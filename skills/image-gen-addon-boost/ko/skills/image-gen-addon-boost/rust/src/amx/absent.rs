//! AMX가 없는 CPU 구조에서 같은 이름을 제공한다. `is_supported`가 거짓이라 계산 함수는 호출되지 않는다.

use super::Matrix;
use crate::nn::Map;

const MESSAGE: &str = "AMX를 지원하지 않는 CPU 구조";

pub fn is_supported() -> bool {
    false
}

#[derive(Default)]
pub struct Rows;

impl Rows {
    /// # Safety
    /// 호출되지 않는다
    pub unsafe fn pack(_: Matrix, _: usize, _: usize, _: bool) -> Self {
        unreachable!("{MESSAGE}")
    }

    /// # Safety
    /// 호출되지 않는다
    pub unsafe fn fill(&mut self, _: Matrix, _: usize, _: usize, _: bool) {
        unreachable!("{MESSAGE}")
    }
}

#[derive(Default)]
pub struct Columns;

impl Columns {
    /// # Safety
    /// 호출되지 않는다
    pub unsafe fn pack(_: Matrix, _: usize, _: usize, _: bool) -> Self {
        unreachable!("{MESSAGE}")
    }

    /// # Safety
    /// 호출되지 않는다
    pub unsafe fn fill(&mut self, _: Matrix, _: usize, _: usize, _: bool) {
        unreachable!("{MESSAGE}")
    }
}

pub struct Kernel;

impl Kernel {
    /// # Safety
    /// 호출되지 않는다
    pub unsafe fn pack(_: &[f32], _: &[usize]) -> Self {
        unreachable!("{MESSAGE}")
    }
}

/// # Safety
/// 호출되지 않는다
pub unsafe fn product(_: &Rows, _: &Columns, _: Matrix, _: f32, _: bool) {
    unreachable!("{MESSAGE}")
}

/// # Safety
/// 호출되지 않는다
pub unsafe fn multiply(_: (usize, usize, usize), _: Matrix, _: Matrix, _: Matrix, _: f32, _: bool) {
    unreachable!("{MESSAGE}")
}

/// # Safety
/// 호출되지 않는다
pub unsafe fn convolve(_: &Map, _: &Kernel, _: Option<&[f32]>, _: usize, _: (usize, usize)) -> Map {
    unreachable!("{MESSAGE}")
}
