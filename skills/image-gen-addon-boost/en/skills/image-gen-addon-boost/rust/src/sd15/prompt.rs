//! Splits a prompt into CLIP tokens and emphasis weights.

use std::collections::HashMap;

use crate::prompt::{CONTRACTIONS, byte_symbols, merge_tokens, parse_emphasis};

/// Token merge rules, one per line in order of priority
const MERGES: &str = include_str!("../../assets/clip_merges.txt");
const WORD_END: &str = "</w>";
const START: u32 = 49_406;
const END: u32 = 49_407;
/// Length of one chunk without the start and end tokens
const CHUNK_TOKENS: usize = 75;

/// The 77 tokens the text encoder reads at once, and the emphasis weight of each token
pub struct Chunk {
    pub tokens: Vec<u32>,
    pub weights: Vec<f32>,
}

/// Splits a long prompt into chunks of 75. `BREAK` makes the text continue in the next chunk
pub fn tokenize(prompt: &str) -> Vec<Chunk> {
    let vocabulary = Vocabulary::new();
    let mut chunks = Vec::new();
    for section in prompt.split(" BREAK ") {
        let mut tokens = Vec::new();
        for (text, weight) in parse_emphasis(section) {
            tokens.extend(
                vocabulary
                    .encode(&text)
                    .into_iter()
                    .map(|token| (token, weight)),
            );
        }
        let groups = tokens
            .chunks(CHUNK_TOKENS)
            .map(<[_]>::to_vec)
            .collect::<Vec<_>>();
        chunks.extend(
            if groups.is_empty() {
                vec![Vec::new()]
            } else {
                groups
            }
            .into_iter()
            .map(to_chunk),
        );
    }
    chunks
}

fn to_chunk(mut tokens: Vec<(u32, f32)>) -> Chunk {
    tokens.insert(0, (START, 1.0));
    tokens.resize(CHUNK_TOKENS + 2, (END, 1.0));
    let (tokens, weights) = tokens.into_iter().unzip();
    Chunk { tokens, weights }
}

struct Vocabulary {
    /// Number of each byte in the middle of a word. At the end of a word, 256 is added
    bytes: [u32; 256],
    /// Number of the merged pair of neighboring tokens. Smaller numbers merge first
    merges: HashMap<(u32, u32), u32>,
}

impl Vocabulary {
    fn new() -> Self {
        let symbols = byte_symbols();
        let mut bytes = [0; 256];
        let mut ids: HashMap<String, u32> = HashMap::new();
        for (id, (byte, symbol)) in symbols.into_iter().enumerate() {
            bytes[byte as usize] = id as u32;
            ids.insert(symbol.to_string(), id as u32);
            ids.insert(format!("{symbol}{WORD_END}"), id as u32 + 256);
        }
        let mut merges = HashMap::new();
        for (order, line) in MERGES
            .lines()
            .skip(1)
            .filter(|line| !line.is_empty())
            .enumerate()
        {
            let id = 512 + order as u32;
            let Some((left, right)) = line.split_once(' ') else {
                continue;
            };
            if let (Some(&left_id), Some(&right_id)) = (ids.get(left), ids.get(right)) {
                merges.insert((left_id, right_id), id);
                ids.insert(format!("{left}{right}"), id);
            }
        }
        Self { bytes, merges }
    }

    fn encode(&self, text: &str) -> Vec<u32> {
        let lower = text.to_lowercase();
        split_words(&lower)
            .into_iter()
            .flat_map(|word| self.encode_word(word))
            .collect()
    }

    fn encode_word(&self, word: &str) -> Vec<u32> {
        let mut tokens: Vec<u32> = word.bytes().map(|byte| self.bytes[byte as usize]).collect();
        if let Some(last) = tokens.last_mut() {
            *last += 256;
        }
        merge_tokens(tokens, |left, right| {
            self.merges.get(&(left, right)).copied()
        })
    }
}

/// Splits into groups of letters, single digits, groups of symbols and English contractions
fn split_words(text: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let mut rest = text.trim_start();
    while let Some(first) = rest.chars().next() {
        let run = |accept: fn(char) -> bool| rest.find(|c| !accept(c)).unwrap_or(rest.len());
        let contraction = CONTRACTIONS
            .into_iter()
            .find(|suffix| rest.starts_with(suffix));
        let length = if let Some(suffix) = contraction {
            suffix.len()
        } else if first.is_alphabetic() {
            run(char::is_alphabetic)
        } else if first.is_numeric() {
            first.len_utf8()
        } else {
            run(|c| !c.is_whitespace() && !c.is_alphabetic() && !c.is_numeric())
        };
        words.push(&rest[..length]);
        rest = rest[length..].trim_start();
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference values from CLIPTokenizer of transformers
    #[test]
    fn tokens_match_reference_tokenizer() {
        let cases: [(&str, &[u32]); 4] = [
            (
                "a woman reading a newspaper in a cafe, upper body, detailed face, photorealistic",
                &[
                    320, 2308, 2337, 320, 8786, 530, 320, 4979, 267, 7067, 1774, 267, 12609, 1710,
                    267, 1153, 16157,
                ],
            ),
            (
                "It's 1024x576: café & 한국어!!",
                &[
                    585, 568, 272, 271, 273, 275, 343, 276, 278, 277, 281, 15304, 261, 15197, 250,
                    31871, 255, 31625, 368, 748,
                ],
            ),
            (
                "semi-transparent   gloss's\n(8k)",
                &[6684, 268, 19017, 22014, 568, 263, 279, 330, 264],
            ),
            (
                "Ünïcode\u{2014}dash, xyzzyqwerty",
                &[
                    6522, 77, 35689, 3217, 2005, 10206, 267, 20023, 21275, 80, 6316, 744,
                ],
            ),
        ];
        for (text, expected) in cases {
            assert_eq!(Vocabulary::new().encode(text), expected, "{text}");
        }
    }

    #[test]
    fn long_prompts_are_split_into_chunks() {
        let chunks = tokenize(&"cat ".repeat(80));
        assert_eq!(chunks.len(), 2);
        assert!(
            chunks
                .iter()
                .all(|chunk| chunk.tokens.len() == 77 && chunk.tokens[0] == START)
        );
        assert_eq!(chunks[1].tokens[6], END);
        assert_eq!(tokenize("").len(), 1);
    }
}
