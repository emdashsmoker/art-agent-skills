//! U-Net of the Stable Diffusion 1.5 family.
//! The block layout differs by model, so it runs in order only the layers that have weight names.

use anyhow::{Context, Result};
use rayon::prelude::*;

use crate::nn::{Attention, Map, Padding, matmul, transpose};
use crate::simd;
use crate::weights::Weights;

const HEADS: usize = 8;
const RESNET_EPS: f64 = 1e-5;
const TRANSFORMER_EPS: f64 = 1e-6;
/// Longest period of the sine waves that represent the training step number
const MAX_PERIOD: f32 = 10_000.0;

pub struct UNet(pub Weights);

impl UNet {
    /// Predicts the noise mixed into the latent image. `context` is the output of the text encoder
    pub fn predict(&self, x: &Map, timestep: f32, context: &[f32]) -> Result<Map> {
        let time = self.time_embedding(timestep)?;
        let mut x = self.0.conv_same("conv_in", x)?;
        let mut skips = vec![x.clone()];
        for level in (0..)
            .map(|level| format!("down_blocks.{level}"))
            .take_while(|level| self.has_resnet(level, 0))
        {
            for index in (0..).take_while(|&index| self.has_resnet(&level, index)) {
                x = self.layer(&level, index, x, &time, context)?;
                skips.push(x.clone());
            }
            let sampler = format!("{level}.downsamplers.0.conv");
            if self.0.has(&format!("{sampler}.weight")) {
                x = self.0.conv(&sampler, &x, 2, Padding::Zero(1))?;
                skips.push(x.clone());
            }
        }
        if self.has_resnet("mid_block", 0) {
            x = self.layer("mid_block", 0, x, &time, context)?;
            x = resnet(&self.0, "mid_block.resnets.1", x, Some(&time), RESNET_EPS)?;
        }
        for level in (0..)
            .map(|level| format!("up_blocks.{level}"))
            .take_while(|level| self.has_resnet(level, 0))
        {
            for index in (0..).take_while(|&index| self.has_resnet(&level, index)) {
                let skip = skips.pop().context("U-Net block layout does not match")?;
                x = self.layer(&level, index, Map::concat(&[&x, &skip]), &time, context)?;
            }
            let sampler = format!("{level}.upsamplers.0.conv");
            if self.0.has(&format!("{sampler}.weight")) {
                // A size that was odd when it was halved differs from twice the half, so it is matched to the size of the layer to join next
                let (h, w) = skips
                    .last()
                    .map_or((x.h * 2, x.w * 2), |skip| (skip.h, skip.w));
                x = self.0.conv_same(&sampler, &x.resize_nearest(h, w))?;
            }
        }
        self.0.group_norm("conv_norm_out", &mut x, RESNET_EPS)?;
        self.0.conv_same("conv_out", &x.silu())
    }

    fn has_resnet(&self, level: &str, index: usize) -> bool {
        self.0.has(&format!("{level}.resnets.{index}.conv1.weight"))
    }

    /// A residual block and the transformer that follows it (only when present)
    fn layer(
        &self,
        level: &str,
        index: usize,
        x: Map,
        time: &[f32],
        context: &[f32],
    ) -> Result<Map> {
        let x = resnet(
            &self.0,
            &format!("{level}.resnets.{index}"),
            x,
            Some(time),
            RESNET_EPS,
        )?;
        let attention = format!("{level}.attentions.{index}");
        if self.0.has(&format!("{attention}.norm.weight")) {
            self.transformer(&attention, x, context)
        } else {
            Ok(x)
        }
    }

    fn time_embedding(&self, timestep: f32) -> Result<Vec<f32>> {
        let half = self.0.shape("time_embedding.linear_1.weight")?[1] / 2;
        let angle = |i: usize| timestep * (-MAX_PERIOD.ln() * i as f32 / half as f32).exp();
        let waves: Vec<f32> = (0..half)
            .map(|i| angle(i).cos())
            .chain((0..half).map(|i| angle(i).sin()))
            .collect();
        let mut hidden = self.0.linear("time_embedding.linear_1", &waves)?;
        simd::silu(&mut hidden);
        self.0.linear("time_embedding.linear_2", &hidden)
    }

    fn transformer(&self, name: &str, x: Map, context: &[f32]) -> Result<Map> {
        let tokens = x.h * x.w;
        let mut normed = x.clone();
        self.0
            .group_norm(&format!("{name}.norm"), &mut normed, TRANSFORMER_EPS)?;
        let mut rows = self.0.linear(
            &format!("{name}.proj_in"),
            &transpose(&normed.data, x.c, tokens),
        )?;
        let block = format!("{name}.transformer_blocks.0");
        let normed = self.0.layer_norm(&format!("{block}.norm1"), &rows)?;
        add_rows(
            &mut rows,
            &self.attention(&format!("{block}.attn1"), &normed, &normed)?,
        );
        let normed = self.0.layer_norm(&format!("{block}.norm2"), &rows)?;
        add_rows(
            &mut rows,
            &self.attention(&format!("{block}.attn2"), &normed, context)?,
        );
        let normed = self.0.layer_norm(&format!("{block}.norm3"), &rows)?;
        add_rows(
            &mut rows,
            &self.feed_forward(&format!("{block}.ff.net"), &normed)?,
        );
        let rows = self.0.linear(&format!("{name}.proj_out"), &rows)?;
        Ok(Map::new(x.c, x.h, x.w, transpose(&rows, tokens, x.c)).plus(&x))
    }

    fn attention(&self, name: &str, rows: &[f32], context: &[f32]) -> Result<Vec<f32>> {
        let query = self.0.linear(&format!("{name}.to_q"), rows)?;
        let key = self.0.linear(&format!("{name}.to_k"), context)?;
        let value = self.0.linear(&format!("{name}.to_v"), context)?;
        let width = self.0.shape(&format!("{name}.to_q.weight"))?[0];
        let mixed = Attention {
            query: &query,
            key: &key,
            value: &value,
            width,
            heads: HEADS,
            key_heads: HEADS,
            causal: false,
        }
        .run();
        self.0.linear(&format!("{name}.to_out.0"), &mixed)
    }

    /// One half is used as values, and the other half passes through GELU and serves as the gate that filters them
    fn feed_forward(&self, name: &str, rows: &[f32]) -> Result<Vec<f32>> {
        let expanded = self.0.linear(&format!("{name}.0.proj"), rows)?;
        let width = self.0.shape(&format!("{name}.0.proj.weight"))?[0] / 2;
        let mut gated = vec![0.0; expanded.len() / 2];
        gated
            .par_chunks_mut(width)
            .zip(expanded.par_chunks(width * 2))
            .for_each(|(out, row)| {
                let (values, gates) = row.split_at(width);
                out.copy_from_slice(gates);
                simd::gelu(out);
                out.iter_mut()
                    .zip(values)
                    .for_each(|(gate, value)| *gate *= value);
            });
        self.0.linear(&format!("{name}.2"), &gated)
    }

    /// Adds a LoRA in kohya format to the weights. Its entry names are diffusers names with dots turned into underscores
    pub fn merge_lora(&mut self, lora: &Weights) -> Result<()> {
        let names: Vec<String> = self
            .0
            .names()
            .filter(|name| name.ends_with(".weight"))
            .cloned()
            .collect();
        for name in names {
            let base = format!(
                "lora_unet_{}",
                name.trim_end_matches(".weight").replace('.', "_")
            );
            if !lora.has(&format!("{base}.lora_down.weight")) {
                continue;
            }
            let down = lora.get(&format!("{base}.lora_down.weight"))?;
            let up = lora.get(&format!("{base}.lora_up.weight"))?;
            let (rank, output) = (down.shape[0], up.shape[0]);
            let scale = lora.get(&format!("{base}.alpha"))?.data[0] / rank as f32;
            let columns = down.data.len() / rank;
            let change = matmul(
                &up.data,
                (output, rank),
                false,
                &down.data,
                (rank, columns),
                false,
            );
            let mut merged = self.0.get(&name)?.data.into_owned();
            merged
                .par_iter_mut()
                .zip(&change)
                .for_each(|(weight, change)| *weight += scale * change);
            self.0.replace(&name, &merged)?;
        }
        Ok(())
    }
}

fn add_rows(rows: &mut [f32], change: &[f32]) {
    rows.par_iter_mut()
        .zip(change)
        .for_each(|(row, change)| *row += change);
}

/// Residual block shared by the U-Net and the VAE. The VAE does not use `time`
pub fn resnet(
    weights: &Weights,
    name: &str,
    x: Map,
    time: Option<&[f32]>,
    eps: f64,
) -> Result<Map> {
    // One array reaches 1GB for a large picture, so when there is a shortcut layer it is computed first to avoid a copy
    let shortcut = format!("{name}.conv_shortcut");
    let (shortcut, mut out) = if weights.has(&format!("{shortcut}.weight")) {
        (weights.conv_same(&shortcut, &x)?, x)
    } else {
        (x.clone(), x)
    };
    weights.group_norm(&format!("{name}.norm1"), &mut out, eps)?;
    out = weights.conv_same(&format!("{name}.conv1"), &out.silu())?;
    if let Some(time) = time {
        let mut time = time.to_vec();
        simd::silu(&mut time);
        let shift = weights.linear(&format!("{name}.time_emb_proj"), &time)?;
        out.for_each_channel(|c, plane| plane.iter_mut().for_each(|v| *v += shift[c]));
    }
    weights.group_norm(&format!("{name}.norm2"), &mut out, eps)?;
    out = weights.conv_same(&format!("{name}.conv2"), &out.silu())?;
    Ok(out.plus(&shortcut))
}
