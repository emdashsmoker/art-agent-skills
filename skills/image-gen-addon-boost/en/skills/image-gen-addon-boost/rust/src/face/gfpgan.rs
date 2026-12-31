//! GFPGAN v1.3 (clean architecture). Sharpens blurry faces.
//! A U-Net produces face features and a style code, and a StyleGAN2 decoder redraws the face.

use anyhow::Result;

use crate::nn::{Map, Padding, conv2d};
use crate::weights::Weights;

const SLOPE: f32 = 0.2;
const STYLE_SIZE: usize = 512;
/// Number of halvings from 512 to 4
const LEVELS: usize = 7;
/// Seed of the texture noise. The original package differs on every run, so it is fixed for reproducibility
const NOISE_SEED: u64 = 0;

pub struct Gfpgan(pub Weights);

impl Gfpgan {
    /// Restores an aligned 512x512 face (from -1 to 1)
    pub fn restore(&self, face: &Map) -> Result<Map> {
        let mut x = self
            .0
            .conv("conv_body_first", face, 1, Padding::Zero(0))?
            .leaky_relu(SLOPE);
        let mut skips = Vec::with_capacity(LEVELS);
        for i in 0..LEVELS {
            x = self.residual(&format!("conv_body_down.{i}"), &x, |x| {
                x.resize_bilinear(x.h / 2, x.w / 2)
            })?;
            skips.push(x.clone());
        }
        x = self.0.conv_same("final_conv", &x)?.leaky_relu(SLOPE);
        let styles = self.0.linear("final_linear", &x.data)?;
        let mut conditions = Vec::with_capacity(LEVELS);
        for (i, skip) in skips.iter().rev().enumerate() {
            x = self.residual(&format!("conv_body_up.{i}"), &x.plus(skip), |x| {
                x.resize_bilinear(x.h * 2, x.w * 2)
            })?;
            let scale = self.condition(&format!("condition_scale.{i}"), &x)?;
            conditions.push((scale, self.condition(&format!("condition_shift.{i}"), &x)?));
        }
        self.decode(&styles, &conditions)
    }

    fn residual(&self, name: &str, x: &Map, rescale: impl Fn(&Map) -> Map) -> Result<Map> {
        let out = self
            .0
            .conv_same(&format!("{name}.conv1"), x)?
            .leaky_relu(SLOPE);
        let out = self
            .0
            .conv_same(&format!("{name}.conv2"), &rescale(&out))?
            .leaky_relu(SLOPE);
        Ok(out.plus(&self.0.conv_same(&format!("{name}.skip"), &rescale(x))?))
    }

    fn condition(&self, name: &str, x: &Map) -> Result<Map> {
        let out = self.0.conv_same(&format!("{name}.0"), x)?.leaky_relu(SLOPE);
        self.0.conv_same(&format!("{name}.2"), &out)
    }

    fn decode(&self, styles: &[f32], conditions: &[(Map, Map)]) -> Result<Map> {
        let style = |i: usize| &styles[i * STYLE_SIZE..(i + 1) * STYLE_SIZE];
        let mut noise = Noise(NOISE_SEED);
        let constant = self.0.get("stylegan_decoder.constant_input.weight")?;
        let start = Map::new(
            constant.shape[1],
            constant.shape[2],
            constant.shape[3],
            constant.data.to_vec(),
        );
        let mut x = self.style_conv("style_conv1", &start, style(0), &mut noise)?;
        let mut image = self.to_rgb("to_rgb1", &x, style(1))?;
        for (i, (scale, shift)) in conditions.iter().enumerate() {
            let up = x.resize_bilinear(x.h * 2, x.w * 2);
            x = self.style_conv(
                &format!("style_convs.{}", i * 2),
                &up,
                style(i * 2 + 1),
                &mut noise,
            )?;
            // U-Net features are applied to only half of the channels, which keeps the look of the original
            let (same, modulated) = {
                let half = x.c / 2;
                x.split(half)
            };
            x = Map::concat(&[&same, &modulated.zip(scale, |a, b| a * b).plus(shift)]);
            x = self.style_conv(
                &format!("style_convs.{}", i * 2 + 1),
                &x,
                style(i * 2 + 2),
                &mut noise,
            )?;
            let rgb = self.to_rgb(&format!("to_rgbs.{i}"), &x, style(i * 2 + 3))?;
            image = rgb.plus(&image.resize_bilinear(image.h * 2, image.w * 2));
        }
        Ok(image)
    }

    fn modulated_conv(&self, name: &str, x: &Map, style: &[f32], demodulate: bool) -> Result<Map> {
        let factors = self.0.linear(&format!("{name}.modulation"), style)?;
        let weight = self.0.get(&format!("{name}.weight"))?;
        let shape = &weight.shape[1..];
        let (kernel_len, filter_len) = (shape[2] * shape[3], shape[1] * shape[2] * shape[3]);
        let mut kernel = weight.data.to_vec();
        for filter in kernel.chunks_mut(filter_len) {
            filter
                .iter_mut()
                .enumerate()
                .for_each(|(i, v)| *v *= factors[i / kernel_len]);
            if demodulate {
                let scale = (filter.iter().map(|v| v * v).sum::<f32>() + 1e-8)
                    .sqrt()
                    .recip();
                filter.iter_mut().for_each(|v| *v *= scale);
            }
        }
        Ok(conv2d(
            x,
            shape,
            &kernel,
            None,
            1,
            Padding::Zero(shape[2] / 2),
        ))
    }

    fn style_conv(&self, name: &str, x: &Map, style: &[f32], noise: &mut Noise) -> Result<Map> {
        let name = format!("stylegan_decoder.{name}");
        let mut out = self.modulated_conv(&format!("{name}.modulated_conv"), x, style, true)?;
        let strength = self.0.get(&format!("{name}.weight"))?.data[0];
        let bias = &self.0.get(&format!("{name}.bias"))?.data;
        let field: Vec<f32> = (0..out.h * out.w)
            .map(|_| noise.next() * strength)
            .collect();
        out.for_each_channel(|c, plane| {
            plane
                .iter_mut()
                .zip(&field)
                .for_each(|(v, n)| *v = *v * std::f32::consts::SQRT_2 + n + bias[c]);
        });
        Ok(out.leaky_relu(SLOPE))
    }

    fn to_rgb(&self, name: &str, x: &Map, style: &[f32]) -> Result<Map> {
        let name = format!("stylegan_decoder.{name}");
        let mut out = self.modulated_conv(&format!("{name}.modulated_conv"), x, style, false)?;
        let bias = &self.0.get(&format!("{name}.bias"))?.data;
        out.for_each_channel(|c, plane| plane.iter_mut().for_each(|v| *v += bias[c]));
        Ok(out)
    }
}

/// Random numbers from the standard normal distribution (SplitMix64 and the Box-Muller transform)
struct Noise(u64);

impl Noise {
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn next(&mut self) -> f32 {
        let radius = (-2.0 * (1.0 - self.uniform()).ln()).sqrt();
        (radius * (std::f64::consts::TAU * self.uniform()).cos()) as f32
    }
}
