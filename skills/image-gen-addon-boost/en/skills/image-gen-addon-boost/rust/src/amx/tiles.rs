//! Computations built on AMX tile instructions. Stable Rust has no AMX intrinsics, so the instructions are written in assembly.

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

/// Rows of one tile, and output columns
const BLOCK: usize = 16;
/// Inner values that fit in one tile row
const INNER: usize = 32;
/// Bytes of one tile row
const ROW_BYTES: usize = INNER * size_of::<u16>();
/// Unit of output rows one thread takes. The height of two tiles
const TASK_ROWS: usize = 2 * BLOCK;

/// Whether the CPU and the operating system allow AMX bfloat16 computation
pub fn is_supported() -> bool {
    static SUPPORTED: OnceLock<bool> = OnceLock::new();
    *SUPPORTED.get_or_init(|| cpu_has_amx() && request_permission())
}

/// Whether the integer instructions used for 4-bit matrix products are allowed as well
pub fn has_integer_tiles() -> bool {
    const AMX_INT8: u32 = 1 << 25;
    #[allow(unused_unsafe)]
    let features = unsafe { __cpuid_count(7, 0) };
    is_supported() && features.edx & AMX_INT8 != 0
}

// The functions that read CPU information are marked unsafe or not depending on the Rust version
#[allow(unused_unsafe)]
fn cpu_has_amx() -> bool {
    const AMX_BF16: u32 = 1 << 22;
    const AMX_TILE: u32 = 1 << 24;
    const AVX512_BF16: u32 = 1 << 5;
    const OSXSAVE: u32 = 1 << 27;
    /// Bits that show whether the operating system preserves the tile configuration and the tile data of each thread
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

/// On Linux a process has to request permission before it can use tile data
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

/// Not used on other operating systems, where its behavior has not been checked
#[cfg(not(target_os = "linux"))]
fn request_permission() -> bool {
    false
}

/// An array of 16-bit values aligned to 64 bytes.
/// Tiles load fast only when row addresses sit on a cache line boundary (a misaligned load is about 6 times slower)
struct Words {
    pointer: NonNull<u16>,
    len: usize,
    capacity: usize,
}

// It owns the array alone, so it can move between threads under the same conditions as Vec
unsafe impl Send for Words {}
unsafe impl Sync for Words {}

impl Words {
    fn layout(capacity: usize) -> Layout {
        Layout::from_size_align(capacity * size_of::<u16>(), ROW_BYTES).expect("array size")
    }

    /// An array filled with 0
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

    /// Sets the length. The caller fills all of the contents again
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

/// A place that receives the results of 4 tiles. Tiles store fast only to an aligned place
#[repr(C, align(64))]
struct Scratch([f32; 4 * BLOCK * BLOCK]);

/// The left matrix (m x k) of a product, converted to bfloat16. Padded with 0 to a multiple of 16 rows and 32 columns
#[derive(Default)]
pub struct Rows {
    data: Words,
    m: usize,
    wide_k: usize,
}

impl Rows {
    /// # Safety
    /// The m x k range that `a` points to must be valid. `is_supported()` must be true
    pub unsafe fn pack(a: Matrix, m: usize, k: usize, parallel: bool) -> Self {
        let mut rows = Self::default();
        unsafe { rows.fill(a, m, k, parallel) };
        rows
    }

    /// Fills the memory that is already allocated again
    ///
    /// # Safety
    /// Same as `pack`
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

/// The right matrix (k x n) of a product, arranged in the layout that tiles read.
/// For every group of 16 columns, two inner values sit side by side as a pair: [column group][pair index][column][order in the pair]
#[derive(Default)]
pub struct Columns {
    data: Words,
    n: usize,
    wide_k: usize,
}

impl Columns {
    /// # Safety
    /// The k x n range that `b` points to must be valid. `is_supported()` must be true
    pub unsafe fn pack(b: Matrix, k: usize, n: usize, parallel: bool) -> Self {
        let mut columns = Self::default();
        unsafe { columns.fill(b, k, n, parallel) };
        columns
    }

    /// Fills the memory that is already allocated again
    ///
    /// # Safety
    /// Same as `pack`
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

/// `out = scale * rows * columns`. The result is m x n.
/// For every 32x32 of output, it accumulates sums in 4 tiles and reads 2 tiles of each matrix at a time
///
/// # Safety
/// The range that `out` points to must be valid and must not overlap any other place. `is_supported()` must be true
pub unsafe fn product(rows: &Rows, columns: &Columns, out: Matrix, scale: f32, parallel: bool) {
    assert_eq!(
        rows.wide_k, columns.wide_k,
        "inner sizes of the matrix product do not match"
    );
    let (m, n, wide_k) = (rows.m, columns.n, rows.wide_k);
    let column_bytes = wide_k / 2 * ROW_BYTES;
    let work = |(task, a): (usize, &[u16])| unsafe {
        let first = task * TASK_ROWS;
        // When only one block is left, the same block is computed once more and the result is stored only once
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
        // Tiles must be released so that a thread switch does not pay for saving the tile data
        asm!("tilerelease", options(nostack, nomem));
    };
    let tasks = TASK_ROWS * wide_k;
    if parallel {
        rows.data.par_chunks(tasks).enumerate().for_each(work);
    } else {
        rows.data.chunks(tasks).enumerate().for_each(work);
    }
}

/// Moves the `rows` x `columns` range of one tile result to the place that starts at `corner`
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

/// `out = scale * a * b`. `a` is m x k, `b` is k x n, and `out` is m x n.
///
/// # Safety
/// The ranges that the three matrices point to must be valid, and `out` must not overlap any other place. `is_supported()` must be true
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

/// Largest distance between values that can be gathered at once with 32-bit indexes
const MAX_GATHER_STRIDE: usize = (i32::MAX / BLOCK as i32) as usize;
const LANE_NUMBERS: __m512i =
    unsafe { std::mem::transmute([0i32, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]) };

/// Converts 16 32-bit values to the nearest bfloat16
#[target_feature(enable = "avx512f,avx512bf16")]
unsafe fn narrow(values: *const f32) -> __m256i {
    unsafe { std::mem::transmute(_mm512_cvtneps_pbh(_mm512_loadu_ps(values))) }
}

/// Reads `count` values placed at an interval into 16 values, padded with 0
unsafe fn spaced(source: *const f32, stride: isize, count: usize) -> [f32; BLOCK] {
    let mut values = [0.0; BLOCK];
    for (index, value) in values.iter_mut().enumerate().take(count) {
        *value = unsafe { *source.offset(index as isize * stride) };
    }
    values
}

/// Converts `k` values of row `i` of `a` to bfloat16 and fills the remaining places with 0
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

/// Places the two lines of a pair (16 values each) side by side in one tile row
#[target_feature(enable = "avx512f,avx512bf16")]
unsafe fn join(even: __m256i, odd: __m256i, target: &mut [u16]) {
    let joined = _mm512_or_si512(
        _mm512_cvtepu16_epi32(even),
        _mm512_slli_epi32(_mm512_cvtepu16_epi32(odd), 16),
    );
    unsafe { _mm512_storeu_si512(target.as_mut_ptr() as *mut __m512i, joined) };
}

/// Moves one column group from a matrix whose inner-direction rows run along the columns (stored row-major)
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

/// Moves one column group from a matrix whose values run along the inner direction (stored transposed).
/// It converts the consecutive values of each column to bfloat16 first and then gathers them pair by pair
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
        // Pair p of column j sits at j * (wide_k / 2) + p in 32-bit units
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
    /// A place that briefly holds 16 columns of a transposed matrix converted to bfloat16
    static LINES: RefCell<Vec<u16>> = const { RefCell::new(Vec::new()) };
}

/// Convolution weights arranged in the layout that tiles read:
/// [output channel group][kernel place][input channel group][input channel pair][output channel][order in the pair].
/// One tile (1024 bytes) takes the products of 16 output channels and 32 input channels
pub struct Kernel {
    data: Words,
    out_c: usize,
    /// Length of one side of the kernel
    size: usize,
    wide_in: usize,
}

/// Number of 16-bit values that fit in one tile
const TILE_WORDS: usize = BLOCK * INNER;

impl Kernel {
    /// `weight` is ordered as [output channel][input channel][height][width].
    ///
    /// # Safety
    /// `is_supported()` must be true
    pub unsafe fn pack(weight: &[f32], shape: &[usize]) -> Self {
        let (out_c, in_c, size) = (shape[0], shape[1], shape[2]);
        let (places, wide_in) = (size * size, in_c.next_multiple_of(INNER));
        let steps = wide_in / INNER;
        // Values of the same input channel and kernel place are this far apart from one output channel to the next
        let out_stride = in_c * places;
        assert!(
            out_stride < MAX_GATHER_STRIDE,
            "convolution weights are too large"
        );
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

/// Fills one tile. `source` is the first value of the first output channel of the group at this kernel place.
/// `strides` is the distance (between output channels, between input channels)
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

/// The input moved to pixel-first order: [pixel][channel]. The plane with its padding is joined into one line.
/// 16 pixels become the rows of a tile, and row addresses stay on a 64-byte boundary when the kernel place moves
struct Pixels(Words);

impl Pixels {
    /// `pad` is the width of 0 added at (left and top, right and bottom). `count` is the number of pixels the tiles read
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

/// Moves line `y` of the picture to bfloat16 in [pixel][channel] order.
///
/// It first gathers the lines of 16 channels in a small buffer and then swaps rows and columns 16x16 at a time.
/// When the plane size is a power of 2, the same place of every channel plane falls into the same cache set,
/// and reading 16 planes in turn makes them evict one another from the cache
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

/// Swaps the rows and columns of 16x16 values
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

/// Size of the input handled at once. The input of a large picture stays in the cache only when all output channels
/// of the pixels in this range are computed before moving on to the next pixels
const CHUNK_BYTES: usize = 512 << 10;

/// Layout of the output places the tiles take. A place number counts along lines of the padded input width,
/// so the pixel to read for each kernel place shifts by the same distance at every output place
#[derive(Clone, Copy)]
struct Grid {
    /// Width of the input with its padding. The distance between lines in place numbers
    width: usize,
    out_w: usize,
    out_h: usize,
    /// Number of spans in which tile groups (32 places) run on, and the number of groups in each span.
    /// With a stride of 1 the end of a line joins the start of the next, so everything is one span. Otherwise each line is a span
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

    /// First place number of a tile group
    fn position(&self, tile: usize) -> usize {
        tile / self.span_tiles * self.width + tile % self.span_tiles * 2 * BLOCK
    }

    fn is_kept(&self, position: usize) -> bool {
        position % self.width < self.out_w && position / self.width < self.out_h
    }

    /// Number of result pixels before this place. Without the skipped places, results run on across line boundaries
    fn index(&self, position: usize) -> usize {
        let line = position / self.width;
        if line >= self.out_h {
            return self.out_h * self.out_w;
        }
        line * self.out_w + (position % self.width).min(self.out_w)
    }
}

/// Convolution. `pad` is the width of 0 added at (left and top, right and bottom).
///
/// When the padded input plane is joined into one line, the pixel to read shifts by the same distance for each kernel
/// place, so 32 pixels are read straight into tiles without a step that gathers pixels. Results at places that run over
/// from the end of one line to the next are discarded
///
/// # Safety
/// `is_supported()` must be true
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
        "input channel count of the convolution does not match"
    );
    let width = x.w + pad.0 + pad.1;
    let out_size = (
        (x.h + pad.0 + pad.1 - size) / stride + 1,
        (width - size) / stride + 1,
    );
    let grid = Grid::new(width, out_size, stride);
    let tiles = grid.spans * grid.span_tiles;
    // Allocates up to the pixels that the last tile group reads at the last kernel place
    let reach = stride * (grid.position(tiles - 1) + 2 * BLOCK) + (size - 1) * (width + 1);
    let pixels = unsafe { Pixels::new(x, pad, reach) };
    let out_plane = grid.out_h * grid.out_w;
    let mut data = vec![0.0f32; out_c * out_plane];
    let target = Matrix::target(&mut data, out_plane);
    let steps = wide_in / INNER;
    let block_words = size * size * steps * TILE_WORDS;
    let (blocks, pairs) = (out_c.div_ceil(BLOCK), out_c.div_ceil(2 * BLOCK));
    let chunk = (CHUNK_BYTES / (stride * wide_in * size_of::<u16>() * 2 * BLOCK)).max(1);
    // When the whole input fits in the cache, it must not be split, so that the weights are read only once
    let chunk = if tiles <= 2 * chunk { tiles } else { chunk };
    // Length of the lines that briefly hold results. Avoiding a power of 2 keeps channel lines from evicting one another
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
            // Weights follow the order of kernel places and input channel groups, so they are read in sequence to the end
            let mut b0 = weights;
            for place in 0..size * size {
                let shift = place / size * width + place % size;
                let a0 = pixels.0.as_ptr().add((stride * position + shift) * wide_in);
                // The sums stay in the tiles, and the products of the next place are added to them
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
                    // Shifts the start so that the first result of this chunk becomes the start of the line
                    let lines = held[channel * held_len..].as_mut_ptr().wrapping_sub(start);
                    store_channels(values, (lines, held_len), grid, position + tile / 2 * BLOCK);
                }
            }
        }
        // Tiles must be released so that a thread switch does not pay for saving the tile data
        asm!("tilerelease", options(nostack, nomem));
        // Moves the gathered results channel by channel at once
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
    /// A place that gathers the results of several tile groups by channel
    static HELD: Cell<Vec<f32>> = const { Cell::new(Vec::new()) };
}

/// `target = source + shift`
#[target_feature(enable = "avx512f")]
fn add_into(source: &[f32], shift: f32, target: &mut [f32]) {
    for (value, place) in source.iter().zip(target) {
        *place = value + shift;
    }
}

/// Moves one tile result [16 pixels][16 channels] to the line of each channel. `lines` is (line of the first channel,
/// distance between lines), and `position` is the place number of the first pixel. Places without a result are skipped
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

/// A configuration that uses all 8 tiles with 16 rows of 64 bytes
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

    /// Convolutions whose channels, size, stride or padding do not fit the tile units also match the 32-bit result within bfloat16 error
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
                "{out_c}x{in_c}x{size} {h}x{w} stride {stride} error {worst}"
            );
        }
    }

    /// Matrices whose sizes are not multiples of 16 and 32, and transposed ones, also match the 32-bit result within bfloat16 error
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
            // `b` is a transposed matrix stored as n x k, and `straight` holds the same values stored as k x n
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
                    assert!(
                        error < 2e-2,
                        "row-major {m}x{n}x{k} ({i},{j}) error {error}"
                    );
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
                    assert!(error < 2e-2, "{m}x{n}x{k} ({i},{j}) error {error}");
                }
            }
        }
    }
}
