//! Z-Image의 확산 트랜스포머. 글과 그림을 각각 다듬은 뒤 한 줄로 이어 함께 계산한다.

use std::path::Path;

use anyhow::Result;

use super::Transformer;
use super::layers::{
    HeadNorm, Pairing, Rotary, TimeEmbedding, add, add_scaled, attend, gate_rows, modulated_norm,
    rms_norm, silu_linear, split_columns,
};
use crate::gguf::{Gguf, Linear};
use crate::nn::Map;

const WIDTH: usize = 3840;
const NORM_EPS: f32 = 1e-5;
const ROTARY_WIDTHS: [usize; 3] = [32, 48, 48];
const ROTARY_BASE: f64 = 256.0;
/// 토큰 하나가 맡는 잠재 이미지의 한 변
const PATCH: usize = 2;
/// 글과 그림의 토큰 수를 각각 이 값의 배수로 맞춘다
const TOKEN_STEP: usize = 32;

struct Block {
    attention_in: Linear,
    attention_out: Linear,
    head_norm: HeadNorm,
    /// 어텐션 앞뒤와 중간 층 앞뒤의 크기 조정
    norms: [Vec<f32>; 4],
    gate: Linear,
    value: Linear,
    feed_out: Linear,
    /// 글만 다루는 블록은 시각에 따라 달라지지 않는다
    modulation: Option<Linear>,
}

impl Block {
    fn load(file: &Gguf, block: &str, timed: bool) -> Result<Self> {
        let norm = |part: &str| file.values(&format!("{block}.{part}.weight"));
        let linear = |part: &str| file.linear(&format!("{block}.{part}"));
        Ok(Self {
            attention_in: linear("attention.qkv")?,
            attention_out: linear("attention.out")?,
            head_norm: HeadNorm::load(
                file,
                &format!("{block}.attention.q_norm.weight"),
                &format!("{block}.attention.k_norm.weight"),
            )?,
            norms: [
                norm("attention_norm1")?,
                norm("attention_norm2")?,
                norm("ffn_norm1")?,
                norm("ffn_norm2")?,
            ],
            gate: linear("feed_forward.w1")?,
            value: linear("feed_forward.w3")?,
            feed_out: linear("feed_forward.w2")?,
            modulation: if timed {
                Some(linear("adaLN_modulation.0")?)
            } else {
                None
            },
        })
    }

    fn load_all(file: &Gguf, name: &str, timed: bool) -> Result<Vec<Self>> {
        let count = file.layers(name, "attention.qkv.weight");
        (0..count)
            .map(|index| Self::load(file, &format!("{name}.{index}"), timed))
            .collect()
    }

    fn apply(&self, rows: &mut [f32], time: &[f32], rotary: &Rotary) {
        // 어텐션의 배율과 반영 정도, 중간 층의 배율과 반영 정도 순서
        let modulation = self.modulation.as_ref().map(|layer| layer.apply(time));
        let part = |index: usize| {
            modulation
                .as_ref()
                .map(|values| &values[index * WIDTH..][..WIDTH])
        };
        let normed = self.scaled_norm(rows, 0, part(0));
        self.join(rows, self.attend(&normed, rotary), 1, part(1));
        let normed = self.scaled_norm(rows, 2, part(2));
        self.join(rows, self.feed(&normed), 3, part(3));
    }

    fn scaled_norm(&self, rows: &[f32], norm: usize, scale: Option<&[f32]>) -> Vec<f32> {
        let mut rows = rows.to_vec();
        match scale {
            Some(scale) => {
                let scale: Vec<f32> = self.norms[norm]
                    .iter()
                    .zip(scale)
                    .map(|(norm, scale)| norm * (1.0 + scale))
                    .collect();
                rms_norm(&mut rows, &scale, NORM_EPS);
            }
            None => rms_norm(&mut rows, &self.norms[norm], NORM_EPS),
        }
        rows
    }

    fn join(&self, rows: &mut [f32], mut change: Vec<f32>, norm: usize, gate: Option<&[f32]>) {
        rms_norm(&mut change, &self.norms[norm], NORM_EPS);
        match gate {
            Some(gate) => add_scaled(
                rows,
                &change,
                &gate.iter().map(|v| v.tanh()).collect::<Vec<_>>(),
            ),
            None => add(rows, &change),
        }
    }

    fn attend(&self, rows: &[f32], rotary: &Rotary) -> Vec<f32> {
        let [mut query, mut key, value] = split_columns(&self.attention_in.apply(rows), [WIDTH; 3]);
        self.head_norm.apply(&mut query, &mut key);
        self.attention_out.apply(&attend(
            query,
            key,
            &value,
            WIDTH,
            rotary,
            Pairing::Adjacent,
        ))
    }

    fn feed(&self, rows: &[f32]) -> Vec<f32> {
        self.feed_out
            .apply(&gate_rows(&self.gate.apply(rows), &self.value.apply(rows)))
    }
}

pub struct ZImage {
    image_in: Linear,
    image_padding: Vec<f32>,
    text_norm: Vec<f32>,
    text_in: Linear,
    text_padding: Vec<f32>,
    time: TimeEmbedding,
    text_blocks: Vec<Block>,
    image_blocks: Vec<Block>,
    joint_blocks: Vec<Block>,
    last_modulation: Linear,
    output: Linear,
}

impl ZImage {
    pub fn load(path: &Path) -> Result<Self> {
        let file = &Gguf::open(path)?;
        Ok(Self {
            image_in: file.linear("x_embedder")?,
            image_padding: file.values("x_pad_token")?,
            text_norm: file.values("cap_embedder.0.weight")?,
            text_in: file.linear("cap_embedder.1")?,
            text_padding: file.values("cap_pad_token")?,
            time: TimeEmbedding::load(file, "t_embedder.mlp.0", "t_embedder.mlp.2")?,
            text_blocks: Block::load_all(file, "context_refiner", false)?,
            image_blocks: Block::load_all(file, "noise_refiner", true)?,
            joint_blocks: Block::load_all(file, "layers", true)?,
            last_modulation: file.linear("final_layer.adaLN_modulation.1")?,
            output: file.linear("final_layer.linear")?,
        })
    }
}

fn pad_tokens(rows: &mut Vec<f32>, padding: &[f32]) {
    while !(rows.len() / WIDTH).is_multiple_of(TOKEN_STEP) {
        rows.extend(padding);
    }
}

fn text_positions(tokens: usize) -> impl Iterator<Item = [f32; 3]> {
    (1..=tokens).map(|i| [i as f32, 0.0, 0.0])
}

impl Transformer for ZImage {
    fn prepare_text(&self, features: &[f32]) -> Vec<f32> {
        let mut features = features.to_vec();
        rms_norm(&mut features, &self.text_norm, NORM_EPS);
        let mut text = self.text_in.apply(&features);
        pad_tokens(&mut text, &self.text_padding);
        let positions: Vec<_> = text_positions(text.len() / WIDTH).collect();
        let rotary = Rotary::new(&positions, ROTARY_WIDTHS, ROTARY_BASE);
        self.text_blocks
            .iter()
            .for_each(|block| block.apply(&mut text, &[], &rotary));
        text
    }

    fn predict(&self, latents: &Map, sigma: f32, text: &[f32], _reference: Option<&Map>) -> Map {
        let text_tokens = text.len() / WIDTH;
        let (rows, columns) = (latents.h / PATCH, latents.w / PATCH);
        let mut image = self.image_in.apply(&to_patches(latents));
        pad_tokens(&mut image, &self.image_padding);
        let time = self.time.apply((1.0 - sigma) * 1000.0);

        let image_positions = (0..rows * columns).map(|i| {
            [
                text_tokens as f32 + 1.0,
                (i / columns) as f32,
                (i % columns) as f32,
            ]
        });
        let mut positions: Vec<_> = text_positions(text_tokens).chain(image_positions).collect();
        let tokens = text_tokens + image.len() / WIDTH;
        positions.resize(tokens, [0.0; 3]);
        let rotary = Rotary::new(&positions, ROTARY_WIDTHS, ROTARY_BASE);
        let image_rotary = rotary.slice(text_tokens..tokens);
        self.image_blocks
            .iter()
            .for_each(|block| block.apply(&mut image, &time, &image_rotary));
        let mut joined = text.to_vec();
        joined.extend(image);
        self.joint_blocks
            .iter()
            .for_each(|block| block.apply(&mut joined, &time, &rotary));

        let scale = silu_linear(&self.last_modulation, &time);
        let image = &joined[text_tokens * WIDTH..][..rows * columns * WIDTH];
        let output = self
            .output
            .apply(&modulated_norm(image, &scale, &vec![0.0; WIDTH]));
        // 모델은 잡음을 없애는 방향을 예측하므로 부호를 바꾼다
        from_patches(&output, latents).apply(|v| -v)
    }
}

/// 토큰 하나의 `index`번째 값이 놓이는 잠재 이미지의 위치
fn patch_position(latents: &Map, token: usize, index: usize) -> usize {
    let columns = latents.w / PATCH;
    let (channel, inner) = (index % latents.c, index / latents.c);
    let (row, column) = (
        token / columns * PATCH + inner / PATCH,
        token % columns * PATCH + inner % PATCH,
    );
    (channel * latents.h + row) * latents.w + column
}

fn to_patches(latents: &Map) -> Vec<f32> {
    let width = latents.c * PATCH * PATCH;
    (0..latents.data.len())
        .map(|i| latents.data[patch_position(latents, i / width, i % width)])
        .collect()
}

fn from_patches(rows: &[f32], latents: &Map) -> Map {
    let width = latents.c * PATCH * PATCH;
    let mut data = vec![0.0; rows.len()];
    rows.iter()
        .enumerate()
        .for_each(|(i, value)| data[patch_position(latents, i / width, i % width)] = *value);
    Map::new(latents.c, latents.h, latents.w, data)
}
