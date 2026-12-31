//! Provides the same names on CPU architectures without AMX. `is_supported` is false, so the computing functions are never called.

use super::Matrix;
use crate::nn::Map;

const MESSAGE: &str = "CPU architecture without AMX support";

pub fn is_supported() -> bool {
    false
}

#[derive(Default)]
pub struct Rows;

impl Rows {
    /// # Safety
    /// Never called
    pub unsafe fn pack(_: Matrix, _: usize, _: usize, _: bool) -> Self {
        unreachable!("{MESSAGE}")
    }

    /// # Safety
    /// Never called
    pub unsafe fn fill(&mut self, _: Matrix, _: usize, _: usize, _: bool) {
        unreachable!("{MESSAGE}")
    }
}

#[derive(Default)]
pub struct Columns;

impl Columns {
    /// # Safety
    /// Never called
    pub unsafe fn pack(_: Matrix, _: usize, _: usize, _: bool) -> Self {
        unreachable!("{MESSAGE}")
    }

    /// # Safety
    /// Never called
    pub unsafe fn fill(&mut self, _: Matrix, _: usize, _: usize, _: bool) {
        unreachable!("{MESSAGE}")
    }
}

pub struct Kernel;

impl Kernel {
    /// # Safety
    /// Never called
    pub unsafe fn pack(_: &[f32], _: &[usize]) -> Self {
        unreachable!("{MESSAGE}")
    }
}

/// # Safety
/// Never called
pub unsafe fn product(_: &Rows, _: &Columns, _: Matrix, _: f32, _: bool) {
    unreachable!("{MESSAGE}")
}

/// # Safety
/// Never called
pub unsafe fn multiply(_: (usize, usize, usize), _: Matrix, _: Matrix, _: Matrix, _: f32, _: bool) {
    unreachable!("{MESSAGE}")
}

/// # Safety
/// Never called
pub unsafe fn convolve(_: &Map, _: &Kernel, _: Option<&[f32]>, _: usize, _: (usize, usize)) -> Map {
    unreachable!("{MESSAGE}")
}
