//! 그래픽 카드가 없을 때 쓰는 Stable Diffusion 1.5 계열의 CPU 전용 구현.
//!
//! 같은 시드로 PyTorch(diffusers)와 같은 그림을 만들도록 난수 순서와 샘플러 계산을 맞췄다.

mod prompt;
pub mod random;
mod sampler;
mod text;
mod unet;
pub mod vae;

use std::path::Path;

use anyhow::{Result, bail};
use image::RgbImage;

use crate::amx;
use crate::imaging::{self, Size};
use crate::nn::Map;
use crate::presets::ModelFiles;
use crate::store;
use crate::weights::Weights;
use random::TorchRandom;
pub use sampler::Sampler;
use sampler::Schedule;
use text::TextEncoder;
use unet::UNet;
use vae::Vae;

/// 화소 크기와 잠재 공간 크기의 비율
const LATENT_SCALE: u32 = 8;
const LATENT_CHANNELS: usize = 4;

pub struct Pipeline {
    text: TextEncoder,
    unet: UNet,
    vae: Vae,
    sampler: Sampler,
}

pub struct Settings<'a> {
    pub prompt: &'a str,
    pub negative: &'a str,
    pub steps: usize,
    /// 1 이하이면 부정 프롬프트를 계산하지 않는다
    pub guidance: f32,
    pub seed: i64,
}

/// 원본 이미지에서 다시 그릴 부위
pub struct Repaint<'a> {
    pub image: &'a RgbImage,
    /// 다시 그릴 화소가 참인 행 우선 배열
    pub mask: &'a [bool],
    pub strength: f64,
}

impl Pipeline {
    /// 모델 파일이 없으면 내려받아 연다
    pub fn open(files: &ModelFiles, sampler: Sampler) -> Result<Self> {
        let (text, unet, vae) = match files {
            ModelFiles::Folder { parts } => {
                // 계산을 시작하기 전에 모든 파일을 준비한다
                let paths = parts
                    .iter()
                    .map(store::fetch_converted)
                    .collect::<Result<Vec<_>>>()?;
                let part = |index: usize| {
                    Weights::map_safetensors(&paths[index], |name| Some(name.to_string()))
                };
                (part(2)?, part(0)?, part(1)?)
            }
            ModelFiles::Split { .. } => bail!("CPU 전용 구현이 없는 모델"),
        };
        Ok(Self {
            text: TextEncoder(text),
            unet: UNet(unet),
            vae: Vae(vae),
            sampler,
        })
    }

    pub fn merge_lora(&mut self, path: &Path) -> Result<()> {
        self.unet
            .merge_lora(&Weights::map_safetensors(path, |name| {
                Some(name.to_string())
            })?)
    }

    pub fn generate(&self, settings: &Settings, size: Size) -> Result<RgbImage> {
        let _fast = amx::Scope::new();
        let mut random = TorchRandom::new(settings.seed);
        let schedule = Schedule::new(self.sampler, settings.steps, 1.0)?;
        let latent = Size {
            width: size.width / LATENT_SCALE,
            height: size.height / LATENT_SCALE,
        };
        let noise = random.normal_map(LATENT_CHANNELS, latent);
        let guide = Guide::new(&self.text, settings)?;
        let latents = schedule.run(noise, &mut random, |x, timestep| {
            guide.predict(&self.unet, x, timestep)
        })?;
        self.vae.decode(&latents)
    }

    /// 잡음을 섞은 `image`에서 출발해 그린다. `strength`가 클수록 잡음을 많이 섞어 `image`가 적게 남는다
    pub fn transform(
        &self,
        settings: &Settings,
        image: &RgbImage,
        strength: f64,
    ) -> Result<RgbImage> {
        let _fast = amx::Scope::new();
        let mut random = TorchRandom::new(settings.seed);
        let schedule = Schedule::new(self.sampler, settings.steps, strength)?;
        let encoded = self
            .vae
            .encode(&imaging::to_signed_map(image), &mut random)?;
        let latent = Size {
            width: encoded.w as u32,
            height: encoded.h as u32,
        };
        let noise = random.normal_map(LATENT_CHANNELS, latent);
        let start = schedule.add_noise(&encoded, noise);
        let guide = Guide::new(&self.text, settings)?;
        let latents = schedule.run(start, &mut random, |x, timestep| {
            guide.predict(&self.unet, x, timestep)
        })?;
        self.vae.decode(&latents)
    }

    /// 인페인팅 전용 U-Net은 잠재 이미지, 마스크, 가린 원본을 함께 입력받는다
    pub fn repaint(&self, settings: &Settings, repaint: &Repaint) -> Result<RgbImage> {
        let _fast = amx::Scope::new();
        let mut random = TorchRandom::new(settings.seed);
        let schedule = Schedule::new(self.sampler, settings.steps, repaint.strength)?;
        let size = imaging::size_of(repaint.image);
        let original = imaging::to_signed_map(repaint.image);
        let latent = Size {
            width: size.width / LATENT_SCALE,
            height: size.height / LATENT_SCALE,
        };
        // 강도가 1이면 원본의 잠재 이미지가 필요 없다. 난수 순서를 맞추려면 이때 난수도 쓰지 않아야 함
        let encoded = if repaint.strength < 1.0 {
            Some(self.vae.encode(&original, &mut random)?)
        } else {
            None
        };
        let noise = random.normal_map(LATENT_CHANNELS, latent);
        let start = match &encoded {
            Some(encoded) => schedule.add_noise(encoded, noise),
            None => noise,
        };
        let mut masked = original;
        masked.for_each_channel(|_, plane| {
            plane
                .iter_mut()
                .zip(repaint.mask)
                .filter(|(_, hidden)| **hidden)
                .for_each(|(v, _)| *v = 0.0);
        });
        let masked = self.vae.encode(&masked, &mut random)?;
        let mask = latent_mask(repaint.mask, size, &masked);
        let guide = Guide::new(&self.text, settings)?;
        let latents = schedule.run(start, &mut random, |x, timestep| {
            guide.predict(&self.unet, &Map::concat(&[x, &mask, &masked]), timestep)
        })?;
        self.vae.decode(&latents)
    }
}

/// 잠재 공간 칸마다 왼쪽 위 화소의 마스크 값을 쓴다
fn latent_mask(mask: &[bool], size: Size, latent: &Map) -> Map {
    let scale = LATENT_SCALE as usize;
    let value = |i: usize| mask[(i / latent.w * size.width as usize + i % latent.w) * scale];
    let data = (0..latent.h * latent.w)
        .map(|i| if value(i) { 1.0 } else { 0.0 })
        .collect();
    Map::new(1, latent.h, latent.w, data)
}

/// 프롬프트와 부정 프롬프트의 예측을 합쳐 프롬프트 반영 강도를 조절한다
struct Guide {
    prompt: Vec<f32>,
    negative: Option<Vec<f32>>,
    strength: f32,
}

impl Guide {
    fn new(encoder: &TextEncoder, settings: &Settings) -> Result<Self> {
        let negative = if settings.guidance > 1.0 {
            Some(encoder.encode(settings.negative)?)
        } else {
            None
        };
        Ok(Self {
            prompt: encoder.encode(settings.prompt)?,
            negative,
            strength: settings.guidance,
        })
    }

    fn predict(&self, unet: &UNet, x: &Map, timestep: f32) -> Result<Map> {
        let guided = unet.predict(x, timestep, &self.prompt)?;
        let Some(negative) = &self.negative else {
            return Ok(guided);
        };
        let plain = unet.predict(x, timestep, negative)?;
        Ok(plain.zip(&guided, |plain, guided| {
            plain + self.strength * (guided - plain)
        }))
    }
}
