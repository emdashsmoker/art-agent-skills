//! The text encoder of MOSS-Image (Qwen3.5). One layer in four uses ordinary attention, and the rest use linear attention.

use std::path::Path;

use anyhow::{Context, Result};
use rayon::prelude::*;

use super::layers::{add, gate_rows, rms_norm};
use super::tokenizer::Tokenizer;
use super::vision::Seen;
use crate::gguf::{Gguf, Linear};
use crate::nn::Attention;
use crate::simd;

const NORM_EPS: f32 = 1e-6;
/// Text written in advance at the start of the reply
const REPLY: &str = "<think>\n";
/// The token that marks where the result of reading the image goes
const PICTURE_TOKEN: &str = "<|image_pad|>";

/// Returns features with one token per row for each prompt. Layers are read one at a time and dropped, which keeps memory use low.
/// `picture` is the reference image to read before the prompt.
/// Wording for the image and layout coordinates contain brackets, so brackets are read as plain characters
pub fn encode(path: &Path, prompts: &[&str], picture: Option<&Seen>) -> Result<Vec<Vec<f32>>> {
    let file = Gguf::open(path)?;
    let tokenizer = Tokenizer::load(&file)?;
    let opening = picture.map_or(String::new(), |picture| {
        let marks = PICTURE_TOKEN.repeat(picture.grid.0 * picture.grid.1);
        format!("Picture 1: <|vision_start|>{marks}<|vision_end|>")
    });
    let tokens = prompts
        .iter()
        .map(|prompt| tokenizer.chat(&opening, &[(prompt.to_string(), 1.0)], REPLY, 0))
        .collect::<Result<Vec<_>>>()?;
    let mut states = tokens
        .iter()
        .map(|tokens| file.rows("token_embd.weight", &tokens.ids))
        .collect::<Result<Vec<_>>>()?;
    let mut place = None;
    if let (Some(picture), Some(first)) = (picture, tokens.first()) {
        // The image comes before the prompt, so its place is the same in every prompt
        let mark = tokenizer.special(PICTURE_TOKEN)?;
        let start = first.ids.iter().position(|id| *id == mark);
        let start = start.context("no place for the image")?;
        let width = states[0].len() / first.ids.len();
        for state in &mut states {
            state[start * width..][..picture.rows.len()].copy_from_slice(&picture.rows);
        }
        place = Some((start, picture.grid));
    }
    let turns: Vec<Turns> = tokens
        .iter()
        .map(|tokens| Turns::new(&positions(tokens.ids.len(), place)))
        .collect();
    for index in 0..file.layers("blk", "ffn_down.weight") {
        let layer = Layer::load(&file, index)?;
        for (state, turns) in states.iter_mut().zip(&turns) {
            layer.apply(state, turns);
        }
    }
    let last_norm = file.values("output_norm.weight")?;
    Ok(states
        .into_iter()
        .map(|mut state| {
            rms_norm(&mut state, &last_norm, NORM_EPS);
            state
        })
        .collect())
}

struct Layer {
    mixer: Mixer,
    mixer_norm: Vec<f32>,
    gate: Linear,
    up: Linear,
    down: Linear,
    feed_norm: Vec<f32>,
}

/// How the tokens exchange information
enum Mixer {
    Memory(Box<MemoryMixer>),
    Attention(Box<GatedAttention>),
}

impl Layer {
    fn load(file: &Gguf, index: usize) -> Result<Self> {
        let block = format!("blk.{index}");
        let name = |part: &str| format!("{block}.{part}");
        let mixer = if file.has(&name("ssm_a")) {
            Mixer::Memory(Box::new(MemoryMixer::load(file, &block)?))
        } else {
            Mixer::Attention(Box::new(GatedAttention::load(file, &block)?))
        };
        Ok(Self {
            mixer,
            mixer_norm: file.values(&name("attn_norm.weight"))?,
            gate: file.linear(&name("ffn_gate"))?,
            up: file.linear(&name("ffn_up"))?,
            down: file.linear(&name("ffn_down"))?,
            feed_norm: file.values(&name("post_attention_norm.weight"))?,
        })
    }

    fn apply(&self, state: &mut [f32], turns: &Turns) {
        let count = state.len() / self.mixer_norm.len();
        let mut normed = state.to_vec();
        rms_norm(&mut normed, &self.mixer_norm, NORM_EPS);
        let mixed = match &self.mixer {
            Mixer::Memory(mixer) => mixer.apply(&normed, count),
            Mixer::Attention(attention) => attention.apply(&normed, count, turns),
        };
        add(state, &mixed);
        let mut normed = state.to_vec();
        rms_norm(&mut normed, &self.feed_norm, NORM_EPS);
        let hidden = gate_rows(&self.gate.apply(&normed), &self.up.apply(&normed));
        add(state, &self.down.apply(&hidden));
    }
}

/// Linear attention (gated delta net). Each head rewrites one small memory matrix in the order of the tokens.
/// It does not compare every pair of tokens, so the work grows in proportion to the token count
struct MemoryMixer {
    projection: Linear,
    gate: Linear,
    output: Linear,
    /// The layers that decide for each token how much of the memory fades and how much of the new value is applied
    decay: Linear,
    rate: Linear,
    decay_scale: Vec<f32>,
    decay_bias: Vec<f32>,
    /// Weights that mix a few preceding tokens. Laid out as `preceding order * width + column`
    kernels: Vec<Vec<f32>>,
    head_norm: Vec<f32>,
}

impl MemoryMixer {
    fn load(file: &Gguf, block: &str) -> Result<Self> {
        let name = |part: &str| format!("{block}.{part}");
        let decay_scale = file.values(&name("ssm_a"))?;
        let projection = file.linear(&name("attn_qkv"))?;
        let kernel = file.values(&name("ssm_conv1d.weight"))?;
        // The file stores the weights column by column, so they are gathered again by token order
        let length = kernel.len() / projection.outputs();
        let kernels = (0..length)
            .map(|lag| kernel.iter().skip(lag).step_by(length).copied().collect())
            .collect();
        Ok(Self {
            projection,
            gate: file.linear(&name("attn_gate"))?,
            output: file.linear(&name("ssm_out"))?,
            decay: file.linear(&name("ssm_alpha"))?,
            rate: file.linear(&name("ssm_beta"))?,
            decay_scale,
            decay_bias: file.values(&name("ssm_dt.bias"))?,
            kernels,
            head_norm: file.values(&name("ssm_norm.weight"))?,
        })
    }

    fn apply(&self, normed: &[f32], count: usize) -> Vec<f32> {
        let (heads, head_width) = (self.decay_scale.len(), self.head_norm.len());
        let value_width = heads * head_width;
        let mut mixed = self.mix_recent(&self.projection.apply(normed), count);
        let width = mixed.len() / count;
        // Queries and keys come first, then values. Queries and keys can have fewer heads than values
        let key_width = (width - value_width) / 2;
        let key_heads = key_width / head_width;
        mixed.par_chunks_mut(width).for_each(|row| {
            row[..2 * key_width]
                .chunks_mut(head_width)
                .for_each(unit_length);
        });
        let (decay, rate) = (self.decay.apply(normed), self.rate.apply(normed));
        let answers: Vec<Vec<f32>> = (0..heads)
            .into_par_iter()
            .map(|head| {
                let mut memory = vec![0.0; head_width * head_width];
                let mut answers = vec![0.0; count * head_width];
                for (token, answer) in answers.chunks_mut(head_width).enumerate() {
                    let row = &mixed[token * width..][..width];
                    let part =
                        |start: usize, head: usize| &row[start + head * head_width..][..head_width];
                    let key_head = head % key_heads;
                    let index = token * heads + head;
                    let speed = softplus(decay[index] + self.decay_bias[head]);
                    simd::update_memory(
                        &mut memory,
                        part(0, key_head),
                        part(key_width, key_head),
                        part(2 * key_width, head),
                        (speed * self.decay_scale[head]).exp(),
                        1.0 / (1.0 + (-rate[index]).exp()),
                        answer,
                    );
                }
                let scale = (head_width as f32).sqrt().recip();
                for answer in answers.chunks_mut(head_width) {
                    simd::scale_shift(answer, scale, 0.0);
                    simd::rms_norm(answer, &self.head_norm, NORM_EPS);
                }
                answers
            })
            .collect();
        let mut joined = vec![0.0; count * value_width];
        joined
            .par_chunks_mut(value_width)
            .enumerate()
            .for_each(|(token, row)| {
                for (target, answers) in row.chunks_mut(head_width).zip(&answers) {
                    target.copy_from_slice(&answers[token * head_width..][..head_width]);
                }
            });
        self.output
            .apply(&gate_rows(&self.gate.apply(normed), &joined))
    }

    /// Mixes the same column of the tokens right before. Before the first token counts as 0
    fn mix_recent(&self, rows: &[f32], count: usize) -> Vec<f32> {
        let width = rows.len() / count;
        let last = self.kernels.len() - 1;
        let mut out = vec![0.0; rows.len()];
        out.par_chunks_mut(width)
            .enumerate()
            .for_each(|(token, target)| {
                for (index, kernel) in self.kernels.iter().enumerate() {
                    if let Some(source) = (token + index).checked_sub(last) {
                        simd::add_scaled(target, &rows[source * width..][..width], kernel);
                    }
                }
                simd::silu(target);
            });
        out
    }
}

/// Scales the vector to a length of 1
fn unit_length(values: &mut [f32]) {
    let squares: f32 = values.iter().map(|v| v * v).sum();
    simd::scale_shift(values, (squares + NORM_EPS).sqrt().recip(), 0.0);
}

fn softplus(x: f32) -> f32 {
    x.exp().ln_1p()
}

/// Ordinary attention that also decides how much of each result is applied
struct GatedAttention {
    query: Linear,
    key: Linear,
    value: Linear,
    output: Linear,
    query_norm: Vec<f32>,
    key_norm: Vec<f32>,
}

impl GatedAttention {
    fn load(file: &Gguf, block: &str) -> Result<Self> {
        let name = |part: &str| format!("{block}.{part}");
        Ok(Self {
            query: file.linear(&name("attn_q"))?,
            key: file.linear(&name("attn_k"))?,
            value: file.linear(&name("attn_v"))?,
            output: file.linear(&name("attn_output"))?,
            query_norm: file.values(&name("attn_q_norm.weight"))?,
            key_norm: file.values(&name("attn_k_norm.weight"))?,
        })
    }

    fn apply(&self, normed: &[f32], count: usize, turns: &Turns) -> Vec<f32> {
        let head_width = self.query_norm.len();
        // Query and gate alternate for each head
        let (mut query, gate): (Vec<_>, Vec<_>) = {
            let pairs = self.query.apply(normed);
            let halves = pairs
                .chunks(2 * head_width)
                .map(|pair| pair.split_at(head_width));
            let (query, gate): (Vec<_>, Vec<_>) = halves.unzip();
            (query.concat(), gate.concat())
        };
        let (mut key, value) = (self.key.apply(normed), self.value.apply(normed));
        rms_norm(&mut query, &self.query_norm, NORM_EPS);
        rms_norm(&mut key, &self.key_norm, NORM_EPS);
        let (width, key_width) = (query.len() / count, key.len() / count);
        turns.apply(&mut query, width, head_width);
        turns.apply(&mut key, key_width, head_width);
        let mut mixed = Attention {
            query: &query,
            key: &key,
            value: &value,
            width,
            heads: width / head_width,
            key_heads: key_width / head_width,
            causal: true,
        }
        .run();
        simd::sigmoid_gate(&mut mixed, &gate);
        self.output.apply(&mixed)
    }
}

/// Position of each token as (order, height, width). Text has the same value in all three, and the image also states its place in the grid.
/// `place` is the first token of the image and the grid size
fn positions(count: usize, place: Option<(usize, (usize, usize))>) -> Vec<[usize; 3]> {
    let Some((start, (height, width))) = place else {
        return (0..count).map(|index| [index; 3]).collect();
    };
    let end = start + height * width;
    // The image takes up only as many places as the long side of its grid, regardless of its token count
    let after = start + height.max(width);
    (0..count)
        .map(|index| match index {
            _ if index < start => [index; 3],
            _ if index < end => {
                let inside = index - start;
                [start, start + inside / width, start + inside % width]
            }
            _ => [after + index - end; 3],
        })
        .collect()
}

/// Position rotation computed in advance for each token. Its pairs alternate between order, height and width
struct Turns {
    cos: Vec<f32>,
    sin: Vec<f32>,
}

impl Turns {
    /// Applies the position rotation only to the front values of each head. The rest carry no position
    const PAIRS: usize = 32;
    const BASE: f64 = 10_000_000.0;

    fn new(positions: &[[usize; 3]]) -> Self {
        let angles = positions.iter().flat_map(|position| {
            (0..Self::PAIRS).map(move |pair| {
                let speed = Self::BASE.powf(-(pair as f64) / Self::PAIRS as f64);
                position[pair % position.len()] as f64 * speed
            })
        });
        let (sin, cos) = angles
            .map(f64::sin_cos)
            .map(|(sin, cos)| (sin as f32, cos as f32))
            .unzip();
        Self { cos, sin }
    }

    fn apply(&self, rows: &mut [f32], width: usize, head_width: usize) {
        let angles = self.cos.par_chunks(Self::PAIRS);
        rows.par_chunks_mut(width)
            .zip(angles.zip(self.sin.par_chunks(Self::PAIRS)))
            .for_each(|(row, (cos, sin))| {
                for head in row.chunks_mut(head_width) {
                    let (left, right) = head[..2 * Self::PAIRS].split_at_mut(Self::PAIRS);
                    simd::rotate(left, right, cos, sin);
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_takes_as_many_positions_as_its_longer_side() {
        let places = positions(10, Some((2, (2, 3))));
        assert_eq!(places[..3], [[0; 3], [1; 3], [2, 2, 2]]);
        assert_eq!(places[5..8], [[2, 3, 2], [2, 3, 3], [2, 3, 4]]);
        assert_eq!(places[8..], [[5; 3], [6; 3]]);
        assert_eq!(positions(2, None), [[0; 3], [1; 3]]);
    }
}
