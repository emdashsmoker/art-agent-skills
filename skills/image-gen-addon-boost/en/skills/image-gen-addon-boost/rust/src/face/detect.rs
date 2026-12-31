//! RetinaFace (ResNet-50) face detection. Finds face boxes and the coordinates of the eyes, nose and mouth corners.

use anyhow::Result;
use image::RgbImage;

use crate::nn::{Map, Padding};
use crate::weights::Weights;

const MEAN_BGR: [f32; 3] = [104.0, 117.0, 123.0];
const NMS_IOU: f32 = 0.4;
const VARIANCE: [f32; 2] = [0.1, 0.2];
/// For each feature map, (stride, two reference box sizes)
const LEVELS: [(usize, [f32; 2]); 3] =
    [(8, [16.0, 32.0]), (16, [64.0, 128.0]), (32, [256.0, 512.0])];
/// Number of blocks in each ResNet-50 stage and the stride of its first block
const STAGES: [(usize, usize); 4] = [(3, 1), (4, 2), (6, 2), (3, 2)];

#[derive(Clone, Debug)]
pub struct Face {
    /// Left, top, right, bottom
    pub bbox: [f32; 4],
    pub score: f32,
    /// Left eye, right eye, nose, left mouth corner, right mouth corner
    pub landmarks: [[f32; 2]; 5],
}

pub struct Detector(pub Weights);

impl Detector {
    pub fn detect(&self, image: &RgbImage, min_score: f32) -> Result<Vec<Face>> {
        let features = self.features(&input_map(image))?;
        let mut faces = Vec::new();
        for (level, feature) in features.iter().enumerate() {
            let boxes = self
                .0
                .conv_same(&format!("BboxHead.{level}.conv1x1"), feature)?;
            let scores = self
                .0
                .conv_same(&format!("ClassHead.{level}.conv1x1"), feature)?;
            let points = self
                .0
                .conv_same(&format!("LandmarkHead.{level}.conv1x1"), feature)?;
            decode_level(
                LEVELS[level],
                [&boxes, &scores, &points],
                min_score,
                &mut faces,
            );
        }
        faces.sort_by(|a, b| b.score.total_cmp(&a.score));
        Ok(suppress_overlaps(faces))
    }

    fn conv_bn(&self, conv: &str, norm: &str, x: &Map, stride: usize) -> Result<Map> {
        let kernel = self.0.get(&format!("{conv}.weight"))?.shape[2];
        let mut out = self.0.conv(conv, x, stride, Padding::Zero(kernel / 2))?;
        self.0.batch_norm(norm, &mut out)?;
        Ok(out)
    }

    /// A convolution (number 0) followed by a batch normalization (number 1)
    fn sequential(&self, name: &str, x: &Map) -> Result<Map> {
        self.conv_bn(&format!("{name}.0"), &format!("{name}.1"), x, 1)
    }

    fn bottleneck(&self, name: &str, x: Map, stride: usize) -> Result<Map> {
        let part = |i: usize| (format!("{name}.conv{i}"), format!("{name}.bn{i}"));
        let (first, second, third) = (part(1), part(2), part(3));
        let out = self.conv_bn(&first.0, &first.1, &x, 1)?.relu();
        let out = self.conv_bn(&second.0, &second.1, &out, stride)?.relu();
        let out = self.conv_bn(&third.0, &third.1, &out, 1)?;
        let shortcut = format!("{name}.downsample");
        let identity = if self.0.has(&format!("{shortcut}.0.weight")) {
            self.conv_bn(
                &format!("{shortcut}.0"),
                &format!("{shortcut}.1"),
                &x,
                stride,
            )?
        } else {
            x
        };
        Ok(out.plus(&identity).relu())
    }

    fn features(&self, x: &Map) -> Result<[Map; 3]> {
        let mut x = self
            .conv_bn("body.conv1", "body.bn1", x, 2)?
            .relu()
            .max_pool_3x3_stride2();
        let mut stages = Vec::new();
        for (index, (blocks, stride)) in STAGES.into_iter().enumerate() {
            for block in 0..blocks {
                x = self.bottleneck(
                    &format!("body.layer{}.{block}", index + 1),
                    x,
                    if block == 0 { stride } else { 1 },
                )?;
            }
            stages.push(x.clone());
        }
        let lateral = |i: usize| {
            Ok::<_, anyhow::Error>(
                self.sequential(&format!("fpn.output{i}"), &stages[i])?
                    .relu(),
            )
        };
        let (fine, middle, coarse) = (lateral(1)?, lateral(2)?, lateral(3)?);
        let up = coarse.resize_nearest(middle.h, middle.w);
        let middle = self.sequential("fpn.merge2", &middle.plus(&up))?.relu();
        let up = middle.resize_nearest(fine.h, fine.w);
        let fine = self.sequential("fpn.merge1", &fine.plus(&up))?.relu();
        Ok([
            self.context("ssh1", &fine)?,
            self.context("ssh2", &middle)?,
            self.context("ssh3", &coarse)?,
        ])
    }

    /// Merges three branches with different receptive fields to add the surrounding context
    fn context(&self, name: &str, x: &Map) -> Result<Map> {
        let narrow = self.sequential(&format!("{name}.conv3X3"), x)?;
        let shared = self.sequential(&format!("{name}.conv5X5_1"), x)?.relu();
        let medium = self.sequential(&format!("{name}.conv5X5_2"), &shared)?;
        let wide = self
            .sequential(&format!("{name}.conv7X7_2"), &shared)?
            .relu();
        let wide = self.sequential(&format!("{name}.conv7x7_3"), &wide)?;
        Ok(Map::concat(&[&narrow, &medium, &wide]).relu())
    }
}

/// Matches the BGR order and the mean values used in training
fn input_map(image: &RgbImage) -> Map {
    let (w, h) = (image.width() as usize, image.height() as usize);
    let data = (0..3)
        .flat_map(|c| image.pixels().map(move |p| p.0[2 - c] as f32 - MEAN_BGR[c]))
        .collect();
    Map::new(3, h, w, data)
}

fn decode_level(
    (step, sizes): (usize, [f32; 2]),
    [boxes, scores, points]: [&Map; 3],
    min_score: f32,
    faces: &mut Vec<Face>,
) {
    let plane = boxes.h * boxes.w;
    for index in 0..plane {
        let center = [
            (index % boxes.w) as f32 + 0.5,
            (index / boxes.w) as f32 + 0.5,
        ]
        .map(|v| v * step as f32);
        for (anchor, size) in sizes.into_iter().enumerate() {
            let (background, face) = (
                scores.data[anchor * 2 * plane + index],
                scores.data[(anchor * 2 + 1) * plane + index],
            );
            let score = 1.0 / (1.0 + (background - face).exp());
            if score <= min_score {
                continue;
            }
            let value = |map: &Map, width: usize, item: usize| {
                map.data[(anchor * width + item) * plane + index]
            };
            let middle: [f32; 2] =
                std::array::from_fn(|k| center[k] + value(boxes, 4, k) * VARIANCE[0] * size);
            let half: [f32; 2] =
                std::array::from_fn(|k| size * (value(boxes, 4, k + 2) * VARIANCE[1]).exp() / 2.0);
            let landmark = |i: usize| {
                std::array::from_fn(|k| {
                    center[k] + value(points, 10, i * 2 + k) * VARIANCE[0] * size
                })
            };
            faces.push(Face {
                bbox: [
                    middle[0] - half[0],
                    middle[1] - half[1],
                    middle[0] + half[0],
                    middle[1] + half[1],
                ],
                score,
                landmarks: std::array::from_fn(landmark),
            });
        }
    }
}

fn overlap(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let area = |r: &[f32; 4]| (r[2] - r[0]) * (r[3] - r[1]);
    let width = (a[2].min(b[2]) - a[0].max(b[0])).max(0.0);
    let height = (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
    let shared = width * height;
    shared / (area(a) + area(b) - shared)
}

/// Keeps only one of the boxes that point to the same face, from a list sorted by score
fn suppress_overlaps(sorted: Vec<Face>) -> Vec<Face> {
    let mut kept: Vec<Face> = Vec::new();
    for face in sorted {
        if kept
            .iter()
            .all(|other| overlap(&other.bbox, &face.bbox) <= NMS_IOU)
        {
            kept.push(face);
        }
    }
    kept
}
