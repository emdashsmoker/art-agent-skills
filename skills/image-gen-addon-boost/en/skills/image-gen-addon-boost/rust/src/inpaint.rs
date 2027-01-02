//! Redraws only the given rectangle. The rest keeps the original.
//!
//! In the basic method, Stable Diffusion 1.5 inpainting fills the box.
//! For the precise method FLUX.2 klein, and for the graphic method MOSS-Image, redraws the whole area around the box
//! as instructed, and only the box is brought back into the original.
//! The order of compositing and the rounding match the original skill (Pillow).

use anyhow::{Result, bail};
use clap::ValueEnum;
use image::{GrayImage, Luma, Rgb, RgbImage};

use crate::generate::{self, Request, Source};
use crate::imaging::{PixelBox, Size, crop};
use crate::pillow::{self, Filter};
use crate::presets::{Keep, ModelFiles, Preset, Quant, Setting};
use crate::sd15::{Pipeline, Repaint, Sampler, Settings};
use crate::{store, upscale};

const STEPS: u32 = 6;
const GUIDANCE: f32 = 1.5;
/// Continues the original shape without drawing it over itself. A change that covers bare skin with fabric needs 1, which leaves none of the original color
pub const DEFAULT_STRENGTH: f64 = 0.65;
/// One side of the square the inpainting model handles
const EDGE: u32 = 512;
/// Cuts an area wider than the box so that the model can refer to the colors and folds around it
const CONTEXT_RATIO: f64 = 0.6;
const MASK_PAD_RATIO: f64 = 0.15;
const MASK_BLUR: f32 = 8.0;
const NEGATIVE: &str = "deformed, tangled, broken, blurry";
/// Grid cells over which color matching averages the color difference, from coarse to fine grids
const SHIFT_GRIDS: [usize; 5] = [2, 4, 8, 16, 32];
/// A pixel whose color difference (0 to 255) is larger than this counts as changed on purpose
const SHIFT_LIMIT: f64 = 40.0;
const SHIFT_BLUR: f32 = 2.0;
/// When a grid cell holds unchanged pixels of at least the inverse of this ratio, its average is trusted as it is
const SHIFT_CONFIDENCE: f32 = 8.0;
const MIN_SHARE: f32 = 1e-3;
const FILES: ModelFiles = ModelFiles::Folder {
    parts: [store::INPAINT_UNET, store::INPAINT_VAE, store::INPAINT_TEXT],
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Method {
    /// Fills the box with what the prompt describes
    Basic,
    /// flux2-klein-4b redraws it as the prompt instructs. Takes several minutes
    Precise,
    /// moss-image redraws the area as the prompt instructs. Also used to correct text, and it takes minutes
    Graphic,
}

impl Method {
    /// The model that redraws the area as instructed. None for the basic method, which fills only the box
    fn redrawing_preset(self) -> Option<Preset> {
        match self {
            Method::Basic => None,
            Method::Precise => Some(Preset::Flux2),
            Method::Graphic => Some(Preset::Moss),
        }
    }
}

pub struct Options {
    pub area: PixelBox,
    pub prompt: String,
    pub negative: Option<String>,
    pub seed: i64,
    pub count: u32,
    pub method: Method,
    /// How much the basic method changes the original shape and color
    pub strength: Option<f64>,
    pub steps: Option<u32>,
    pub guidance: Option<f32>,
    /// When the area is larger than the redrawn picture, enlarges it with upscaling
    pub sharpen: bool,
    /// Quantization level of the precise and graphic methods
    pub quant: Option<Quant>,
    /// Pixel size the precise and graphic methods draw
    pub resolution: Setting,
    pub gen_size: Option<Size>,
}

impl Options {
    pub fn strength(&self) -> f64 {
        self.strength.unwrap_or(DEFAULT_STRENGTH)
    }
}

fn square(side: u32) -> Size {
    Size {
        width: side,
        height: side,
    }
}

/// A square area cut out around the box, and the masks used for it
struct Site {
    window: PixelBox,
    /// The area cut from the original
    source: RgbImage,
    /// A soft mask at the size passed to the model. The part to redraw is white
    mask: GrayImage,
    /// The mask moved to the size of the area
    spread: GrayImage,
    /// Paste mask of the precise and graphic methods
    fade: GrayImage,
}

impl Site {
    fn new(image: &RgbImage, area: PixelBox) -> Result<Self> {
        let window = context_window(area, image)?;
        let mask = pillow::blur_gray(&mask(area, window), MASK_BLUR);
        let side = window.width() as u32;
        Ok(Self {
            window,
            source: crop(image, window),
            spread: pillow::resize_gray(&mask, square(side), Filter::Bicubic),
            mask,
            fade: fade(area, window),
        })
    }

    /// Lays the result of the basic method over the original with the soft mask
    fn place_painted(
        &self,
        image: &RgbImage,
        painted: RgbImage,
        sharpen: bool,
    ) -> Result<RgbImage> {
        let patch = enlarge(painted, self.window.width() as u32, sharpen)?;
        Ok(pillow::paste(image, &patch, self.window, &self.spread))
    }

    /// Removes the color change from the area the precise or graphic method redrew and covers only the box and its surroundings in the original
    fn place_drawn(&self, image: &RgbImage, drawn: RgbImage, sharpen: bool) -> Result<RgbImage> {
        let patch = enlarge(drawn, self.window.width() as u32, sharpen)?;
        let outside: Vec<bool> = self.spread.pixels().map(|pixel| pixel.0[0] == 0).collect();
        let patch = match_colors(patch, &self.source, &outside);
        Ok(pillow::paste(image, &patch, self.window, &self.fade))
    }
}

/// Passes the image redrawn with each seed to `each` with its index. The model is opened only once
pub fn repaint(
    image: &RgbImage,
    options: &Options,
    mut each: impl FnMut(u32, RgbImage) -> Result<()>,
) -> Result<()> {
    let preset = options.method.redrawing_preset();
    if preset.is_some() && options.strength.is_some() {
        bail!(
            "the precise and graphic methods read the area as a reference and take no --strength"
        );
    }
    let site = Site::new(image, options.area)?;
    match preset {
        None => {
            let input = pillow::resize(&site.source, square(EDGE), Filter::Lanczos);
            paint(&input, &site.mask, options, |index, painted| {
                each(index, site.place_painted(image, painted, options.sharpen)?)
            })
        }
        Some(preset) => {
            let request = redraw_request(preset, &site.source, options);
            generate::draw(&request, |index, drawn| {
                each(index, site.place_drawn(image, drawn, options.sharpen)?)
            })
        }
    }
}

/// Only the area is passed, so the box receives all pixels of the generation size even in a large photo
fn redraw_request(preset: Preset, source: &RgbImage, options: &Options) -> Request {
    Request {
        prompt: options.prompt.clone(),
        negative: options.negative.clone(),
        preset,
        setting: Setting::Optimized,
        steps: options.steps,
        guidance: options.guidance,
        quant: options.quant,
        text_encoder: None,
        resolution: options.resolution,
        gen_size: options.gen_size,
        size: None,
        ratio: None,
        working_size: false,
        anchor: (0.5, 0.5),
        seed: options.seed,
        count: options.count,
        image: Some(Source {
            image: source.clone(),
            name: String::new(),
            strength: None,
            keep: Keep::Balanced,
        }),
    }
}

/// Redraws the pixels above half of the soft mask
fn is_repainted(mask: &GrayImage, x: u32, y: u32) -> bool {
    mask.get_pixel(x, y).0[0] > u8::MAX / 2
}

fn paint(
    input: &RgbImage,
    mask: &GrayImage,
    options: &Options,
    mut each: impl FnMut(u32, RgbImage) -> Result<()>,
) -> Result<()> {
    let mut pipeline = Pipeline::open(&FILES, Sampler::Lcm)?;
    pipeline.merge_lora(&store::fetch(&store::LCM_LORA)?)?;
    let hidden: Vec<bool> = mask
        .enumerate_pixels()
        .map(|(x, y, _)| is_repainted(mask, x, y))
        .collect();
    for index in 0..options.count {
        let settings = Settings {
            prompt: &options.prompt,
            negative: options.negative.as_deref().unwrap_or(NEGATIVE),
            steps: options.steps.unwrap_or(STEPS) as usize,
            guidance: options.guidance.unwrap_or(GUIDANCE),
            seed: options.seed + index as i64,
        };
        let repaint = Repaint {
            image: input,
            mask: &hidden,
            strength: options.strength(),
        };
        each(index, pipeline.repaint(&settings, &repaint)?)?;
    }
    Ok(())
}

/// A square that keeps the box in the middle and fits inside the image
fn context_window(area: PixelBox, image: &RgbImage) -> Result<PixelBox> {
    let (width, height) = (image.width() as i64, image.height() as i64);
    let longer = area.width().max(area.height());
    let side = ((longer as f64 * (1.0 + CONTEXT_RATIO)) as i64)
        .min(width)
        .min(height);
    let start =
        |low: i64, high: i64, limit: i64| ((low + high) / 2 - side / 2).clamp(0, limit - side);
    let [x0, y0, x1, y1] = area.0;
    let (left, top) = (start(x0, x1, width), start(y0, y1, height));
    let window = PixelBox([left, top, left + side, top + side]);
    if !window.contains(area) {
        bail!(
            "area {area} reaches outside the image or is longer than the short side of the image. Split it into areas smaller than the short side and run each"
        );
    }
    Ok(window)
}

/// A mask with the part to redraw in white. It is slightly wider than the box so that the boundary continues naturally.
/// The margin is set for each direction, so a wide box does not spread into the sound areas above and below it
fn mask(area: PixelBox, window: PixelBox) -> GrayImage {
    let scale = EDGE as f64 / window.width() as f64;
    let pad = |length: i64| (length as f64 * MASK_PAD_RATIO) as i64;
    let (pad_x, pad_y) = (pad(area.width()), pad(area.height()));
    // Fractional coordinates are truncated toward 0, and the pixels at both ends are filled
    let place = |v: i64, origin: i64| ((v - origin) as f64 * scale) as i64;
    let [x0, y0, x1, y1] = area.0;
    let across = place(x0 - pad_x, window.0[0])..=place(x1 + pad_x, window.0[0]);
    let down = place(y0 - pad_y, window.0[1])..=place(y1 + pad_y, window.0[1]);
    GrayImage::from_fn(EDGE, EDGE, |x, y| {
        let inside = across.contains(&(x as i64)) && down.contains(&(y as i64));
        Luma([if inside { u8::MAX } else { 0 }])
    })
}

/// Fits the redrawn picture to the size of the original area.
/// Plain enlargement looks blurrier than the sharp photo around it, so upscaling runs first when chosen
fn enlarge(painted: RgbImage, side: u32, sharpen: bool) -> Result<RgbImage> {
    let painted = if sharpen && side > painted.width() {
        upscale::upscale(&painted, upscale::Mode::General)?
    } else {
        painted
    };
    Ok(pillow::resize(&painted, square(side), Filter::Lanczos))
}

/// Paste mask of the precise and graphic methods. It is opaque inside the box and fades over a width proportional to the long side of the box.
/// A redrawn arm or hair is off from the original by a few pixels, so a wide band blends the two
fn fade(area: PixelBox, window: PixelBox) -> GrayImage {
    let side = window.width();
    let width = area.width().max(area.height()) as f64 * CONTEXT_RATIO / 2.0;
    // 1 between `start` and `end`, falling to 0 within the width outside. A box that touches the edge of the area stays opaque
    let line = |start: i64, end: i64| -> Vec<f64> {
        let (before, after) = (
            width.min(start as f64).max(1.0),
            width.min((side - end) as f64).max(1.0),
        );
        let (rise_from, fall_from) = (
            (start as f64 - before).max(0.0),
            ((side - end) as f64 - after).max(0.0),
        );
        (0..side)
            .map(|i| {
                let rising = ((i + 1) as f64 - rise_from) / before;
                let falling = ((side - i) as f64 - fall_from) / after;
                rising.min(falling).clamp(0.0, 1.0)
            })
            .collect()
    };
    let [x0, y0, x1, y1] = area.0;
    let across = line(x0 - window.0[0], x1 - window.0[0]);
    let down = line(y0 - window.0[1], y1 - window.0[1]);
    GrayImage::from_fn(side as u32, side as u32, |x, y| {
        let level = across[x as usize].min(down[y as usize]);
        let smooth = level * level * (3.0 - 2.0 * level);
        Luma([(smooth * 255.0).round_ties_even() as u8])
    })
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        values[middle]
    } else {
        (values[middle - 1] + values[middle]) / 2.0
    }
}

/// Collects only the values of pixels for which `known` is true
fn chosen(values: &[f64], known: &[bool]) -> Vec<f64> {
    let pairs = values.iter().zip(known);
    pairs
        .filter(|(_, known)| **known)
        .map(|(v, _)| *v)
        .collect()
}

/// Removes the color change that the precise or graphic method added to the whole area.
/// Pixels outside the mask should have stayed the same, so the shift is read beside the box and carried on into it.
/// The shift differs between a blue sky and skin, so one value for the whole area would leave a rectangle on a smooth background
fn match_colors(patch: RgbImage, source: &RgbImage, outside: &[bool]) -> RgbImage {
    if !outside.contains(&true) {
        return patch;
    }
    let (soft_patch, soft_source) = (
        pillow::blur(&patch, SHIFT_BLUR),
        pillow::blur(source, SHIFT_BLUR),
    );
    let difference: [Vec<f64>; 3] = [0, 1, 2].map(|channel| {
        let pairs = soft_patch.pixels().zip(soft_source.pixels());
        pairs
            .map(|(new, old)| new.0[channel] as f64 - old.0[channel] as f64)
            .collect()
    });
    let typical = [0, 1, 2].map(|channel| median(chosen(&difference[channel], outside)));
    // Pixels changed on purpose, such as an object that extends above the box, are left out when the shift is read
    let known: Vec<bool> = (0..outside.len())
        .map(|i| {
            let distance = |channel: usize| (difference[channel][i] - typical[channel]).abs();
            outside[i] && [0, 1, 2].into_iter().map(distance).fold(0.0, f64::max) < SHIFT_LIMIT
        })
        .collect();
    if !known.contains(&true) {
        return patch;
    }
    let size = (patch.width() as usize, patch.height() as usize);
    let shift = [0, 1, 2].map(|channel| local_shift(&difference[channel], &known, size));
    RgbImage::from_fn(patch.width(), patch.height(), |x, y| {
        let index = y as usize * size.0 + x as usize;
        let pixel = patch.get_pixel(x, y).0;
        Rgb([0, 1, 2].map(|channel| {
            let value = pixel[channel] as f64 - shift[channel][index];
            value.clamp(0.0, 255.0).round_ties_even() as u8
        }))
    })
}

/// Color difference of each pixel. Values of known pixels are carried smoothly on to unknown pixels.
/// Known pixels are averaged on a coarse grid and refined on finer grids where known pixels are near
fn local_shift(difference: &[f64], known: &[bool], full: (usize, usize)) -> Vec<f64> {
    let mut shift = vec![median(chosen(difference, known)); difference.len()];
    let presence: Vec<f32> = known.iter().map(|&known| known as u8 as f32).collect();
    let weighted: Vec<f32> = difference
        .iter()
        .zip(known)
        .map(|(&value, &known)| if known { value as f32 } else { 0.0 })
        .collect();
    for cells in SHIFT_GRIDS {
        let grid = (cells, cells);
        let to_grid = |values: &[f32]| pillow::resize_values(values, full, grid, Filter::Box);
        let to_full = |values: &[f32]| pillow::resize_values(values, grid, full, Filter::Bilinear);
        let share = to_grid(&presence);
        let trust: Vec<f32> = share
            .iter()
            .map(|share| (share * SHIFT_CONFIDENCE).clamp(0.0, 1.0))
            .collect();
        let near = to_full(&trust);
        let total = to_grid(&weighted);
        let current: Vec<f32> = shift.iter().map(|&value| value as f32).collect();
        let coarse = to_grid(&current);
        let average: Vec<f32> = (0..cells * cells)
            .map(|cell| {
                if share[cell] > MIN_SHARE {
                    total[cell] / share[cell].max(MIN_SHARE)
                } else {
                    coarse[cell]
                }
            })
            .collect();
        let fine = to_full(&average);
        for ((shift, fine), near) in shift.iter_mut().zip(&fine).zip(&near) {
            *shift += (*fine as f64 - *shift) * *near as f64;
        }
    }
    shift
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(name: &str) -> image::DynamicImage {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/inpaint");
        image::open(format!("{folder}/{name}")).unwrap()
    }

    /// (largest pixel value difference, number of differing pixels)
    fn difference(ours: &[u8], theirs: &[u8]) -> (u8, usize) {
        assert_eq!(ours.len(), theirs.len());
        let gaps = ours.iter().zip(theirs).map(|(a, b)| a.abs_diff(*b));
        gaps.fold((0, 0), |(max, count), gap| {
            (max.max(gap), count + (gap > 0) as usize)
        })
    }

    /// The reference files were made with the functions of region_fix.py of the original skill (tests/data/inpaint/reference.py).
    /// In place of a picture drawn by the model, both sides use a picture made with the same computation
    #[test]
    fn compositing_matches_the_original_skill() {
        const SAME: (u8, usize) = (0, 0);
        let image = reference("image.png").to_rgb8();
        let site = Site::new(&image, PixelBox([70, 60, 130, 100])).unwrap();
        assert_eq!(site.window, PixelBox([52, 32, 148, 128]));
        assert_eq!(
            difference(&site.mask, &reference("mask.png").to_luma8()),
            SAME
        );
        assert_eq!(
            difference(&site.fade, &reference("fade.png").to_luma8()),
            SAME
        );

        let mut painted = pillow::resize(&site.source, square(EDGE), Filter::Lanczos);
        painted
            .iter_mut()
            .for_each(|value| *value = u8::MAX - *value);
        let placed = site.place_painted(&image, painted, false).unwrap();
        let expected = reference("basic.png").to_rgb8();
        assert_eq!(difference(&crop(&placed, site.window), &expected), SAME);

        let mut drawn = pillow::resize(&site.source, square(64), Filter::Lanczos);
        drawn
            .iter_mut()
            .for_each(|value| *value = (*value as u32 * 9 / 10 + 20) as u8);
        for (x, y) in (26..36).flat_map(|y| (28..40).map(move |x| (x, y))) {
            drawn.put_pixel(x, y, Rgb([30, 200, 90]));
        }
        let placed = site.place_drawn(&image, drawn, false).unwrap();
        let expected = reference("precise.png").to_rgb8();
        assert_eq!(difference(&crop(&placed, site.window), &expected), SAME);

        // Not one pixel outside the area changes
        let mut restored = placed;
        image::imageops::replace(&mut restored, &site.source, 52, 32);
        assert_eq!(difference(&restored, &image), SAME);
    }

    /// Reference values that build_mask and build_fade of the original skill produce before the blur
    #[test]
    fn mask_pads_each_direction_by_its_own_length() {
        let (area, window) = (
            PixelBox([330, 400, 470, 440]),
            PixelBox([288, 308, 512, 532]),
        );
        let mask = mask(area, window);
        let filled = |x: u32, y: u32| mask.get_pixel(x, y).0[0] == u8::MAX;
        // The range after moving the horizontal margin 21 and the vertical margin 6 by a factor of 512/224
        assert!(filled(48, 196) && filled(464, 315));
        assert!(!filled(47, 196) && !filled(465, 315) && !filled(48, 195) && !filled(464, 316));
    }

    #[test]
    fn fade_is_opaque_in_the_box_and_clear_at_the_window_edge() {
        let (area, window) = (
            PixelBox([330, 400, 470, 440]),
            PixelBox([288, 308, 512, 532]),
        );
        let fade = fade(area, window);
        let level = |x: u32, y: u32| fade.get_pixel(x, y).0[0];
        assert_eq!(level(100, 110), u8::MAX);
        assert_eq!(level(42, 92), u8::MAX);
        assert_eq!(level(0, 110), 0);
        assert_eq!(level(100, 0), 0);
    }
}
