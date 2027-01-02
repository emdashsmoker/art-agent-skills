//! Splits a prompt into Qwen tokens. The vocabulary is inside the model file.

use std::collections::HashMap;

use anyhow::{Context, Result};

use crate::gguf::Gguf;
use crate::prompt::{CONTRACTIONS, byte_symbols, merge_tokens};

/// A token added at the end to pad the length
const PADDING: &str = "<|endoftext|>";

/// Tokens and the emphasis weight of each
pub struct Tokens {
    pub ids: Vec<u32>,
    pub weights: Vec<f32>,
    /// Number of tokens without the ones added to pad the length
    pub written: usize,
}

pub struct Tokenizer {
    bytes: [u32; 256],
    merges: HashMap<(u32, u32), u32>,
    special: HashMap<String, u32>,
}

impl Tokenizer {
    pub fn load(file: &Gguf) -> Result<Self> {
        let names = file.texts("tokenizer.ggml.tokens")?;
        let ids: HashMap<&str, u32> = names.iter().copied().zip(0..).collect();
        let mut bytes = [0; 256];
        for (byte, symbol) in byte_symbols() {
            bytes[byte as usize] = *ids
                .get(symbol.to_string().as_str())
                .context("byte not in the vocabulary")?;
        }
        let mut merges = HashMap::new();
        for line in file.texts("tokenizer.ggml.merges")? {
            let joined = line.replacen(' ', "", 1);
            let pair = line
                .split_once(' ')
                .and_then(|(left, right)| Some((*ids.get(left)?, *ids.get(right)?)));
            if let (Some(pair), Some(&id)) = (pair, ids.get(joined.as_str())) {
                merges.insert(pair, id);
            }
        }
        let special = ids
            .iter()
            .filter(|(name, _)| name.starts_with('<') && name.ends_with('>'));
        let special = special.map(|(name, id)| (name.to_string(), *id)).collect();
        Ok(Self {
            bytes,
            merges,
            special,
        })
    }

    /// Wraps the user prompt in the chat format. `prompt` is the prompt split into pieces of equal emphasis weight,
    /// `opening` is the text placed before the prompt, `reply` is the start of the reply, and `length` is the minimum length
    pub fn chat(
        &self,
        opening: &str,
        prompt: &[(String, f32)],
        reply: &str,
        length: usize,
    ) -> Result<Tokens> {
        let mut ids = self.template("<|im_start|>user\n")?;
        ids.extend(self.template(opening)?);
        let mut weights = vec![1.0; ids.len()];
        for (text, weight) in prompt {
            ids.extend(self.encode(text));
            weights.resize(ids.len(), *weight);
        }
        ids.extend(self.template(&format!("<|im_end|>\n<|im_start|>assistant\n{reply}"))?);
        let written = ids.len();
        ids.resize(written.max(length), self.special(PADDING)?);
        weights.resize(ids.len(), 1.0);
        Ok(Tokens {
            ids,
            weights,
            written,
        })
    }

    pub fn special(&self, name: &str) -> Result<u32> {
        self.special
            .get(name)
            .copied()
            .with_context(|| format!("token not in the vocabulary: {name}"))
    }

    /// A fixed phrase mixed with special tokens of the form `<name>`
    fn template(&self, text: &str) -> Result<Vec<u32>> {
        let mut ids = Vec::new();
        for piece in text.split_inclusive('>') {
            let start = piece.find('<').unwrap_or(piece.len());
            ids.extend(self.encode(&piece[..start]));
            if start < piece.len() {
                ids.push(self.special(&piece[start..])?);
            }
        }
        Ok(ids)
    }

    fn encode(&self, text: &str) -> Vec<u32> {
        let join = |left, right| self.merges.get(&(left, right)).copied();
        let encode_word = |word: &str| {
            merge_tokens(
                word.bytes().map(|byte| self.bytes[byte as usize]).collect(),
                join,
            )
        };
        split_words(text)
            .into_iter()
            .flat_map(encode_word)
            .collect()
    }
}

/// Splits into contractions, groups of letters with one leading character, single digits, groups of symbols with a leading space, line breaks and spaces, in this order
fn split_words(text: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (word, next) = rest.split_at(word_length(rest));
        words.push(word);
        rest = next;
    }
    words
}

fn word_length(text: &str) -> usize {
    let is_letter = |c: char| c.is_alphabetic() && !c.is_numeric();
    let is_symbol = |c: char| !c.is_whitespace() && !is_letter(c) && !c.is_numeric();
    let is_break = |c: char| c == '\r' || c == '\n';
    let run = |start: usize, accept: &dyn Fn(char) -> bool| {
        start
            + text[start..]
                .find(|c| !accept(c))
                .unwrap_or(text.len() - start)
    };
    let contraction = CONTRACTIONS.into_iter().find(|suffix| {
        text.get(..suffix.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(suffix))
    });
    if let Some(suffix) = contraction {
        return suffix.len();
    }
    let mut letters = text.chars();
    let (Some(first), second) = (letters.next(), letters.next()) else {
        return 0;
    };
    let after_first = first.len_utf8();
    if is_letter(first)
        || (!is_break(first) && !first.is_numeric() && second.is_some_and(is_letter))
    {
        return run(after_first, &is_letter);
    }
    if first.is_numeric() {
        return after_first;
    }
    if is_symbol(first) || (first == ' ' && second.is_some_and(is_symbol)) {
        return run(run(after_first, &is_symbol), &is_break);
    }
    let spaces = run(0, &char::is_whitespace);
    if let Some(last_break) = text[..spaces].rfind(is_break) {
        return last_break + 1;
    }
    // One space right before a word belongs to that word
    let last = text[..spaces]
        .char_indices()
        .last()
        .map_or(0, |(start, _)| start);
    if spaces == text.len() || last == 0 {
        spaces
    } else {
        last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_follow_reference_pattern() {
        let cases: [(&str, &[&str]); 5] = [
            (
                "A red bike, it's 2 m!",
                &["A", " red", " bike", ",", " it", "'s", " ", "2", " m", "!"],
            ),
            ("a  b \n\n c", &["a", " ", " b", " \n\n", " c"]),
            ("x (y)\n z  ", &["x", " (", "y", ")\n", " z", "  "]),
            (
                "빨간 자전거 1024x576",
                &[
                    "빨간",
                    " 자전거",
                    " ",
                    "1",
                    "0",
                    "2",
                    "4",
                    "x",
                    "5",
                    "7",
                    "6",
                ],
            ),
            ("\t\"No\" DON'T", &["\t", "\"No", "\"", " DON", "'T"]),
        ];
        for (text, expected) in cases {
            assert_eq!(split_words(text), expected, "{text}");
        }
    }
}
