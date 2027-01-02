//! AMX 타일 명령으로 구현한 계산. 안정판 Rust에는 AMX 내장 함수가 없어 명령을 어셈블리로 적는다.

use std::alloc::{Layout, alloc_zeroed, dealloc, handle_alloc_error};
use std::arch::asm;
use std::arch::x86_64::*;
use std::cell::{Cell, RefCell};
use std::ops::{Deref, DerefMut};
use std::ptr::NonNull;
use std::sync::OnceLock;

use rayon::prelude::*;

use super::Matrix;
use crate::nn::Map;

/// 타일 하나의 행 수와 출력 열 수
const BLOCK: usize = 16;
/// 타일 한 행에 들어가는 안쪽 값의 수
const INNER: usize = 32;
/// 타일 한 행의 바이트 수
const ROW_BYTES: usize = INNER * size_of::<u16>();
/// 스레드 하나가 맡는 출력 행의 단위. 타일 두 개 높이
const TASK_ROWS: usize = 2 * BLOCK;

/// CPU와 운영체제가 AMX bfloat16 계산을 허용하는지 여부
pub fn is_supported() -> bool {
    static SUPPORTED: OnceLock<bool> = OnceLock::new();
    *SUPPORTED.get_or_init(|| cpu_has_amx() && request_permission())
}

/// 4비트 행렬 곱에 쓰는 정수 명령까지 허용하는지 여부
pub fn has_integer_tiles() -> bool {
    const AMX_INT8: u32 = 1 << 25;
    #[allow(unused_unsafe)]
    let features = unsafe { __cpuid_count(7, 0) };
    is_supported() && features.edx & AMX_INT8 != 0
}

// CPU 정보를 읽는 함수는 Rust 버전에 따라 unsafe 표시가 다르다
#[allow(unused_unsafe)]
fn cpu_has_amx() -> bool {
    const AMX_BF16: u32 = 1 << 22;
    const AMX_TILE: u32 = 1 << 24;
    const AVX512_BF16: u32 = 1 << 5;
    const OSXSAVE: u32 = 1 << 27;
    /// 운영체제가 타일 설정과 타일 값을 스레드마다 보존하는지 나타내는 비트
    const TILE_STATE: u64 = 0b11 << 17;
    let cpuid = |leaf, part| unsafe { __cpuid_count(leaf, part) };
    if cpuid(0, 0).eax < 7 || cpuid(1, 0).ecx & OSXSAVE == 0 {
        return false;
    }
    let (features, more) = (cpuid(7, 0), cpuid(7, 1));
    let wanted = AMX_BF16 | AMX_TILE;
    features.edx & wanted == wanted
        && more.eax & AVX512_BF16 != 0
        && is_x86_feature_detected!("avx512f")
        && unsafe { _xgetbv(0) } & TILE_STATE == TILE_STATE
}

/// 리눅스는 프로세스가 요청해야 타일 값을 쓸 수 있게 해 준다
#[cfg(target_os = "linux")]
fn request_permission() -> bool {
    const ARCH_PRCTL: isize = 158;
    const ARCH_REQ_XCOMP_PERM: usize = 0x1023;
    const XFEATURE_XTILEDATA: usize = 18;
    let result: isize;
    unsafe {
        asm!(
            "syscall",
            inlateout("rax") ARCH_PRCTL => result,
            in("rdi") ARCH_REQ_XCOMP_PERM,
            in("rsi") XFEATURE_XTILEDATA,
            out("rcx") _,
            out("r11") _,
            options(nostack),
        );
    }
    result == 0
}

/// 다른 운영체제에서는 동작을 확인하지 못해 쓰지 않는다
#[cfg(not(target_os = "linux"))]
fn request_permission() -> bool {
    false
}

/// 64바이트 경계에 맞춰 잡은 16비트 값의 배열.
/// 타일은 행 주소가 캐시 한 줄의 경계에 있어야 빠르게 읽는다(어긋나면 읽기가 약 6배 느림)
struct Words {
    pointer: NonNull<u16>,
    len: usize,
    capacity: usize,
}

// 배열을 혼자 소유하므로 Vec과 같은 조건으로 스레드 사이를 오갈 수 있다
unsafe impl Send for Words {}
unsafe impl Sync for Words {}

impl Words {
    fn layout(capacity: usize) -> Layout {
        Layout::from_size_align(capacity * size_of::<u16>(), ROW_BYTES).expect("배열 크기")
    }

    /// 0으로 채운 배열
    fn zeroed(len: usize) -> Self {
        if len == 0 {
            return Self::default();
        }
        let layout = Self::layout(len);
        let pointer = unsafe { alloc_zeroed(layout) } as *mut u16;
        let Some(pointer) = NonNull::new(pointer) else {
            handle_alloc_error(layout)
        };
        Self {
            pointer,
            len,
            capacity: len,
        }
    }

    /// 길이를 맞춘다. 내용은 호출한 쪽이 모두 다시 채운다
    fn resize(&mut self, len: usize) {
        if len > self.capacity {
            *self = Self::zeroed(len);
        }
        self.len = len;
    }
}

impl Default for Words {
    fn default() -> Self {
        Self {
            pointer: NonNull::dangling(),
            len: 0,
            capacity: 0,
        }
    }
}

impl Drop for Words {
    fn drop(&mut self) {
        if self.capacity > 0 {
            unsafe {
                dealloc(
                    self.pointer.as_ptr() as *mut u8,
                    Self::layout(self.capacity),
                )
            };
        }
    }
}

impl Deref for Words {
    type Target = [u16];

    fn deref(&self) -> &[u16] {
        unsafe { std::slice::from_raw_parts(self.pointer.as_ptr(), self.len) }
    }
}

impl DerefMut for Words {
    fn deref_mut(&mut self) -> &mut [u16] {
        unsafe { std::slice::from_raw_parts_mut(self.pointer.as_ptr(), self.len) }
    }
}

/// 타일 4개의 결과를 받는 자리. 타일은 경계에 맞는 자리에 저장해야 빠르다
#[repr(C, align(64))]
struct Scratch([f32; 4 * BLOCK * BLOCK]);

/// 곱의 왼쪽 행렬(m x k)을 bfloat16으로 옮긴 것. 행은 16의 배수, 열은 32의 배수로 0을 채운다
#[derive(Default)]
pub struct Rows {
    data: Words,
    m: usize,
    wide_k: usize,
}

impl Rows {
    /// # Safety
    /// `a`가 가리키는 m x k 범위가 유효해야 한다. `is_supported()`가 참이어야 한다
    pub unsafe fn pack(a: Matrix, m: usize, k: usize, parallel: bool) -> Self {
        let mut rows = Self::default();
        unsafe { rows.fill(a, m, k, parallel) };
        rows
    }

    /// 이미 잡아 둔 메모리에 다시 채운다
    ///
    /// # Safety
    /// `pack`과 같다
    pub unsafe fn fill(&mut self, a: Matrix, m: usize, k: usize, parallel: bool) {
        (self.m, self.wide_k) = (m, k.next_multiple_of(INNER));
        self.data.resize(m.next_multiple_of(BLOCK) * self.wide_k);
        let wide_k = self.wide_k;
        let fill = |(i, row): (usize, &mut [u16])| unsafe {
            pack_row(a, i, if i < m { k } else { 0 }, row);
        };
        if parallel {
            self.data.par_chunks_mut(wide_k).enumerate().for_each(fill);
        } else {
            self.data.chunks_mut(wide_k).enumerate().for_each(fill);
        }
    }
}

/// 곱의 오른쪽 행렬(k x n)을 타일이 읽는 배치로 옮긴 것.
/// 열 16개 묶음마다 안쪽 값 두 개씩을 한 쌍으로 나란히 둔다: [열 묶음][쌍 번호][열][쌍 안의 순서]
#[derive(Default)]
pub struct Columns {
    data: Words,
    n: usize,
    wide_k: usize,
}

impl Columns {
    /// # Safety
    /// `b`가 가리키는 k x n 범위가 유효해야 한다. `is_supported()`가 참이어야 한다
    pub unsafe fn pack(b: Matrix, k: usize, n: usize, parallel: bool) -> Self {
        let mut columns = Self::default();
        unsafe { columns.fill(b, k, n, parallel) };
        columns
    }

    /// 이미 잡아 둔 메모리에 다시 채운다
    ///
    /// # Safety
    /// `pack`과 같다
    pub unsafe fn fill(&mut self, b: Matrix, k: usize, n: usize, parallel: bool) {
        (self.n, self.wide_k) = (n, k.next_multiple_of(INNER));
        let block_len = self.wide_k / 2 * INNER;
        self.data.resize(n.div_ceil(BLOCK) * block_len);
        let fill = |(block, target): (usize, &mut [u16])| unsafe {
            let start = block * BLOCK;
            if b.row_stride == 1 {
                pack_block_from_columns(b, start, BLOCK.min(n - start), k, target);
            } else {
                pack_block_from_rows(b, start, BLOCK.min(n - start), k, target);
            }
        };
        if parallel {
            self.data
                .par_chunks_mut(block_len)
                .enumerate()
                .for_each(fill);
        } else {
            self.data.chunks_mut(block_len).enumerate().for_each(fill);
        }
    }
}

/// `out = scale * rows * columns`. 결과는 m x n.
/// 출력 32x32마다 타일 4개에 합을 쌓고 두 행렬의 타일을 2개씩 읽는다
///
/// # Safety
/// `out`이 가리키는 범위가 유효하고 다른 곳과 겹치지 않아야 한다. `is_supported()`가 참이어야 한다
pub unsafe fn product(rows: &Rows, columns: &Columns, out: Matrix, scale: f32, parallel: bool) {
    assert_eq!(rows.wide_k, columns.wide_k, "행렬 곱의 안쪽 크기 불일치");
    let (m, n, wide_k) = (rows.m, columns.n, rows.wide_k);
    let column_bytes = wide_k / 2 * ROW_BYTES;
    let work = |(task, a): (usize, &[u16])| unsafe {
        let first = task * TASK_ROWS;
        // 블록이 하나만 남으면 같은 블록을 한 번 더 계산하고 결과는 한 번만 저장한다
        let below = if first + BLOCK < m { BLOCK } else { 0 };
        let mut scratch = Scratch([0.0; 4 * BLOCK * BLOCK]);
        asm!("ldtilecfg [{config}]", config = in(reg) &raw const TILE_CONFIG, options(nostack, readonly));
        for j in (0..n).step_by(2 * BLOCK) {
            let right = if j + BLOCK < n { 1 } else { 0 };
            let b = columns.data.as_ptr().byte_add(j / BLOCK * column_bytes);
            asm!(
                "tilezero tmm0",
                "tilezero tmm1",
                "tilezero tmm2",
                "tilezero tmm3",
                "2:",
                "tileloadd tmm4, [{a0} + {a_stride}]",
                "tileloadd tmm5, [{a1} + {a_stride}]",
                "tileloadd tmm6, [{b0} + {b_stride}]",
                "tileloadd tmm7, [{b1} + {b_stride}]",
                "tdpbf16ps tmm0, tmm4, tmm6",
                "tdpbf16ps tmm1, tmm4, tmm7",
                "tdpbf16ps tmm2, tmm5, tmm6",
                "tdpbf16ps tmm3, tmm5, tmm7",
                "add {a0}, 64",
                "add {a1}, 64",
                "add {b0}, 1024",
                "add {b1}, 1024",
                "dec {steps}",
                "jnz 2b",
                "tilestored [{scratch} + {b_stride}], tmm0",
                "tilestored [{scratch} + {b_stride} + 1024], tmm1",
                "tilestored [{scratch} + {b_stride} + 2048], tmm2",
                "tilestored [{scratch} + {b_stride} + 3072], tmm3",
                a0 = inout(reg) a.as_ptr() => _,
                a1 = inout(reg) a.as_ptr().add(below * wide_k) => _,
                b0 = inout(reg) b => _,
                b1 = inout(reg) b.byte_add(right * column_bytes) => _,
                a_stride = in(reg) wide_k * size_of::<u16>(),
                b_stride = in(reg) ROW_BYTES,
                steps = inout(reg) wide_k / INNER => _,
                scratch = in(reg) scratch.0.as_mut_ptr(),
                out("tmm0") _, out("tmm1") _, out("tmm2") _, out("tmm3") _,
                out("tmm4") _, out("tmm5") _, out("tmm6") _, out("tmm7") _,
                options(nostack),
            );
            for (tile, values) in scratch.0.chunks(BLOCK * BLOCK).enumerate() {
                let (row, column) = (first + tile / 2 * BLOCK, j + tile % 2 * BLOCK);
                if row < m && column < n {
                    let corner = Matrix {
                        data: out.place(row, column),
                        ..out
                    };
                    store_tile(
                        values,
                        corner,
                        BLOCK.min(m - row),
                        BLOCK.min(n - column),
                        scale,
                    );
                }
            }
        }
        // 타일을 비워 두어야 스레드를 바꿀 때 타일 값을 저장하는 비용이 들지 않는다
        asm!("tilerelease", options(nostack, nomem));
    };
    let tasks = TASK_ROWS * wide_k;
    if parallel {
        rows.data.par_chunks(tasks).enumerate().for_each(work);
    } else {
        rows.data.chunks(tasks).enumerate().for_each(work);
    }
}

/// 타일 하나의 결과에서 `rows` x `columns` 범위를 `corner`부터 옮긴다
#[target_feature(enable = "avx512f")]
unsafe fn store_tile(values: &[f32], corner: Matrix, rows: usize, columns: usize, scale: f32) {
    let kept = (1u32 << columns) - 1;
    for (i, line) in values.chunks(BLOCK).take(rows).enumerate() {
        unsafe {
            let target = corner.data.offset(i as isize * corner.row_stride) as *mut f32;
            if corner.column_stride == 1 {
                let scaled = _mm512_mul_ps(_mm512_load_ps(line.as_ptr()), _mm512_set1_ps(scale));
                _mm512_mask_storeu_ps(target, kept as __mmask16, scaled);
            } else {
                for (j, value) in line[..columns].iter().enumerate() {
                    *target.offset(j as isize * corner.column_stride) = value * scale;
                }
            }
        }
    }
}

/// `out = scale * a * b`. `a`는 m x k, `b`는 k x n, `out`은 m x n.
///
/// # Safety
/// 세 행렬이 가리키는 범위가 유효하고 `out`이 다른 곳과 겹치지 않아야 한다. `is_supported()`가 참이어야 한다
pub unsafe fn multiply(
    (m, n, k): (usize, usize, usize),
    out: Matrix,
    a: Matrix,
    b: Matrix,
    scale: f32,
    parallel: bool,
) {
    unsafe {
        let rows = Rows::pack(a, m, k, parallel);
        let columns = Columns::pack(b, k, n, parallel);
        product(&rows, &columns, out, scale, parallel);
    }
}

/// 32비트 색인으로 한 번에 모을 수 있는 값 사이의 간격
const MAX_GATHER_STRIDE: usize = (i32::MAX / BLOCK as i32) as usize;
const LANE_NUMBERS: __m512i =
    unsafe { std::mem::transmute([0i32, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]) };

/// 32비트 값 16개를 가장 가까운 bfloat16으로 바꾼다
#[target_feature(enable = "avx512f,avx512bf16")]
unsafe fn narrow(values: *const f32) -> __m256i {
    unsafe { std::mem::transmute(_mm512_cvtneps_pbh(_mm512_loadu_ps(values))) }
}

/// 간격을 두고 놓인 값 `count`개를 0으로 채운 16개로 읽는다
unsafe fn spaced(source: *const f32, stride: isize, count: usize) -> [f32; BLOCK] {
    let mut values = [0.0; BLOCK];
    for (index, value) in values.iter_mut().enumerate().take(count) {
        *value = unsafe { *source.offset(index as isize * stride) };
    }
    values
}

/// `a`의 `i`번째 행에서 값 `k`개를 bfloat16으로 옮기고 남는 자리를 0으로 채운다
#[target_feature(enable = "avx512f,avx512bf16")]
unsafe fn pack_row(a: Matrix, i: usize, k: usize, target: &mut [u16]) {
    unsafe {
        let source = a.data.offset(i as isize * a.row_stride);
        for (block, chunk) in target.chunks_mut(BLOCK).enumerate() {
            let start = block * BLOCK;
            let values = if start + BLOCK <= k && a.column_stride == 1 {
                narrow(source.add(start))
            } else if start + BLOCK <= k && a.column_stride.unsigned_abs() < MAX_GATHER_STRIDE {
                let steps =
                    _mm512_mullo_epi32(LANE_NUMBERS, _mm512_set1_epi32(a.column_stride as i32));
                let first = source.offset(start as isize * a.column_stride);
                let values = _mm512_i32gather_ps::<4>(steps, first);
                std::mem::transmute::<__m256bh, __m256i>(_mm512_cvtneps_pbh(values))
            } else {
                let rest = k.saturating_sub(start).min(BLOCK);
                let first = source.offset(start as isize * a.column_stride);
                narrow(spaced(first, a.column_stride, rest).as_ptr())
            };
            _mm256_storeu_si256(chunk.as_mut_ptr() as *mut __m256i, values);
        }
    }
}

/// 한 쌍을 이루는 두 줄(각 16개 값)을 타일의 한 행으로 나란히 놓는다
#[target_feature(enable = "avx512f,avx512bf16")]
unsafe fn join(even: __m256i, odd: __m256i, target: &mut [u16]) {
    let joined = _mm512_or_si512(
        _mm512_cvtepu16_epi32(even),
        _mm512_slli_epi32(_mm512_cvtepu16_epi32(odd), 16),
    );
    unsafe { _mm512_storeu_si512(target.as_mut_ptr() as *mut __m512i, joined) };
}

/// 안쪽 방향의 행이 열 방향으로 이어진 행렬(행 우선 저장)에서 열 묶음 하나를 옮긴다
#[target_feature(enable = "avx512f,avx512bf16")]
unsafe fn pack_block_from_rows(
    b: Matrix,
    start: usize,
    columns: usize,
    k: usize,
    target: &mut [u16],
) {
    for (pair, row) in target.chunks_mut(INNER).enumerate() {
        let line = |inner: usize| unsafe {
            if inner >= k {
                return _mm256_setzero_si256();
            }
            let source = b
                .data
                .offset(inner as isize * b.row_stride + start as isize * b.column_stride);
            if columns == BLOCK && b.column_stride == 1 {
                narrow(source)
            } else {
                narrow(spaced(source, b.column_stride, columns).as_ptr())
            }
        };
        unsafe { join(line(2 * pair), line(2 * pair + 1), row) };
    }
}

/// 안쪽 방향으로 값이 이어진 행렬(전치해 저장)에서 열 묶음 하나를 옮긴다.
/// 열마다 이어진 값을 먼저 bfloat16으로 바꾼 뒤 쌍 단위로 모은다
#[target_feature(enable = "avx512f,avx512bf16")]
unsafe fn pack_block_from_columns(
    b: Matrix,
    start: usize,
    columns: usize,
    k: usize,
    target: &mut [u16],
) {
    let wide_k = target.len() / BLOCK;
    LINES.with_borrow_mut(|lines| unsafe {
        lines.resize(BLOCK * wide_k, 0);
        for (j, line) in lines.chunks_mut(wide_k).enumerate() {
            let column = Matrix {
                data: b.data.offset((start + j) as isize * b.column_stride),
                column_stride: 1,
                row_stride: 0,
            };
            pack_row(column, 0, if j < columns { k } else { 0 }, line);
        }
        // 열 j의 쌍 p는 32비트 단위로 j * (wide_k / 2) + p 자리에 있다
        let pairs = (wide_k / 2) as i32;
        let offsets = _mm512_mullo_epi32(LANE_NUMBERS, _mm512_set1_epi32(pairs));
        for (pair, row) in target.chunks_mut(INNER).enumerate() {
            let index = _mm512_add_epi32(offsets, _mm512_set1_epi32(pair as i32));
            let values = _mm512_i32gather_epi32::<4>(index, lines.as_ptr() as *const i32);
            _mm512_storeu_si512(row.as_mut_ptr() as *mut __m512i, values);
        }
    });
}

thread_local! {
    /// 전치된 행렬의 열 16개를 bfloat16으로 바꿔 잠시 담는 자리
    static LINES: RefCell<Vec<u16>> = const { RefCell::new(Vec::new()) };
}

/// 합성곱 가중치를 타일이 읽는 배치로 옮긴 것:
/// [출력 채널 묶음][커널 자리][입력 채널 묶음][입력 채널 쌍][출력 채널][쌍 안의 순서].
/// 타일 하나(1024바이트)가 출력 채널 16개와 입력 채널 32개의 곱을 맡는다
pub struct Kernel {
    data: Words,
    out_c: usize,
    /// 커널 한 변의 길이
    size: usize,
    wide_in: usize,
}

/// 타일 하나에 들어가는 16비트 값의 수
const TILE_WORDS: usize = BLOCK * INNER;

impl Kernel {
    /// `weight`는 [출력 채널][입력 채널][세로][가로] 순서.
    ///
    /// # Safety
    /// `is_supported()`가 참이어야 한다
    pub unsafe fn pack(weight: &[f32], shape: &[usize]) -> Self {
        let (out_c, in_c, size) = (shape[0], shape[1], shape[2]);
        let (places, wide_in) = (size * size, in_c.next_multiple_of(INNER));
        let steps = wide_in / INNER;
        // 같은 입력 채널과 커널 자리의 값은 출력 채널마다 이만큼 떨어져 있다
        let out_stride = in_c * places;
        assert!(out_stride < MAX_GATHER_STRIDE, "합성곱 가중치가 너무 큼");
        let mut data = Words::zeroed(out_c.div_ceil(BLOCK) * places * steps * TILE_WORDS);
        data.par_chunks_mut(TILE_WORDS)
            .enumerate()
            .for_each(|(tile, target)| unsafe {
                let (block, place, step) =
                    (tile / steps / places, tile / steps % places, tile % steps);
                let first = block * BLOCK;
                pack_kernel_tile(
                    weight[first * out_stride + place..].as_ptr(),
                    (out_stride, places),
                    BLOCK.min(out_c - first),
                    step * INNER..in_c.min((step + 1) * INNER),
                    target,
                );
            });
        Self {
            data,
            out_c,
            size,
            wide_in,
        }
    }
}

/// 타일 하나를 채운다. `source`는 묶음의 첫 출력 채널과 이 커널 자리의 첫 값.
/// `strides`는 (출력 채널 사이, 입력 채널 사이)의 간격
#[target_feature(enable = "avx512f,avx512bf16")]
unsafe fn pack_kernel_tile(
    source: *const f32,
    (out_stride, in_stride): (usize, usize),
    outputs: usize,
    inputs: std::ops::Range<usize>,
    target: &mut [u16],
) {
    let kept = ((1u32 << outputs) - 1) as __mmask16;
    let steps = _mm512_mullo_epi32(LANE_NUMBERS, _mm512_set1_epi32(out_stride as i32));
    for (pair, row) in target.chunks_mut(INNER).enumerate() {
        let line = |channel: usize| unsafe {
            if channel >= inputs.end {
                return _mm256_setzero_si256();
            }
            let first = source.add(channel * in_stride);
            let values = _mm512_mask_i32gather_ps::<4>(_mm512_setzero_ps(), kept, steps, first);
            std::mem::transmute::<__m256bh, __m256i>(_mm512_cvtneps_pbh(values))
        };
        let even = inputs.start + 2 * pair;
        unsafe { join(line(even), line(even + 1), row) };
    }
}

/// 입력을 화소 우선으로 옮긴 것: [화소][채널]. 채움을 포함한 평면을 한 줄로 잇는다.
/// 화소 16개가 타일의 행이 되고 커널 자리를 옮겨도 행 주소가 64바이트 경계에 머문다
struct Pixels(Words);

impl Pixels {
    /// `pad`는 (왼쪽과 위, 오른쪽과 아래)에 채우는 0의 폭. `count`는 타일이 읽는 화소의 수
    unsafe fn new(x: &Map, pad: (usize, usize), count: usize) -> Self {
        let (width, height) = (x.w + pad.0 + pad.1, x.h + pad.0 + pad.1);
        let wide_in = x.c.next_multiple_of(INNER);
        let mut data = Words::zeroed(count.max(height * width) * wide_in);
        let line = width * wide_in;
        data[pad.0 * line..(pad.0 + x.h) * line]
            .par_chunks_mut(line)
            .enumerate()
            .for_each(|(y, row)| unsafe {
                pack_pixel_row(x, y, &mut row[pad.0 * wide_in..(pad.0 + x.w) * wide_in]);
            });
        Self(data)
    }
}

/// 그림의 `y`번째 줄을 [화소][채널] 순서의 bfloat16으로 옮긴다.
///
/// 채널 16개의 줄을 먼저 작은 버퍼에 모은 뒤 16x16씩 행과 열을 바꾼다. 평면의 크기가 2의
/// 거듭제곱이면 채널 평면의 같은 자리가 모두 같은 캐시 칸에 놓여, 평면 16개를 번갈아 읽으면
/// 캐시에서 서로 밀어내기 때문
#[target_feature(enable = "avx512f,avx512bf16")]
unsafe fn pack_pixel_row(x: &Map, y: usize, target: &mut [u16]) {
    let (plane, wide_in) = (x.h * x.w, target.len() / x.w);
    let line_len = x.w.next_multiple_of(BLOCK);
    let mut lines = vec![0u16; BLOCK * line_len];
    for channel in (0..x.c).step_by(BLOCK) {
        let count = BLOCK.min(x.c - channel);
        for (c, line) in lines.chunks_mut(line_len).enumerate().take(count) {
            let source = &x.data[(channel + c) * plane + y * x.w..][..x.w];
            for (values, place) in source.chunks(BLOCK).zip(line.chunks_mut(BLOCK)) {
                let kept = ((1u32 << values.len()) - 1) as __mmask16;
                unsafe {
                    let values = _mm512_cvtneps_pbh(_mm512_maskz_loadu_ps(kept, values.as_ptr()));
                    _mm256_storeu_si256(
                        place.as_mut_ptr() as *mut __m256i,
                        std::mem::transmute::<__m256bh, __m256i>(values),
                    );
                }
            }
        }
        for first in (0..x.w).step_by(BLOCK) {
            let mut block = [_mm512_setzero_ps(); BLOCK];
            for (c, values) in block.iter_mut().enumerate().take(count) {
                let source = lines[c * line_len + first..].as_ptr() as *const __m256i;
                *values = unsafe {
                    _mm512_castsi512_ps(_mm512_cvtepu16_epi32(_mm256_loadu_si256(source)))
                };
            }
            transpose(&mut block);
            for (pixel, values) in block.iter().enumerate().take(x.w - first) {
                let place = &mut target[(first + pixel) * wide_in + channel..][..BLOCK];
                let values = _mm512_cvtepi32_epi16(_mm512_castps_si512(*values));
                unsafe { _mm256_storeu_si256(place.as_mut_ptr() as *mut __m256i, values) };
            }
        }
    }
}

/// 16x16 값의 행과 열을 바꾼다
#[target_feature(enable = "avx512f")]
fn transpose(lines: &mut [__m512; BLOCK]) {
    let mut pairs = [_mm512_setzero_ps(); BLOCK];
    for i in 0..BLOCK / 2 {
        pairs[2 * i] = _mm512_unpacklo_ps(lines[2 * i], lines[2 * i + 1]);
        pairs[2 * i + 1] = _mm512_unpackhi_ps(lines[2 * i], lines[2 * i + 1]);
    }
    let mut fours = [_mm512_setzero_ps(); BLOCK];
    for i in 0..BLOCK / 4 {
        let [a, b, c, d] = [0, 1, 2, 3].map(|part| _mm512_castps_pd(pairs[4 * i + part]));
        fours[4 * i] = _mm512_castpd_ps(_mm512_unpacklo_pd(a, c));
        fours[4 * i + 1] = _mm512_castpd_ps(_mm512_unpackhi_pd(a, c));
        fours[4 * i + 2] = _mm512_castpd_ps(_mm512_unpacklo_pd(b, d));
        fours[4 * i + 3] = _mm512_castpd_ps(_mm512_unpackhi_pd(b, d));
    }
    let mut eights = [_mm512_setzero_ps(); BLOCK];
    for i in 0..BLOCK / 4 {
        eights[i] = _mm512_shuffle_f32x4::<0x88>(fours[i], fours[i + 4]);
        eights[i + 4] = _mm512_shuffle_f32x4::<0xdd>(fours[i], fours[i + 4]);
        eights[i + 8] = _mm512_shuffle_f32x4::<0x88>(fours[i + 8], fours[i + 12]);
        eights[i + 12] = _mm512_shuffle_f32x4::<0xdd>(fours[i + 8], fours[i + 12]);
    }
    for i in 0..BLOCK / 2 {
        lines[i] = _mm512_shuffle_f32x4::<0x88>(eights[i], eights[i + 8]);
        lines[i + 8] = _mm512_shuffle_f32x4::<0xdd>(eights[i], eights[i + 8]);
    }
}

/// 한 번에 다루는 입력의 크기. 이 범위의 화소에 출력 채널을 모두 계산한 뒤 다음 화소로 넘어가야
/// 큰 그림의 입력이 캐시에 머문다
const CHUNK_BYTES: usize = 512 << 10;

/// 타일이 맡는 출력 자리의 배치. 자리 번호는 채움을 포함한 입력 너비로 줄을 나눈 번호라서
/// 커널의 자리마다 읽을 화소가 모든 출력 자리에서 같은 거리만큼 밀린다
#[derive(Clone, Copy)]
struct Grid {
    /// 채움을 포함한 입력의 너비. 자리 번호에서 줄 사이의 거리
    width: usize,
    out_w: usize,
    out_h: usize,
    /// 타일 묶음(자리 32개)이 이어지는 구간의 수와 구간마다의 묶음 수.
    /// 간격 1이면 줄의 끝과 다음 줄의 처음이 이어지므로 전체가 한 구간이고, 그 밖에는 줄마다 한 구간
    spans: usize,
    span_tiles: usize,
}

impl Grid {
    fn new(width: usize, (out_h, out_w): (usize, usize), stride: usize) -> Self {
        let (spans, span_len) = if stride == 1 {
            (1, out_h * width)
        } else {
            (out_h, out_w)
        };
        Self {
            width,
            out_w,
            out_h,
            spans,
            span_tiles: span_len.div_ceil(2 * BLOCK),
        }
    }

    /// 타일 묶음의 첫 자리 번호
    fn position(&self, tile: usize) -> usize {
        tile / self.span_tiles * self.width + tile % self.span_tiles * 2 * BLOCK
    }

    fn is_kept(&self, position: usize) -> bool {
        position % self.width < self.out_w && position / self.width < self.out_h
    }

    /// 이 자리보다 앞에 있는 결과 화소의 수. 건너뛰는 자리를 빼면 결과는 줄의 경계를 넘어서도 이어진다
    fn index(&self, position: usize) -> usize {
        let line = position / self.width;
        if line >= self.out_h {
            return self.out_h * self.out_w;
        }
        line * self.out_w + (position % self.width).min(self.out_w)
    }
}

/// 합성곱. `pad`는 (왼쪽과 위, 오른쪽과 아래)에 채우는 0의 폭.
///
/// 채움을 포함한 입력 평면을 한 줄로 이으면 커널의 자리마다 읽을 화소가 같은 거리만큼 밀리므로,
/// 화소를 모으는 단계 없이 화소 32개를 타일로 바로 읽는다. 줄의 끝에서 다음 줄로 걸친
/// 자리의 결과는 버린다
///
/// # Safety
/// `is_supported()`가 참이어야 한다
pub unsafe fn convolve(
    x: &Map,
    kernel: &Kernel,
    bias: Option<&[f32]>,
    stride: usize,
    pad: (usize, usize),
) -> Map {
    let (size, out_c, wide_in) = (kernel.size, kernel.out_c, kernel.wide_in);
    assert_eq!(
        wide_in,
        x.c.next_multiple_of(INNER),
        "합성곱 입력 채널 수 불일치"
    );
    let width = x.w + pad.0 + pad.1;
    let out_size = (
        (x.h + pad.0 + pad.1 - size) / stride + 1,
        (width - size) / stride + 1,
    );
    let grid = Grid::new(width, out_size, stride);
    let tiles = grid.spans * grid.span_tiles;
    // 마지막 타일 묶음이 커널의 마지막 자리에서 읽는 화소까지 잡아 둔다
    let reach = stride * (grid.position(tiles - 1) + 2 * BLOCK) + (size - 1) * (width + 1);
    let pixels = unsafe { Pixels::new(x, pad, reach) };
    let out_plane = grid.out_h * grid.out_w;
    let mut data = vec![0.0f32; out_c * out_plane];
    let target = Matrix::target(&mut data, out_plane);
    let steps = wide_in / INNER;
    let block_words = size * size * steps * TILE_WORDS;
    let (blocks, pairs) = (out_c.div_ceil(BLOCK), out_c.div_ceil(2 * BLOCK));
    let chunk = (CHUNK_BYTES / (stride * wide_in * size_of::<u16>() * 2 * BLOCK)).max(1);
    // 입력 전체가 캐시에 들어가면 나누지 않아야 가중치를 한 번만 읽는다
    let chunk = if tiles <= 2 * chunk { tiles } else { chunk };
    // 결과를 잠시 담는 줄의 길이. 2의 거듭제곱을 피해야 채널 줄이 캐시에서 서로 밀어내지 않는다
    let held_len = (chunk * 2 + 1) * BLOCK;
    let task = |task: usize| unsafe {
        let block = task % pairs * 2;
        let has_second = block + 1 < blocks;
        let weights = kernel.data.as_ptr().add(block * block_words);
        let first = task / pairs * chunk;
        let last = tiles.min(first + chunk);
        let start = grid.index(grid.position(first));
        let mut scratch = Scratch([0.0; 4 * BLOCK * BLOCK]);
        let mut held = HELD.take();
        held.resize(2 * BLOCK * held_len, 0.0);
        asm!("ldtilecfg [{config}]", config = in(reg) &raw const TILE_CONFIG, options(nostack, readonly));
        for position in (first..last).map(|tile| grid.position(tile)) {
            asm!(
                "tilezero tmm0", "tilezero tmm1", "tilezero tmm2", "tilezero tmm3",
                out("tmm0") _, out("tmm1") _, out("tmm2") _, out("tmm3") _,
                options(nostack, nomem),
            );
            // 가중치는 커널 자리와 입력 채널 묶음의 순서로 이어져 있어 끝까지 차례로 읽는다
            let mut b0 = weights;
            for place in 0..size * size {
                let shift = place / size * width + place % size;
                let a0 = pixels.0.as_ptr().add((stride * position + shift) * wide_in);
                // 타일의 합은 다음 자리의 곱까지 타일에 남겨 두고 이어서 더한다
                if has_second {
                    asm!(
                        "2:",
                        "tileloadd tmm4, [{a0} + {a_stride}]",
                        "tileloadd tmm5, [{a1} + {a_stride}]",
                        "tileloadd tmm6, [{b0} + {b_stride}]",
                        "tileloadd tmm7, [{b1} + {b_stride}]",
                        "tdpbf16ps tmm0, tmm4, tmm6",
                        "tdpbf16ps tmm1, tmm4, tmm7",
                        "tdpbf16ps tmm2, tmm5, tmm6",
                        "tdpbf16ps tmm3, tmm5, tmm7",
                        "add {a0}, 64",
                        "add {a1}, 64",
                        "add {b0}, 1024",
                        "add {b1}, 1024",
                        "dec {steps}",
                        "jnz 2b",
                        a0 = inout(reg) a0 => _,
                        a1 = inout(reg) a0.add(BLOCK * stride * wide_in) => _,
                        b0 = inout(reg) b0,
                        b1 = inout(reg) b0.add(block_words) => _,
                        a_stride = in(reg) stride * wide_in * size_of::<u16>(),
                        b_stride = in(reg) ROW_BYTES,
                        steps = inout(reg) steps => _,
                        out("tmm4") _, out("tmm5") _, out("tmm6") _, out("tmm7") _,
                        options(nostack, readonly),
                    );
                } else {
                    asm!(
                        "2:",
                        "tileloadd tmm4, [{a0} + {a_stride}]",
                        "tileloadd tmm5, [{a1} + {a_stride}]",
                        "tileloadd tmm6, [{b0} + {b_stride}]",
                        "tdpbf16ps tmm0, tmm4, tmm6",
                        "tdpbf16ps tmm2, tmm5, tmm6",
                        "add {a0}, 64",
                        "add {a1}, 64",
                        "add {b0}, 1024",
                        "dec {steps}",
                        "jnz 2b",
                        a0 = inout(reg) a0 => _,
                        a1 = inout(reg) a0.add(BLOCK * stride * wide_in) => _,
                        b0 = inout(reg) b0,
                        a_stride = in(reg) stride * wide_in * size_of::<u16>(),
                        b_stride = in(reg) ROW_BYTES,
                        steps = inout(reg) steps => _,
                        out("tmm4") _, out("tmm5") _, out("tmm6") _,
                        options(nostack, readonly),
                    );
                }
            }
            asm!(
                "tilestored [{scratch} + {stride}], tmm0",
                "tilestored [{scratch} + {stride} + 1024], tmm1",
                "tilestored [{scratch} + {stride} + 2048], tmm2",
                "tilestored [{scratch} + {stride} + 3072], tmm3",
                scratch = in(reg) scratch.0.as_mut_ptr(),
                stride = in(reg) ROW_BYTES,
                options(nostack),
            );
            for (tile, values) in scratch.0.chunks(BLOCK * BLOCK).enumerate() {
                let channel = tile % 2 * BLOCK;
                if block * BLOCK + channel < out_c {
                    // 줄의 처음이 이 조각의 첫 결과가 되도록 당겨 둔다
                    let lines = held[channel * held_len..].as_mut_ptr().wrapping_sub(start);
                    store_channels(values, (lines, held_len), grid, position + tile / 2 * BLOCK);
                }
            }
        }
        // 타일을 비워 두어야 스레드를 바꿀 때 타일 값을 저장하는 비용이 들지 않는다
        asm!("tilerelease", options(nostack, nomem));
        // 모아 둔 결과를 채널마다 한 번에 옮긴다
        let count = grid.index(grid.position(last - 1) + 2 * BLOCK) - start;
        for (channel, line) in held.chunks(held_len).enumerate() {
            let channel = block * BLOCK + channel;
            if channel < out_c {
                let place = target.place(channel, start);
                let place = std::slice::from_raw_parts_mut(place, count);
                let shift = bias.map_or(0.0, |bias| bias[channel]);
                add_into(&line[..count], shift, place);
            }
        }
        HELD.set(held);
    };
    (0..tiles.div_ceil(chunk) * pairs)
        .into_par_iter()
        .for_each(task);
    Map::new(out_c, grid.out_h, grid.out_w, data)
}

thread_local! {
    /// 타일 묶음 여러 개의 결과를 채널별로 모으는 자리
    static HELD: Cell<Vec<f32>> = const { Cell::new(Vec::new()) };
}

/// `target = source + shift`
#[target_feature(enable = "avx512f")]
fn add_into(source: &[f32], shift: f32, target: &mut [f32]) {
    for (value, place) in source.iter().zip(target) {
        *place = value + shift;
    }
}

/// 타일 하나의 결과 [화소 16][채널 16]을 채널별 줄로 옮긴다. `lines`는 (첫 채널의 줄, 줄 사이의 간격),
/// `position`은 첫 화소의 자리 번호. 결과가 없는 자리는 건너뛴다
#[target_feature(enable = "avx512f")]
unsafe fn store_channels(values: &[f32], lines: (*mut f32, usize), grid: Grid, position: usize) {
    let kept = (0..BLOCK)
        .filter(|&i| grid.is_kept(position + i))
        .fold(0u32, |mask, i| mask | 1 << i);
    if kept == 0 {
        return;
    }
    let first = grid.index(position);
    let filled = ((1u32 << kept.count_ones()) - 1) as __mmask16;
    let mut block = [_mm512_setzero_ps(); BLOCK];
    for (line, row) in block.iter_mut().zip(values.chunks(BLOCK)) {
        *line = unsafe { _mm512_load_ps(row.as_ptr()) };
    }
    transpose(&mut block);
    for (channel, line) in block.iter().enumerate() {
        let packed = _mm512_maskz_compress_ps(kept as __mmask16, *line);
        unsafe {
            _mm512_mask_storeu_ps(
                lines.0.wrapping_add(channel * lines.1 + first),
                filled,
                packed,
            )
        };
    }
}

/// 타일 8개를 모두 16행 64바이트로 쓰는 설정
#[repr(C, align(64))]
struct TileConfig([u8; 64]);

static TILE_CONFIG: TileConfig = {
    let mut config = [0u8; 64];
    config[0] = 1;
    let mut tile = 0;
    while tile < 8 {
        config[16 + 2 * tile] = ROW_BYTES as u8;
        config[48 + tile] = BLOCK as u8;
        tile += 1;
    }
    TileConfig(config)
};

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(count: usize, seed: u64) -> Vec<f32> {
        let mut state = seed;
        let next = |_| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 40) as f32 / (1u64 << 24) as f32 - 0.5
        };
        (0..count).map(next).collect()
    }

    /// 채널 수, 크기, 간격, 채움이 타일 단위에 맞지 않는 합성곱도 32비트 계산과 bfloat16 오차 안에서 같다
    #[test]
    fn convolution_matches_single_precision() {
        if !is_supported() {
            return;
        }
        use crate::nn::{Padding, conv2d};
        let cases = [
            (7, 5, 3, 9, 13, 1, Padding::Zero(1)),
            (32, 64, 3, 16, 16, 1, Padding::Zero(1)),
            (48, 33, 1, 32, 20, 1, Padding::Zero(0)),
            (40, 3, 3, 8, 70, 1, Padding::Zero(1)),
            (33, 40, 3, 64, 64, 2, Padding::Zero(1)),
            (16, 35, 3, 10, 14, 2, Padding::Zero(1)),
            (20, 32, 3, 12, 66, 2, Padding::ZeroRightBottom(1)),
            (64, 96, 3, 150, 130, 1, Padding::Zero(1)),
        ];
        for (out_c, in_c, size, h, w, stride, padding) in cases {
            let pad = match padding {
                Padding::Zero(pad) => (pad, pad),
                Padding::ZeroRightBottom(pad) => (0, pad),
                Padding::Reflect(_) => unreachable!(),
            };
            let x = Map::new(in_c, h, w, noise(in_c * h * w, 3));
            let weight = noise(out_c * in_c * size * size, 4);
            let bias = noise(out_c, 5);
            let shape = [out_c, in_c, size, size];
            let expected = conv2d(&x, &shape, &weight, Some(&bias), stride, padding);
            let kernel = unsafe { Kernel::pack(&weight, &shape) };
            let out = unsafe { convolve(&x, &kernel, Some(&bias), stride, pad) };
            assert_eq!((out.c, out.h, out.w), (expected.c, expected.h, expected.w));
            let worst = out
                .data
                .iter()
                .zip(&expected.data)
                .map(|(a, b)| (a - b).abs());
            let worst = worst.fold(0.0, f32::max);
            assert!(
                worst < 3e-2,
                "{out_c}x{in_c}x{size} {h}x{w} 간격 {stride} 오차 {worst}"
            );
        }
    }

    /// 크기가 16과 32의 배수가 아니거나 전치된 행렬도 32비트 계산과 bfloat16 오차 안에서 같다
    #[test]
    fn product_matches_single_precision() {
        if !is_supported() {
            return;
        }
        for (m, n, k) in [
            (16, 16, 32),
            (64, 48, 64),
            (37, 53, 71),
            (130, 5, 300),
            (3, 200, 9),
        ] {
            let (a, b) = (noise(m * k, 1), noise(n * k, 2));
            // `b`는 n x k로 저장한 전치 행렬, `straight`는 같은 값을 k x n으로 저장한 행렬
            let straight: Vec<f32> = (0..k * n).map(|at| b[at % n * k + at / n]).collect();
            let expected = |i: usize, j: usize| -> f32 {
                (0..k).map(|x| a[i * k + x] * b[j * k + x]).sum::<f32>() * 0.5
            };
            let mut out = vec![0.0f32; m * n];
            for parallel in [false, true] {
                let rows = Matrix {
                    data: a.as_ptr(),
                    column_stride: 1,
                    row_stride: k as isize,
                };
                let columns = Matrix {
                    data: straight.as_ptr(),
                    column_stride: 1,
                    row_stride: n as isize,
                };
                let target = Matrix {
                    data: out.as_mut_ptr(),
                    column_stride: 1,
                    row_stride: n as isize,
                };
                unsafe { multiply((m, n, k), target, rows, columns, 0.5, parallel) };
                for (i, j) in (0..m).flat_map(|i| (0..n).map(move |j| (i, j))) {
                    let error = (out[i * n + j] - expected(i, j)).abs();
                    assert!(error < 2e-2, "행 우선 {m}x{n}x{k} ({i},{j}) 오차 {error}");
                }
                out.fill(0.0);
                unsafe {
                    multiply(
                        (m, n, k),
                        Matrix {
                            data: out.as_mut_ptr(),
                            column_stride: 1,
                            row_stride: n as isize,
                        },
                        Matrix {
                            data: a.as_ptr(),
                            column_stride: 1,
                            row_stride: k as isize,
                        },
                        Matrix {
                            data: b.as_ptr(),
                            column_stride: k as isize,
                            row_stride: 1,
                        },
                        0.5,
                        parallel,
                    );
                }
                for (i, j) in (0..m).flat_map(|i| (0..n).map(move |j| (i, j))) {
                    let error = (out[i * n + j] - expected(i, j)).abs();
                    assert!(error < 2e-2, "{m}x{n}x{k} ({i},{j}) 오차 {error}");
                }
            }
        }
    }
}
