//! CPU-only implementation of the Stable Diffusion 1.5 family, for use without a graphics card.
//!
//! The order of random numbers and the sampler computation are matched so that the same seed gives the same picture as PyTorch (diffusers).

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

/// Ratio of pixel size to latent size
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
    /// At 1 or below, the negative prompt is not computed
    pub guidance: f32,
    pub seed: i64,
}

/// The part of the original image to redraw
pub struct Repaint<'a> {
    pub image: &'a RgbImage,
    /// A row-major array that is true at the pixels to redraw
    pub mask: &'a [bool],
    pub strength: f64,
}

impl Pipeline {
    /// Opens the model files, and downloads them when they are missing
    pub fn open(files: &ModelFiles, sampler: Sampler) -> Result<Self> {
        let (text, unet, vae) = match files {
            ModelFiles::Folder { parts } => {
                // Prepares every file before the computation starts
                let paths = parts
                    .iter()
                    .map(store::fetch_converted)
                    .collect::<Result<Vec<_>>>()?;
                let part = |index: usize| {
                    Weights::map_safetensors(&paths[index], |name| Some(name.to_string()))
                };
                (part(2)?, part(0)?, part(1)?)
            }
            ModelFiles::Split { .. } => bail!("a model without a CPU-only implementation"),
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

    /// Draws from `image` mixed with noise. A larger `strength` mixes in more noise and leaves less of `image`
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

    /// The U-Net made for inpainting takes the latent image, the mask and the masked original together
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
        // At a strength of 1 the latents of the original are not needed. To match the order of random numbers, none may be drawn in this case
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

/// For each latent cell, uses the mask value of its top left pixel
fn latent_mask(mask: &[bool], size: Size, latent: &Map) -> Map {
    let scale = LATENT_SCALE as usize;
    let value = |i: usize| mask[(i / latent.w * size.width as usize + i % latent.w) * scale];
    let data = (0..latent.h * latent.w)
        .map(|i| if value(i) { 1.0 } else { 0.0 })
        .collect();
    Map::new(1, latent.h, latent.w, data)
}

/// Combines the predictions of the prompt and the negative prompt to control how strongly the prompt is reflected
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
