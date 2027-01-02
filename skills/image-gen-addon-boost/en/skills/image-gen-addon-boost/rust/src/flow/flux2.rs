//! The diffusion transformer of FLUX.2 klein. The front blocks handle picture and text separately, and the back blocks handle them together.

use std::path::Path;

use anyhow::Result;

use super::Transformer;
use super::layers::{
    HeadNorm, Pairing, Rotary, TimeEmbedding, add_scaled, attend, gated_silu, join_columns,
    modulated_norm, silu_linear, split_columns,
};
use crate::gguf::{Gguf, Linear};
use crate::nn::{Map, transpose};

const WIDTH: usize = 3072;
/// Width of the middle layer before the activation function
const FEED_WIDTH: usize = WIDTH * 6;
const ROTARY_WIDTHS: [usize; 4] = [32; 4];
const ROTARY_BASE: f64 = 2000.0;
/// Position number that reference image tokens have on the first axis
const REFERENCE_INDEX: f32 = 10.0;

/// Shift, scale and gate that depend on the time value
struct Modulation<'a> {
    shift: &'a [f32],
    scale: &'a [f32],
    gate: &'a [f32],
}

impl<'a> Modulation<'a> {
    fn new(values: &'a [f32], index: usize) -> Self {
        let part = |i: usize| &values[(index * 3 + i) * WIDTH..][..WIDTH];
        Self {
            shift: part(0),
            scale: part(1),
            gate: part(2),
        }
    }

    fn norm(&self, rows: &[f32]) -> Vec<f32> {
        modulated_norm(rows, self.scale, self.shift)
    }
}

/// Layers that take one side, picture or text, in a front block
struct Stream {
    attention_in: Linear,
    attention_out: Linear,
    head_norm: HeadNorm,
    feed_in: Linear,
    feed_out: Linear,
}

impl Stream {
    fn load(file: &Gguf, block: &str, side: &str) -> Result<Self> {
        let norm = |part: &str| format!("{block}.{side}_attn.norm.{part}_norm.scale");
        Ok(Self {
            attention_in: file.linear(&format!("{block}.{side}_attn.qkv"))?,
            attention_out: file.linear(&format!("{block}.{side}_attn.proj"))?,
            head_norm: HeadNorm::load(file, &norm("query"), &norm("key"))?,
            feed_in: file.linear(&format!("{block}.{side}_mlp.0"))?,
            feed_out: file.linear(&format!("{block}.{side}_mlp.2"))?,
        })
    }

    fn project(&self, rows: &[f32], modulation: &Modulation) -> [Vec<f32>; 3] {
        let [mut query, mut key, value] =
            split_columns(&self.attention_in.apply(&modulation.norm(rows)), [WIDTH; 3]);
        self.head_norm.apply(&mut query, &mut key);
        [query, key, value]
    }

    fn finish(&self, rows: &mut [f32], mixed: &[f32], modulations: &[Modulation; 2]) {
        add_scaled(rows, &self.attention_out.apply(mixed), modulations[0].gate);
        let hidden = gated_silu(&self.feed_in.apply(&modulations[1].norm(rows)), FEED_WIDTH);
        add_scaled(rows, &self.feed_out.apply(&hidden), modulations[1].gate);
    }
}

struct JointBlock {
    image: Stream,
    text: Stream,
}

impl JointBlock {
    fn apply(
        &self,
        image: &mut [f32],
        text: &mut [f32],
        modulations: [&[Modulation; 2]; 2],
        rotary: &Rotary,
    ) {
        let [mut query, mut key, mut value] = self.text.project(text, &modulations[1][0]);
        let [image_query, image_key, image_value] = self.image.project(image, &modulations[0][0]);
        query.extend(image_query);
        key.extend(image_key);
        value.extend(image_value);
        let mixed = attend(query, key, &value, WIDTH, rotary, Pairing::Adjacent);
        let (text_mixed, image_mixed) = mixed.split_at(text.len());
        self.image.finish(image, image_mixed, modulations[0]);
        self.text.finish(text, text_mixed, modulations[1]);
    }
}

/// A back block that computes attention and the middle layer at once
struct MergedBlock {
    input: Linear,
    output: Linear,
    head_norm: HeadNorm,
}

impl MergedBlock {
    fn load(file: &Gguf, block: &str) -> Result<Self> {
        let norm = |part: &str| format!("{block}.norm.{part}_norm.scale");
        Ok(Self {
            input: file.linear(&format!("{block}.linear1"))?,
            output: file.linear(&format!("{block}.linear2"))?,
            head_norm: HeadNorm::load(file, &norm("query"), &norm("key"))?,
        })
    }

    fn apply(&self, rows: &mut [f32], modulation: &Modulation, rotary: &Rotary) {
        let projected = self.input.apply(&modulation.norm(rows));
        let [mut query, mut key, value, hidden] =
            split_columns(&projected, [WIDTH, WIDTH, WIDTH, FEED_WIDTH]);
        self.head_norm.apply(&mut query, &mut key);
        let mixed = attend(query, key, &value, WIDTH, rotary, Pairing::Adjacent);
        let hidden = gated_silu(&hidden, FEED_WIDTH);
        let joined = join_columns(&[&mixed, &hidden], rows.len() / WIDTH);
        add_scaled(rows, &self.output.apply(&joined), modulation.gate);
    }
}

pub struct Flux2 {
    image_in: Linear,
    text_in: Linear,
    time: TimeEmbedding,
    image_modulation: Linear,
    text_modulation: Linear,
    merged_modulation: Linear,
    joint: Vec<JointBlock>,
    merged: Vec<MergedBlock>,
    last_modulation: Linear,
    output: Linear,
}

impl Flux2 {
    pub fn load(path: &Path) -> Result<Self> {
        let file = &Gguf::open(path)?;
        let joint = (0..file.layers("double_blocks", "img_attn.qkv.weight")).map(|index| {
            let block = format!("double_blocks.{index}");
            Ok(JointBlock {
                image: Stream::load(file, &block, "img")?,
                text: Stream::load(file, &block, "txt")?,
            })
        });
        let merged = (0..file.layers("single_blocks", "linear1.weight"))
            .map(|index| MergedBlock::load(file, &format!("single_blocks.{index}")));
        Ok(Self {
            image_in: file.linear("img_in")?,
            text_in: file.linear("txt_in")?,
            time: TimeEmbedding::load(file, "time_in.in_layer", "time_in.out_layer")?,
            image_modulation: file.linear("double_stream_modulation_img.lin")?,
            text_modulation: file.linear("double_stream_modulation_txt.lin")?,
            merged_modulation: file.linear("single_stream_modulation.lin")?,
            joint: joint.collect::<Result<_>>()?,
            merged: merged.collect::<Result<_>>()?,
            last_modulation: file.linear("final_layer.adaLN_modulation.1")?,
            output: file.linear("final_layer.linear")?,
        })
    }
}

impl Transformer for Flux2 {
    fn prepare_text(&self, features: &[f32]) -> Vec<f32> {
        self.text_in.apply(features)
    }

    fn predict(&self, latents: &Map, sigma: f32, text: &[f32], reference: Option<&Map>) -> Map {
        let mut text = text.to_vec();
        let text_tokens = text.len() / WIDTH;
        let image_tokens = latents.h * latents.w;
        let tokens = |map: &Map| {
            self.image_in
                .apply(&transpose(&map.data, map.c, map.h * map.w))
        };
        let grid = |map: &Map, index: f32| {
            let width = map.w;
            (0..map.h * width).map(move |i| [index, (i / width) as f32, (i % width) as f32, 0.0])
        };
        let mut image = tokens(latents);
        let text_positions = (0..text_tokens).map(|i| [0.0, 0.0, 0.0, i as f32]);
        let mut positions: Vec<[f32; 4]> = text_positions.chain(grid(latents, 0.0)).collect();
        // The reference follows the picture tokens, and its number on the first axis tells it apart from the picture
        if let Some(reference) = reference {
            image.extend(tokens(reference));
            positions.extend(grid(reference, REFERENCE_INDEX));
        }
        let rotary = Rotary::new(&positions, ROTARY_WIDTHS, ROTARY_BASE);

        let time = self.time.apply(sigma * 1000.0);
        let values =
            [&self.image_modulation, &self.text_modulation].map(|layer| silu_linear(layer, &time));
        let [image_modulations, text_modulations] = [0, 1].map(|side| {
            [
                Modulation::new(&values[side], 0),
                Modulation::new(&values[side], 1),
            ]
        });
        for block in &self.joint {
            block.apply(
                &mut image,
                &mut text,
                [&image_modulations, &text_modulations],
                &rotary,
            );
        }
        let values = silu_linear(&self.merged_modulation, &time);
        let modulation = Modulation::new(&values, 0);
        let mut rows = text;
        rows.extend(image);
        for block in &self.merged {
            block.apply(&mut rows, &modulation, &rotary);
        }
        let values = silu_linear(&self.last_modulation, &time);
        let (shift, scale) = values.split_at(WIDTH);
        let image = &rows[text_tokens * WIDTH..][..image_tokens * WIDTH];
        let rows = self.output.apply(&modulated_norm(image, scale, shift));
        Map::new(
            latents.c,
            latents.h,
            latents.w,
            transpose(&rows, latents.h * latents.w, latents.c),
        )
    }
}
