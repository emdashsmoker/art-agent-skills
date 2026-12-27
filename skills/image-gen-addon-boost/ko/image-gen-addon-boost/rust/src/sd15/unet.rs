//! Stable Diffusion 1.5 계열 U-Net.
//! 블록 구성이 모델마다 달라 가중치 이름이 있는 층만 차례로 실행한다.

use anyhow::{Context, Result};
use rayon::prelude::*;

use crate::nn::{Attention, Map, Padding, matmul, transpose};
use crate::simd;
use crate::weights::Weights;

const HEADS: usize = 8;
const RESNET_EPS: f64 = 1e-5;
const TRANSFORMER_EPS: f64 = 1e-6;
/// 학습 스텝 번호를 나타내는 사인파의 가장 긴 주기
const MAX_PERIOD: f32 = 10_000.0;

pub struct UNet(pub Weights);

impl UNet {
    /// 잠재 이미지에 섞인 잡음을 예측한다. `context`는 텍스트 인코더 출력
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
                let skip = skips.pop().context("U-Net 블록 구성이 맞지 않음")?;
                x = self.layer(&level, index, Map::concat(&[&x, &skip]), &time, context)?;
            }
            let sampler = format!("{level}.upsamplers.0.conv");
            if self.0.has(&format!("{sampler}.weight")) {
                // 줄일 때 홀수였던 크기는 2배와 다르므로 다음에 합칠 층의 크기로 맞춤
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

    /// 잔차 블록과 (있을 때만) 이어지는 트랜스포머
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

    /// 절반은 값, 나머지 절반은 GELU를 거쳐 값을 거르는 문으로 쓴다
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

    /// kohya 형식 LoRA를 가중치에 더한다. 항목 이름은 점을 밑줄로 바꾼 diffusers 이름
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

/// U-Net과 VAE가 함께 쓰는 잔차 블록. VAE는 `time`을 쓰지 않는다
pub fn resnet(
    weights: &Weights,
    name: &str,
    x: Map,
    time: Option<&[f32]>,
    eps: f64,
) -> Result<Map> {
    // 큰 그림에서는 배열 하나가 1GB에 이르므로 지름길 층이 있으면 먼저 계산해 사본을 만들지 않는다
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
