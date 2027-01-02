//! The network with which the text encoder (Qwen3.5) reads the reference image. It turns the image into tokens as wide as those of the text.

use std::path::Path;

use anyhow::Result;
use image::RgbImage;
use rayon::prelude::*;

use super::layers::{add, split_columns};
use crate::gguf::{Gguf, Linear};
use crate::imaging::{Size, size_of, to_signed_map};
use crate::nn::{self, Attention, Map, matmul};
use crate::pillow::{self, Filter};
use crate::simd;

/// Side of one patch (pixels)
const PATCH: usize = 16;
/// Side of the patches merged into one token (patches)
const MERGE: usize = 2;
/// Side of the pixels one token covers
const CELL: f64 = (PATCH * MERGE) as f64;
const HEADS: usize = 16;
const ROTARY_BASE: f64 = 10_000.0;
const NORM_EPS: f64 = 1e-6;
/// Largest pixel count of a reference image the diffusion model used in its editing training
const MAX_PIXELS: f64 = 384.0 * 384.0;
/// Smallest pixel count the image encoder takes
const MIN_PIXELS: f64 = 256.0 * 256.0;

/// The result of reading the image. One token is one row, from the top left across
pub struct Seen {
    pub rows: Vec<f32>,
    /// Token counts of the height and the width
    pub grid: (usize, usize),
}

/// Reads the layers one at a time and drops them, which keeps memory use low
pub fn encode(path: &Path, image: &RgbImage) -> Result<Seen> {
    let file = Gguf::open(path)?;
    let size = readable_size(size_of(image));
    let picture = to_signed_map(&pillow::resize(image, size, Filter::Bicubic));
    let patches = patch_order(picture.h / PATCH, picture.w / PATCH);
    let mut rows = embed(&file, &picture, &patches)?;
    let turns = Turns::new(&patches, rows.len() / patches.len() / HEADS);
    for index in 0..file.layers("v.blk", "attn_qkv.weight") {
        Layer::load(&file, index)?.apply(&mut rows, &turns);
    }
    Norm::load(&file, "v.post_ln")?.apply(&mut rows);
    // Four neighbouring patches are stored next to each other, so they are read as one row
    let mut hidden = file.linear("mm.0")?.apply(&rows);
    hidden.par_chunks_mut(1 << 12).for_each(simd::gelu);
    Ok(Seen {
        rows: file.linear("mm.2")?.apply(&hidden),
        grid: (picture.h / PATCH / MERGE, picture.w / PATCH / MERGE),
    })
}

/// A size that fits the token grid. It keeps the ratio and fits the pixel count to the allowed range
fn readable_size(size: Size) -> Size {
    let (width, height) = (size.width as f64, size.height as f64);
    let shrink = (MAX_PIXELS / (width * height)).sqrt().min(1.0);
    let (width, height) = (width * shrink, height * shrink);
    let side = |length: f64| (length / CELL).round().max(1.0) * CELL;
    let (mut fitted_width, mut fitted_height) = (side(width), side(height));
    if fitted_width * fitted_height < MIN_PIXELS {
        let grow = (MIN_PIXELS / (width * height)).sqrt();
        let side = |length: f64| (length * grow / CELL).ceil() * CELL;
        (fitted_width, fitted_height) = (side(width), side(height));
    }
    Size {
        width: fitted_width as u32,
        height: fitted_height as u32,
    }
}

/// (Row, column) of the patches in reading order. The four patches merged into one token are placed next to each other
fn patch_order(height: usize, width: usize) -> Vec<(usize, usize)> {
    let cells = (0..height / MERGE).flat_map(|y| (0..width / MERGE).map(move |x| (y, x)));
    cells
        .flat_map(|(y, x)| {
            (0..MERGE * MERGE).map(move |i| (y * MERGE + i / MERGE, x * MERGE + i % MERGE))
        })
        .collect()
}

/// Turns the pixels of each patch into the token width and adds its position within the image
fn embed(file: &Gguf, picture: &Map, patches: &[(usize, usize)]) -> Result<Vec<f32>> {
    // Two kernels trained for video read two consecutive frames. For a photo the two are the same, so the kernels are added up and computed once
    let mut kernel = file.values("v.patch_embd.weight")?;
    add(&mut kernel, &file.values("v.patch_embd.weight.1")?);
    let bias = file.values("v.patch_embd.bias")?;
    let (width, inputs) = (bias.len(), picture.c * PATCH * PATCH);
    let mut pixels = Vec::with_capacity(patches.len() * inputs);
    for (y, x) in patches {
        for channel in picture.data.chunks(picture.h * picture.w) {
            for line in 0..PATCH {
                let start = (y * PATCH + line) * picture.w + x * PATCH;
                pixels.extend_from_slice(&channel[start..start + PATCH]);
            }
        }
    }
    let count = patches.len();
    let mut rows = matmul(
        &pixels,
        (count, inputs),
        false,
        &kernel,
        (width, inputs),
        true,
    );
    rows.par_chunks_mut(width).for_each(|row| add(row, &bias));
    let learned = file.values("v.position_embd.weight")?;
    let shape = (picture.h / PATCH, picture.w / PATCH);
    rows.par_chunks_mut(width)
        .zip(patches)
        .for_each(|(row, place)| {
            for (index, weight) in position_weights(*place, shape, learned.len() / width) {
                let source = &learned[index * width..][..width];
                row.iter_mut()
                    .zip(source)
                    .for_each(|(v, position)| *v += position * weight);
            }
        });
    Ok(rows)
}

/// The four cells around the place of the patch in the learned square position table, with their weights
fn position_weights(
    (y, x): (usize, usize),
    (height, width): (usize, usize),
    learned: usize,
) -> [(usize, f32); 4] {
    let edge = learned.isqrt();
    // (Front cell, back cell, weight of the back cell). The patches at both ends land on both ends of the position table
    let place = |index: usize, count: usize| {
        let at = (edge - 1) as f64 * index as f64 / (count - 1).max(1) as f64;
        let low = at as usize;
        (low, (low + 1).min(edge - 1), at - low as f64)
    };
    let ((top, bottom, down), (left, right, across)) = (place(y, height), place(x, width));
    [
        (top, left, (1.0 - down) * (1.0 - across)),
        (top, right, (1.0 - down) * across),
        (bottom, left, down * (1.0 - across)),
        (bottom, right, down * across),
    ]
    .map(|(y, x, weight)| (y * edge + x, weight as f32))
}

/// Position rotation computed in advance for each patch. The front pairs of a head stand for the height, the back pairs for the width
struct Turns {
    cos: Vec<f32>,
    sin: Vec<f32>,
    pairs: usize,
}

impl Turns {
    fn new(patches: &[(usize, usize)], head_width: usize) -> Self {
        let pairs = head_width / 2;
        let waves = pairs / 2;
        let angles = patches.iter().flat_map(|(y, x)| {
            [*y, *x].into_iter().flat_map(move |place| {
                (0..waves).map(move |i| place as f64 * ROTARY_BASE.powf(-(i as f64) / waves as f64))
            })
        });
        let (sin, cos) = angles
            .map(f64::sin_cos)
            .map(|(sin, cos)| (sin as f32, cos as f32))
            .unzip();
        Self { cos, sin, pairs }
    }

    fn apply(&self, rows: &mut [f32], width: usize) {
        let angles = self.cos.par_chunks(self.pairs);
        rows.par_chunks_mut(width)
            .zip(angles.zip(self.sin.par_chunks(self.pairs)))
            .for_each(|(row, (cos, sin))| {
                for head in row.chunks_mut(2 * self.pairs) {
                    let (left, right) = head.split_at_mut(self.pairs);
                    simd::rotate(left, right, cos, sin);
                }
            });
    }
}

struct Norm {
    weight: Vec<f32>,
    bias: Vec<f32>,
}

impl Norm {
    fn load(file: &Gguf, name: &str) -> Result<Self> {
        Ok(Self {
            weight: file.values(&format!("{name}.weight"))?,
            bias: file.values(&format!("{name}.bias"))?,
        })
    }

    fn apply(&self, rows: &mut [f32]) {
        nn::layer_norm(rows, &self.weight, &self.bias, NORM_EPS);
    }
}

struct Layer {
    attention_norm: Norm,
    attention_in: Linear,
    attention_out: Linear,
    feed_norm: Norm,
    feed_in: Linear,
    feed_out: Linear,
}

impl Layer {
    fn load(file: &Gguf, index: usize) -> Result<Self> {
        let name = |part: &str| format!("v.blk.{index}.{part}");
        Ok(Self {
            attention_norm: Norm::load(file, &name("ln1"))?,
            attention_in: file.linear(&name("attn_qkv"))?,
            attention_out: file.linear(&name("attn_out"))?,
            feed_norm: Norm::load(file, &name("ln2"))?,
            feed_in: file.linear(&name("ffn_up"))?,
            feed_out: file.linear(&name("ffn_down"))?,
        })
    }

    fn apply(&self, rows: &mut [f32], turns: &Turns) {
        let width = self.attention_out.outputs();
        let mut normed = rows.to_vec();
        self.attention_norm.apply(&mut normed);
        let [mut query, mut key, value] =
            split_columns(&self.attention_in.apply(&normed), [width; 3]);
        turns.apply(&mut query, width);
        turns.apply(&mut key, width);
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
        add(rows, &self.attention_out.apply(&mixed));
        let mut normed = rows.to_vec();
        self.feed_norm.apply(&mut normed);
        let mut hidden = self.feed_in.apply(&normed);
        hidden.par_chunks_mut(1 << 12).for_each(simd::gelu_tanh);
        add(rows, &self.feed_out.apply(&hidden));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(width: u32, height: u32) -> Size {
        Size { width, height }
    }

    #[test]
    fn readable_sizes_keep_the_ratio_inside_the_range() {
        let cases = [
            (size(384, 384), size(384, 384)),
            (size(384, 304), size(384, 320)),
            (size(1536, 1536), size(384, 384)),
            (size(64, 64), size(256, 256)),
            (size(384, 128), size(448, 160)),
        ];
        for (source, expected) in cases {
            let fitted = readable_size(source);
            assert_eq!(
                (fitted.width, fitted.height),
                (expected.width, expected.height),
                "{source}"
            );
        }
    }

    #[test]
    fn merged_patches_are_read_together() {
        let order = patch_order(4, 4);
        assert_eq!(order[..5], [(0, 0), (0, 1), (1, 0), (1, 1), (0, 2)]);
        assert_eq!(order.len(), 16);
    }

    #[test]
    fn position_weights_reach_both_ends() {
        const LEARNED: usize = 48 * 48;
        let first = position_weights((0, 0), (24, 12), LEARNED);
        let last = position_weights((23, 11), (24, 12), LEARNED);
        assert_eq!(first[0], (0, 1.0));
        assert!(last.contains(&(LEARNED - 1, 1.0)));
        let middle = position_weights((7, 5), (24, 12), LEARNED);
        let total: f32 = middle.iter().map(|(_, weight)| weight).sum();
        assert!((total - 1.0).abs() < 1e-6);
    }
}
