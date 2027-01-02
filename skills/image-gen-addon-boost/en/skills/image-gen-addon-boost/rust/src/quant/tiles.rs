//! 4-bit matrix product implemented with AMX integer instructions.
//!
//! One instruction adds up the products of 16 input rows, 16 output rows and 32 neighbouring columns. The sums are 32-bit integers,
//! so multiplying by the scales in the same order as the AVX-512 computation gives a result equal in every bit.

use std::arch::asm;
use std::arch::x86_64::*;

use super::{BLOCK, GROUP, Input, PANEL, PANEL_BLOCK_BYTES, Panel};

/// Number of input rows computed at once
pub const ROWS: usize = 16;
/// Number of column blocks gathered in the tiles for one computation. Alternating between four result tiles hides the latency of the instruction
const STEP: usize = 4;
/// Unit in which unpacking the weights, the tile computation and multiplying by the scales alternate.
/// A tile cannot read values right after they are written, so the writing stage and the reading stage are kept apart
const BATCH: usize = 8;
const LINE_BYTES: usize = 64;

#[repr(C, align(64))]
struct Aligned<T, const N: usize>([T; N]);

/// Tile sizes: result 16 rows of 64 bytes (0-3), input 16 rows of 32 bytes (4, 5), weights 8 rows of 64 bytes (6, 7)
static CONFIG: Aligned<u8, 64> = {
    let mut bytes = [0u8; 64];
    bytes[0] = 1;
    let mut tile = 0;
    while tile < 8 {
        let (rows, width) = match tile {
            0..=3 => (ROWS, LINE_BYTES),
            4 | 5 => (ROWS, BLOCK),
            _ => (BLOCK / GROUP, LINE_BYTES),
        };
        bytes[16 + tile * 2] = width as u8;
        bytes[48 + tile] = rows as u8;
        tile += 1;
    }
    Aligned(bytes)
};

/// Keeps the tiles of this thread set up for integer products while it is alive
pub struct Session;

impl Session {
    /// # Safety
    /// The CPU and the operating system must allow the AMX integer instructions
    pub unsafe fn new() -> Self {
        unsafe {
            asm!("ldtilecfg [{config}]", config = in(reg) &raw const CONFIG, options(nostack, readonly))
        };
        Self
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // Emptying the tiles avoids the cost of saving their values when threads are switched
        unsafe { asm!("tilerelease", options(nostack, nomem)) };
    }
}

/// Multiplies 16 input rows by one group and adds the products to `out`
///
/// # Safety
/// `Session` must be alive, and the 16 rows from `row` on must lie within the input
#[target_feature(enable = "avx512f,avx512bw,avx512vl,f16c")]
pub unsafe fn product(panel: &Panel, input: &Input, row: usize, out: &mut [[f32; PANEL]]) {
    let mask = _mm512_set1_epi8(15);
    let mut weights = Aligned([0u8; BATCH * BLOCK * PANEL]);
    let mut sums = Aligned([0i32; BATCH * ROWS * PANEL]);
    let mut totals = [_mm512_setzero_ps(); ROWS];
    let stride = input.blocks * BLOCK;
    for first in (0..input.blocks).step_by(BATCH) {
        let count = BATCH.min(input.blocks - first);
        unsafe {
            for index in 0..count {
                let levels = panel
                    .levels
                    .as_ptr()
                    .add((first + index) * PANEL_BLOCK_BYTES);
                let target = weights.0.as_mut_ptr().add(index * BLOCK * PANEL);
                for line in 0..GROUP {
                    let bytes = _mm512_loadu_si512(levels.add(line * LINE_BYTES).cast());
                    let low = _mm512_and_si512(bytes, mask);
                    let high = _mm512_and_si512(_mm512_srli_epi16::<4>(bytes), mask);
                    _mm512_store_si512(target.add(line * LINE_BYTES).cast(), low);
                    _mm512_store_si512(target.add((line + GROUP) * LINE_BYTES).cast(), high);
                }
            }
            let mut index = 0;
            while index < count {
                let values = input
                    .values
                    .as_ptr()
                    .add(row * stride + (first + index) * BLOCK);
                let weights = weights.0.as_ptr().add(index * BLOCK * PANEL);
                let sums = sums.0.as_mut_ptr().add(index * ROWS * PANEL);
                if count - index >= STEP {
                    four(values, stride, weights, sums);
                    index += STEP;
                } else {
                    one(values, stride, weights, sums);
                    index += 1;
                }
            }
            for index in 0..count {
                let block = first + index;
                let half = |values: &[half::f16]| {
                    _mm512_cvtph_ps(_mm256_loadu_si256(
                        values.as_ptr().add(block * PANEL).cast(),
                    ))
                };
                let (scale, offset) = (half(panel.scales), half(panel.offsets));
                for (i, total) in totals.iter_mut().enumerate() {
                    let place = (row + i) * input.blocks + block;
                    let sum =
                        _mm512_load_si512(sums.0.as_ptr().add((index * ROWS + i) * PANEL).cast());
                    let shift =
                        _mm512_mul_ps(offset, _mm512_set1_ps(*input.sums.get_unchecked(place)));
                    let value = _mm512_fmadd_ps(scale, _mm512_cvtepi32_ps(sum), shift);
                    *total = _mm512_fmadd_ps(
                        value,
                        _mm512_set1_ps(*input.scales.get_unchecked(place)),
                        *total,
                    );
                }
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

/// Computes the sums of four consecutive column blocks
unsafe fn four(values: *const i8, stride: usize, weights: *const u8, sums: *mut i32) {
    unsafe {
        asm!(
            "tilezero tmm0", "tilezero tmm1", "tilezero tmm2", "tilezero tmm3",
            "tileloadd tmm4, [{a} + {stride}]",
            "tileloadd tmm6, [{b} + {line}]",
            "tdpbsud tmm0, tmm4, tmm6",
            "tileloadd tmm5, [{a} + {stride} + 32]",
            "tileloadd tmm7, [{b} + {line} + 512]",
            "tdpbsud tmm1, tmm5, tmm7",
            "tileloadd tmm4, [{a} + {stride} + 64]",
            "tileloadd tmm6, [{b} + {line} + 1024]",
            "tdpbsud tmm2, tmm4, tmm6",
            "tileloadd tmm5, [{a} + {stride} + 96]",
            "tileloadd tmm7, [{b} + {line} + 1536]",
            "tdpbsud tmm3, tmm5, tmm7",
            "tilestored [{out} + {line}], tmm0",
            "tilestored [{out} + {line} + 1024], tmm1",
            "tilestored [{out} + {line} + 2048], tmm2",
            "tilestored [{out} + {line} + 3072], tmm3",
            a = in(reg) values, b = in(reg) weights, out = in(reg) sums,
            stride = in(reg) stride, line = in(reg) LINE_BYTES,
            out("tmm0") _, out("tmm1") _, out("tmm2") _, out("tmm3") _,
            out("tmm4") _, out("tmm5") _, out("tmm6") _, out("tmm7") _,
            options(nostack),
        )
    };
}

unsafe fn one(values: *const i8, stride: usize, weights: *const u8, sums: *mut i32) {
    unsafe {
        asm!(
            "tilezero tmm0",
            "tileloadd tmm4, [{a} + {stride}]",
            "tileloadd tmm6, [{b} + {line}]",
            "tdpbsud tmm0, tmm4, tmm6",
            "tilestored [{out} + {line}], tmm0",
            a = in(reg) values, b = in(reg) weights, out = in(reg) sums,
            stride = in(reg) stride, line = in(reg) LINE_BYTES,
            out("tmm0") _, out("tmm4") _, out("tmm6") _,
            options(nostack),
        )
    };
}
