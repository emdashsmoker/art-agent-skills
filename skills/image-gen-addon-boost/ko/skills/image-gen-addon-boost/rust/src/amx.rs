//! 인텔 AMX 명령으로 계산하는 bfloat16 행렬 곱과 합성곱.
//!
//! AMX는 명령 하나로 16x16 출력에 안쪽 32개 값의 곱을 더해 AVX-512보다 몇 배 빠르다.
//! 입력을 16비트(bfloat16)로 줄여 읽고 합은 32비트로 쌓으므로 결과가 32비트 계산과 조금 다르다.
//! 그래서 정밀도의 영향을 확인한 구간(`Scope`)에서만 쓰고 사용자가 끌 수 있게 한다.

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

/// 이보다 작은 곱은 값을 16비트로 옮기는 시간이 더 커서 32비트로 계산한다
const MIN_PRODUCTS: usize = 1 << 18;

/// 행과 열의 간격으로 나타낸 행렬. 전치된 행렬도 복사 없이 가리킨다.
/// 결과를 쓸 자리도 이 형식으로 넘긴다
#[derive(Clone, Copy)]
pub struct Matrix {
    pub data: *const f32,
    pub column_stride: isize,
    pub row_stride: isize,
}

// 계산하는 동안 읽기만 하거나 작업마다 겹치지 않는 자리에만 쓰는 포인터
unsafe impl Send for Matrix {}
unsafe impl Sync for Matrix {}

impl Matrix {
    /// 행이 `stride`칸 간격으로 이어진 행렬
    pub fn rows(data: &[f32], stride: usize) -> Self {
        Self {
            data: data.as_ptr(),
            column_stride: 1,
            row_stride: stride as isize,
        }
    }

    /// 결과를 쓸 자리. 행이 `stride`칸 간격으로 이어진다
    pub fn target(data: &mut [f32], stride: usize) -> Self {
        Self {
            data: data.as_mut_ptr(),
            column_stride: 1,
            row_stride: stride as isize,
        }
    }

    /// 열이 `stride`칸 간격으로 이어진 행렬. 행 우선으로 저장한 행렬의 전치
    pub fn columns(data: &[f32], stride: usize) -> Self {
        Self {
            data: data.as_ptr(),
            column_stride: stride as isize,
            row_stride: 1,
        }
    }

    /// `row`행 `column`열의 자리. 결과를 쓸 행렬에서 쓴다
    pub fn place(self, row: usize, column: usize) -> *mut f32 {
        let offset = row as isize * self.row_stride + column as isize * self.column_stride;
        self.data.wrapping_offset(offset) as *mut f32
    }
}

/// CPU 계산의 정밀도
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Precision {
    /// CPU가 AMX를 지원하면 표준, 경량, 플랫 모델을 bfloat16으로 더 빠르게 계산
    Auto,
    /// 항상 32비트로 계산. 같은 시드에서 CPU 종류와 관계없이 같은 그림
    F32,
}

/// 사용자가 bfloat16 계산을 허용했는지 여부
static ALLOWED: AtomicBool = AtomicBool::new(true);
/// bfloat16 계산을 켠 구간의 수. 모델마다 정밀도의 영향을 확인한 구간에서만 켠다
static ACTIVE: AtomicUsize = AtomicUsize::new(0);

/// 실행 옵션으로 정한 정밀도를 적용한다
pub fn choose(precision: Precision) {
    ALLOWED.store(precision == Precision::Auto, Ordering::Relaxed);
}

/// bfloat16 계산을 켜는 구간에서 실제로 쓰게 되는지 여부
pub fn is_available() -> bool {
    ALLOWED.load(Ordering::Relaxed) && is_supported()
}

/// 살아 있는 동안 bfloat16 계산을 켠다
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

/// 지금 bfloat16 계산을 쓰는 구간인지 여부
pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Relaxed) > 0
}

/// 지금 이 크기의 곱을 AMX로 계산하는지 여부
pub fn is_used(m: usize, n: usize, k: usize) -> bool {
    is_active() && m * n * k >= MIN_PRODUCTS
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 32비트 계산을 고르면 구간 안에서도 bfloat16 계산이 켜지지 않는다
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
