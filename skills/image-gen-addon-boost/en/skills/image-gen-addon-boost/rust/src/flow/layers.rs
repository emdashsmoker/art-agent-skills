//! Computations shared by several transformers. One token is one row.

use anyhow::Result;
use rayon::prelude::*;

use crate::gguf::{Gguf, Linear};
use crate::nn::Attention;
use crate::simd;

/// Width of one attention head. The same in every supported model
pub const HEAD_WIDTH: usize = 128;
const PAIRS: usize = HEAD_WIDTH / 2;

pub fn rms_norm(rows: &mut [f32], scale: &[f32], eps: f32) {
    rows.par_chunks_mut(scale.len())
        .for_each(|row| simd::rms_norm(row, scale, eps));
}

pub fn modulated_norm(rows: &[f32], scale: &[f32], shift: &[f32]) -> Vec<f32> {
    const EPS: f32 = 1e-6;
    let mut rows = rows.to_vec();
    rows.par_chunks_mut(scale.len())
        .for_each(|row| simd::modulated_norm(row, scale, shift, EPS));
    rows
}

/// Evens out the root mean square, multiplies by `weight`, then applies the scale and shift of the time step
pub fn modulated_rms_norm(rows: &[f32], weight: &[f32], scale: &[f32], shift: &[f32]) -> Vec<f32> {
    const EPS: f32 = 1e-6;
    let mut rows = rows.to_vec();
    rows.par_chunks_mut(weight.len())
        .for_each(|row| simd::modulated_rms_norm(row, weight, scale, shift, EPS));
    rows
}

pub fn add_scaled(rows: &mut [f32], change: &[f32], scale: &[f32]) {
    let width = scale.len();
    rows.par_chunks_mut(width)
        .zip(change.par_chunks(width))
        .for_each(|(row, change)| simd::add_scaled(row, change, scale));
}

pub fn add(rows: &mut [f32], change: &[f32]) {
    rows.par_iter_mut()
        .zip(change)
        .for_each(|(v, change)| *v += change);
}

/// Multiplies `value` by `gate` after the activation function
pub fn gate_rows(gate: &[f32], value: &[f32]) -> Vec<f32> {
    const CHUNK: usize = 4096;
    let mut out = vec![0.0; gate.len()];
    out.par_chunks_mut(CHUNK)
        .zip(gate.par_chunks(CHUNK).zip(value.par_chunks(CHUNK)))
        .for_each(|(out, (gate, value))| simd::gated_silu(out, gate, value));
    out
}

/// In each row, multiplies the second half by the first half after the activation function
pub fn gated_silu(rows: &[f32], width: usize) -> Vec<f32> {
    let mut out = vec![0.0; rows.len() / 2];
    out.par_chunks_mut(width / 2)
        .zip(rows.par_chunks(width))
        .for_each(|(out, row)| {
            let (gate, value) = row.split_at(width / 2);
            simd::gated_silu(out, gate, value);
        });
    out
}

/// Passes `gate` and `value` through activation functions with an upper limit and multiplies them
pub fn situ_rows(gate: &[f32], value: &[f32]) -> Vec<f32> {
    const CHUNK: usize = 4096;
    let mut out = vec![0.0; gate.len()];
    out.par_chunks_mut(CHUNK)
        .zip(gate.par_chunks(CHUNK).zip(value.par_chunks(CHUNK)))
        .for_each(|(out, (gate, value))| simd::gated_situ(out, gate, value));
    out
}

/// Cuts each row into the given `widths` and gathers them by column group
pub fn split_columns<const N: usize>(rows: &[f32], widths: [usize; N]) -> [Vec<f32>; N] {
    let total: usize = widths.iter().sum();
    let mut start = 0;
    widths.map(|width| {
        let mut out = vec![0.0; rows.len() / total * width];
        out.par_chunks_mut(width)
            .zip(rows.par_chunks(total))
            .for_each(|(out, row)| out.copy_from_slice(&row[start..start + width]));
        start += width;
        out
    })
}

/// Joins the values of the same token side by side
pub fn join_columns(parts: &[&[f32]], rows: usize) -> Vec<f32> {
    let total: usize = parts.iter().map(|part| part.len() / rows).sum();
    let mut out = vec![0.0; rows * total];
    out.par_chunks_mut(total)
        .enumerate()
        .for_each(|(row, mut out)| {
            for part in parts {
                let width = part.len() / rows;
                let (target, rest) = out.split_at_mut(width);
                target.copy_from_slice(&part[row * width..][..width]);
                out = rest;
            }
        });
    out
}

/// Computing large angles in 32 bits gives results that differ by operating system, and the difference grows with every layer
fn precise_sin_cos(angle: f64) -> (f32, f32) {
    let (sin, cos) = angle.sin_cos();
    (sin as f32, cos as f32)
}

/// Expresses the position of a token as rotations with a different angle for each pair
pub struct Rotary {
    cos: Vec<f32>,
    sin: Vec<f32>,
}

/// Layout of the two values that rotate together within a head
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pairing {
    /// Two neighboring values
    Adjacent,
    /// The same place in the first half and the second half
    Halves,
}

impl Rotary {
    /// `widths` is the width assigned to each position axis, and their sum equals the head width
    pub fn new<const AXES: usize>(
        positions: &[[f32; AXES]],
        widths: [usize; AXES],
        base: f64,
    ) -> Self {
        let frequencies: Vec<(usize, f64)> = widths
            .into_iter()
            .enumerate()
            .flat_map(|(axis, width)| {
                (0..width / 2).map(move |i| (axis, base.powf(-(2.0 * i as f64) / width as f64)))
            })
            .collect();
        let angles = positions.iter().flat_map(|position| {
            frequencies
                .iter()
                .map(|(axis, scale)| position[*axis] as f64 * scale)
        });
        let (sin, cos) = angles.map(precise_sin_cos).unzip();
        Self { cos, sin }
    }

    pub fn slice(&self, tokens: std::ops::Range<usize>) -> Self {
        let range = tokens.start * PAIRS..tokens.end * PAIRS;
        Self {
            cos: self.cos[range.clone()].to_vec(),
            sin: self.sin[range].to_vec(),
        }
    }

    pub fn apply(&self, rows: &mut [f32], width: usize, pairing: Pairing) {
        rows.par_chunks_mut(width)
            .zip(self.cos.par_chunks(PAIRS).zip(self.sin.par_chunks(PAIRS)))
            .for_each(|(row, (cos, sin))| {
                row.chunks_mut(HEAD_WIDTH)
                    .for_each(|head| rotate_head(head, cos, sin, pairing))
            });
    }
}

fn rotate_head(head: &mut [f32], cos: &[f32], sin: &[f32], pairing: Pairing) {
    match pairing {
        Pairing::Halves => {
            let (left, right) = head.split_at_mut(PAIRS);
            simd::rotate(left, right, cos, sin);
        }
        Pairing::Adjacent => {
            let mut left: [f32; PAIRS] = std::array::from_fn(|i| head[2 * i]);
            let mut right: [f32; PAIRS] = std::array::from_fn(|i| head[2 * i + 1]);
            simd::rotate(&mut left, &mut right, cos, sin);
            for (pair, (x, y)) in head
                .as_chunks_mut::<2>()
                .0
                .iter_mut()
                .zip(left.into_iter().zip(right))
            {
                *pair = [x, y];
            }
        }
    }
}

/// Scales that match the sizes of query and key so that attention scores do not grow large
pub struct HeadNorm {
    query: Vec<f32>,
    key: Vec<f32>,
}

impl HeadNorm {
    pub fn load(file: &Gguf, query: &str, key: &str) -> Result<Self> {
        Ok(Self {
            query: file.values(query)?,
            key: file.values(key)?,
        })
    }

    pub fn apply(&self, query: &mut [f32], key: &mut [f32]) {
        const EPS: f32 = 1e-6;
        rms_norm(query, &self.query, EPS);
        rms_norm(key, &self.key, EPS);
    }
}

/// Computes attention with position rotation applied. `query` and `key` are values with matched sizes
pub fn attend(
    mut query: Vec<f32>,
    mut key: Vec<f32>,
    value: &[f32],
    width: usize,
    rotary: &Rotary,
    pairing: Pairing,
) -> Vec<f32> {
    rotary.apply(&mut query, width, pairing);
    rotary.apply(&mut key, width, pairing);
    let heads = width / HEAD_WIDTH;
    Attention {
        query: &query,
        key: &key,
        value,
        width,
        heads,
        key_heads: heads,
        causal: false,
    }
    .run()
}

/// Applies position rotation to a query and a key with different numbers of attention heads
pub fn rotate_text(query: &mut [f32], key: &mut [f32], widths: (usize, usize), rotary: &Rotary) {
    rotary.apply(query, widths.0, Pairing::Halves);
    rotary.apply(key, widths.1, Pairing::Halves);
}

/// Two layers that turn one time value into a network input
pub struct TimeEmbedding {
    first: Linear,
    second: Linear,
}

impl TimeEmbedding {
    pub fn load(file: &Gguf, first: &str, second: &str) -> Result<Self> {
        Ok(Self {
            first: file.linear(first)?,
            second: file.linear(second)?,
        })
    }

    /// `time` is a value from 0 to 1000
    pub fn apply(&self, time: f32) -> Vec<f32> {
        const WAVES: usize = 128;
        const LONGEST: f64 = 10_000.0;
        let angles = (0..WAVES).map(|i| time as f64 * LONGEST.powf(-(i as f64) / WAVES as f64));
        let (sin, mut waves): (Vec<f32>, Vec<f32>) = angles.map(precise_sin_cos).unzip();
        waves.extend(sin);
        let mut hidden = self.first.apply(&waves);
        simd::silu(&mut hidden);
        self.second.apply(&hidden)
    }
}

/// Applies the layer after the activation function
pub fn silu_linear(layer: &Linear, input: &[f32]) -> Vec<f32> {
    let mut input = input.to_vec();
    simd::silu(&mut input);
    layer.apply(&input)
}
