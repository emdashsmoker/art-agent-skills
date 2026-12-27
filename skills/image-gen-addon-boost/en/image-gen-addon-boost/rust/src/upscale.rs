//! Enlarges 4x with the compact Real-ESRGAN network (SRVGGNetCompact).

use anyhow::Result;
use image::RgbImage;

use crate::imaging::{from_unit_map, to_unit_map};
use crate::nn::Map;
use crate::store::{self, Asset};
use crate::weights::Weights;

pub const FACTOR: usize = 4;
/// Splits into tiles to limit memory use. The margin covers the receptive field and removes seams
const TILE_SIZE: usize = 256;
const TILE_PAD: usize = 36;

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Mode {
    /// Most styles
    General,
    /// Flat vector art only
    Flat,
}

impl Mode {
    pub fn asset(self) -> Asset {
        match self {
            Mode::General => store::UPSCALE_GENERAL,
            Mode::Flat => store::UPSCALE_FLAT,
        }
    }
}

struct Upscaler(Weights);

impl Upscaler {
    /// Convolutions (even numbers) and PReLU (odd numbers) follow one another in turn
    fn forward(&self, x: &Map) -> Result<Map> {
        let mut out = self.0.conv_same("body.0", x)?;
        let mut layer = 1;
        while self.0.has(&format!("body.{}.weight", layer + 1)) {
            let slopes = &self.0.get(&format!("body.{layer}.weight"))?.data;
            out.for_each_channel(|c, plane| {
                plane
                    .iter_mut()
                    .filter(|v| **v < 0.0)
                    .for_each(|v| *v *= slopes[c]);
            });
            out = self.0.conv_same(&format!("body.{}", layer + 1), &out)?;
            layer += 2;
        }
        let base = x.resize_nearest(x.h * FACTOR, x.w * FACTOR);
        Ok(out.pixel_shuffle(FACTOR).plus(&base))
    }
}

pub fn upscale(image: &RgbImage, mode: Mode) -> Result<RgbImage> {
    let network = Upscaler(Weights::load_pth(
        &store::fetch(&mode.asset())?,
        Some("params"),
        "",
    )?);
    let x = to_unit_map(image);
    let mut out = Map::new(
        3,
        x.h * FACTOR,
        x.w * FACTOR,
        vec![0.0; 3 * x.h * x.w * FACTOR * FACTOR],
    );
    for top in (0..x.h).step_by(TILE_SIZE) {
        for left in (0..x.w).step_by(TILE_SIZE) {
            let (bottom, right) = ((top + TILE_SIZE).min(x.h), (left + TILE_SIZE).min(x.w));
            let (pad_top, pad_left) = (top.saturating_sub(TILE_PAD), left.saturating_sub(TILE_PAD));
            let (pad_bottom, pad_right) =
                ((bottom + TILE_PAD).min(x.h), (right + TILE_PAD).min(x.w));
            let tile = network.forward(&crop(&x, pad_top..pad_bottom, pad_left..pad_right))?;
            paste_tile(
                &mut out,
                &tile,
                (top..bottom, left..right),
                (top - pad_top, left - pad_left),
            );
        }
    }
    Ok(from_unit_map(&out))
}

fn crop(x: &Map, rows: std::ops::Range<usize>, columns: std::ops::Range<usize>) -> Map {
    let mut data = Vec::with_capacity(x.c * rows.len() * columns.len());
    for c in 0..x.c {
        for y in rows.clone() {
            let start = (c * x.h + y) * x.w;
            data.extend_from_slice(&x.data[start + columns.start..start + columns.end]);
        }
    }
    Map::new(x.c, rows.len(), columns.len(), data)
}

/// Moves an enlarged tile without its margin to `area` of the result. `area` and `offset` are coordinates before enlargement
fn paste_tile(
    out: &mut Map,
    tile: &Map,
    area: (std::ops::Range<usize>, std::ops::Range<usize>),
    offset: (usize, usize),
) {
    let (rows, columns) = area;
    let width = columns.len() * FACTOR;
    for c in 0..out.c {
        for y in 0..rows.len() * FACTOR {
            let from = (c * tile.h + offset.0 * FACTOR + y) * tile.w + offset.1 * FACTOR;
            let to = (c * out.h + rows.start * FACTOR + y) * out.w + columns.start * FACTOR;
            out.data[to..to + width].copy_from_slice(&tile.data[from..from + width]);
        }
    }
}
