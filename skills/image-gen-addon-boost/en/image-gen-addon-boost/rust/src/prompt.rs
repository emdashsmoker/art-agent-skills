//! Prompt rules shared by every kind of text encoder.

use std::ops::Range;

use crate::simd;

pub const CONTRACTIONS: [&str; 7] = ["'s", "'t", "'re", "'ve", "'m", "'ll", "'d"];

/// Emphasis factor that one bracket applies
const EMPHASIS_STEP: f32 = 1.1;

/// Kinds of brackets that mark emphasis
#[derive(Clone, Copy, PartialEq)]
enum Bracket {
    Round,
    Square,
}

impl Bracket {
    const ALL: [Self; 2] = [Self::Round, Self::Square];

    /// Factor of a bracket without a written factor
    fn factor(self) -> f32 {
        match self {
            Bracket::Round => EMPHASIS_STEP,
            Bracket::Square => 1.0 / EMPHASIS_STEP,
        }
    }
}

/// A range of letters inside the same brackets, which share a factor
struct Span {
    letters: Range<usize>,
    factor: f32,
}

/// The letters of a prompt without its emphasis marks, and the emphasized ranges
#[derive(Default)]
struct Markup {
    letters: Vec<char>,
    spans: Vec<Span>,
    /// Brackets not closed yet, with the number of the first letter inside each
    open: Vec<(Bracket, usize)>,
}

impl Markup {
    fn read(text: &str) -> Self {
        let mut markup = Self::default();
        let mut rest = text.chars();
        while let Some(letter) = rest.next() {
            let is_mark = match letter {
                '(' => markup.start(Bracket::Round),
                '[' => markup.start(Bracket::Square),
                ')' => markup.finish(Bracket::Round, Bracket::Round.factor()),
                ']' => markup.finish(Bracket::Square, Bracket::Square.factor()),
                ':' => written_factor(rest.as_str()).is_some_and(|(factor, after)| {
                    let finished = markup.finish(Bracket::Round, factor);
                    if finished {
                        rest = after.chars();
                    }
                    finished
                }),
                _ => false,
            };
            if !is_mark {
                let escaped = rest.clone().next().filter(|next| "()[]\\".contains(*next));
                markup.letters.push(match escaped {
                    Some(next) if letter == '\\' => {
                        rest.next();
                        next
                    }
                    _ => letter,
                });
            }
        }
        markup.finish_open();
        markup
    }

    fn start(&mut self, bracket: Bracket) -> bool {
        self.open.push((bracket, self.letters.len()));
        true
    }

    /// Returns false when there is no matching opening bracket, so that the closing bracket stays as a letter
    fn finish(&mut self, bracket: Bracket, factor: f32) -> bool {
        let pair = self.open.iter().rposition(|(kind, _)| *kind == bracket);
        if let Some(pair) = pair {
            let (_, first) = self.open.remove(pair);
            self.add_span(first, factor);
        }
        pair.is_some()
    }

    /// A bracket that is never closed emphasizes up to the last letter
    fn finish_open(&mut self) {
        for bracket in Bracket::ALL {
            let kept = self.open.iter().filter(|(kind, _)| *kind == bracket);
            let starts: Vec<usize> = kept.map(|(_, first)| *first).collect();
            for first in starts {
                self.add_span(first, bracket.factor());
            }
        }
    }

    fn add_span(&mut self, first: usize, factor: f32) {
        self.spans.push(Span {
            letters: first..self.letters.len(),
            factor,
        });
    }

    fn weight(&self, at: usize) -> f32 {
        let around = self.spans.iter().filter(|span| span.letters.contains(&at));
        around.map(|span| span.factor).product()
    }
}

/// `(word)` is 1.1 times, `(word:1.3)` is 1.3 times, and `[word]` is 1/1.1 times. Brackets after a backslash are read as characters
pub fn parse_emphasis(text: &str) -> Vec<(String, f32)> {
    let markup = Markup::read(text);
    let weighted: Vec<(char, f32)> = markup
        .letters
        .iter()
        .enumerate()
        .map(|(at, &letter)| (letter, markup.weight(at)))
        .collect();
    // Neighboring letters with the same weight must form one piece so that tokens do not split in the middle of a word
    weighted
        .chunk_by(|(_, left), (_, right)| left == right)
        .map(|run| (run.iter().map(|(letter, _)| letter).collect(), run[0].1))
        .collect()
}

/// Returns the factor and the remaining text when `1.3)` follows the colon
fn written_factor(text: &str) -> Option<(f32, &str)> {
    let (number, after) = text.split_once(')')?;
    let factor = number.parse::<f32>().ok()?;
    factor.is_finite().then_some((factor, after))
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

    /// Brackets without a pair, and brackets that cross each other
    #[test]
    fn unpaired_and_crossed_brackets_keep_every_letter() {
        let cases: [(&str, &[(&str, f32)]); 4] = [
            ("a) b] :1.3)", &[("a) b] :1.3)", 1.0)]),
            ("a (b", &[("a ", 1.0), ("b", 1.1)]),
            ("(a [b) c]", &[("a ", 1.1), ("b", 1.0), (" c", 1.0 / 1.1)]),
            ("(a:big) \\n", &[("a:big", 1.1), (" \\n", 1.0)]),
        ];
        for (text, expected) in cases {
            let parts = parse_emphasis(text);
            assert_eq!(parts.len(), expected.len(), "{parts:?}");
            for ((part, weight), (expected_part, expected_weight)) in parts.iter().zip(expected) {
                assert_eq!(part, expected_part);
                assert!((weight - expected_weight).abs() < 1e-5, "{parts:?}");
            }
        }
    }
}
