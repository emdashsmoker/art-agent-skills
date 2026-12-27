//! CLIP ViT-L/14 text encoder.

use anyhow::Result;

use super::prompt;
use crate::nn::Attention;
use crate::prompt::emphasize;
use crate::simd;
use crate::weights::Weights;

const LAYERS: usize = 12;
const HEADS: usize = 12;

pub struct TextEncoder(pub Weights);

impl TextEncoder {
    /// Returns features with one row per token. For a long prompt it joins the results of several chunks
    pub fn encode(&self, prompt: &str) -> Result<Vec<f32>> {
        let mut context = Vec::new();
        for chunk in prompt::tokenize(prompt) {
            context.extend(emphasize(
                self.encode_tokens(&chunk.tokens)?,
                &chunk.weights,
            ));
        }
        Ok(context)
    }

    fn encode_tokens(&self, tokens: &[u32]) -> Result<Vec<f32>> {
        let embedding = self.0.get("text_model.embeddings.token_embedding.weight")?;
        let position = self
            .0
            .get("text_model.embeddings.position_embedding.weight")?;
        let width = embedding.shape[1];
        let mut x: Vec<f32> = Vec::with_capacity(tokens.len() * width);
        for (token, position) in tokens.iter().zip(position.data.chunks(width)) {
            let start = *token as usize * width;
            x.extend(
                embedding.data[start..start + width]
                    .iter()
                    .zip(position)
                    .map(|(token, position)| token + position),
            );
        }
        for layer in 0..LAYERS {
            x = self.layer(&format!("text_model.encoder.layers.{layer}"), x, width)?;
        }
        self.0.layer_norm("text_model.final_layer_norm", &x)
    }

    fn layer(&self, name: &str, x: Vec<f32>, width: usize) -> Result<Vec<f32>> {
        let normed = self.0.layer_norm(&format!("{name}.layer_norm1"), &x)?;
        let project = |part: &str| self.0.linear(&format!("{name}.self_attn.{part}"), &normed);
        let (query, key, value) = (project("q_proj")?, project("k_proj")?, project("v_proj")?);
        let mixed = Attention {
            query: &query,
            key: &key,
            value: &value,
            width,
            heads: HEADS,
            key_heads: HEADS,
            causal: true,
        }
        .run();
        let x = add(
            x,
            &self
                .0
                .linear(&format!("{name}.self_attn.out_proj"), &mixed)?,
        );
        let normed = self.0.layer_norm(&format!("{name}.layer_norm2"), &x)?;
        let mut hidden = self.0.linear(&format!("{name}.mlp.fc1"), &normed)?;
        simd::quick_gelu(&mut hidden);
        Ok(add(x, &self.0.linear(&format!("{name}.mlp.fc2"), &hidden)?))
    }
}

fn add(mut x: Vec<f32>, change: &[f32]) -> Vec<f32> {
    x.iter_mut()
        .zip(change)
        .for_each(|(x, change)| *x += change);
    x
}
