//! Prompt rules shared by every kind of text encoder.

use crate::simd;

pub const CONTRACTIONS: [&str; 7] = ["'s", "'t", "'re", "'ve", "'m", "'ll", "'d"];

/// `(word)` is 1.1 times, `(word:1.3)` is 1.3 times, and `[word]` is 1/1.1 times. Brackets after a backslash are read as characters
pub fn parse_emphasis(text: &str) -> Vec<(String, f32)> {
    const STEP: f32 = 1.1;
    let mut parts: Vec<(String, f32)> = Vec::new();
    let (mut round, mut square) = (Vec::new(), Vec::new());
    let multiply = |parts: &mut Vec<(String, f32)>, from: usize, factor: f32| {
        parts[from..]
            .iter_mut()
            .for_each(|(_, weight)| *weight *= factor);
    };
    let mut rest = text;
    while let Some(letter) = rest.chars().next() {
        let mut consumed = letter.len_utf8();
        match letter {
            '(' => round.push(parts.len()),
            '[' => square.push(parts.len()),
            ')' if !round.is_empty() => multiply(&mut parts, round.pop().unwrap_or(0), STEP),
            ']' if !square.is_empty() => {
                multiply(&mut parts, square.pop().unwrap_or(0), 1.0 / STEP)
            }
            ':' if !round.is_empty() && closing_weight(rest).is_some() => {
                let (weight, length) = closing_weight(rest).unwrap_or((1.0, consumed));
                multiply(&mut parts, round.pop().unwrap_or(0), weight);
                consumed = length;
            }
            _ => {
                let escaped = rest[consumed..]
                    .chars()
                    .next()
                    .filter(|next| letter == '\\' && "()[]\\".contains(*next));
                if let Some(next) = escaped {
                    parts.push((next.to_string(), 1.0));
                    consumed += next.len_utf8();
                } else {
                    let end = rest[consumed..]
                        .find(['(', ')', '[', ']', ':', '\\'])
                        .map_or(rest.len(), |i| i + consumed);
                    parts.push((rest[..end].to_string(), 1.0));
                    consumed = end;
                }
            }
        }
        rest = &rest[consumed..];
    }
    round
        .into_iter()
        .for_each(|from| multiply(&mut parts, from, STEP));
    square
        .into_iter()
        .for_each(|from| multiply(&mut parts, from, 1.0 / STEP));
    // Pieces with the same weight must be joined so that tokens do not split in the middle of a word
    parts.into_iter().fold(
        Vec::new(),
        |mut merged: Vec<(String, f32)>, (text, weight)| {
            match merged.last_mut() {
                Some((last, last_weight)) if *last_weight == weight => last.push_str(&text),
                _ => merged.push((text, weight)),
            }
            merged
        },
    )
}

/// Returns the weight and the length for the form `:1.3)`
fn closing_weight(text: &str) -> Option<(f32, usize)> {
    let end = text.find(')')?;
    let weight = text[1..end]
        .parse::<f32>()
        .ok()
        .filter(|weight| weight.is_finite())?;
    Some((weight, end + 1))
}

/// Multiplies each token by its weight and then restores the overall mean. Same as the generation engine
pub fn emphasize(mut features: Vec<f32>, weights: &[f32]) -> Vec<f32> {
    if weights.iter().all(|&weight| weight == 1.0) {
        return features;
    }
    let before = simd::mean_variance(&features).0;
    let width = features.len() / weights.len();
    for (row, weight) in features.chunks_mut(width).zip(weights) {
        row.iter_mut().for_each(|v| *v *= weight);
    }
    let after = simd::mean_variance(&features).0;
    if after != 0.0 {
        features
            .iter_mut()
            .for_each(|v| *v *= (before / after) as f32);
    }
    features
}

/// Order of the first part of the CLIP and Qwen vocabularies: visible bytes come first, and the others are stood in for by characters from 256 on
pub fn byte_symbols() -> Vec<(u8, char)> {
    let visible: Vec<u8> = (b'!'..=b'~')
        .chain(0xA1..=0xAC)
        .chain(0xAE..=0xFF)
        .collect();
    let hidden = (0..=u8::MAX).filter(|byte| !visible.contains(byte));
    let replaced = hidden
        .zip(256u32..)
        .filter_map(|(byte, code)| Some((byte, char::from_u32(code)?)));
    visible
        .iter()
        .map(|&byte| (byte, byte as char))
        .chain(replaced)
        .collect()
}

/// Merges neighboring tokens into longer tokens in the vocabulary, starting with the pair whose merged number is smallest
pub fn merge_tokens(mut tokens: Vec<u32>, join: impl Fn(u32, u32) -> Option<u32>) -> Vec<u32> {
    let merged = |pair: &[u32]| join(pair[0], pair[1]);
    while let Some(best) = tokens.windows(2).filter_map(merged).min() {
        let mut next = Vec::with_capacity(tokens.len());
        let mut i = 0;
        while i < tokens.len() {
            let joined = tokens.get(i..i + 2).and_then(merged) == Some(best);
            next.push(if joined { best } else { tokens[i] });
            i += if joined { 2 } else { 1 };
        }
        tokens = next;
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emphasis_follows_brackets() {
        let parts = parse_emphasis(r"a (red:1.3) [car] ((x)) \(y\) b:2");
        let expected = [
            ("a ", 1.0),
            ("red", 1.3),
            (" ", 1.0),
            ("car", 1.0 / 1.1),
            (" ", 1.0),
            ("x", 1.21),
            (" (y) b:2", 1.0),
        ];
        assert_eq!(parts.len(), expected.len(), "{parts:?}");
        for ((text, weight), (expected_text, expected_weight)) in parts.iter().zip(expected) {
            assert!(
                text == expected_text && (weight - expected_weight).abs() < 1e-5,
                "{parts:?}"
            );
        }
    }
}
