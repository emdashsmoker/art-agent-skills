//! CPU-only implementation of FLUX.2 klein, Z-Image and MOSS-Image, used when there is no graphics card.
//!
//! The order of random numbers and of computation is matched so that the same seed gives the same picture as the generation engine.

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

/// A network that predicts the direction that turns noise into a picture
trait Transformer {
    /// Finishes the text-side computation, which is the same in every step, in advance. `features` is the result of the text encoder
    fn prepare_text(&self, features: &[f32]) -> Vec<f32>;

    /// `sigma` is the share of noise. 1 means noise only.
    /// `reference` holds the latents of the reference image to read together with the picture
    fn predict(&self, latents: &Map, sigma: f32, text: &[f32], reference: Option<&Map>) -> Map;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Flux2,
    ZImage,
    Moss,
}

/// The input image fitted to the size the model reads
pub struct Input<'a> {
    pub image: &'a RgbImage,
    /// How much noise is mixed in. Models that read the input image as a reference do not use it
    pub strength: f32,
}

/// The input image turned into the latents the diffusion model uses
enum Start {
    /// A reference read together with the picture
    Reference(Map),
    /// A latent image mixed with noise and used as the starting point
    Initial { latents: Map, strength: f32 },
}

const ZIMAGE_FACTOR: f32 = 0.3611;
const ZIMAGE_SHIFT: f32 = 0.1159;
/// Factor by which the FLUX.2 VAE moves 2 pixels into channels
const FLUX2_PATCH: usize = 2;

impl Family {
    /// Turns the meaning of the prompts into numbers. `picture` is the reference image the text encoder reads together with the prompt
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

    /// (number of latent channels, ratio of pixel size to latent size)
    fn latent_shape(self) -> (usize, u32) {
        match self {
            Family::Flux2 | Family::Moss => (128, 16),
            Family::ZImage => (16, 8),
        }
    }

    /// Turns the input image into latents. Like the generation engine, it draws values from the distribution with the seed of the first image and uses them for every image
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

    /// Converts the latents of the diffusion model to the range and layout the VAE decoder takes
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

    /// Share of noise to leave at each step. The last value is 0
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
            Family::Moss => unreachable!("uses a schedule of its own"),
        };
        (0..steps)
            .map(|step| sigma(step) as f32)
            .chain([0.0])
            .collect()
    }
}

/// With more tokens, the noisy range is computed in more detail. The coefficients were set by the publisher of FLUX.2
fn flux2_shift(tokens: f64, steps: f64) -> f64 {
    const MANY_TOKENS: f64 = 4300.0;
    let at_200_steps = 0.000_169_27 * tokens + 0.456_666_66;
    if tokens > MANY_TOKENS {
        return at_200_steps;
    }
    let at_10_steps = 8.738_095e-5 * tokens + 1.898_333_3;
    at_200_steps + (at_200_steps - at_10_steps) / 190.0 * (steps - 200.0)
}

/// Mean and standard deviation of FLUX.2 latents by channel
fn flux2_statistics(vae: &Vae) -> Result<(Vec<f32>, Vec<f32>)> {
    let mean = vae.0.get("bn.running_mean")?.data.to_vec();
    let variance = vae.0.get("bn.running_var")?;
    Ok((mean, variance.data.iter().map(|v| v.sqrt()).collect()))
}

/// Keeps only as many of the last steps as the strength allows. The order of computation matches the generation engine, and one step always remains
fn keep_by_strength(sigmas: Vec<f32>, strength: f32) -> Vec<f32> {
    if strength >= 1.0 {
        return sigmas;
    }
    let steps = sigmas.len() - 1;
    let kept = ((steps as f32 * strength) as usize).min(steps - 1);
    sigmas[steps - kept - 1..].to_vec()
}

/// A diffusion model with the prompt already read
struct Denoiser {
    transformer: Box<dyn Transformer>,
    prompt: Vec<f32>,
    /// Not computed when the guidance is 1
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
    /// Downloads the model files when they are missing. The text encoder is released right after it reads the prompt, to save memory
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
            bail!("separate model files are required");
        };
        // Prepares every file before the computation starts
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
        // Finishes before the text encoder and the diffusion model are loaded, so that their memory use does not overlap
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

    /// For the last image, releases the diffusion model before converting to pixels, to save memory
    pub fn generate(&mut self, settings: &Settings, size: Size, is_last: bool) -> Result<RgbImage> {
        let denoiser = self
            .denoiser
            .as_ref()
            .context("a model that already finished the last image")?;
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

    /// The reference is the computation order of the generation engine: it keeps as many of the last steps as the strength times the step count, rounded down, plus one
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

    /// Reference values computed in double precision with the formula of the generation engine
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
