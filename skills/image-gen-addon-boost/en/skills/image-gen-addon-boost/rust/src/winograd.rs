//! Winograd transform (F(4x4, 3x3)) that cuts the multiplications of a 3x3 convolution to a quarter.
//!
//! The output is split into 4x4 tiles, and the 6x6 input pixels of each tile are turned into 36 components.
//! After a matrix product for each component, the result is turned back into 4x4 pixels.

use rayon::prelude::*;

use crate::nn::{Map, SharedOutput};

const OUT: usize = 4;
const IN: usize = 6;
const KERNEL: usize = 3;
const PARTS: usize = IN * IN;
/// Number of tiles one thread handles at once. A size at which the transformed values stay in the CPU cache
const TILES_PER_TASK: usize = 48;

/// Groups as many values as one vector instruction computes. The compiler uses vector instructions only when the group length is fixed
const LANES: usize = 16;

/// Applies a transform in one direction to `n` values side by side. A position is (first value, distance to the next value)
#[inline(always)]
fn transform<const I: usize, const O: usize>(
    (source, from): (&[f32], (usize, usize)),
    (target, to): (&mut [f32], (usize, usize)),
    n: usize,
    line: impl Fn([f32; I]) -> [f32; O],
) {
    let sources: [_; I] = std::array::from_fn(|k| source[from.0 + k * from.1..][..n].as_chunks());
    let mut lines = target[to.0..].chunks_mut(to.1);
    let targets: [_; O] = std::array::from_fn(|_| {
        let line = lines.next().expect("place for the transform result");
        line[..n].as_chunks_mut()
    });
    for block in 0..n / LANES {
        let output = transform_lanes(sources.map(|(blocks, _)| blocks[block]), &line);
        for (k, lanes) in output.into_iter().enumerate() {
            targets[k].0[block] = lanes;
        }
    }
    let rest = n % LANES;
    if rest > 0 {
        let input = sources.map(|(_, values)| {
            let mut lanes = [0.0; LANES];
            lanes[..rest].copy_from_slice(values);
            lanes
        });
        for (k, lanes) in transform_lanes(input, &line).into_iter().enumerate() {
            targets[k].1.copy_from_slice(&lanes[..rest]);
        }
    }
}

#[inline(always)]
fn transform_lanes<const I: usize, const O: usize>(
    input: [[f32; LANES]; I],
    line: &impl Fn([f32; I]) -> [f32; O],
) -> [[f32; LANES]; O] {
    let mut output = [[0.0; LANES]; O];
    for i in 0..LANES {
        let result = line(std::array::from_fn(|k| input[k][i]));
        for k in 0..O {
            output[k][i] = result[k];
        }
    }
    output
}

#[inline(always)]
fn input_line([d0, d1, d2, d3, d4, d5]: [f32; IN]) -> [f32; IN] {
    let (a, b) = (d4 - 4.0 * d2, d3 - 4.0 * d1);
    let (c, d) = (d4 - d2, 2.0 * (d3 - d1));
    [
        4.0 * d0 - 5.0 * d2 + d4,
        a + b,
        a - b,
        c + d,
        c - d,
        4.0 * d1 - 5.0 * d3 + d5,
    ]
}

#[inline(always)]
fn kernel_line([g0, g1, g2]: [f32; KERNEL]) -> [f32; IN] {
    let (even, odd) = ((-1.0 / 6.0) * (g0 + g2), (-1.0 / 6.0) * g1);
    let (far_even, far_odd) = ((1.0 / 24.0) * (g0 + 4.0 * g2), (1.0 / 12.0) * g1);
    [
        0.25 * g0,
        even + odd,
        even - odd,
        far_even + far_odd,
        far_even - far_odd,
        g2,
    ]
}

#[inline(always)]
fn output_line([m0, m1, m2, m3, m4, m5]: [f32; IN]) -> [f32; OUT] {
    let (a, b, c, d) = (m1 + m2, m1 - m2, m3 + m4, m3 - m4);
    [m0 + a + c, b + 2.0 * d, a + 4.0 * c, b + 8.0 * d + m5]
}

vectorized! {
    /// Turns a 6x6 input into 36 components. The components are placed in `out` at intervals of `stride`
    pub fn transform_input(patch: &[f32], scratch: &mut [f32], out: &mut [f32], stride: usize, n: usize) {
        for i in 0..IN {
            transform((patch, (i * n, IN * n)), (scratch, (i * n, IN * n)), n, input_line);
        }
        for i in 0..IN {
            transform((scratch, (i * IN * n, n)), (out, (i * IN * stride, stride)), n, input_line);
        }
    }
}

vectorized! {
    pub fn transform_kernel(kernel: &[f32], scratch: &mut [f32], out: &mut [f32], n: usize) {
        for i in 0..KERNEL {
            transform((kernel, (i * n, KERNEL * n)), (scratch, (i * n, KERNEL * n)), n, kernel_line);
        }
        for i in 0..IN {
            transform((scratch, (i * KERNEL * n, n)), (out, (i * IN * n, n)), n, kernel_line);
        }
    }
}

vectorized! {
    /// Turns 36 components placed at intervals of `stride` back into 4x4 pixels
    pub fn transform_output(parts: &[f32], stride: usize, scratch: &mut [f32], out: &mut [f32], n: usize) {
        for i in 0..IN {
            transform((parts, (i * stride, IN * stride)), (scratch, (i * n, IN * n)), n, output_line);
        }
        for i in 0..OUT {
            transform((scratch, (i * IN * n, n)), (out, (i * OUT * n, n)), n, output_line);
        }
    }
}

/// Kernel arranged in the order of component, output channel and input channel
fn kernel_parts(weight: &[f32], out_c: usize, in_c: usize) -> Vec<f32> {
    let mut parts = vec![0.0f32; PARTS * out_c * in_c];
    let output = SharedOutput::new(&mut parts);
    weight
        .par_chunks(in_c * KERNEL * KERNEL)
        .enumerate()
        .for_each_init(
            || {
                (
                    vec![0.0; KERNEL * KERNEL * in_c],
                    vec![0.0; IN * KERNEL * in_c],
                    vec![0.0; PARTS * in_c],
                )
            },
            |(kernel, scratch, line), (o, filter)| {
                for (i, values) in filter.chunks(KERNEL * KERNEL).enumerate() {
                    values
                        .iter()
                        .enumerate()
                        .for_each(|(k, &value)| kernel[k * in_c + i] = value);
                }
                transform_kernel(kernel, scratch, line, in_c);
                for (part, values) in line.chunks(in_c).enumerate() {
                    // Writes to rows that do not overlap between output channels
                    unsafe { output.write((part * out_c + o) * in_c, values) };
                }
            },
        );
    parts
}

/// Convolution with a 3x3 kernel, stride 1 and padding 1. `shape` is (output channels, input channels, 3, 3)
pub fn conv3x3(x: &Map, shape: &[usize], weight: &[f32]) -> Map {
    let (out_c, in_c) = (shape[0], shape[1]);
    let (rows, columns) = (x.h.div_ceil(OUT), x.w.div_ceil(OUT));
    let kernel = kernel_parts(weight, out_c, in_c);
    let mut data = vec![0.0f32; out_c * x.h * x.w];
    let output = SharedOutput::new(&mut data);
    let tiles = rows * columns;
    (0..tiles.div_ceil(TILES_PER_TASK))
        .into_par_iter()
        .for_each_init(
            || Buffers::new(in_c, out_c),
            |buffers, task| {
                let first = task * TILES_PER_TASK;
                let n = TILES_PER_TASK.min(tiles - first);
                for c in 0..in_c {
                    let plane = &x.data[c * x.h * x.w..(c + 1) * x.h * x.w];
                    for run in Run::split(first, n, columns) {
                        run.gather(plane, (x.h, x.w), &mut buffers.row, &mut buffers.patch);
                    }
                    let parts = &mut buffers.input[c * n..];
                    transform_input(&buffers.patch, &mut buffers.scratch, parts, in_c * n, n);
                }
                for part in 0..PARTS {
                    // All three matrices are read and written only inside the section of one component
                    unsafe {
                        #[rustfmt::skip]
                    gemm::gemm(
                        out_c, n, in_c,
                        buffers.output.as_mut_ptr().add(part * out_c * n), 1, n as isize, false,
                        kernel.as_ptr().add(part * out_c * in_c), 1, in_c as isize,
                        buffers.input.as_ptr().add(part * in_c * n), 1, n as isize,
                        0.0, 1.0, false, false, false, gemm::Parallelism::None,
                    );
                    }
                }
                for o in 0..out_c {
                    let parts = &buffers.output[o * n..];
                    transform_output(
                        parts,
                        out_c * n,
                        &mut buffers.scratch,
                        &mut buffers.patch,
                        n,
                    );
                    for run in Run::split(first, n, columns) {
                        let row = &mut buffers.row[..run.length * OUT];
                        for y in 0..OUT.min(x.h - run.top) {
                            join_line(&buffers.patch[y * OUT * n..], row, run.first, n);
                            let start = (o * x.h + run.top + y) * x.w + run.left;
                            // Writes to pixels that do not overlap between tiles
                            unsafe { output.write(start, &row[..row.len().min(x.w - run.left)]) };
                        }
                    }
                }
            },
        );
    Map::new(out_c, x.h, x.w, data)
}

struct Buffers {
    /// Pixels of the tiles joined into one line
    row: Vec<f32>,
    patch: Vec<f32>,
    scratch: Vec<f32>,
    input: Vec<f32>,
    output: Vec<f32>,
}

impl Buffers {
    fn new(in_c: usize, out_c: usize) -> Self {
        let part = || vec![0.0; PARTS * TILES_PER_TASK];
        let channels = |count: usize| vec![0.0; PARTS * TILES_PER_TASK * count];
        Self {
            row: vec![0.0; TILES_PER_TASK * OUT + IN - OUT],
            patch: part(),
            scratch: part(),
            input: channels(in_c),
            output: channels(out_c),
        }
    }
}

/// Tiles placed side by side in one line. Their pixels are consecutive, so they can be read and written line by line
#[derive(Clone, Copy)]
struct Run {
    /// Position where the top left tile starts in the output image
    top: usize,
    left: usize,
    /// Number of the first tile within the task
    first: usize,
    length: usize,
    /// Total number of tiles in the task. Values of the same component run on for this many
    tiles: usize,
}

impl Run {
    /// Splits `tiles` tiles from `start` into lines
    fn split(start: usize, tiles: usize, columns: usize) -> impl Iterator<Item = Self> {
        let mut first = 0;
        std::iter::from_fn(move || {
            let (row, column) = ((start + first) / columns, (start + first) % columns);
            let run = Self {
                top: row * OUT,
                left: column * OUT,
                first,
                length: (columns - column).min(tiles - first),
                tiles,
            };
            first += run.length;
            (run.length > 0).then_some(run)
        })
    }

    /// Gathers the 6x6 input that the tiles see by component. Outside the image is 0
    fn gather(self, plane: &[f32], (h, w): (usize, usize), line: &mut [f32], patch: &mut [f32]) {
        let line = &mut line[..self.length * OUT + IN - OUT];
        for i in 0..IN {
            line.fill(0.0);
            // Padding is 1, so the input starts one pixel above and to the left of the tile
            if let Some(y) = (self.top + i).checked_sub(1).filter(|&y| y < h) {
                let skipped = usize::from(self.left == 0);
                let start = self.left + skipped - 1;
                let count = (line.len() - skipped).min(w - start);
                line[skipped..][..count].copy_from_slice(&plane[y * w + start..][..count]);
            }
            split_line(
                line,
                &mut patch[i * IN * self.tiles..],
                self.first,
                self.tiles,
            );
        }
    }
}

vectorized! {
    /// Splits a line of consecutive pixels by position within a tile. `tiles` is the distance between positions
    pub fn split_line(line: &[f32], out: &mut [f32], first: usize, tiles: usize) {
        let groups = line[..line.len() + OUT - IN].as_chunks::<OUT>().0;
        let length = groups.len();
        for j in 0..OUT {
            for (value, group) in out[j * tiles + first..][..length].iter_mut().zip(groups) {
                *value = group[j];
            }
        }
        // The fifth and sixth values are the first and second values of the next tile
        for j in 0..IN - OUT {
            let out = &mut out[(j + OUT) * tiles + first..][..length];
            for (value, group) in out.iter_mut().zip(&groups[1..]) {
                *value = group[j];
            }
            out[length - 1] = line[length * OUT + j];
        }
    }
}

vectorized! {
    /// Turns values gathered by position within a tile back into a line of consecutive pixels
    pub fn join_line(parts: &[f32], line: &mut [f32], first: usize, tiles: usize) {
        let groups = line.as_chunks_mut::<OUT>().0;
        let length = groups.len();
        let [a, b, c, d] = [0, 1, 2, 3].map(|j| &parts[j * tiles + first..][..length]);
        for (i, group) in groups.iter_mut().enumerate() {
            *group = [a[i], b[i], c[i], d[i]];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_direct_convolution() {
        let (in_c, out_c, h, w) = (5, 7, 30, 41);
        let wave = |i: usize| ((i * 7919 % 1000) as f32 / 500.0 - 1.0).sin();
        let x = Map::new(in_c, h, w, (0..in_c * h * w).map(wave).collect());
        let weight: Vec<f32> = (0..out_c * in_c * 9).map(|i| wave(i + 13)).collect();
        let fast = conv3x3(&x, &[out_c, in_c, 3, 3], &weight);
        for (o, y, column) in [(0, 0, 0), (3, 29, 40), (6, 15, 20), (2, 3, 4), (5, 28, 1)] {
            let mut expected = 0.0;
            for (c, ky, kx) in (0..in_c * 9).map(|i| (i / 9, i / 3 % 3, i % 3)) {
                let (sy, sx) = ((y + ky).wrapping_sub(1), (column + kx).wrapping_sub(1));
                if sy < h && sx < w {
                    expected +=
                        x.data[(c * h + sy) * w + sx] * weight[((o * in_c + c) * 3 + ky) * 3 + kx];
                }
            }
            let got = fast.data[(o * h + y) * w + column];
            assert!(
                (got - expected).abs() < 1e-4,
                "{o} {y} {column}: {got} {expected}"
            );
        }
    }
}
