//! The text encoder (Qwen3) that turns the meaning of a prompt into numbers.

use std::path::Path;

use anyhow::Result;

use super::layers::{
    HEAD_WIDTH, HeadNorm, Rotary, add, gate_rows, join_columns, rms_norm, rotate_text,
};
use super::tokenizer::{Tokenizer, Tokens};
use crate::gguf::{Gguf, Linear};
use crate::nn::Attention;
use crate::prompt::{emphasize, parse_emphasis};

const NORM_EPS: f32 = 1e-6;
const ROTARY_BASE: f64 = 1_000_000.0;

struct Layer {
    query: Linear,
    key: Linear,
    value: Linear,
    output: Linear,
    head_norm: HeadNorm,
    attention_norm: Vec<f32>,
    gate: Linear,
    up: Linear,
    down: Linear,
    feed_norm: Vec<f32>,
}

/// The chat format and the layers used as the result differ by diffusion model
pub struct Reading {
    /// Text written in advance at the start of the reply
    pub reply: &'static str,
    pub length: usize,
    /// Joins the values computed up to these layer numbers for each token
    pub layers: &'static [usize],
}

/// Returns features with one row per token for each prompt.
/// It reads layers one at a time and discards them, which keeps memory use low
pub fn encode(path: &Path, prompts: &[&str], reading: &Reading) -> Result<Vec<Vec<f32>>> {
    let file = Gguf::open(path)?;
    let tokenizer = Tokenizer::load(&file)?;
    let tokens = prompts
        .iter()
        .map(|prompt| tokenizer.chat("", &parse_emphasis(prompt), reading.reply, reading.length));
    let tokens = tokens.collect::<Result<Vec<Tokens>>>()?;
    let mut states = tokens
        .iter()
        .map(|tokens| file.rows("token_embd.weight", &tokens.ids))
        .collect::<Result<Vec<_>>>()?;
    let mut kept: Vec<Vec<Vec<f32>>> = prompts.iter().map(|_| Vec::new()).collect();
    for index in 0..reading.layers.iter().copied().max().unwrap_or(0) {
        let layer = Layer::load(&file, index)?;
        for ((state, tokens), kept) in states.iter_mut().zip(&tokens).zip(&mut kept) {
            layer.apply(state, tokens);
            if reading.layers.contains(&(index + 1)) {
                kept.push(state.clone());
            }
        }
    }
    let joined = |kept: &[Vec<f32>], tokens: &Tokens| {
        let parts: Vec<&[f32]> = kept.iter().map(Vec::as_slice).collect();
        join_columns(&parts, tokens.ids.len())
    };
    Ok(kept
        .iter()
        .zip(&tokens)
        .map(|(kept, tokens)| emphasize(joined(kept, tokens), &tokens.weights))
        .collect())
}

impl Layer {
    fn load(file: &Gguf, index: usize) -> Result<Self> {
        let name = |part: &str| format!("blk.{index}.{part}");
        Ok(Self {
            query: file.linear(&name("attn_q"))?,
            key: file.linear(&name("attn_k"))?,
            value: file.linear(&name("attn_v"))?,
            output: file.linear(&name("attn_output"))?,
            head_norm: HeadNorm::load(
                file,
                &name("attn_q_norm.weight"),
                &name("attn_k_norm.weight"),
            )?,
            attention_norm: file.values(&name("attn_norm.weight"))?,
            gate: file.linear(&name("ffn_gate"))?,
            up: file.linear(&name("ffn_up"))?,
            down: file.linear(&name("ffn_down"))?,
            feed_norm: file.values(&name("ffn_norm.weight"))?,
        })
    }

    fn apply(&self, state: &mut [f32], tokens: &Tokens) {
        let mut normed = state.to_vec();
        rms_norm(&mut normed, &self.attention_norm, NORM_EPS);
        add(state, &self.attend(&normed, tokens));
        let mut normed = state.to_vec();
        rms_norm(&mut normed, &self.feed_norm, NORM_EPS);
        let hidden = gate_rows(&self.gate.apply(&normed), &self.up.apply(&normed));
        add(state, &self.down.apply(&hidden));
    }

    fn attend(&self, normed: &[f32], tokens: &Tokens) -> Vec<f32> {
        let count = tokens.ids.len();
        let (mut query, mut key, mut value) = (
            self.query.apply(normed),
            self.key.apply(normed),
            self.value.apply(normed),
        );
        self.head_norm.apply(&mut query, &mut key);
        let (width, key_width) = (query.len() / count, key.len() / count);
        let positions: Vec<[f32; 1]> = (0..count).map(|i| [i as f32]).collect();
        let rotary = Rotary::new(&positions, [HEAD_WIDTH], ROTARY_BASE);
        rotate_text(&mut query, &mut key, (width, key_width), &rotary);
        // Other tokens do not look at tokens added to pad the length
        key.truncate(tokens.written * key_width);
        value.truncate(tokens.written * key_width);
        let mixed = Attention {
            query: &query,
            key: &key,
            value: &value,
            width,
            heads: width / HEAD_WIDTH,
            key_heads: key_width / HEAD_WIDTH,
            causal: true,
        };
        self.output.apply(&mixed.run())
    }
}
