//! ParseNet face parsing. Builds the mask used to paste a restored face.

use anyhow::Result;

use crate::nn::{Map, Padding};
use crate::weights::Weights;

/// Whether each class number is an area to paste. The background (0), hats (14) and everything from necklaces on (16-18) keep the original
const IS_FACE: [bool; 19] = [
    false, true, true, true, true, true, true, true, true, true, true, true, true, true, false,
    true, false, false, false,
];
const DOWN_BLOCKS: usize = 4;
const BODY_BLOCKS: usize = 10;

#[derive(Clone, Copy, PartialEq)]
enum Scale {
    Keep,
    Up,
    Down,
}

pub struct Parser(pub Weights);

impl Parser {
    /// For each pixel of a 512x512 face (from -1 to 1), 1 on the face and 0 elsewhere
    pub fn face_mask(&self, face: &Map) -> Result<Vec<f32>> {
        let mut x = self.conv("encoder.0", face, Scale::Keep)?;
        for i in 1..=DOWN_BLOCKS {
            x = self.block(&format!("encoder.{i}"), x, Scale::Down)?;
        }
        let skip = x.clone();
        for i in 0..BODY_BLOCKS {
            x = self.block(&format!("body.{i}"), x, Scale::Keep)?;
        }
        x = x.plus(&skip);
        for i in 0..DOWN_BLOCKS {
            x = self.block(&format!("decoder.{i}"), x, Scale::Up)?;
        }
        let scores = self.conv("out_mask_conv", &x, Scale::Keep)?;
        let plane = scores.h * scores.w;
        let class_at = |i: usize| {
            (0..scores.c)
                .max_by(|&a, &b| scores.data[a * plane + i].total_cmp(&scores.data[b * plane + i]))
        };
        Ok((0..plane)
            .map(|i| {
                if IS_FACE[class_at(i).unwrap_or(0)] {
                    1.0
                } else {
                    0.0
                }
            })
            .collect())
    }

    fn conv(&self, name: &str, x: &Map, scale: Scale) -> Result<Map> {
        let name = format!("{name}.conv2d");
        match scale {
            Scale::Keep => self.0.conv(&name, x, 1, Padding::Reflect(1)),
            Scale::Down => self.0.conv(&name, x, 2, Padding::Reflect(1)),
            Scale::Up => self.0.conv(
                &name,
                &x.resize_nearest(x.h * 2, x.w * 2),
                1,
                Padding::Reflect(1),
            ),
        }
    }

    fn block(&self, name: &str, x: Map, scale: Scale) -> Result<Map> {
        let (first, second) = match scale {
            Scale::Keep => (Scale::Keep, Scale::Keep),
            Scale::Up => (Scale::Up, Scale::Keep),
            Scale::Down => (Scale::Keep, Scale::Down),
        };
        let mut out = self.conv(&format!("{name}.conv1"), &x, first)?;
        self.0
            .batch_norm(&format!("{name}.conv1.norm.norm"), &mut out)?;
        let mut out = self.conv(&format!("{name}.conv2"), &out.leaky_relu(0.2), second)?;
        self.0
            .batch_norm(&format!("{name}.conv2.norm.norm"), &mut out)?;
        let shortcut = format!("{name}.shortcut_func");
        let identity = if self.0.has(&format!("{shortcut}.conv2d.weight")) {
            self.conv(&shortcut, &x, scale)?
        } else {
            x
        };
        Ok(out.plus(&identity))
    }
}
