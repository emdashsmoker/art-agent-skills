//! The VAE that converts between latent images and pixel images. The light model uses a small decoder (TAESD architecture).

use anyhow::Result;
use image::RgbImage;

use super::LATENT_CHANNELS;
use super::random::TorchRandom;
use super::unet::resnet;
use crate::imaging::{Size, from_signed_map};
use crate::nn::{Attention, Map, Padding, transpose};
use crate::weights::Weights;

const EPS: f64 = 1e-6;
const LATENT_FACTOR: f32 = 0.18215;
/// Limit of the latent values the small decoder takes
const TINY_LIMIT: f32 = 3.0;

/// Draws one value from the distribution given by a mean and a variance
pub fn sample(mean: Map, log_variance: Map, random: &mut TorchRandom) -> Map {
    const LOG_VARIANCE_RANGE: (f32, f32) = (-30.0, 20.0);
    // Single-precision results of the exponential function differ by operating system, so it is computed in double precision to give the same picture
    let deviation = log_variance.apply(|v| {
        let limited = v.clamp(LOG_VARIANCE_RANGE.0, LOG_VARIANCE_RANGE.1);
        (0.5 * limited as f64).exp() as f32
    });
    let noise = random.normal_map(
        mean.c,
        Size {
            width: mean.w as u32,
            height: mean.h as u32,
        },
    );
    mean.plus(&deviation.zip(&noise, |d, n| d * n))
}

pub struct Vae(pub Weights);

impl Vae {
    pub fn decode(&self, latents: &Map) -> Result<RgbImage> {
        let decoded = if self.0.has("decoder.layers.0.weight") {
            self.decode_tiny(latents)?
        } else {
            self.decode_full(latents.clone().apply(|v| v / LATENT_FACTOR))?
        };
        Ok(from_signed_map(&decoded))
    }

    /// `latents` holds values in the range the encoder outputs
    pub fn decode_full(&self, mut latents: Map) -> Result<Map> {
        if self.0.has("post_quant_conv.weight") {
            latents = self.0.conv_same("post_quant_conv", &latents)?;
        }
        let x = self.0.conv_same("decoder.conv_in", &latents)?;
        let mut x = self.middle("decoder.mid_block", x)?;
        for level in self.levels("decoder.up_blocks") {
            x = self.resnets(&level, x)?;
            let sampler = format!("{level}.upsamplers.0.conv");
            if self.0.has(&format!("{sampler}.weight")) {
                x = self
                    .0
                    .conv_same(&sampler, &x.resize_nearest(x.h * 2, x.w * 2))?;
            }
        }
        self.output("decoder", x)
    }

    /// `image` ranges from -1 to 1. Draws one sample at random from the distribution the encoder gives
    pub fn encode(&self, image: &Map, random: &mut TorchRandom) -> Result<Map> {
        let (mean, log_variance) = self.encode_distribution(image)?;
        debug_assert_eq!(mean.c, LATENT_CHANNELS);
        Ok(sample(mean, log_variance, random).apply(|v| v * LATENT_FACTOR))
    }

    /// Distribution of latents for a pixel image. (mean, log of variance)
    pub fn encode_distribution(&self, image: &Map) -> Result<(Map, Map)> {
        let mut x = self.0.conv_same("encoder.conv_in", image)?;
        for level in self.levels("encoder.down_blocks") {
            x = self.resnets(&level, x)?;
            let sampler = format!("{level}.downsamplers.0.conv");
            if self.0.has(&format!("{sampler}.weight")) {
                x = self.0.conv(&sampler, &x, 2, Padding::ZeroRightBottom(1))?;
            }
        }
        let mut x = self.output("encoder", self.middle("encoder.mid_block", x)?)?;
        if self.0.has("quant_conv.weight") {
            x = self.0.conv_same("quant_conv", &x)?;
        }
        let channels = x.c / 2;
        Ok(x.split(channels))
    }

    fn levels(&self, name: &str) -> impl Iterator<Item = String> {
        (0..)
            .map(move |level| format!("{name}.{level}"))
            .take_while(|level| self.0.has(&format!("{level}.resnets.0.conv1.weight")))
    }

    fn resnets(&self, level: &str, mut x: Map) -> Result<Map> {
        for name in (0..).map(|index| format!("{level}.resnets.{index}")) {
            if !self.0.has(&format!("{name}.conv1.weight")) {
                break;
            }
            x = resnet(&self.0, &name, x, None, EPS)?;
        }
        Ok(x)
    }

    fn middle(&self, name: &str, x: Map) -> Result<Map> {
        let x = resnet(&self.0, &format!("{name}.resnets.0"), x, None, EPS)?;
        let x = self.attention(&format!("{name}.attentions.0"), x)?;
        resnet(&self.0, &format!("{name}.resnets.1"), x, None, EPS)
    }

    fn attention(&self, name: &str, x: Map) -> Result<Map> {
        let tokens = x.h * x.w;
        let mut normed = x.clone();
        self.0
            .group_norm(&format!("{name}.group_norm"), &mut normed, EPS)?;
        let rows = transpose(&normed.data, x.c, tokens);
        let project = |part: &str| self.0.linear(&format!("{name}.{part}"), &rows);
        let (query, key, value) = (project("to_q")?, project("to_k")?, project("to_v")?);
        let mixed = Attention {
            query: &query,
            key: &key,
            value: &value,
            width: x.c,
            heads: 1,
            key_heads: 1,
            causal: false,
        }
        .run();
        let mixed = self.0.linear(&format!("{name}.to_out.0"), &mixed)?;
        Ok(Map::new(x.c, x.h, x.w, transpose(&mixed, tokens, x.c)).plus(&x))
    }

    fn output(&self, side: &str, mut x: Map) -> Result<Map> {
        self.0
            .group_norm(&format!("{side}.conv_norm_out"), &mut x, EPS)?;
        self.0.conv_same(&format!("{side}.conv_out"), &x.silu())
    }

    /// Numbers without weights are activation functions (number 1) or 2x enlargement
    fn decode_tiny(&self, latents: &Map) -> Result<Map> {
        const LAST_LAYER: usize = 18;
        let mut x = latents
            .clone()
            .apply(|v| (v / TINY_LIMIT).tanh() * TINY_LIMIT);
        for index in 0..=LAST_LAYER {
            let name = format!("decoder.layers.{index}");
            x = if self.0.has(&format!("{name}.conv.0.weight")) {
                self.tiny_block(&name, x)?
            } else if self.0.has(&format!("{name}.weight")) {
                self.0.conv_same(&name, &x)?
            } else if index == 1 {
                x.relu()
            } else {
                x.resize_nearest(x.h * 2, x.w * 2)
            };
        }
        // The small decoder outputs values from 0 to 1
        Ok(x.apply(|v| v * 2.0 - 1.0))
    }

    fn tiny_block(&self, name: &str, x: Map) -> Result<Map> {
        let out = self.0.conv_same(&format!("{name}.conv.0"), &x)?.relu();
        let out = self.0.conv_same(&format!("{name}.conv.2"), &out)?.relu();
        Ok(self
            .0
            .conv_same(&format!("{name}.conv.4"), &out)?
            .plus(&x)
            .relu())
    }
}
