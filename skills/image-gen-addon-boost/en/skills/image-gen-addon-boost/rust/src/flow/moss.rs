//! Diffusion transformer of MOSS-Image. It joins the picture and the text and computes them with the same 42 blocks.
//!
//! The tokens of a reference image are computed at the noise-free timestep and read only each other. Their values stay the same across steps,
//! so each block computes their keys and values once and the picture and the text read them.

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

/// Values for the noise schedule of the distributor. The timesteps are spaced evenly, shifted toward the noisy side and fitted to a scale of 1000 steps
const SCHEDULE_SHIFT: f64 = 5.0;
const SCHEDULE_LEVELS: f64 = 1000.0;

/// Noise ratio of each step. With 4 steps it becomes 1.0, 0.910, 0.717 and 0.024, which the step LoRA was trained on
pub fn sigmas(steps: usize) -> Vec<f32> {
    let last = SCHEDULE_SHIFT / (SCHEDULE_LEVELS + SCHEDULE_SHIFT - 1.0);
    let level = |step: usize| {
        let time = 1.0 - (1.0 - last) * step as f64 / steps.saturating_sub(1).max(1) as f64;
        let shifted = SCHEDULE_SHIFT * time / (1.0 + (SCHEDULE_SHIFT - 1.0) * time);
        ((shifted * SCHEDULE_LEVELS).round() / SCHEDULE_LEVELS) as f32
    };
    (0..steps).map(level).chain([0.0]).collect()
}

/// Block that refines the text features for the diffusion model. The timestep does not affect it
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

/// Keys and values that other tokens read in attention
struct Sources {
    key: Vec<f32>,
    value: Vec<f32>,
}

/// Computes attention from rows that hold the query, key and value side by side, and also returns the keys and values it read.
/// With a `reference`, it reads those tokens as well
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

/// Shift, scale and gate of each timestep, shared by all blocks
struct Modulation<'a> {
    shift: &'a [f32],
    scale: &'a [f32],
    gate: &'a [f32],
}

impl<'a> Modulation<'a> {
    /// Reads from a row that holds the values of attention and the next layer in order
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

    /// Returns the keys and values that the attention of this block read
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

/// LoRA to add to one layer. The query, key and value are stored separately in a file and joined in order, and the values of several files are added together
fn load_adapter(files: &[Weights], layer: &str, parts: &[&str]) -> Result<Adapter> {
    let parts = parts.iter().map(|part| {
        let pairs = files.iter();
        pairs
            .map(|file| load_pair(file, &format!("{layer}.{part}")))
            .collect()
    });
    Adapter::new(&parts.collect::<Result<Vec<_>>>()?)
}

/// Each distributor writes the names and the scale in a different way
fn load_pair<'a>(file: &'a Weights, name: &str) -> Result<Pair<'a>> {
    // In the edit LoRA the alpha of every layer equals the rank, so the scale is 1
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
        bail!("no LoRA scale: {name}");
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
    /// Keys and values of the reference image computed in advance for each block. Empty without a reference image
    reference: Vec<Sources>,
}

impl Moss {
    /// `adapters` are the LoRA files to add together, and `reference` is the latent of the reference image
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

/// Positions of the text tokens. `first` is the order of the first token
fn text_positions(first: f32, count: usize) -> impl Iterator<Item = [f32; 4]> {
    (0..count).map(move |index| [0.0, first + index as f32, 0.0, 0.0])
}

/// Positions of the picture tokens as (picture number, order in the text, row, column). The row and the column are 0 at the center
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

    /// The reference image was read when the model was opened, so `_reference` is not used
    fn predict(&self, latents: &Map, sigma: f32, text: &[f32], _reference: Option<&Map>) -> Map {
        let (image_tokens, text_tokens) = (latents.h * latents.w, text.len() / WIDTH);
        // The picture comes after the last text token. With a reference image, the picture and the reference are both set to number 0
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
