//! CPU operations shared by the face restoration and upscaling networks.
//!
//! The batch size is always 1, so only plane arrays of (channel, height, width) are handled.
//! A convolution splits the output pixels into tiles and computes each tile as a matrix product (gemm).
//! The tile buffer stays in the CPU cache, so it is faster than general tensor libraries at large resolutions.

use std::borrow::Cow;

use rayon::prelude::*;

pub use crate::amx::Matrix;
use crate::amx::{self, Columns, Rows};
use crate::{simd, winograd};

/// Target number of elements in a tile buffer. Chosen by measuring several channel counts
const TILE_BUFFER_ELEMENTS: usize = 2_000_000;
const TILE_PIXELS_RANGE: (usize, usize) = (64, 4096);
/// On images smaller than this, transforming the kernel takes longer than the multiplications it saves
const WINOGRAD_MIN_PIXELS: usize = 4096;
/// Images of this size or smaller are not split into tiles. The output channels are divided among the threads instead,
/// because in layers with many channels reading the kernel again for each tile takes longer than the computation
const SINGLE_TILE_MAX_PIXELS: usize = 1024;

#[derive(Clone)]
pub struct Map {
    pub c: usize,
    pub h: usize,
    pub w: usize,
    pub data: Vec<f32>,
}

/// One weight tensor
pub struct Param<'a> {
    pub shape: Vec<usize>,
    pub data: Cow<'a, [f32]>,
}

#[derive(Clone, Copy)]
pub enum Padding {
    Zero(usize),
    /// Pads 0 only on the right and the bottom
    ZeroRightBottom(usize),
    Reflect(usize),
}

impl Map {
    pub fn new(c: usize, h: usize, w: usize, data: Vec<f32>) -> Self {
        assert_eq!(
            data.len(),
            c * h * w,
            "size of the plane array does not match"
        );
        Self { c, h, w, data }
    }

    pub fn for_each_channel(&mut self, action: impl Fn(usize, &mut [f32]) + Sync) {
        let plane_len = self.h * self.w;
        self.data
            .par_chunks_mut(plane_len)
            .enumerate()
            .for_each(|(c, plane)| action(c, plane));
    }

    pub fn apply(mut self, function: impl Fn(f32) -> f32 + Sync) -> Self {
        self.for_each_channel(|_, plane| plane.iter_mut().for_each(|v| *v = function(*v)));
        self
    }

    pub fn leaky_relu(self, slope: f32) -> Self {
        self.apply(|v| if v < 0.0 { v * slope } else { v })
    }

    pub fn relu(self) -> Self {
        self.leaky_relu(0.0)
    }

    pub fn silu(mut self) -> Self {
        self.for_each_channel(|_, plane| simd::silu(plane));
        self
    }

    /// Combines two arrays of the same size pixel by pixel
    pub fn zip(mut self, other: &Map, function: impl Fn(f32, f32) -> f32 + Sync) -> Self {
        assert_eq!(
            (self.c, self.h, self.w),
            (other.c, other.h, other.w),
            "sizes of the arrays to combine do not match"
        );
        let plane_len = self.h * self.w;
        self.for_each_channel(|c, plane| {
            let source = &other.data[c * plane_len..(c + 1) * plane_len];
            plane
                .iter_mut()
                .zip(source)
                .for_each(|(a, b)| *a = function(*a, *b));
        });
        self
    }

    pub fn plus(self, other: &Map) -> Self {
        self.zip(other, |a, b| a + b)
    }

    pub fn concat(parts: &[&Map]) -> Map {
        let (h, w) = (parts[0].h, parts[0].w);
        let data = parts
            .iter()
            .flat_map(|part| part.data.iter().copied())
            .collect();
        Map::new(parts.iter().map(|part| part.c).sum(), h, w, data)
    }

    /// Splits into the first `count` channels and the rest
    pub fn split(mut self, count: usize) -> (Map, Map) {
        let rest = self.data.split_off(count * self.h * self.w);
        (
            Map::new(count, self.h, self.w, self.data),
            Map::new(self.c - count, self.h, self.w, rest),
        )
    }

    pub fn resize_nearest(&self, h: usize, w: usize) -> Map {
        let mut out = Map::new(self.c, h, w, vec![0.0; self.c * h * w]);
        out.for_each_channel(|c, plane| {
            let source = &self.data[c * self.h * self.w..];
            for (y, row) in plane.chunks_mut(w).enumerate() {
                let from = &source[(y * self.h / h) * self.w..];
                row.iter_mut()
                    .enumerate()
                    .for_each(|(x, v)| *v = from[x * self.w / w]);
            }
        });
        out
    }

    /// Bilinear resize with aligned pixel centers (PyTorch align_corners=False)
    pub fn resize_bilinear(&self, h: usize, w: usize) -> Map {
        let (rows, columns) = (bilinear_weights(self.h, h), bilinear_weights(self.w, w));
        let mut out = Map::new(self.c, h, w, vec![0.0; self.c * h * w]);
        out.for_each_channel(|c, plane| {
            let source = &self.data[c * self.h * self.w..];
            for (row, &(y0, y1, fy)) in plane.chunks_mut(w).zip(&rows) {
                let (top, bottom) = (&source[y0 * self.w..], &source[y1 * self.w..]);
                for (v, &(x0, x1, fx)) in row.iter_mut().zip(&columns) {
                    let upper = top[x0] + (top[x1] - top[x0]) * fx;
                    let lower = bottom[x0] + (bottom[x1] - bottom[x0]) * fx;
                    *v = upper + (lower - upper) * fy;
                }
            }
        });
        out
    }

    pub fn pixel_shuffle(&self, factor: usize) -> Map {
        let (c, h, w) = (self.c / (factor * factor), self.h * factor, self.w * factor);
        let mut out = Map::new(c, h, w, vec![0.0; c * h * w]);
        out.for_each_channel(|c, plane| {
            for (i, v) in plane.iter_mut().enumerate() {
                let (y, x) = (i / w, i % w);
                let channel = (c * factor + y % factor) * factor + x % factor;
                *v = self.data[(channel * self.h + y / factor) * self.w + x / factor];
            }
        });
        out
    }

    /// The reverse of `pixel_shuffle`. Moves each `factor` x `factor` block of pixels to channels
    pub fn pixel_unshuffle(&self, factor: usize) -> Map {
        let (c, h, w) = (self.c * factor * factor, self.h / factor, self.w / factor);
        let mut out = Map::new(c, h, w, vec![0.0; c * h * w]);
        out.for_each_channel(|c, plane| {
            let (source, dy, dx) = (c / (factor * factor), c / factor % factor, c % factor);
            for (i, v) in plane.iter_mut().enumerate() {
                let (y, x) = (i / w * factor + dy, i % w * factor + dx);
                *v = self.data[(source * self.h + y) * self.w + x];
            }
        });
        out
    }

    /// Max pooling with kernel 3, stride 2 and padding 1
    pub fn max_pool_3x3_stride2(&self) -> Map {
        let (h, w) = (self.h.div_ceil(2), self.w.div_ceil(2));
        let mut out = Map::new(self.c, h, w, vec![0.0; self.c * h * w]);
        out.for_each_channel(|c, plane| {
            let source = &self.data[c * self.h * self.w..(c + 1) * self.h * self.w];
            for (i, v) in plane.iter_mut().enumerate() {
                let (cy, cx) = (i / w * 2, i % w * 2);
                let ys = cy.saturating_sub(1)..(cy + 2).min(self.h);
                *v = ys
                    .flat_map(|y| {
                        source[y * self.w + cx.saturating_sub(1)..y * self.w + (cx + 2).min(self.w)]
                            .iter()
                    })
                    .fold(f32::NEG_INFINITY, |a, &b| a.max(b));
            }
        });
        out
    }

    fn without_border(&self, size: usize) -> Map {
        let (h, w) = (self.h - 2 * size, self.w - 2 * size);
        let mut data = Vec::with_capacity(self.c * h * w);
        for row in (0..self.c).flat_map(|c| (0..h).map(move |y| c * self.h + y + size)) {
            data.extend_from_slice(&self.data[row * self.w + size..][..w]);
        }
        Map::new(self.c, h, w, data)
    }

    fn pad_reflect(&self, pad: usize) -> Map {
        let mirror = |i: usize, len: usize| {
            let position = i as isize - pad as isize;
            let last = len as isize - 1;
            (if position < 0 {
                -position
            } else if position > last {
                2 * last - position
            } else {
                position
            }) as usize
        };
        let (h, w) = (self.h + 2 * pad, self.w + 2 * pad);
        let mut out = Map::new(self.c, h, w, vec![0.0; self.c * h * w]);
        out.for_each_channel(|c, plane| {
            let source = &self.data[c * self.h * self.w..];
            for (y, row) in plane.chunks_mut(w).enumerate() {
                let from = &source[mirror(y, self.h) * self.w..];
                row.iter_mut()
                    .enumerate()
                    .for_each(|(x, v)| *v = from[mirror(x, self.w)]);
            }
        });
        out
    }
}

/// For each output position, (pixel before, pixel after, share of the pixel after)
fn bilinear_weights(input: usize, output: usize) -> Vec<(usize, usize, f32)> {
    let scale = input as f64 / output as f64;
    (0..output)
        .map(|i| {
            let position = ((i as f64 + 0.5) * scale - 0.5).max(0.0);
            let low = (position as usize).min(input - 1);
            (
                low,
                (low + 1).min(input - 1),
                (position - low as f64) as f32,
            )
        })
        .collect()
}

#[derive(Clone, Copy)]
pub struct SharedOutput(*mut f32);
// Each tile writes only to its own columns, so it is safe to share between threads
unsafe impl Send for SharedOutput {}
unsafe impl Sync for SharedOutput {}

impl SharedOutput {
    pub fn new(values: &mut [f32]) -> Self {
        Self(values.as_mut_ptr())
    }

    fn column(self, index: usize) -> *mut f32 {
        unsafe { self.0.add(index) }
    }

    /// # Safety
    /// The written range must lie inside the original array and must not overlap other ranges written at the same time
    pub unsafe fn write(self, start: usize, values: &[f32]) {
        unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), self.0.add(start), values.len()) }
    }
}

struct Geometry {
    kernel: usize,
    stride: usize,
    pad: usize,
    out_w: usize,
}

/// `shape` is (output channels, input channels, kernel, kernel)
pub fn conv2d(
    x: &Map,
    shape: &[usize],
    weight: &[f32],
    bias: Option<&[f32]>,
    stride: usize,
    padding: Padding,
) -> Map {
    let (pad, pad_end) = match padding {
        Padding::Zero(size) => (size, size),
        Padding::ZeroRightBottom(size) => (0, size),
        // Pads one more pixel, computes with the fast method, and then drops the border
        Padding::Reflect(1) if uses_winograd(x, shape, stride) => {
            let full = conv2d(&x.pad_reflect(1), shape, weight, bias, 1, Padding::Zero(1));
            return full.without_border(1);
        }
        Padding::Reflect(size) => {
            return conv2d(
                &x.pad_reflect(size),
                shape,
                weight,
                bias,
                stride,
                Padding::Zero(0),
            );
        }
    };
    assert_eq!(
        shape[1], x.c,
        "input channel count of the convolution does not match"
    );
    let mut out = if (pad, pad_end) == (1, 1) && uses_winograd(x, shape, stride) {
        winograd::conv3x3(x, shape, weight)
    } else {
        conv_direct(x, shape, weight, stride, (pad, pad_end))
    };
    if let Some(bias) = bias {
        out.for_each_channel(|c, plane| plane.iter_mut().for_each(|v| *v += bias[c]));
    }
    out
}

/// True for a size-preserving 3x3 convolution on an image large enough to make up for the time of the transform
fn uses_winograd(x: &Map, shape: &[usize], stride: usize) -> bool {
    (shape[2], stride) == (3, 1) && x.h * x.w >= WINOGRAD_MIN_PIXELS
}

fn conv_direct(
    x: &Map,
    shape: &[usize],
    weight: &[f32],
    stride: usize,
    (pad, pad_end): (usize, usize),
) -> Map {
    let (out_c, in_c, kernel) = (shape[0], shape[1], shape[2]);
    let out_h = (x.h + pad + pad_end - kernel) / stride + 1;
    let out_w = (x.w + pad + pad_end - kernel) / stride + 1;
    let (pixels, rows) = (out_h * out_w, in_c * kernel * kernel);
    let geometry = Geometry {
        kernel,
        stride,
        pad,
        out_w,
    };
    let mut data = vec![0.0f32; out_c * pixels];
    let output = SharedOutput::new(&mut data);
    // Writes the results of `count` pixels to columns [start, start + count) of each output row
    let multiply = |patches: &[f32],
                    start: usize,
                    count: usize,
                    spacing: usize,
                    parallelism: gemm::Parallelism| unsafe {
        #[rustfmt::skip]
        gemm::gemm(
            out_c, count, rows,
            output.column(start), 1, pixels as isize, false,
            weight.as_ptr(), 1, rows as isize,
            patches.as_ptr(), 1, spacing as isize,
            0.0, 1.0, false, false, false, parallelism,
        );
    };
    if pixels <= SINGLE_TILE_MAX_PIXELS {
        let mut patches = vec![0.0f32; rows * pixels];
        patches
            .par_chunks_mut(pixels)
            .enumerate()
            .for_each(|(row, target)| gather_row(x, &geometry, row, 0, target));
        multiply(&patches, 0, pixels, pixels, gemm::Parallelism::Rayon(0));
        return Map::new(out_c, out_h, out_w, data);
    }
    let tile = (TILE_BUFFER_ELEMENTS / rows).clamp(TILE_PIXELS_RANGE.0, TILE_PIXELS_RANGE.1);
    (0..pixels.div_ceil(tile)).into_par_iter().for_each_init(
        || vec![0.0f32; rows * tile],
        |patches, index| {
            let start = index * tile;
            let count = tile.min(pixels - start);
            for (row, target) in patches.chunks_mut(tile).enumerate() {
                gather_row(x, &geometry, row, start, &mut target[..count]);
            }
            // The columns written by each tile do not overlap
            multiply(patches, start, count, tile, gemm::Parallelism::None);
        },
    );
    Map::new(out_c, out_h, out_w, data)
}

/// Gathers the input pixels that the consecutive output pixels from `start` see at kernel place `row`
fn gather_row(x: &Map, geometry: &Geometry, row: usize, start: usize, target: &mut [f32]) {
    let Geometry {
        kernel,
        stride,
        pad,
        out_w,
    } = *geometry;
    let (channel, ky, kx) = (row / (kernel * kernel), row / kernel % kernel, row % kernel);
    let plane = &x.data[channel * x.h * x.w..(channel + 1) * x.h * x.w];
    let mut done = 0;
    while done < target.len() {
        let (out_y, out_x) = ((start + done) / out_w, (start + done) % out_w);
        let run = (out_w - out_x).min(target.len() - done);
        let part = &mut target[done..done + run];
        let in_y = (out_y * stride + ky) as isize - pad as isize;
        if (0..x.h as isize).contains(&in_y) {
            let line = &plane[in_y as usize * x.w..(in_y as usize + 1) * x.w];
            copy_run(
                line,
                (out_x * stride + kx) as isize - pad as isize,
                stride,
                part,
            );
        } else {
            part.fill(0.0);
        }
        done += run;
    }
}

fn copy_run(line: &[f32], first: isize, stride: usize, target: &mut [f32]) {
    if stride == 1 && first >= 0 && first as usize + target.len() <= line.len() {
        target.copy_from_slice(&line[first as usize..first as usize + target.len()]);
        return;
    }
    for (i, v) in target.iter_mut().enumerate() {
        let position = first + (i * stride) as isize;
        *v = if position >= 0 {
            line.get(position as usize).copied().unwrap_or(0.0)
        } else {
            0.0
        };
    }
}

/// `out = scale * a * b`. `a` is m x k and `b` is k x n.
/// Computes with AMX in a section with bfloat16 computation on when the CPU supports it, and with 32-bit AVX otherwise.
///
/// # Safety
/// The ranges that the three matrices point to must be valid, and `out` must not overlap any other place
pub unsafe fn multiply(
    (m, n, k): (usize, usize, usize),
    out: Matrix,
    a: Matrix,
    b: Matrix,
    scale: f32,
    parallel: bool,
) {
    if amx::is_used(m, n, k) {
        return unsafe { amx::multiply((m, n, k), out, a, b, scale, parallel) };
    }
    let parallelism = if parallel {
        gemm::Parallelism::Rayon(0)
    } else {
        gemm::Parallelism::None
    };
    unsafe {
        #[rustfmt::skip]
        gemm::gemm(
            m, n, k,
            out.data as *mut f32, out.column_stride, out.row_stride, false,
            a.data, a.column_stride, a.row_stride,
            b.data, b.column_stride, b.row_stride,
            0.0, scale, false, false, false, parallelism,
        );
    }
}

/// Row-major matrix product. When `transpose` is true, that matrix is multiplied transposed
pub fn matmul(
    a: &[f32],
    a_shape: (usize, usize),
    a_t: bool,
    b: &[f32],
    b_shape: (usize, usize),
    b_t: bool,
) -> Vec<f32> {
    // (row count, column count, matrix)
    let view = |data: &[f32], shape: (usize, usize), transpose: bool| {
        if transpose {
            (shape.1, shape.0, Matrix::columns(data, shape.1))
        } else {
            (shape.0, shape.1, Matrix::rows(data, shape.1))
        }
    };
    let (rows, inner, a) = view(a, a_shape, a_t);
    let (b_inner, columns, b) = view(b, b_shape, b_t);
    assert_eq!(
        inner, b_inner,
        "inner sizes of the matrix product do not match"
    );
    let mut out = vec![0.0f32; rows * columns];
    // All three matrices are read and written only inside their own ranges
    unsafe {
        multiply(
            (rows, columns, inner),
            Matrix::target(&mut out, columns),
            a,
            b,
            1.0,
            true,
        );
    }
    out
}

/// Normalizes each row to mean 0 and variance 1, then multiplies by `weight` and adds `bias`
pub fn layer_norm(rows: &mut [f32], weight: &[f32], bias: &[f32], eps: f64) {
    rows.par_chunks_mut(weight.len()).for_each(|row| {
        let (mean, variance) = simd::mean_variance(row);
        let inverse = 1.0 / (variance + eps).sqrt();
        simd::scale_shift(row, inverse as f32, (-mean * inverse) as f32);
        row.iter_mut()
            .zip(weight.iter().zip(bias))
            .for_each(|(v, (w, b))| *v = *v * w + b);
    });
}

pub fn transpose(data: &[f32], rows: usize, columns: usize) -> Vec<f32> {
    let mut out = vec![0.0; data.len()];
    out.par_chunks_mut(rows)
        .enumerate()
        .for_each(|(column, target)| {
            target
                .iter_mut()
                .zip(data[column..].iter().step_by(columns))
                .for_each(|(v, &source)| *v = source);
        });
    out
}

/// Query, key and value of attention. In the query, `width` values form one row for each token
pub struct Attention<'a> {
    pub query: &'a [f32],
    pub key: &'a [f32],
    pub value: &'a [f32],
    pub width: usize,
    pub heads: usize,
    /// Number of key and value heads. When it is smaller than `heads`, several query heads share a key and a value
    pub key_heads: usize,
    /// Does not look at the tokens that come after
    pub causal: bool,
}

impl Attention<'_> {
    /// Splits heads and query rows into small pieces so that the score matrix stays in the CPU cache
    pub fn run(&self) -> Vec<f32> {
        const BLOCK_ROWS: usize = 128;
        let (width, head_width) = (self.width, self.width / self.heads);
        let key_width = head_width * self.key_heads;
        let (rows, columns) = (self.query.len() / width, self.key.len() / key_width);
        let scale = (head_width as f32).sqrt().recip();
        let mut out = vec![0.0f32; self.query.len()];
        let output = SharedOutput::new(&mut out);
        let blocks = rows.div_ceil(BLOCK_ROWS);
        let (stride, key_stride) = (width as isize, key_width as isize);
        let key_head = |head: usize| head * self.key_heads / self.heads * head_width;
        // (transposed key, value) of each head. Every query piece uses them again, so they are converted to bfloat16 only once
        let packed = amx::is_used(rows, columns, width).then(|| {
            let pack = |head: usize| unsafe {
                let (key, value) = (
                    Matrix {
                        data: self.key.as_ptr().add(key_head(head)),
                        column_stride: key_stride,
                        row_stride: 1,
                    },
                    Matrix {
                        data: self.value.as_ptr().add(key_head(head)),
                        column_stride: 1,
                        row_stride: key_stride,
                    },
                );
                (
                    Columns::pack(key, head_width, columns, false),
                    Columns::pack(value, columns, head_width, false),
                )
            };
            (0..self.heads)
                .into_par_iter()
                .map(pack)
                .collect::<Vec<_>>()
        });
        (0..self.heads * blocks).into_par_iter().for_each_init(
            || (vec![0.0f32; BLOCK_ROWS * columns], Rows::default()),
            |(scores, left), task| {
                let (head, start) = (task / blocks, task % blocks * BLOCK_ROWS);
                let count = BLOCK_ROWS.min(rows - start);
                let offset = start * width + head * head_width;
                // The ranges read lie inside each matrix, and the ranges written are rows and columns that do not overlap between pieces
                let (query, target) = unsafe {
                    (
                        Matrix {
                            data: self.query.as_ptr().add(offset),
                            column_stride: 1,
                            row_stride: stride,
                        },
                        Matrix {
                            data: output.column(offset),
                            column_stride: 1,
                            row_stride: stride,
                        },
                    )
                };
                let weigh = |scores: &mut [f32]| {
                    for (row, line) in scores.chunks_mut(columns).take(count).enumerate() {
                        if self.causal {
                            line[(start + row + 1).min(columns)..].fill(f32::NEG_INFINITY);
                        }
                        simd::softmax(line);
                    }
                };
                if let Some(packed) = &packed {
                    let (key, value) = &packed[head];
                    unsafe {
                        left.fill(query, count, head_width, false);
                        amx::product(left, key, Matrix::target(scores, columns), scale, false);
                        weigh(scores);
                        left.fill(Matrix::rows(scores, columns), count, columns, false);
                        amx::product(left, value, target, 1.0, false);
                    }
                    return;
                }
                let size = (count, columns, head_width);
                let (key, value) = unsafe {
                    (
                        Matrix {
                            data: self.key.as_ptr().add(key_head(head)),
                            column_stride: key_stride,
                            row_stride: 1,
                        },
                        Matrix {
                            data: self.value.as_ptr().add(key_head(head)),
                            column_stride: 1,
                            row_stride: key_stride,
                        },
                    )
                };
                unsafe {
                    multiply(
                        size,
                        Matrix::target(scores, columns),
                        query,
                        key,
                        scale,
                        false,
                    )
                };
                weigh(scores);
                let size = (count, head_width, columns);
                unsafe {
                    multiply(
                        size,
                        target,
                        Matrix::rows(scores, columns),
                        value,
                        1.0,
                        false,
                    )
                };
            },
        );
        out
    }
}
