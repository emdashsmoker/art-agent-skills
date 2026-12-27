//! Geometric transforms and mask filters used to align and paste faces.

use image::RgbImage;
use rayon::prelude::*;

/// Reference positions of the eyes, nose and mouth corners in a 512x512 face (FFHQ alignment)
const TEMPLATE: [[f64; 2]; 5] = [
    [192.98138, 239.94708],
    [318.90277, 240.1936],
    [256.63416, 314.01935],
    [201.26117, 371.41043],
    [313.08905, 371.15118],
];

/// 2x3 transform matrix: x' = m[0]x + m[1]y + m[2], y' = m[3]x + m[4]y + m[5]
#[derive(Clone, Copy, Debug)]
pub struct Affine(pub [f64; 6]);

impl Affine {
    /// A transform limited to scale, rotation and translation
    fn similarity(a: f64, b: f64, tx: f64, ty: f64) -> Self {
        Self([a, -b, tx, b, a, ty])
    }

    fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        let m = &self.0;
        (m[0] * x + m[1] * y + m[2], m[3] * x + m[4] * y + m[5])
    }

    pub fn inverse(&self) -> Self {
        let m = &self.0;
        let det = m[0] * m[4] - m[1] * m[3];
        let (a, b, c, d) = (m[4] / det, -m[1] / det, -m[3] / det, m[0] / det);
        Self([a, b, -(a * m[2] + b * m[5]), c, d, -(c * m[2] + d * m[5])])
    }

    /// Fits pairs of points by least squares
    fn fit(pairs: &[([f64; 2], [f64; 2])]) -> Self {
        let count = pairs.len() as f64;
        let mean =
            |pick: fn(&([f64; 2], [f64; 2])) -> f64| pairs.iter().map(pick).sum::<f64>() / count;
        let (x, y, u, v) = (
            mean(|p| p.0[0]),
            mean(|p| p.0[1]),
            mean(|p| p.1[0]),
            mean(|p| p.1[1]),
        );
        let (mut dot, mut cross, mut norm) = (0.0, 0.0, 0.0);
        for (from, to) in pairs {
            let (dx, dy, du, dv) = (from[0] - x, from[1] - y, to[0] - u, to[1] - v);
            dot += dx * du + dy * dv;
            cross += dx * dv - dy * du;
            norm += dx * dx + dy * dy;
        }
        let (a, b) = (dot / norm, cross / norm);
        Self::similarity(a, b, u - (a * x - b * y), v - (b * x + a * y))
    }
}

/// Finds the transform that moves facial landmarks to the reference positions.
/// It follows the same procedure as least median of squares (LMEDS) of OpenCV, so that landmarks far off, as in a profile, do not sway it.
/// The order of random numbers must match as well, so that it picks the same pairs of points as the original package.
pub fn alignment(landmarks: &[[f32; 2]; 5]) -> Affine {
    const ITERATIONS: usize = 13;
    const MIN_SIGMA: f64 = 0.001;
    let pairs: Vec<_> = landmarks
        .iter()
        .map(|p| p.map(|v| v as f64))
        .zip(TEMPLATE)
        .collect();
    let errors = |transform: &Affine| -> Vec<f64> {
        let error = |(from, to): &([f64; 2], [f64; 2])| {
            let (x, y) = transform.apply(from[0], from[1]);
            (x - to[0]).powi(2) + (y - to[1]).powi(2)
        };
        pairs.iter().map(error).collect()
    };
    let mut random = OpenCvRandom(u64::MAX);
    let mut best = (f64::INFINITY, Affine::fit(&pairs));
    for _ in 0..ITERATIONS {
        let first = random.below(pairs.len());
        let second = std::iter::repeat_with(|| random.below(pairs.len()))
            .find(|&i| i != first)
            .unwrap_or(first);
        let candidate = Affine::fit(&[pairs[first], pairs[second]]);
        let mut sorted = errors(&candidate);
        sorted.sort_by(f64::total_cmp);
        let median = sorted[pairs.len() / 2];
        if median < best.0 {
            best = (median, candidate);
        }
    }
    let sigma =
        (2.5 * 1.4826 * (1.0 + 5.0 / (pairs.len() - 2) as f64) * best.0.sqrt()).max(MIN_SIGMA);
    let close = errors(&best.1)
        .into_iter()
        .map(|error| error <= sigma * sigma);
    let inliers: Vec<_> = pairs
        .iter()
        .zip(close)
        .filter(|(_, close)| *close)
        .map(|(pair, _)| *pair)
        .collect();
    if inliers.len() < 2 {
        best.1
    } else {
        Affine::fit(&inliers)
    }
}

struct OpenCvRandom(u64);

impl OpenCvRandom {
    fn below(&mut self, limit: usize) -> usize {
        const COEFFICIENT: u64 = 4_164_903_690;
        self.0 = (self.0 as u32 as u64)
            .wrapping_mul(COEFFICIENT)
            .wrapping_add(self.0 >> 32);
        self.0 as u32 as usize % limit
    }
}

/// A grid of floating-point pixels with one or more channels
#[derive(Clone)]
pub struct Plane {
    pub width: usize,
    pub height: usize,
    pub data: Vec<f32>,
}

/// Reads the inversely transformed input position of each output position bilinearly. Outside the input it is `border`
fn sample<const N: usize>(
    size: (usize, usize),
    x: f64,
    y: f64,
    border: [f32; N],
    read: impl Fn(usize, usize) -> [f32; N],
) -> [f32; N] {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = ((x - x0) as f32, (y - y0) as f32);
    let at = |dx: f64, dy: f64| {
        let (px, py) = (x0 + dx, y0 + dy);
        let inside = px >= 0.0 && py >= 0.0 && px < size.0 as f64 && py < size.1 as f64;
        if inside {
            read(px as usize, py as usize)
        } else {
            border
        }
    };
    let (p00, p10, p01, p11) = (at(0.0, 0.0), at(1.0, 0.0), at(0.0, 1.0), at(1.0, 1.0));
    std::array::from_fn(|c| {
        let top = p00[c] * (1.0 - fx) + p10[c] * fx;
        let bottom = p01[c] * (1.0 - fx) + p11[c] * fx;
        top * (1.0 - fy) + bottom * fy
    })
}

/// `transform` moves input coordinates to output coordinates
pub fn warp_image(
    image: &RgbImage,
    transform: &Affine,
    size: (usize, usize),
    border: [u8; 3],
) -> RgbImage {
    let inverse = transform.inverse();
    let source = (image.width() as usize, image.height() as usize);
    let mut data = vec![0u8; size.0 * size.1 * 3];
    data.par_chunks_mut(size.0 * 3)
        .enumerate()
        .for_each(|(y, row)| {
            for (x, pixel) in row.chunks_mut(3).enumerate() {
                let (sx, sy) = inverse.apply(x as f64, y as f64);
                let read =
                    |x: usize, y: usize| image.get_pixel(x as u32, y as u32).0.map(f32::from);
                let value = sample(source, sx, sy, border.map(f32::from), read);
                pixel.copy_from_slice(&value.map(|v| v.round_ties_even() as u8));
            }
        });
    RgbImage::from_raw(size.0 as u32, size.1 as u32, data)
        .expect("the output buffer is allocated to match the size")
}

pub fn warp_plane(plane: &Plane, transform: &Affine, size: (usize, usize)) -> Plane {
    let inverse = transform.inverse();
    let mut data = vec![0.0; size.0 * size.1];
    data.par_chunks_mut(size.0)
        .enumerate()
        .for_each(|(y, row)| {
            for (x, value) in row.iter_mut().enumerate() {
                let (sx, sy) = inverse.apply(x as f64, y as f64);
                [*value] = sample((plane.width, plane.height), sx, sy, [0.0], |x, y| {
                    [plane.data[y * plane.width + x]]
                });
            }
        });
    Plane {
        width: size.0,
        height: size.1,
        data,
    }
}

impl Plane {
    /// Applies the same filter to each row, then transposes and applies it to the columns
    fn separable(&self, filter: impl Fn(&[f32], usize) -> f32 + Sync) -> Plane {
        let pass = |plane: &Plane| {
            let mut data = vec![0.0; plane.data.len()];
            data.par_chunks_mut(plane.width)
                .zip(plane.data.par_chunks(plane.width))
                .for_each(|(out, row)| {
                    out.iter_mut()
                        .enumerate()
                        .for_each(|(x, v)| *v = filter(row, x));
                });
            Plane {
                width: plane.width,
                height: plane.height,
                data,
            }
            .transposed()
        };
        pass(&pass(self))
    }

    fn transposed(&self) -> Plane {
        let mut data = vec![0.0; self.data.len()];
        data.par_chunks_mut(self.height)
            .enumerate()
            .for_each(|(x, column)| {
                column
                    .iter_mut()
                    .enumerate()
                    .for_each(|(y, v)| *v = self.data[y * self.width + x]);
            });
        Plane {
            width: self.height,
            height: self.width,
            data,
        }
    }

    /// Without `sigma`, it follows from the window size (the OpenCV rule)
    pub fn blurred(&self, window: usize, sigma: Option<f64>) -> Plane {
        let sigma = sigma.unwrap_or(0.3 * ((window as f64 - 1.0) * 0.5 - 1.0) + 0.8);
        let radius = window / 2;
        let mut kernel: Vec<f64> = (0..window)
            .map(|i| (-(i as f64 - radius as f64).powi(2) / (2.0 * sigma * sigma)).exp())
            .collect();
        let sum: f64 = kernel.iter().sum();
        kernel.iter_mut().for_each(|v| *v /= sum);
        self.separable(|row, x| {
            let last = row.len() as isize - 1;
            let mirrored = |i: isize| {
                (if i < 0 {
                    -i
                } else if i > last {
                    2 * last - i
                } else {
                    i
                })
                .clamp(0, last) as usize
            };
            kernel
                .iter()
                .enumerate()
                .map(|(i, k)| k * row[mirrored(x as isize + i as isize - radius as isize)] as f64)
                .sum::<f64>() as f32
        })
    }

    pub fn clear_border(&mut self, thickness: usize) {
        for (i, v) in self.data.iter_mut().enumerate() {
            let (x, y) = (i % self.width, i / self.width);
            if x.min(y) < thickness || x + thickness >= self.width || y + thickness >= self.height {
                *v = 0.0;
            }
        }
    }
}
