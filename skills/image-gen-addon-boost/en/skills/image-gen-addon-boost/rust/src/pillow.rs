//! Resizing, blurring and pasting that match Pillow, which the original skill uses, down to the pixel value.
//!
//! When an input image is fitted or a redrawn part is composited, a difference of one pixel level can show as a seam, so the same order of computation is followed.

use image::{GrayImage, RgbImage};

use crate::imaging::{PixelBox, Size};

/// Fixed-point digits used for 8-bit pixels
const PRECISION_BITS: u32 = 32 - 8 - 2;
/// Number of box blur passes that approximate a Gaussian blur
const BLUR_PASSES: usize = 3;

#[derive(Clone, Copy)]
pub enum Filter {
    /// Averages the pixels in a cell evenly
    Box,
    Bilinear,
    Bicubic,
    Lanczos,
}

impl Filter {
    /// Distance within which weights are not 0
    fn support(self) -> f64 {
        match self {
            Filter::Box => 0.5,
            Filter::Bilinear => 1.0,
            Filter::Bicubic => 2.0,
            Filter::Lanczos => 3.0,
        }
    }

    fn weight(self, x: f64) -> f64 {
        const BICUBIC_A: f64 = -0.5;
        const LANCZOS_LOBES: f64 = 3.0;
        let sinc = |x: f64| {
            if x == 0.0 {
                1.0
            } else {
                let x = x * std::f64::consts::PI;
                x.sin() / x
            }
        };
        let distance = x.abs();
        match self {
            Filter::Box => (x > -0.5 && x <= 0.5) as u8 as f64,
            Filter::Bilinear => (1.0 - distance).max(0.0),
            Filter::Bicubic if distance < 1.0 => {
                ((BICUBIC_A + 2.0) * distance - (BICUBIC_A + 3.0)) * distance * distance + 1.0
            }
            Filter::Bicubic if distance < 2.0 => {
                (((distance - 5.0) * distance + 8.0) * distance - 4.0) * BICUBIC_A
            }
            Filter::Bicubic => 0.0,
            Filter::Lanczos if (-LANCZOS_LOBES..LANCZOS_LOBES).contains(&x) => {
                sinc(x) * sinc(x / LANCZOS_LOBES)
            }
            Filter::Lanczos => 0.0,
        }
    }
}

/// Start position and weights of the input pixels that one output pixel reads
struct Taps<T: Sample> {
    start: usize,
    weights: Vec<T::Weight>,
}

/// Weights that move the input range `from` to `to` into `out_size` cells. When shrinking, the filter is widened so that no pixel is skipped
fn taps<T: Sample>(
    in_size: usize,
    (from, to): (f64, f64),
    out_size: usize,
    filter: Filter,
) -> Vec<Taps<T>> {
    let scale = (to - from) / out_size as f64;
    let filter_scale = scale.max(1.0);
    let support = filter.support() * filter_scale;
    (0..out_size)
        .map(|index| {
            let center = from + (index as f64 + 0.5) * scale;
            let start = ((center - support + 0.5) as i64).max(0) as usize;
            let end = ((center + support + 0.5) as i64).min(in_size as i64) as usize;
            let mut weights: Vec<f64> = (start..end)
                .map(|x| filter.weight((x as f64 - center + 0.5) / filter_scale))
                .collect();
            let total: f64 = weights.iter().sum();
            if total != 0.0 {
                weights.iter_mut().for_each(|weight| *weight /= total);
            }
            Taps {
                start,
                weights: weights.into_iter().map(T::weight).collect(),
            }
        })
        .collect()
}

/// Weight representation and summing method that differ by pixel value type
trait Sample: Copy + Default {
    type Weight: Copy;
    fn weight(weight: f64) -> Self::Weight;
    fn mix(values: impl Iterator<Item = Self>, weights: &[Self::Weight]) -> Self;
}

impl Sample for f32 {
    type Weight = f64;

    fn weight(weight: f64) -> f64 {
        weight
    }

    fn mix(values: impl Iterator<Item = f32>, weights: &[f64]) -> f32 {
        let sum: f64 = values.zip(weights).map(|(v, w)| v as f64 * w).sum();
        sum as f32
    }
}

impl Sample for u8 {
    type Weight = i32;

    fn weight(weight: f64) -> i32 {
        let scaled = weight * (1u32 << PRECISION_BITS) as f64;
        (scaled + if weight < 0.0 { -0.5 } else { 0.5 }) as i32
    }

    fn mix(values: impl Iterator<Item = u8>, weights: &[i32]) -> u8 {
        let half = 1i32 << (PRECISION_BITS - 1);
        let sum = values
            .zip(weights)
            .fold(half, |sum, (v, &w)| sum + v as i32 * w);
        (sum >> PRECISION_BITS).clamp(0, u8::MAX as i32) as u8
    }
}

/// Resizes the plane of one channel horizontally and then vertically. `area` is the range to read (left, top, right, bottom)
fn resize_plane<T: Sample>(
    data: &[T],
    (width, height): (usize, usize),
    area: [f64; 4],
    (out_width, out_height): (usize, usize),
    filter: Filter,
) -> Vec<T> {
    let columns = taps::<T>(width, (area[0], area[2]), out_width, filter);
    let rows = taps::<T>(height, (area[1], area[3]), out_height, filter);
    let mut wide = vec![T::default(); out_width * height];
    for (source, target) in data.chunks(width).zip(wide.chunks_mut(out_width)) {
        for (value, taps) in target.iter_mut().zip(&columns) {
            *value = T::mix(source[taps.start..].iter().copied(), &taps.weights);
        }
    }
    let mut out = vec![T::default(); out_width * out_height];
    for (target, taps) in out.chunks_mut(out_width).zip(&rows) {
        for (x, value) in target.iter_mut().enumerate() {
            let column = (taps.start..).map(|y| wide[y * out_width + x]);
            *value = T::mix(column, &taps.weights);
        }
    }
    out
}

fn whole(width: usize, height: usize) -> [f64; 4] {
    [0.0, 0.0, width as f64, height as f64]
}

/// Resizes a plane of floating-point values
pub fn resize_values(
    data: &[f32],
    from: (usize, usize),
    to: (usize, usize),
    filter: Filter,
) -> Vec<f32> {
    if from == to {
        return data.to_vec();
    }
    resize_plane(data, from, whole(from.0, from.1), to, filter)
}

fn planes(image: &RgbImage) -> [Vec<u8>; 3] {
    [0, 1, 2].map(|channel| image.pixels().map(|pixel| pixel.0[channel]).collect())
}

fn from_planes(planes: &[Vec<u8>; 3], width: usize, height: usize) -> RgbImage {
    RgbImage::from_fn(width as u32, height as u32, |x, y| {
        let index = y as usize * width + x as usize;
        image::Rgb([planes[0][index], planes[1][index], planes[2][index]])
    })
}

fn resize_area(image: &RgbImage, area: [f64; 4], size: Size, filter: Filter) -> RgbImage {
    let from = (image.width() as usize, image.height() as usize);
    let to = (size.width as usize, size.height as usize);
    if from == to && area == whole(from.0, from.1) {
        return image.clone();
    }
    let resized = planes(image).map(|plane| resize_plane(&plane, from, area, to, filter));
    from_planes(&resized, to.0, to.1)
}

pub fn resize(image: &RgbImage, size: Size, filter: Filter) -> RgbImage {
    let area = whole(image.width() as usize, image.height() as usize);
    resize_area(image, area, size, filter)
}

pub fn resize_gray(image: &GrayImage, size: Size, filter: Filter) -> GrayImage {
    let from = (image.width() as usize, image.height() as usize);
    let to = (size.width as usize, size.height as usize);
    if from == to {
        return image.clone();
    }
    let resized = resize_plane(image.as_raw(), from, whole(from.0, from.1), to, filter);
    GrayImage::from_raw(size.width, size.height, resized).expect("same size as the plane")
}

/// Fits the image to cover the target size without gaps. The excess from a different ratio is cut equally from both sides
pub fn fit(image: &RgbImage, size: Size) -> RgbImage {
    let (width, height) = (image.width() as f64, image.height() as f64);
    let (ratio, target_ratio) = (width / height, size.width as f64 / size.height as f64);
    let (crop_width, crop_height) = if ratio == target_ratio {
        (width, height)
    } else if ratio >= target_ratio {
        (target_ratio * height, height)
    } else {
        (width, width / target_ratio)
    };
    let (left, top) = ((width - crop_width) * 0.5, (height - crop_height) * 0.5);
    let area = [left, top, left + crop_width, top + crop_height];
    resize_area(image, area, size, Filter::Lanczos)
}

/// Blurs one line with a box average. The fractional part of the radius goes into the weights of the pixels at both ends
fn blur_line(line: &[u8], out: &mut [u8], radius: f32) {
    const ONE: u32 = 1 << 24;
    let whole = radius as usize;
    let inner = (ONE as f32 / (radius * 2.0 + 1.0)) as u32;
    let outer = (ONE - (whole as u32 * 2 + 1) * inner) / 2;
    let last = line.len() - 1;
    // Pixels outside the line are taken to equal the edge pixels
    let at = |index: isize| line[index.clamp(0, last as isize) as usize] as u32;
    let mut sum: u32 = (-(whole as isize)..=whole as isize).map(at).sum();
    for (x, value) in out.iter_mut().enumerate() {
        let (left, right) = (x as isize - whole as isize - 1, (x + whole) as isize + 1);
        let bulk = sum * inner + (at(left) + at(right)) * outer;
        *value = ((bulk + (1 << 23)) >> 24) as u8;
        sum = sum + at(right) - at(left + 1);
    }
}

fn transposed(data: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut out = vec![0; data.len()];
    for (y, row) in data.chunks(width).enumerate() {
        for (x, &value) in row.iter().enumerate() {
            out[x * height + y] = value;
        }
    }
    out
}

/// Box radius of one pass. Three box blurs in a row come close to a Gaussian blur
fn box_radius(radius: f32) -> f32 {
    let variance = radius * radius / BLUR_PASSES as f32;
    let length = (12.0 * variance as f64 + 1.0).sqrt() as f32;
    let whole = ((length as f64 - 1.0) / 2.0).floor() as f32;
    let fraction = (2.0 * whole + 1.0) * (whole * (whole + 1.0) - 3.0 * variance)
        / (6.0 * (variance - (whole + 1.0) * (whole + 1.0)));
    whole + fraction
}

fn blur_plane(data: &[u8], width: usize, height: usize, radius: f32) -> Vec<u8> {
    let radius = box_radius(radius);
    let pass = |data: Vec<u8>, width: usize| {
        (0..BLUR_PASSES).fold(data, |data, _| {
            let mut out = vec![0; data.len()];
            for (line, out) in data.chunks(width).zip(out.chunks_mut(width)) {
                blur_line(line, out, radius);
            }
            out
        })
    };
    let across = pass(data.to_vec(), width);
    let down = pass(transposed(&across, width, height), height);
    transposed(&down, height, width)
}

/// Gaussian blur. `radius` is the standard deviation
pub fn blur(image: &RgbImage, radius: f32) -> RgbImage {
    let (width, height) = (image.width() as usize, image.height() as usize);
    let blurred = planes(image).map(|plane| blur_plane(&plane, width, height, radius));
    from_planes(&blurred, width, height)
}

pub fn blur_gray(image: &GrayImage, radius: f32) -> GrayImage {
    let (width, height) = (image.width() as usize, image.height() as usize);
    let blurred = blur_plane(image.as_raw(), width, height, radius);
    GrayImage::from_raw(image.width(), image.height(), blurred).expect("same size as the plane")
}

/// Rounded division by 255
fn divide_by_255(value: u32) -> u8 {
    let rounded = value + 128;
    (((rounded >> 8) + rounded) >> 8) as u8
}

/// The image with `patch` laid over `window` by `opacity`. Pixels with an opacity of 0 stay as in the original
pub fn paste(
    image: &RgbImage,
    patch: &RgbImage,
    window: PixelBox,
    opacity: &GrayImage,
) -> RgbImage {
    let mut out = image.clone();
    for (x, y, new) in patch.enumerate_pixels() {
        let opacity = opacity.get_pixel(x, y).0[0] as u32;
        let pixel = out.get_pixel_mut(window.0[0] as u32 + x, window.0[1] as u32 + y);
        for (old, &new) in pixel.0.iter_mut().zip(&new.0) {
            let mixed = *old as u32 * (u8::MAX as u32 - opacity) + new as u32 * opacity;
            *old = divide_by_255(mixed);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference values computed with Image.resize of Pillow
    #[test]
    fn resize_matches_pillow() {
        let line: Vec<u8> = vec![0, 10, 200, 30, 255, 90, 0, 60];
        let resize = |to: usize, filter| resize_plane(&line, (8, 1), whole(8, 1), (to, 1), filter);
        assert_eq!(resize(5, Filter::Lanczos), [2, 109, 160, 102, 20]);
        assert_eq!(
            resize(11, Filter::Bicubic),
            [0, 0, 70, 199, 49, 142, 242, 96, 15, 19, 63]
        );
        let values: Vec<f32> = line.iter().map(|&v| v as f32).collect();
        assert_eq!(
            resize_values(&values, (8, 1), (3, 1), Filter::Box),
            [70.0, 142.5, 50.0]
        );
    }

    /// Reference values computed with ImageOps.fit of Pillow. With a different ratio, the excess is cut at fractional coordinates
    #[test]
    fn fit_matches_pillow() {
        let image = RgbImage::from_fn(7, 5, |x, y| {
            image::Rgb([0, 1, 2].map(|c| ((x * 37 + y * 91 + c * 53) % 256) as u8))
        });
        let cases: [(u32, u32, &[u8]); 2] = [
            (
                4,
                4,
                &[
                    49, 122, 166, 123, 182, 150, 172, 181, 212, 159, 178, 75, 165, 122, 139, 104,
                    178, 28, 171, 101, 108, 63, 75, 181, 100, 59, 108, 40, 102, 218, 101, 182, 136,
                    182, 228, 103, 113, 209, 208, 214, 165, 74, 110, 58, 88, 57, 124, 102,
                ],
            ),
            (
                3,
                6,
                &[
                    72, 124, 196, 104, 157, 226, 135, 196, 255, 166, 227, 39, 197, 250, 88, 246,
                    92, 115, 68, 134, 28, 104, 149, 72, 139, 69, 137, 2, 67, 193, 39, 123, 214, 95,
                    186, 132, 136, 177, 170, 165, 152, 198, 140, 169, 42, 201, 210, 6, 222, 7, 60,
                    19, 27, 106,
                ],
            ),
        ];
        for (width, height, expected) in cases {
            assert_eq!(fit(&image, Size { width, height }).as_raw(), expected);
        }
    }

    /// Reference values computed with ImageFilter.GaussianBlur of Pillow
    #[test]
    fn blur_matches_pillow() {
        let line: Vec<u8> = vec![0, 0, 0, 255, 255, 0, 0, 90, 0, 0, 0, 0];
        assert_eq!(
            blur_plane(&line, 12, 1, 2.0),
            [31, 51, 76, 95, 99, 87, 65, 42, 25, 13, 7, 3]
        );
    }
}
