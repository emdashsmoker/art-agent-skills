//! 그래픽 카드가 없을 때 쓰는 FLUX.2 klein, Z-Image, MOSS-Image의 CPU 전용 구현.
//!
//! 같은 시드로 생성 엔진과 같은 그림을 만들도록 난수 순서와 계산 순서를 맞췄다.

mod flux2;
mod layers;
mod moss;
mod qwen3;
mod qwen35;
mod tokenizer;
mod vision;
mod zimage;

use std::path::Path;

use anyhow::{Context, Result, bail};
use image::RgbImage;

use crate::imaging::{Size, from_signed_map, to_signed_map};
use crate::nn::Map;
use crate::presets::ModelFiles;
use crate::progress::{self, Progress};
use crate::sd15::Settings;
use crate::sd15::random::TorchRandom;
use crate::sd15::vae::{self, Vae};
use crate::store;
use crate::weights::Weights;
use qwen3::Reading;

/// 잡음을 그림으로 바꾸는 방향을 예측하는 신경망
trait Transformer {
    /// 스텝마다 같은 글 쪽 계산을 미리 끝낸다. `features`는 텍스트 인코더의 결과
    fn prepare_text(&self, features: &[f32]) -> Vec<f32>;

    /// `sigma`는 잡음의 비율. 1은 잡음뿐인 상태.
    /// `reference`는 그림과 함께 읽을 참조 이미지의 잠재 값
    fn predict(&self, latents: &Map, sigma: f32, text: &[f32], reference: Option<&Map>) -> Map;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Flux2,
    ZImage,
    Moss,
}

/// 모델이 읽는 크기에 맞춘 입력 이미지
pub struct Input<'a> {
    pub image: &'a RgbImage,
    /// 잡음을 섞는 정도. 입력 이미지를 참조로 읽는 모델은 쓰지 않는다
    pub strength: f32,
}

/// 입력 이미지를 확산모델이 쓰는 잠재 값으로 바꾼 결과
enum Start {
    /// 그림과 함께 읽는 참조
    Reference(Map),
    /// 잡음을 섞어 출발점으로 쓰는 잠재 이미지
    Initial { latents: Map, strength: f32 },
}

const ZIMAGE_FACTOR: f32 = 0.3611;
const ZIMAGE_SHIFT: f32 = 0.1159;
/// FLUX.2의 VAE가 화소 2칸을 채널로 옮겨 쓰는 배율
const FLUX2_PATCH: usize = 2;

impl Family {
    /// 프롬프트의 뜻을 숫자로 바꾼다. `picture`는 텍스트 인코더가 프롬프트와 함께 읽을 참조 이미지
    fn read(
        self,
        path: &Path,
        prompts: &[&str],
        picture: Option<&vision::Seen>,
    ) -> Result<Vec<Vec<f32>>> {
        let reading = match self {
            Family::Flux2 => Reading {
                reply: "<think>\n\n</think>\n\n",
                length: 512,
                layers: &[9, 18, 27],
            },
            Family::ZImage => Reading {
                reply: "",
                length: 0,
                layers: &[35],
            },
            Family::Moss => return qwen35::encode(path, prompts, picture),
        };
        qwen3::encode(path, prompts, &reading)
    }

    /// (잠재 이미지의 채널 수, 화소 크기와 잠재 이미지 크기의 비율)
    fn latent_shape(self) -> (usize, u32) {
        match self {
            Family::Flux2 | Family::Moss => (128, 16),
            Family::ZImage => (16, 8),
        }
    }

    /// 입력 이미지를 잠재 값으로 바꾼다. 생성 엔진처럼 첫 장의 시드로 분포에서 값을 뽑아 모든 장에 쓴다
    fn encode(self, vae: &Vae, input: &Input, seed: i64) -> Result<Start> {
        let (mean, log_variance) = vae.encode_distribution(&to_signed_map(input.image))?;
        Ok(match self {
            Family::Flux2 | Family::Moss => {
                let mut x = mean.pixel_unshuffle(FLUX2_PATCH);
                let (mean, deviation) = flux2_statistics(vae)?;
                x.for_each_channel(|channel, plane| {
                    let (mean, deviation) = (mean[channel], deviation[channel]);
                    plane.iter_mut().for_each(|v| *v = (*v - mean) / deviation);
                });
                Start::Reference(x)
            }
            Family::ZImage => {
                let sampled = vae::sample(mean, log_variance, &mut TorchRandom::new(seed));
                Start::Initial {
                    latents: sampled.apply(|v| (v - ZIMAGE_SHIFT) * ZIMAGE_FACTOR),
                    strength: input.strength,
                }
            }
        })
    }

    /// 확산모델이 쓰는 잠재 값을 VAE 디코더가 받는 범위와 배치로 바꾼다
    fn to_vae_range(self, vae: &Vae, mut x: Map) -> Result<Map> {
        match self {
            Family::Flux2 | Family::Moss => {
                let (mean, deviation) = flux2_statistics(vae)?;
                x.for_each_channel(|channel, plane| {
                    let (mean, deviation) = (mean[channel], deviation[channel]);
                    plane.iter_mut().for_each(|v| *v = *v * deviation + mean);
                });
                Ok(x.pixel_shuffle(FLUX2_PATCH))
            }
            Family::ZImage => Ok(x.apply(|v| v / ZIMAGE_FACTOR + ZIMAGE_SHIFT)),
        }
    }

    /// 스텝마다 남길 잡음의 비율. 마지막 값은 0
    fn sigmas(self, steps: usize, tokens: usize) -> Vec<f32> {
        if self == Family::Moss {
            return moss::sigmas(steps);
        }
        let sigma = |step: usize| match self {
            Family::Flux2 => {
                let time = 1.0 - step as f64 / steps as f64;
                let shift = flux2_shift(tokens as f64, steps as f64).exp();
                shift / (shift + 1.0 / time - 1.0)
            }
            Family::ZImage => {
                const SHIFT: f64 = 3.0;
                const LAST: f64 = 999.0;
                let time = (LAST - LAST * step as f64 / (steps - 1).max(1) as f64 + 1.0) / 1000.0;
                SHIFT * time / (1.0 + (SHIFT - 1.0) * time)
            }
            Family::Moss => unreachable!("자체 일정을 씀"),
        };
        (0..steps)
            .map(|step| sigma(step) as f32)
            .chain([0.0])
            .collect()
    }
}

/// 토큰이 많을수록 잡음이 많은 구간을 더 자세히 계산한다. 계수는 FLUX.2 배포처가 정한 값
fn flux2_shift(tokens: f64, steps: f64) -> f64 {
    const MANY_TOKENS: f64 = 4300.0;
    let at_200_steps = 0.000_169_27 * tokens + 0.456_666_66;
    if tokens > MANY_TOKENS {
        return at_200_steps;
    }
    let at_10_steps = 8.738_095e-5 * tokens + 1.898_333_3;
    at_200_steps + (at_200_steps - at_10_steps) / 190.0 * (steps - 200.0)
}

/// FLUX.2 잠재 값의 채널별 평균과 표준편차
fn flux2_statistics(vae: &Vae) -> Result<(Vec<f32>, Vec<f32>)> {
    let mean = vae.0.get("bn.running_mean")?.data.to_vec();
    let variance = vae.0.get("bn.running_var")?;
    Ok((mean, variance.data.iter().map(|v| v.sqrt()).collect()))
}

/// 강도만큼의 뒤쪽 스텝만 남긴다. 계산 순서는 생성 엔진과 같고 한 스텝은 항상 남는다
fn keep_by_strength(sigmas: Vec<f32>, strength: f32) -> Vec<f32> {
    if strength >= 1.0 {
        return sigmas;
    }
    let steps = sigmas.len() - 1;
    let kept = ((steps as f32 * strength) as usize).min(steps - 1);
    sigmas[steps - kept - 1..].to_vec()
}

/// 프롬프트를 미리 읽어 둔 확산모델
struct Denoiser {
    transformer: Box<dyn Transformer>,
    prompt: Vec<f32>,
    /// 프롬프트 반영 강도가 1이면 계산하지 않는다
    negative: Option<Vec<f32>>,
}

impl Denoiser {
    fn predict(&self, x: &Map, sigma: f32, guidance: f32, reference: Option<&Map>) -> Map {
        let guided = self.transformer.predict(x, sigma, &self.prompt, reference);
        let Some(negative) = &self.negative else {
            return guided;
        };
        let plain = self.transformer.predict(x, sigma, negative, reference);
        plain.zip(&guided, |plain, guided| plain + guidance * (guided - plain))
    }
}

pub struct Pipeline {
    family: Family,
    denoiser: Option<Denoiser>,
    vae: Vae,
    start: Option<Start>,
}

impl Pipeline {
    /// 모델 파일이 없으면 내려받는다. 텍스트 인코더는 프롬프트를 읽은 뒤 바로 비워 메모리를 아낀다
    pub fn open(
        files: &ModelFiles,
        family: Family,
        settings: &Settings,
        input: Option<&Input>,
    ) -> Result<Self> {
        let ModelFiles::Split {
            diffusion,
            text_encoder,
            vae,
            adapter,
            editor,
        } = files
        else {
            bail!("나뉜 모델 파일이 필요함");
        };
        // 계산을 시작하기 전에 모든 파일을 준비한다
        let vae_path = store::fetch_converted(vae)?;
        let text_path = store::fetch_converted(text_encoder)?;
        let path = store::fetch_converted(diffusion)?;
        let mut adapters: Vec<_> = adapter.iter().collect();
        let mut vision_path = None;
        if let (Some(editor), Some(_)) = (editor, input) {
            adapters.push(&editor.adapter);
            vision_path = Some(store::fetch_converted(&editor.vision)?);
        }
        let adapters = adapters
            .into_iter()
            .map(store::fetch_converted)
            .collect::<Result<Vec<_>>>()?;
        let vae = Vae(Weights::map_safetensors(&vae_path, |name| {
            Some(name.to_string())
        })?);
        // 텍스트 인코더와 확산모델을 올리기 전에 끝내 메모리 사용이 겹치지 않게 함
        let start = input
            .map(|input| family.encode(&vae, input, settings.seed))
            .transpose()?;
        let mut prompts = vec![settings.prompt];
        if settings.guidance > 1.0 {
            prompts.push(settings.negative);
        }
        let picture = vision_path
            .zip(input)
            .map(|(path, input)| vision::encode(&path, input.image))
            .transpose()?;
        let features = family.read(&text_path, &prompts, picture.as_ref())?;
        let transformer: Box<dyn Transformer> = match family {
            Family::Flux2 => Box::new(flux2::Flux2::load(&path)?),
            Family::ZImage => Box::new(zimage::ZImage::load(&path)?),
            Family::Moss => {
                let reference = match &start {
                    Some(Start::Reference(latents)) => Some(latents),
                    _ => None,
                };
                Box::new(moss::Moss::load(&path, &adapters, reference)?)
            }
        };
        let mut texts = features
            .iter()
            .map(|features| transformer.prepare_text(features))
            .collect::<Vec<_>>()
            .into_iter();
        let (prompt, negative) = (texts.next().unwrap_or_default(), texts.next());
        Ok(Self {
            family,
            denoiser: Some(Denoiser {
                transformer,
                prompt,
                negative,
            }),
            vae,
            start,
        })
    }

    /// 마지막 장이면 확산모델을 비운 뒤 화소로 바꿔 메모리를 아낀다
    pub fn generate(&mut self, settings: &Settings, size: Size, is_last: bool) -> Result<RgbImage> {
        let denoiser = self
            .denoiser
            .as_ref()
            .context("마지막 장까지 생성을 마친 모델")?;
        let (channels, scale) = self.family.latent_shape();
        let latent = Size {
            width: size.width / scale,
            height: size.height / scale,
        };
        let mut x = TorchRandom::new(settings.seed).normal_map(channels, latent);
        let mut sigmas = self.family.sigmas(settings.steps, x.h * x.w);
        let mut reference = None;
        match &self.start {
            Some(Start::Reference(latents)) => reference = Some(latents),
            Some(Start::Initial { latents, strength }) => {
                sigmas = keep_by_strength(sigmas, *strength);
                let noise = sigmas[0];
                x = x.zip(latents, |x, latent| latent * (1.0 - noise) + x * noise);
            }
            None => {}
        }
        for (index, pair) in sigmas.windows(2).enumerate() {
            progress::show(Progress::Step {
                current: index as u64 + 1,
                total: sigmas.len() as u64 - 1,
            });
            let direction = denoiser.predict(&x, pair[0], settings.guidance, reference);
            let step = pair[1] - pair[0];
            x = x.zip(&direction, |x, direction| x + step * direction);
        }
        progress::show(Progress::Finished);
        if is_last {
            self.denoiser = None;
        }
        Ok(from_signed_map(
            &self
                .vae
                .decode_full(self.family.to_vae_range(&self.vae, x)?)?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 기준은 생성 엔진의 계산 순서: 강도에 스텝 수를 곱해 내림한 수의 스텝을 건너뛰고 남긴다
    #[test]
    fn strength_keeps_the_last_steps() {
        let sigmas = vec![1.0, 0.8, 0.6, 0.3, 0.0];
        assert_eq!(keep_by_strength(sigmas.clone(), 1.0), sigmas);
        assert_eq!(keep_by_strength(sigmas.clone(), 0.5), [0.8, 0.6, 0.3, 0.0]);
        assert_eq!(
            keep_by_strength(sigmas.clone(), 0.99),
            [1.0, 0.8, 0.6, 0.3, 0.0]
        );
        assert_eq!(keep_by_strength(sigmas, 0.1), [0.3, 0.0]);
    }

    /// 기준값은 생성 엔진의 계산식을 배정밀도로 계산한 결과
    #[test]
    fn schedules_match_reference() {
        let cases: [(Family, usize, usize, &[f32]); 4] = [
            (Family::Moss, 4, 1024, &[1.0, 0.910, 0.717, 0.024, 0.0]),
            (Family::Moss, 1, 1024, &[1.0, 0.0]),
            (Family::Flux2, 2, 624, &[1.0, 0.881_99, 0.0]),
            (Family::ZImage, 2, 2496, &[1.0, 0.002_994, 0.0]),
        ];
        for (family, steps, tokens, expected) in cases {
            for (sigma, expected) in family.sigmas(steps, tokens).into_iter().zip(expected) {
                assert!((sigma - expected).abs() < 1e-5, "{sigma} {expected}");
            }
        }
    }
}
