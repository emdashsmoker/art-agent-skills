//! 4비트로 양자화된 가중치의 행렬 곱.
//!
//! 가중치는 4비트 그대로 두고 입력을 8비트 정수로 바꿔 정수 명령으로 곱한다.
//! 32비트 실수로 풀어 계산할 때보다 메모리를 적게 읽고 명령 하나가 처리하는 값이 많다.

use half::f16;
use rayon::prelude::*;

use crate::nn::SharedOutput;

#[cfg(target_arch = "x86_64")]
mod tiles;

/// 배율 하나를 함께 쓰는 열의 수. GGUF의 4비트 형식과 같다
pub const BLOCK: usize = 32;
/// 한 묶음으로 엮어 동시에 계산하는 출력 행의 수
const PANEL: usize = 16;
/// 정수 곱 명령이 한 번에 더하는 이웃한 열의 수
const GROUP: usize = 4;
/// 묶음 하나에서 열 블록 하나가 차지하는 바이트 수
const PANEL_BLOCK_BYTES: usize = PANEL * BLOCK / 2;
/// 작업 하나가 처리하는 입력 행과 묶음의 수. 입력이 CPU 캐시에 머무는 크기
const TASK_ROWS: usize = 48;
const TASK_PANELS: usize = 8;

/// 열 블록 하나: 정수 `levels`에 대해 가중치는 `scale * level + offset`
pub struct Block {
    pub levels: [u8; BLOCK],
    pub scale: f32,
    pub offset: f32,
}

/// 정수 하나를 표현하는 비트 수
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bits {
    Four,
    Eight,
}

pub struct PackedMatrix {
    rows: usize,
    columns: usize,
    /// 8비트 값은 위 4비트와 아래 4비트를 별도의 층으로 나눠 같은 명령으로 계산한다
    layers: Vec<Layer>,
}

/// 출력 행 16개를 엮은 4비트 가중치
struct Layer {
    levels: Vec<u8>,
    scales: Vec<f16>,
    offsets: Vec<f16>,
}

/// 8비트로 바꾼 입력 행렬
struct Input {
    values: Vec<i8>,
    /// 행과 열 블록마다의 배율과 값의 합계
    scales: Vec<f32>,
    sums: Vec<f32>,
    blocks: usize,
}

impl Block {
    /// 실수 값을 비트 수에 맞는 단계로 나눈다
    pub fn from_values(values: &[f32; BLOCK], bits: Bits) -> Self {
        let last_level = match bits {
            Bits::Four => 15.0,
            Bits::Eight => 255.0,
        };
        let low = values.iter().copied().fold(f32::INFINITY, f32::min);
        let high = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let scale = (high - low) / last_level;
        let level = |v: f32| {
            if scale > 0.0 {
                ((v - low) / scale + 0.5) as u8
            } else {
                0
            }
        };
        Self {
            levels: values.map(level),
            scale,
            offset: low,
        }
    }

    pub fn values(&self) -> [f32; BLOCK] {
        self.levels
            .map(|level| level as f32 * self.scale + self.offset)
    }

    fn upper(mut self) -> Self {
        self.levels.iter_mut().for_each(|level| *level >>= 4);
        Self {
            scale: self.scale * 16.0,
            ..self
        }
    }

    fn lower(mut self) -> Self {
        self.levels.iter_mut().for_each(|level| *level &= 15);
        Self {
            offset: 0.0,
            ..self
        }
    }
}

impl PackedMatrix {
    /// `block(행, 열 블록)`으로 원래 가중치를 읽는다
    pub fn new(
        rows: usize,
        columns: usize,
        bits: Bits,
        block: impl Fn(usize, usize) -> Block + Sync,
    ) -> Self {
        let layers = match bits {
            Bits::Four => vec![Layer::new(rows, columns, block)],
            Bits::Eight => vec![
                Layer::new(rows, columns, |row, index| block(row, index).upper()),
                Layer::new(rows, columns, |row, index| block(row, index).lower()),
            ],
        };
        Self {
            rows,
            columns,
            layers,
        }
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn columns(&self) -> usize {
        self.columns
    }

    /// `x`의 각 행에 가중치를 곱한다. 결과의 한 행은 출력 행 수만큼의 값
    pub fn multiply(&self, x: &[f32]) -> Vec<f32> {
        let count = x.len() / self.columns;
        let input = Input::new(x, self.columns);
        let mut out = vec![0.0f32; count * self.rows];
        let output = SharedOutput::new(&mut out);
        let kernel = Kernel::available().pop().unwrap_or(Kernel::Portable);
        let panels = self.rows.div_ceil(PANEL);
        let (row_tasks, panel_tasks) = (count.div_ceil(TASK_ROWS), panels.div_ceil(TASK_PANELS));
        (0..row_tasks * panel_tasks)
            .into_par_iter()
            .for_each(|task| {
                let _session = kernel.prepare();
                let (row_task, panel_task) = (task / panel_tasks, task % panel_tasks);
                let rows = row_task * TASK_ROWS..((row_task + 1) * TASK_ROWS).min(count);
                for panel in panel_task * TASK_PANELS..((panel_task + 1) * TASK_PANELS).min(panels)
                {
                    let (first, width) = (panel * PANEL, PANEL.min(self.rows - panel * PANEL));
                    let layers = self
                        .layers
                        .iter()
                        .map(|layer| layer.panel(panel, input.blocks));
                    let layers: Vec<Panel> = layers.collect();
                    let mut row = rows.start;
                    while row < rows.end {
                        let mut results = [[0.0; PANEL]; MAX_ROWS];
                        for layer in &layers {
                            kernel.run(layer, &input, row, rows.end - row, &mut results);
                        }
                        for result in results.iter().take(rows.end - row) {
                            // 작업마다 서로 겹치지 않는 행과 열에 쓴다
                            unsafe { output.write(row * self.rows + first, &result[..width]) };
                            row += 1;
                        }
                    }
                }
            });
        out
    }
}

impl Layer {
    /// 가중치를 계산 순서에 맞게 다시 늘어놓는다
    fn new(rows: usize, columns: usize, block: impl Fn(usize, usize) -> Block + Sync) -> Self {
        let blocks = columns / BLOCK;
        let panels = rows.div_ceil(PANEL);
        let mut levels = vec![0u8; panels * blocks * PANEL_BLOCK_BYTES];
        let mut scales = vec![f16::ZERO; panels * blocks * PANEL];
        let mut offsets = scales.clone();
        levels
            .par_chunks_mut(blocks * PANEL_BLOCK_BYTES)
            .zip(scales.par_chunks_mut(blocks * PANEL))
            .zip(offsets.par_chunks_mut(blocks * PANEL))
            .enumerate()
            .for_each(|(panel, ((levels, scales), offsets))| {
                for lane in 0..PANEL.min(rows - panel * PANEL) {
                    for index in 0..blocks {
                        let source = block(panel * PANEL + lane, index);
                        scales[index * PANEL + lane] = f16::from_f32(source.scale);
                        offsets[index * PANEL + lane] = f16::from_f32(source.offset);
                        let target = &mut levels[index * PANEL_BLOCK_BYTES..][..PANEL_BLOCK_BYTES];
                        // 앞쪽 16개 열은 아래 4비트, 뒤쪽 16개 열은 위 4비트에 둔다
                        let (front, back) = source.levels.split_at(BLOCK / 2);
                        let joined: [u8; BLOCK / 2] =
                            std::array::from_fn(|i| front[i] | back[i] << 4);
                        for (line, group) in joined.as_chunks::<GROUP>().0.iter().enumerate() {
                            target[(line * PANEL + lane) * GROUP..][..GROUP].copy_from_slice(group);
                        }
                    }
                }
            });
        Self {
            levels,
            scales,
            offsets,
        }
    }

    fn panel(&self, index: usize, blocks: usize) -> Panel<'_> {
        let (bytes, lanes) = (blocks * PANEL_BLOCK_BYTES, blocks * PANEL);
        Panel {
            levels: &self.levels[index * bytes..][..bytes],
            scales: &self.scales[index * lanes..][..lanes],
            offsets: &self.offsets[index * lanes..][..lanes],
        }
    }
}

struct Panel<'a> {
    levels: &'a [u8],
    scales: &'a [f16],
    offsets: &'a [f16],
}

impl Input {
    fn new(x: &[f32], columns: usize) -> Self {
        let blocks = columns / BLOCK;
        let count = x.len() / columns;
        let mut values = vec![0i8; x.len()];
        let mut scales = vec![0.0; count * blocks];
        let mut sums = scales.clone();
        values
            .par_chunks_mut(columns)
            .zip(x.par_chunks(columns))
            .zip(
                scales
                    .par_chunks_mut(blocks)
                    .zip(sums.par_chunks_mut(blocks)),
            )
            .for_each(|((values, x), (scales, sums))| quantize_row(x, values, scales, sums));
        Self {
            values,
            scales,
            sums,
            blocks,
        }
    }
}

vectorized! {
    /// 블록마다 가장 큰 값이 127이 되도록 맞춘다
    pub fn quantize_row(x: &[f32], values: &mut [i8], scales: &mut [f32], sums: &mut [f32]) {
        const LIMIT: f32 = 127.0;
        /// 더한 뒤 비트의 아랫부분이 반올림한 정수가 되게 하는 값
        const ROUNDING: f32 = 12_582_912.0;
        for (((x, values), scale), sum) in
            x.as_chunks::<BLOCK>().0.iter().zip(values.as_chunks_mut::<BLOCK>().0).zip(scales).zip(sums)
        {
            let mut largest = 0.0f32;
            for v in x {
                largest = if v.abs() > largest { v.abs() } else { largest };
            }
            let inverse = if largest > 0.0 { LIMIT / largest } else { 0.0 };
            let mut total = 0i32;
            for (value, v) in values.iter_mut().zip(x) {
                let rounded = (v * inverse + ROUNDING).to_bits().wrapping_sub(ROUNDING.to_bits()) as i32;
                *value = rounded as i8;
                total += rounded;
            }
            *scale = largest / LIMIT;
            *sum = total as f32;
        }
    }
}

/// 한 번에 계산하는 입력 행의 최댓값
const MAX_ROWS: usize = 16;
/// AVX-512와 NEON이 레지스터에 담아 함께 계산하는 입력 행의 수
const VECTOR_ROWS: usize = 4;

#[cfg(target_arch = "x86_64")]
use tiles::Session;
#[cfg(not(target_arch = "x86_64"))]
struct Session;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kernel {
    Portable,
    #[cfg(target_arch = "x86_64")]
    Avx2,
    /// AVX-512가 없는 데스크톱과 노트북 CPU의 정수 곱 명령
    #[cfg(target_arch = "x86_64")]
    AvxVnni,
    #[cfg(target_arch = "x86_64")]
    Avx512,
    #[cfg(target_arch = "x86_64")]
    Amx,
    #[cfg(target_arch = "aarch64")]
    Neon,
}

impl Kernel {
    /// 이 CPU에서 쓸 수 있는 방식을 느린 것부터 나열한다
    fn available() -> Vec<Self> {
        #[allow(unused_mut)]
        let mut kernels = vec![Kernel::Portable];
        #[cfg(target_arch = "x86_64")]
        {
            let basic = is_x86_feature_detected!("avx2")
                && is_x86_feature_detected!("fma")
                && is_x86_feature_detected!("f16c");
            let wide = is_x86_feature_detected!("avx512vnni")
                && is_x86_feature_detected!("avx512bw")
                && is_x86_feature_detected!("avx512vl");
            let choices = [
                (Kernel::Avx2, basic),
                (
                    Kernel::AvxVnni,
                    basic && is_x86_feature_detected!("avxvnni"),
                ),
                (Kernel::Avx512, basic && wide),
                (
                    Kernel::Amx,
                    basic && wide && crate::amx::has_integer_tiles(),
                ),
            ];
            kernels.extend(
                choices
                    .into_iter()
                    .filter(|(_, supported)| *supported)
                    .map(|(kernel, _)| kernel),
            );
        }
        #[cfg(target_arch = "aarch64")]
        if std::arch::is_aarch64_feature_detected!("dotprod") {
            kernels.push(Kernel::Neon);
        }
        kernels
    }

    /// 작업 하나를 계산하는 동안 이 스레드에서 필요한 준비를 해 둔다
    fn prepare(self) -> Option<Session> {
        #[cfg(target_arch = "x86_64")]
        if self == Kernel::Amx {
            return Some(unsafe { Session::new() });
        }
        None
    }

    /// `row`부터 `remaining`개 가운데 최대 16개 입력 행과 묶음 하나를 곱해 `out`에 더한다
    fn run(
        self,
        panel: &Panel,
        input: &Input,
        row: usize,
        remaining: usize,
        out: &mut [[f32; PANEL]; MAX_ROWS],
    ) {
        let rows = remaining.min(MAX_ROWS);
        let mut start = 0;
        // 명령 집합 지원은 available에서 확인했고 슬라이스 길이는 묶음과 입력을 만들 때 정해짐
        while start < rows {
            let (row, out) = (row + start, &mut out[start..]);
            start += match (self, rows - start) {
                (Kernel::Portable, _) => {
                    portable(panel, input, row, &mut out[0]);
                    1
                }
                #[cfg(target_arch = "x86_64")]
                (Kernel::Amx, tiles::ROWS) => {
                    unsafe { tiles::product(panel, input, row, out) };
                    tiles::ROWS
                }
                #[cfg(target_arch = "x86_64")]
                (Kernel::Avx512 | Kernel::Amx, VECTOR_ROWS..) => {
                    unsafe { x86::avx512::<VECTOR_ROWS>(panel, input, row, out) };
                    VECTOR_ROWS
                }
                #[cfg(target_arch = "x86_64")]
                (Kernel::Avx512 | Kernel::Amx, _) => {
                    unsafe { x86::avx512::<1>(panel, input, row, out) };
                    1
                }
                #[cfg(target_arch = "x86_64")]
                (Kernel::Avx2, 1) => {
                    unsafe { x86::avx2::<1>(panel, input, row, out) };
                    1
                }
                #[cfg(target_arch = "x86_64")]
                (Kernel::Avx2, _) => {
                    unsafe { x86::avx2::<2>(panel, input, row, out) };
                    2
                }
                #[cfg(target_arch = "x86_64")]
                (Kernel::AvxVnni, VECTOR_ROWS..) => {
                    unsafe { x86::avx_vnni::<VECTOR_ROWS>(panel, input, row, out) };
                    VECTOR_ROWS
                }
                #[cfg(target_arch = "x86_64")]
                (Kernel::AvxVnni, _) => {
                    unsafe { x86::avx_vnni::<1>(panel, input, row, out) };
                    1
                }
                #[cfg(target_arch = "aarch64")]
                (Kernel::Neon, VECTOR_ROWS..) => {
                    unsafe { arm::neon::<VECTOR_ROWS>(panel, input, row, out) };
                    VECTOR_ROWS
                }
                #[cfg(target_arch = "aarch64")]
                (Kernel::Neon, _) => {
                    unsafe { arm::neon::<1>(panel, input, row, out) };
                    1
                }
            };
        }
    }
}

fn portable(panel: &Panel, input: &Input, row: usize, out: &mut [f32; PANEL]) {
    let values = &input.values[row * input.blocks * BLOCK..];
    for block in 0..input.blocks {
        let levels = &panel.levels[block * PANEL_BLOCK_BYTES..];
        let (scale, sum) = (
            input.scales[row * input.blocks + block],
            input.sums[row * input.blocks + block],
        );
        for (lane, out) in out.iter_mut().enumerate() {
            let mut total = 0i32;
            for column in 0..BLOCK {
                let (group, position) = (column / GROUP, column % GROUP);
                let byte = levels[((group % GROUP) * PANEL + lane) * GROUP + position];
                let level = byte >> (group / GROUP * 4) & 15;
                total += level as i32 * values[block * BLOCK + column] as i32;
            }
            let index = block * PANEL + lane;
            *out += scale
                * (panel.scales[index].to_f32() * total as f32
                    + panel.offsets[index].to_f32() * sum);
        }
    }
}

#[cfg(target_arch = "x86_64")]
mod x86 {
    use std::arch::x86_64::*;

    use super::{BLOCK, GROUP, Input, PANEL, PANEL_BLOCK_BYTES, Panel};

    /// 입력에서 이웃한 4개 값을 한 번에 읽는다
    #[inline(always)]
    unsafe fn group(values: *const i8, index: usize) -> i32 {
        unsafe { values.add(index * GROUP).cast::<i32>().read_unaligned() }
    }

    #[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,f16c")]
    pub unsafe fn avx512<const ROWS: usize>(
        panel: &Panel,
        input: &Input,
        row: usize,
        out: &mut [[f32; PANEL]],
    ) {
        let mask = _mm512_set1_epi8(15);
        let mut totals = [_mm512_setzero_ps(); ROWS];
        for block in 0..input.blocks {
            unsafe {
                let levels = panel.levels.as_ptr().add(block * PANEL_BLOCK_BYTES);
                let mut sums = [_mm512_setzero_si512(); ROWS];
                for line in 0..GROUP {
                    let bytes = _mm512_loadu_si512(levels.add(line * 64).cast());
                    let low = _mm512_and_si512(bytes, mask);
                    let high = _mm512_and_si512(_mm512_srli_epi16::<4>(bytes), mask);
                    for (i, sum) in sums.iter_mut().enumerate() {
                        let values = input
                            .values
                            .as_ptr()
                            .add(((row + i) * input.blocks + block) * BLOCK);
                        *sum =
                            _mm512_dpbusd_epi32(*sum, low, _mm512_set1_epi32(group(values, line)));
                        *sum = _mm512_dpbusd_epi32(
                            *sum,
                            high,
                            _mm512_set1_epi32(group(values, line + GROUP)),
                        );
                    }
                }
                let scale = _mm512_cvtph_ps(_mm256_loadu_si256(
                    panel.scales.as_ptr().add(block * PANEL).cast(),
                ));
                let offset = _mm512_cvtph_ps(_mm256_loadu_si256(
                    panel.offsets.as_ptr().add(block * PANEL).cast(),
                ));
                for (i, (total, sum)) in totals.iter_mut().zip(sums).enumerate() {
                    let index = (row + i) * input.blocks + block;
                    let shift =
                        _mm512_mul_ps(offset, _mm512_set1_ps(*input.sums.get_unchecked(index)));
                    let value = _mm512_fmadd_ps(scale, _mm512_cvtepi32_ps(sum), shift);
                    *total = _mm512_fmadd_ps(
                        value,
                        _mm512_set1_ps(*input.scales.get_unchecked(index)),
                        *total,
                    );
                }
            }
        }
        for (out, total) in out.iter_mut().zip(totals) {
            unsafe {
                _mm512_storeu_ps(
                    out.as_mut_ptr(),
                    _mm512_add_ps(total, _mm512_loadu_ps(out.as_ptr())),
                )
            };
        }
    }

    /// 묶음을 8행씩 둘로 나눠 계산한다
    #[target_feature(enable = "avx2,fma,f16c")]
    pub unsafe fn avx2<const ROWS: usize>(
        panel: &Panel,
        input: &Input,
        row: usize,
        out: &mut [[f32; PANEL]],
    ) {
        const HALF: usize = PANEL / 2;
        unsafe {
            let (mask, ones) = (_mm256_set1_epi8(15), _mm256_set1_epi16(1));
            for half in 0..2 {
                let mut totals = [_mm256_setzero_ps(); ROWS];
                for block in 0..input.blocks {
                    let levels = panel
                        .levels
                        .as_ptr()
                        .add(block * PANEL_BLOCK_BYTES + half * 32);
                    // 가장 큰 합이 15 * 127 * 2 * 8로 16비트 범위 안이라 블록이 끝날 때 한 번만 넓힌다
                    let mut sums = [_mm256_setzero_si256(); ROWS];
                    for line in 0..GROUP {
                        let bytes = _mm256_loadu_si256(levels.add(line * 64).cast());
                        let low = _mm256_and_si256(bytes, mask);
                        let high = _mm256_and_si256(_mm256_srli_epi16::<4>(bytes), mask);
                        for (i, sum) in sums.iter_mut().enumerate() {
                            let values = input
                                .values
                                .as_ptr()
                                .add(((row + i) * input.blocks + block) * BLOCK);
                            let first =
                                _mm256_maddubs_epi16(low, _mm256_set1_epi32(group(values, line)));
                            let second = _mm256_maddubs_epi16(
                                high,
                                _mm256_set1_epi32(group(values, line + GROUP)),
                            );
                            *sum = _mm256_add_epi16(*sum, _mm256_add_epi16(first, second));
                        }
                    }
                    let lane = block * PANEL + half * HALF;
                    let scale =
                        _mm256_cvtph_ps(_mm_loadu_si128(panel.scales.as_ptr().add(lane).cast()));
                    let offset =
                        _mm256_cvtph_ps(_mm_loadu_si128(panel.offsets.as_ptr().add(lane).cast()));
                    for (i, (total, sum)) in totals.iter_mut().zip(sums).enumerate() {
                        let index = (row + i) * input.blocks + block;
                        let shift =
                            _mm256_mul_ps(offset, _mm256_set1_ps(*input.sums.get_unchecked(index)));
                        let value = _mm256_fmadd_ps(
                            scale,
                            _mm256_cvtepi32_ps(_mm256_madd_epi16(sum, ones)),
                            shift,
                        );
                        *total = _mm256_fmadd_ps(
                            value,
                            _mm256_set1_ps(*input.scales.get_unchecked(index)),
                            *total,
                        );
                    }
                }
                for (out, total) in out.iter_mut().zip(totals) {
                    let target = out.as_mut_ptr().add(half * HALF);
                    _mm256_storeu_ps(target, _mm256_add_ps(total, _mm256_loadu_ps(target)));
                }
            }
        }
    }

    /// AVX2와 같은 순서로 계산하되 곱과 합을 명령 하나로 처리해 더 많은 입력 행을 함께 다룬다
    #[target_feature(enable = "avx2,fma,f16c,avxvnni")]
    pub unsafe fn avx_vnni<const ROWS: usize>(
        panel: &Panel,
        input: &Input,
        row: usize,
        out: &mut [[f32; PANEL]],
    ) {
        const HALF: usize = PANEL / 2;
        unsafe {
            let mask = _mm256_set1_epi8(15);
            for half in 0..2 {
                let mut totals = [_mm256_setzero_ps(); ROWS];
                for block in 0..input.blocks {
                    let levels = panel
                        .levels
                        .as_ptr()
                        .add(block * PANEL_BLOCK_BYTES + half * 32);
                    let mut sums = [_mm256_setzero_si256(); ROWS];
                    for line in 0..GROUP {
                        let bytes = _mm256_loadu_si256(levels.add(line * 64).cast());
                        let low = _mm256_and_si256(bytes, mask);
                        let high = _mm256_and_si256(_mm256_srli_epi16::<4>(bytes), mask);
                        for (i, sum) in sums.iter_mut().enumerate() {
                            let values = input
                                .values
                                .as_ptr()
                                .add(((row + i) * input.blocks + block) * BLOCK);
                            for (levels, index) in [(low, line), (high, line + GROUP)] {
                                let values = _mm256_set1_epi32(group(values, index));
                                *sum = _mm256_dpbusd_avx_epi32(*sum, levels, values);
                            }
                        }
                    }
                    let lane = block * PANEL + half * HALF;
                    let scale =
                        _mm256_cvtph_ps(_mm_loadu_si128(panel.scales.as_ptr().add(lane).cast()));
                    let offset =
                        _mm256_cvtph_ps(_mm_loadu_si128(panel.offsets.as_ptr().add(lane).cast()));
                    for (i, (total, sum)) in totals.iter_mut().zip(sums).enumerate() {
                        let index = (row + i) * input.blocks + block;
                        let shift =
                            _mm256_mul_ps(offset, _mm256_set1_ps(*input.sums.get_unchecked(index)));
                        let value = _mm256_fmadd_ps(scale, _mm256_cvtepi32_ps(sum), shift);
                        *total = _mm256_fmadd_ps(
                            value,
                            _mm256_set1_ps(*input.scales.get_unchecked(index)),
                            *total,
                        );
                    }
                }
                for (out, total) in out.iter_mut().zip(totals) {
                    let target = out.as_mut_ptr().add(half * HALF);
                    _mm256_storeu_ps(target, _mm256_add_ps(total, _mm256_loadu_ps(target)));
                }
            }
        }
    }
}

#[cfg(target_arch = "aarch64")]
mod arm {
    use std::arch::aarch64::*;
    use std::arch::asm;

    use half::f16;

    use super::{BLOCK, GROUP, Input, PANEL, PANEL_BLOCK_BYTES, Panel};

    /// 레지스터당 출력 행 수와 패널당 레지스터 수
    const LANES: usize = 4;
    const PARTS: usize = PANEL / LANES;

    /// 이웃한 열 4개의 곱을 출력 행마다 더한다. 표준 라이브러리의 대응 함수는 `rust-version`보다 높은 Rust가 필요하다
    #[inline]
    #[target_feature(enable = "neon,dotprod")]
    fn add_dot(mut sums: int32x4_t, levels: uint8x16_t, values: int8x16_t) -> int32x4_t {
        unsafe {
            asm!(
                "sdot {sums:v}.4s, {levels:v}.16b, {values:v}.16b",
                sums = inout(vreg) sums,
                levels = in(vreg) levels,
                values = in(vreg) values,
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        sums
    }

    /// 16비트 부동소수점을 32비트로 확장한다. 표준 라이브러리의 대응 함수는 `rust-version`보다 높은 Rust가 필요하다
    #[inline]
    #[target_feature(enable = "neon")]
    unsafe fn widen(values: *const f16) -> float32x4_t {
        let wide: float32x4_t;
        unsafe {
            asm!(
                "fcvtl {wide:v}.4s, {narrow:v}.4h",
                wide = lateout(vreg) wide,
                narrow = in(vreg) vld1_u16(values.cast()),
                options(pure, nomem, nostack, preserves_flags),
            );
        }
        wide
    }

    /// 패널 전체를 한 번에 계산한다. 덧셈 명령은 앞 결과를 기다리므로 동시에 계산하는 합이 많을수록 대기 시간이 감소한다
    #[target_feature(enable = "neon,dotprod")]
    pub unsafe fn neon<const ROWS: usize>(
        panel: &Panel,
        input: &Input,
        row: usize,
        out: &mut [[f32; PANEL]],
    ) {
        let mask = vdupq_n_u8(15);
        let mut totals = [[vdupq_n_f32(0.0); PARTS]; ROWS];
        for block in 0..input.blocks {
            unsafe {
                let levels = panel.levels.as_ptr().add(block * PANEL_BLOCK_BYTES);
                // 이웃한 입력 값 4개를 읽어 레지스터 전체에 반복한다
                let group = |i: usize, index: usize| {
                    let start = ((row + i) * input.blocks + block) * BLOCK + index * GROUP;
                    let values = input.values.as_ptr().add(start).cast::<i32>();
                    vreinterpretq_s8_s32(vdupq_n_s32(values.read_unaligned()))
                };
                let mut sums = [[vdupq_n_s32(0); PARTS]; ROWS];
                for line in 0..GROUP {
                    let bytes: [uint8x16_t; PARTS] = std::array::from_fn(|part| {
                        vld1q_u8(levels.add((line * PARTS + part) * LANES * GROUP))
                    });
                    let low = bytes.map(|bytes| vandq_u8(bytes, mask));
                    let high = bytes.map(|bytes| vshrq_n_u8::<4>(bytes));
                    for (levels, index) in [(low, line), (high, line + GROUP)] {
                        for (i, sums) in sums.iter_mut().enumerate() {
                            let values = group(i, index);
                            for (sum, levels) in sums.iter_mut().zip(levels) {
                                *sum = add_dot(*sum, levels, values);
                            }
                        }
                    }
                }
                for part in 0..PARTS {
                    let lane = block * PANEL + part * LANES;
                    let scale = widen(panel.scales.as_ptr().add(lane));
                    let offset = widen(panel.offsets.as_ptr().add(lane));
                    for (i, (totals, sums)) in totals.iter_mut().zip(&sums).enumerate() {
                        let index = (row + i) * input.blocks + block;
                        let shift = vmulq_n_f32(offset, *input.sums.get_unchecked(index));
                        let value = vfmaq_f32(shift, scale, vcvtq_f32_s32(sums[part]));
                        totals[part] =
                            vfmaq_n_f32(totals[part], value, *input.scales.get_unchecked(index));
                    }
                }
            }
        }
        for (out, totals) in out.iter_mut().zip(totals) {
            for (out, total) in out.as_chunks_mut::<LANES>().0.iter_mut().zip(totals) {
                unsafe { vst1q_f32(out.as_mut_ptr(), vaddq_f32(total, vld1q_f32(out.as_ptr()))) };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(rows: usize, columns: usize, bits: Bits) -> (PackedMatrix, Vec<f32>) {
        let count = if bits == Bits::Four { 16 } else { 256 };
        let block = |row: usize, index: usize| Block {
            levels: std::array::from_fn(|i| ((row * 31 + index * 17 + i * 7) % count) as u8),
            scale: 0.16 / count as f32 * (1 + (row + index) % 5) as f32,
            offset: -0.06 - 0.01 * (row % 3) as f32,
        };
        let dense = (0..rows)
            .flat_map(|row| (0..columns / BLOCK).flat_map(move |index| block(row, index).values()));
        (
            PackedMatrix::new(rows, columns, bits, block),
            dense.collect(),
        )
    }

    #[test]
    fn every_kernel_matches_dense_product() {
        let (rows, columns, count) = (40, 416, 23);
        let x: Vec<f32> = (0..count * columns)
            .map(|i| ((i * 37 % 101) as f32 / 50.0 - 1.0) * 1.7)
            .collect();
        let input = Input::new(&x, columns);
        let kernels = Kernel::available();
        for (bits, kernel) in [Bits::Four, Bits::Eight]
            .into_iter()
            .flat_map(|bits| kernels.iter().map(move |k| (bits, *k)))
        {
            let (matrix, dense) = sample(rows, columns, bits);
            let _session = kernel.prepare();
            for (row, panel) in
                (0..count).flat_map(|row| (0..rows.div_ceil(PANEL)).map(move |panel| (row, panel)))
            {
                let mut results = [[0.0; PANEL]; MAX_ROWS];
                for layer in &matrix.layers {
                    kernel.run(
                        &layer.panel(panel, input.blocks),
                        &input,
                        row,
                        count - row,
                        &mut results,
                    );
                }
                for lane in 0..PANEL.min(rows - panel * PANEL) {
                    let weights = &dense[(panel * PANEL + lane) * columns..][..columns];
                    let expected: f32 = weights
                        .iter()
                        .zip(&x[row * columns..])
                        .map(|(w, x)| w * x)
                        .sum();
                    assert!(
                        (results[0][lane] - expected).abs() < 0.2,
                        "{} {expected}",
                        results[0][lane]
                    );
                }
            }
        }
    }

    /// 타일의 합은 정수라서 AVX-512와 모든 비트가 같다
    #[cfg(target_arch = "x86_64")]
    #[test]
    fn tiles_match_avx512_exactly() {
        if !Kernel::available().contains(&Kernel::Amx) {
            return;
        }
        let (rows, columns) = (48, 352);
        let x: Vec<f32> = (0..MAX_ROWS * columns)
            .map(|i| ((i * 29 % 113) as f32 / 56.0 - 1.0) * 2.3)
            .collect();
        let input = Input::new(&x, columns);
        for bits in [Bits::Four, Bits::Eight] {
            let (matrix, _) = sample(rows, columns, bits);
            for (layer, panel) in matrix
                .layers
                .iter()
                .flat_map(|l| (0..3).map(move |p| (l, p)))
            {
                let run = |kernel: Kernel| {
                    let _session = kernel.prepare();
                    let mut results = [[0.0; PANEL]; MAX_ROWS];
                    kernel.run(
                        &layer.panel(panel, input.blocks),
                        &input,
                        0,
                        MAX_ROWS,
                        &mut results,
                    );
                    results.map(|row| row.map(f32::to_bits))
                };
                assert_eq!(run(Kernel::Avx512), run(Kernel::Amx));
            }
        }
    }

    #[test]
    fn product_fills_every_row_and_column() {
        let (rows, columns, count) = (40, 96, 101);
        let (matrix, dense) = sample(rows, columns, Bits::Eight);
        let x: Vec<f32> = (0..count * columns)
            .map(|i| (i * 53 % 97) as f32 / 48.0 - 1.0)
            .collect();
        let out = matrix.multiply(&x);
        for (i, value) in out.iter().enumerate() {
            let (row, column) = (i / rows, i % rows);
            let weights = &dense[column * columns..][..columns];
            let expected: f32 = weights
                .iter()
                .zip(&x[row * columns..])
                .map(|(w, x)| w * x)
                .sum();
            assert!((value - expected).abs() < 0.05, "{value} {expected}");
        }
    }

    #[test]
    fn values_survive_requantization() {
        let values: [f32; BLOCK] = std::array::from_fn(|i| (i as f32 * 0.7).sin() * 0.2);
        for (value, original) in Block::from_values(&values, Bits::Eight)
            .values()
            .into_iter()
            .zip(values)
        {
            assert!((value - original).abs() < 0.001, "{value} {original}");
        }
    }
}
