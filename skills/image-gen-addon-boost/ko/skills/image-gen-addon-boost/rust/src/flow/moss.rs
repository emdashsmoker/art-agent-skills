//! MOSS-Image의 확산 트랜스포머. 그림과 글을 이어 붙여 같은 블록 42개로 계산한다.
//!
//! 참조 이미지의 토큰은 잡음이 없는 시각으로 계산하고 서로만 읽는다. 스텝이 바뀌어도 값이 같으므로
//! 블록마다 키와 값을 한 번만 계산해 두고 그림과 글이 그 값을 읽는다.

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

use super::Transformer;
use super::layers::{
    HEAD_WIDTH, HeadNorm, Pairing, Rotary, TimeEmbedding, add, add_scaled, modulated_rms_norm,
    rms_norm, situ_rows, split_columns,
};
use crate::gguf::{Adapter, Gguf, Linear, Pair};
use crate::nn::{Attention, Map, transpose};
use crate::weights::Weights;

const WIDTH: usize = 3072;
const FEED_WIDTH: usize = 8192;
const NORM_EPS: f32 = 1e-6;
const ROTARY_WIDTHS: [usize; 4] = [32; 4];
const ROTARY_BASE: f64 = 10_000.0;

/// 배포처의 잡음 일정에 쓰는 값. 시각을 고르게 나눈 뒤 잡음이 많은 쪽으로 옮기고 1000단계의 눈금에 맞춘다
const SCHEDULE_SHIFT: f64 = 5.0;
const SCHEDULE_LEVELS: f64 = 1000.0;

/// 스텝마다의 잡음 비율. 4스텝이면 스텝 LoRA가 학습한 1.0, 0.910, 0.717, 0.024가 된다
pub fn sigmas(steps: usize) -> Vec<f32> {
    let last = SCHEDULE_SHIFT / (SCHEDULE_LEVELS + SCHEDULE_SHIFT - 1.0);
    let level = |step: usize| {
        let time = 1.0 - (1.0 - last) * step as f64 / steps.saturating_sub(1).max(1) as f64;
        let shifted = SCHEDULE_SHIFT * time / (1.0 + (SCHEDULE_SHIFT - 1.0) * time);
        ((shifted * SCHEDULE_LEVELS).round() / SCHEDULE_LEVELS) as f32
    };
    (0..steps).map(level).chain([0.0]).collect()
}

/// 글 특징을 확산모델에 맞게 다듬는 블록. 시각의 영향을 받지 않는다
struct TextBlock {
    attention_norm: Vec<f32>,
    attention_in: Linear,
    attention_out: Linear,
    head_norm: HeadNorm,
    feed_norm: Vec<f32>,
    feed_up: Linear,
    feed_gate: Linear,
    feed_down: Linear,
}

impl TextBlock {
    fn load(file: &Gguf, block: &str) -> Result<Self> {
        let name = |part: &str| format!("{block}.{part}");
        Ok(Self {
            attention_norm: file.values(&name("norm1.weight"))?,
            attention_in: file.linear(&name("qkv"))?,
            attention_out: file.linear(&name("proj"))?,
            head_norm: HeadNorm::load(file, &name("q_norm.weight"), &name("k_norm.weight"))?,
            feed_norm: file.values(&name("norm2.weight"))?,
            feed_up: file.linear(&name("ffn_up"))?,
            feed_gate: file.linear(&name("ffn_gate"))?,
            feed_down: file.linear(&name("ffn_down"))?,
        })
    }

    fn apply(&self, rows: &mut [f32], rotary: &Rotary) {
        let mut normed = rows.to_vec();
        rms_norm(&mut normed, &self.attention_norm, NORM_EPS);
        let projected = self.attention_in.apply(&normed);
        let (mixed, _) = self_attention(&projected, &self.head_norm, rotary, None);
        add(rows, &self.attention_out.apply(&mixed));
        let mut normed = rows.to_vec();
        rms_norm(&mut normed, &self.feed_norm, NORM_EPS);
        let hidden = situ_rows(&self.feed_gate.apply(&normed), &self.feed_up.apply(&normed));
        add(rows, &self.feed_down.apply(&hidden));
    }
}

/// 어텐션에서 다른 토큰이 읽는 키와 값
struct Sources {
    key: Vec<f32>,
    value: Vec<f32>,
}

/// 질의, 키, 값이 옆으로 이어진 행으로 어텐션을 계산하고 읽은 키와 값을 함께 돌려준다.
/// `reference`가 있으면 그 토큰들도 함께 읽는다
fn self_attention(
    projected: &[f32],
    head_norm: &HeadNorm,
    rotary: &Rotary,
    reference: Option<&Sources>,
) -> (Vec<f32>, Sources) {
    const HEADS: usize = WIDTH / HEAD_WIDTH;
    let [mut query, mut key, mut value] = split_columns(projected, [WIDTH; 3]);
    head_norm.apply(&mut query, &mut key);
    rotary.apply(&mut query, WIDTH, Pairing::Halves);
    rotary.apply(&mut key, WIDTH, Pairing::Halves);
    if let Some(reference) = reference {
        key.extend_from_slice(&reference.key);
        value.extend_from_slice(&reference.value);
    }
    let mixed = Attention {
        query: &query,
        key: &key,
        value: &value,
        width: WIDTH,
        heads: HEADS,
        key_heads: HEADS,
        causal: false,
    }
    .run();
    (mixed, Sources { key, value })
}

struct Block {
    attention_norm: Vec<f32>,
    attention_in: Linear,
    attention_out: Linear,
    head_norm: HeadNorm,
    feed_norm: Vec<f32>,
    feed_in: Linear,
    feed_out: Linear,
}

/// 모든 블록이 함께 쓰는 시각별 이동, 배율, 반영 정도
struct Modulation<'a> {
    shift: &'a [f32],
    scale: &'a [f32],
    gate: &'a [f32],
}

impl<'a> Modulation<'a> {
    /// 어텐션과 그다음 층의 값이 차례로 이어진 행에서 읽는다
    fn split(values: &'a [f32]) -> [Self; 2] {
        let part = |index: usize| &values[index * WIDTH..][..WIDTH];
        [0, 3].map(|start| Self {
            shift: part(start),
            scale: part(start + 1),
            gate: part(start + 2),
        })
    }
}

impl Block {
    fn load(file: &Gguf, adapters: &[Weights], block: &str) -> Result<Self> {
        let name = |part: &str| format!("{block}.{part}");
        let linear = |part: &str, adapted: &[&str]| -> Result<Linear> {
            let adapter = load_adapter(adapters, &name("proj"), adapted)?;
            Ok(file
                .linear(&name(&format!("proj.{part}")))?
                .with_adapter(Some(adapter)))
        };
        Ok(Self {
            attention_norm: file.values(&name("norm1.weight"))?,
            attention_in: linear("qkv", &["q", "k", "v"])?,
            attention_out: linear("o", &["o"])?,
            head_norm: HeadNorm::load(file, &name("q_norm.weight"), &name("k_norm.weight"))?,
            feed_norm: file.values(&name("norm2.weight"))?,
            feed_in: linear("ffn_up_gate", &["ffn_up_gate"])?,
            feed_out: linear("ffn_down", &["ffn_down"])?,
        })
    }

    /// 이 블록의 어텐션이 읽은 키와 값을 돌려준다
    fn apply(
        &self,
        rows: &mut [f32],
        modulations: &[Modulation; 2],
        rotary: &Rotary,
        reference: Option<&Sources>,
    ) -> Sources {
        let [attention, feed] = modulations;
        let normed =
            modulated_rms_norm(rows, &self.attention_norm, attention.scale, attention.shift);
        let projected = self.attention_in.apply(&normed);
        let (mixed, sources) = self_attention(&projected, &self.head_norm, rotary, reference);
        add_scaled(rows, &self.attention_out.apply(&mixed), attention.gate);
        let normed = modulated_rms_norm(rows, &self.feed_norm, feed.scale, feed.shift);
        let [value, gate] = split_columns(&self.feed_in.apply(&normed), [FEED_WIDTH; 2]);
        add_scaled(
            rows,
            &self.feed_out.apply(&situ_rows(&gate, &value)),
            feed.gate,
        );
        sources
    }
}

/// 한 층에 더할 LoRA. 질의, 키, 값은 파일에 따로 들어 있어 순서대로 잇고 여러 파일의 값은 함께 더한다
fn load_adapter(files: &[Weights], layer: &str, parts: &[&str]) -> Result<Adapter> {
    let parts = parts.iter().map(|part| {
        let pairs = files.iter();
        pairs
            .map(|file| load_pair(file, &format!("{layer}.{part}")))
            .collect()
    });
    Adapter::new(&parts.collect::<Result<Vec<_>>>()?)
}

/// 배포처마다 이름과 배율을 적는 방식이 다르다
fn load_pair<'a>(file: &'a Weights, name: &str) -> Result<Pair<'a>> {
    // 편집용 LoRA는 모든 층의 alpha가 좁힌 너비와 같아 배율이 1이다
    if file.has(&format!("{name}.lora_A")) {
        let (down, up) = (format!("{name}.lora_A"), format!("{name}.lora_B"));
        return Ok((file.get(&down)?, file.get(&up)?, 1.0));
    }
    let item = |kind: &str| file.get(&format!("diffusion_model.{name}.{kind}"));
    let (down, up, alpha) = (
        item("lora_down.weight")?,
        item("lora_up.weight")?,
        item("alpha")?,
    );
    let Some(alpha) = alpha.data.first() else {
        bail!("LoRA 배율 없음: {name}");
    };
    let scale = alpha / down.shape[0] as f32;
    Ok((down, up, scale))
}

pub struct Moss {
    image_in: Linear,
    text_in: Linear,
    text_blocks: Vec<TextBlock>,
    time: TimeEmbedding,
    modulation: Linear,
    blocks: Vec<Block>,
    last_modulation: Linear,
    last_norm: Vec<f32>,
    output: Linear,
    /// 블록마다 미리 계산한 참조 이미지의 키와 값. 참조 이미지가 없으면 비어 있다
    reference: Vec<Sources>,
}

impl Moss {
    /// `adapters`는 함께 더할 LoRA 파일, `reference`는 참조 이미지의 잠재 값
    pub fn load(path: &Path, adapters: &[PathBuf], reference: Option<&Map>) -> Result<Self> {
        let file = &Gguf::open(path)?;
        let adapters = adapters
            .iter()
            .map(|path| Weights::map_safetensors(path, |name| Some(name.to_string())))
            .collect::<Result<Vec<_>>>()?;
        let text_blocks = (0..file.layers("text_embedder.blocks", "qkv.weight"))
            .map(|index| TextBlock::load(file, &format!("text_embedder.blocks.{index}")));
        let blocks = (0..file.layers("layers", "proj.qkv.weight"))
            .map(|index| Block::load(file, &adapters, &format!("layers.{index}")));
        let mut model = Self {
            image_in: file.linear("video_embedder")?,
            text_in: file.linear("text_embedder.proj")?,
            text_blocks: text_blocks.collect::<Result<_>>()?,
            time: TimeEmbedding::load(file, "time_embedding.0", "time_embedding.2")?,
            modulation: file.linear("shared_block_modulation")?,
            blocks: blocks.collect::<Result<_>>()?,
            last_modulation: file.linear("video_head_modulation")?,
            last_norm: file.values("final_norm_video.weight")?,
            output: file.linear("final_linear_video")?,
            reference: Vec::new(),
        };
        if let Some(reference) = reference {
            model.reference = model.read_reference(reference);
        }
        Ok(model)
    }

    fn embed(&self, latents: &Map) -> Vec<f32> {
        let pixels = latents.h * latents.w;
        self.image_in
            .apply(&transpose(&latents.data, latents.c, pixels))
    }

    fn read_reference(&self, reference: &Map) -> Vec<Sources> {
        const INDEX: f32 = 1.0;
        let positions: Vec<_> = grid_positions(reference, INDEX, 0.0).collect();
        let rotary = Rotary::new(&positions, ROTARY_WIDTHS, ROTARY_BASE);
        let values = self.modulation.apply(&self.time.apply(0.0));
        let modulations = Modulation::split(&values);
        let mut rows = self.embed(reference);
        self.blocks
            .iter()
            .map(|block| block.apply(&mut rows, &modulations, &rotary, None))
            .collect()
    }
}

/// 글 토큰의 위치. `first`는 첫 토큰의 순서
fn text_positions(first: f32, count: usize) -> impl Iterator<Item = [f32; 4]> {
    (0..count).map(move |index| [0.0, first + index as f32, 0.0, 0.0])
}

/// 그림 토큰의 (그림 번호, 글 안의 순서, 세로, 가로) 위치. 세로와 가로는 가운데가 0이다
fn grid_positions(latents: &Map, index: f32, order: f32) -> impl Iterator<Item = [f32; 4]> {
    let (height, width) = (latents.h, latents.w);
    let center = |place: usize, count: usize| place as f32 - (count as f32 - 1.0) / 2.0;
    (0..height * width).map(move |i| {
        let (y, x) = (center(i / width, height), center(i % width, width));
        [index, order, y, x]
    })
}

impl Transformer for Moss {
    fn prepare_text(&self, features: &[f32]) -> Vec<f32> {
        let mut text = self.text_in.apply(features);
        let positions: Vec<_> = text_positions(0.0, text.len() / WIDTH).collect();
        let rotary = Rotary::new(&positions, ROTARY_WIDTHS, ROTARY_BASE);
        for block in &self.text_blocks {
            block.apply(&mut text, &rotary);
        }
        text
    }

    /// 참조 이미지는 모델을 열 때 미리 읽었으므로 `_reference`를 쓰지 않는다
    fn predict(&self, latents: &Map, sigma: f32, text: &[f32], _reference: Option<&Map>) -> Map {
        let (image_tokens, text_tokens) = (latents.h * latents.w, text.len() / WIDTH);
        // 그림은 마지막 글 토큰 다음에 놓인다. 참조 이미지가 있으면 그림과 참조를 0번에 맞춘다
        let first = if self.reference.is_empty() {
            0.0
        } else {
            -(text_tokens as f32)
        };
        let grid = grid_positions(latents, 0.0, first + text_tokens as f32);
        let positions: Vec<_> = grid.chain(text_positions(first, text_tokens)).collect();
        let rotary = Rotary::new(&positions, ROTARY_WIDTHS, ROTARY_BASE);

        let time = self.time.apply(sigma * 1000.0);
        let values = self.modulation.apply(&time);
        let modulations = Modulation::split(&values);
        let mut rows = self.embed(latents);
        rows.extend_from_slice(text);
        for (index, block) in self.blocks.iter().enumerate() {
            block.apply(&mut rows, &modulations, &rotary, self.reference.get(index));
        }
        let values = self.last_modulation.apply(&time);
        let (shift, scale) = values.split_at(WIDTH);
        let image = &rows[..image_tokens * WIDTH];
        let rows = self
            .output
            .apply(&modulated_rms_norm(image, &self.last_norm, scale, shift));
        Map::new(
            latents.c,
            latents.h,
            latents.w,
            transpose(&rows, image_tokens, latents.c),
        )
    }
}
