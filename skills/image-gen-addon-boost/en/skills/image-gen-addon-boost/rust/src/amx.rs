//! bfloat16 matrix multiplication and convolution computed with Intel AMX instructions.
//!
//! One AMX instruction adds the products of 32 inner values to a 16x16 output, several times faster than AVX-512.
//! Inputs are read reduced to 16 bits (bfloat16) and sums are kept in 32 bits, so results differ slightly from a 32-bit computation.
//! It is therefore used only in sections (`Scope`) where the effect of the precision was checked, and the user can turn it off.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use clap::ValueEnum;

#[cfg(not(target_arch = "x86_64"))]
mod absent;
#[cfg(target_arch = "x86_64")]
mod tiles;

#[cfg(not(target_arch = "x86_64"))]
pub use absent::*;
#[cfg(target_arch = "x86_64")]
pub use tiles::*;

/// Products smaller than this are computed in 32 bits, because converting the values to 16 bits takes longer
const MIN_PRODUCTS: usize = 1 << 18;

/// A matrix described by its row and column strides. It also points to a transposed matrix without a copy.
/// The place to write a result is passed in this form as well
#[derive(Clone, Copy)]
pub struct Matrix {
    pub data: *const f32,
    pub column_stride: isize,
    pub row_stride: isize,
}

// The pointer is only read during a computation, or written at places that do not overlap between tasks
unsafe impl Send for Matrix {}
unsafe impl Sync for Matrix {}

impl Matrix {
    /// A matrix whose rows follow one another `stride` elements apart
    pub fn rows(data: &[f32], stride: usize) -> Self {
        Self {
            data: data.as_ptr(),
            column_stride: 1,
            row_stride: stride as isize,
        }
    }

    /// A place to write a result. Its rows follow one another `stride` elements apart
    pub fn target(data: &mut [f32], stride: usize) -> Self {
        Self {
            data: data.as_mut_ptr(),
            column_stride: 1,
            row_stride: stride as isize,
        }
    }

    /// A matrix whose columns follow one another `stride` elements apart, the transpose of a row-major matrix
    pub fn columns(data: &[f32], stride: usize) -> Self {
        Self {
            data: data.as_ptr(),
            column_stride: stride as isize,
            row_stride: 1,
        }
    }

    /// The place of row `row` and column `column`. Used on a matrix that receives a result
    pub fn place(self, row: usize, column: usize) -> *mut f32 {
        let offset = row as isize * self.row_stride + column as isize * self.column_stride;
        self.data.wrapping_offset(offset) as *mut f32
    }
}

/// Precision of the CPU computation
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Precision {
    /// Computes the standard, light and flat models faster in bfloat16 when the CPU supports AMX
    Auto,
    /// Always computes in 32 bits. The same seed gives the same picture on every kind of CPU
    F32,
}

/// Whether the user allowed bfloat16 computation
static ALLOWED: AtomicBool = AtomicBool::new(true);
/// Number of sections with bfloat16 computation on. It is turned on only in the sections of each model where the effect of the precision was checked
static ACTIVE: AtomicUsize = AtomicUsize::new(0);

/// Applies the precision set by the command option
pub fn choose(precision: Precision) {
    ALLOWED.store(precision == Precision::Auto, Ordering::Relaxed);
}

/// Whether a section that turns bfloat16 computation on will really use it
pub fn is_available() -> bool {
    ALLOWED.load(Ordering::Relaxed) && is_supported()
}

/// Keeps bfloat16 computation on while it is alive
pub struct Scope(bool);

impl Scope {
    pub fn new() -> Self {
        let is_on = is_available();
        if is_on {
            ACTIVE.fetch_add(1, Ordering::Relaxed);
        }
        Self(is_on)
    }
}

impl Default for Scope {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        if self.0 {
            ACTIVE.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

/// Whether the current section uses bfloat16 computation
pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Relaxed) > 0
}

/// Whether a product of this size is computed with AMX now
pub fn is_used(m: usize, n: usize, k: usize) -> bool {
    is_active() && m * n * k >= MIN_PRODUCTS
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With 32-bit computation chosen, bfloat16 computation stays off even inside a section
    #[test]
    fn single_precision_choice_keeps_the_scope_off() {
        choose(Precision::F32);
        let scope = Scope::new();
        assert!(!is_available() && !is_used(1 << 10, 1 << 10, 1 << 10));
        drop(scope);
        choose(Precision::Auto);
        assert_eq!(is_available(), is_supported());
    }
}
