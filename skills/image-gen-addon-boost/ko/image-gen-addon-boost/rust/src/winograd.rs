//! 3x3 합성곱의 곱셈 횟수를 4분의 1로 줄이는 위노그라드 변환(F(4x4, 3x3)).
//!
//! 출력을 4x4 타일로 나누고 타일마다 입력 6x6 화소를 36개 성분으로 바꾼다.
//! 성분별 행렬 곱을 계산한 뒤 결과를 4x4 화소로 되돌린다.

use rayon::prelude::*;

use crate::nn::{Map, SharedOutput};

const OUT: usize = 4;
const IN: usize = 6;
const KERNEL: usize = 3;
const PARTS: usize = IN * IN;
/// 스레드 하나가 한 번에 처리하는 타일 수. 변환 결과가 CPU 캐시에 머무는 크기
const TILES_PER_TASK: usize = 48;

/// 벡터 명령 하나로 계산할 만큼의 값을 묶는다. 묶음이 이 길이로 고정되어야 컴파일러가 벡터 명령을 쓴다
const LANES: usize = 16;

/// 한 방향 변환을 `n`개 값에 나란히 적용한다. 위치는 (첫 값, 다음 값까지의 간격)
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
        let line = lines.next().expect("변환 결과를 담을 자리");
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
    /// 6x6 입력을 36개 성분으로 바꾼다. 성분은 `out`에 `stride` 간격으로 놓인다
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
    /// `stride` 간격으로 놓인 36개 성분을 4x4 화소로 되돌린다
    pub fn transform_output(parts: &[f32], stride: usize, scratch: &mut [f32], out: &mut [f32], n: usize) {
        for i in 0..IN {
            transform((parts, (i * stride, IN * stride)), (scratch, (i * n, IN * n)), n, output_line);
        }
        for i in 0..OUT {
            transform((scratch, (i * IN * n, n)), (out, (i * OUT * n, n)), n, output_line);
        }
    }
}

/// 성분, 출력 채널, 입력 채널 순서로 늘어놓은 커널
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
                    // 출력 채널마다 서로 겹치지 않는 행에 쓴다
                    unsafe { output.write((part * out_c + o) * in_c, values) };
                }
            },
        );
    parts
}

/// 커널 3x3, 간격 1, 채움 1의 합성곱. `shape`는 (출력 채널, 입력 채널, 3, 3)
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
                    // 세 행렬 모두 성분 하나에 해당하는 구간 안에서만 읽고 쓴다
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
                            // 타일마다 서로 겹치지 않는 화소에 쓴다
                            unsafe { output.write(start, &row[..row.len().min(x.w - run.left)]) };
                        }
                    }
                }
            },
        );
    Map::new(out_c, x.h, x.w, data)
}

struct Buffers {
    /// 한 줄로 이어진 타일의 화소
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

/// 한 줄에 나란히 놓인 타일들. 화소가 이어져 있어 줄 단위로 읽고 쓸 수 있다
#[derive(Clone, Copy)]
struct Run {
    /// 왼쪽 위 타일이 출력 이미지에서 시작하는 위치
    top: usize,
    left: usize,
    /// 작업 안에서 첫 타일의 번호
    first: usize,
    length: usize,
    /// 작업의 전체 타일 수. 같은 성분의 값이 이만큼 이어진다
    tiles: usize,
}

impl Run {
    /// `start`번째부터 `tiles`개 타일을 줄 단위로 나눈다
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

    /// 타일이 보는 6x6 입력을 성분별로 모은다. 이미지 밖은 0
    fn gather(self, plane: &[f32], (h, w): (usize, usize), line: &mut [f32], patch: &mut [f32]) {
        let line = &mut line[..self.length * OUT + IN - OUT];
        for i in 0..IN {
            line.fill(0.0);
            // 채움이 1이므로 입력은 타일보다 한 화소 위와 왼쪽에서 시작함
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
    /// 이어진 화소 줄을 타일 안의 위치별로 나눈다. `tiles`는 위치 사이의 간격
    pub fn split_line(line: &[f32], out: &mut [f32], first: usize, tiles: usize) {
        let groups = line[..line.len() + OUT - IN].as_chunks::<OUT>().0;
        let length = groups.len();
        for j in 0..OUT {
            for (value, group) in out[j * tiles + first..][..length].iter_mut().zip(groups) {
                *value = group[j];
            }
        }
        // 다섯째와 여섯째 값은 바로 다음 타일의 첫째와 둘째 값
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
    /// 타일 안의 위치별로 모인 값을 이어진 화소 줄로 되돌린다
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
