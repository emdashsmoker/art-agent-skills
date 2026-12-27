//! 신경망 추론에서 호출 횟수가 많은 원소별 연산.

/// 구형 CPU에서도 실행되도록 같은 본문을 명령 집합별로 컴파일해 실행 시점에 고른다
macro_rules! vectorized {
    ($(#[$note:meta])* pub fn $name:ident($($arg:ident: $kind:ty),* $(,)?) $(-> $out:ty)? $body:block) => {
        $(#[$note])*
        pub fn $name($($arg: $kind),*) $(-> $out)? {
            #[inline(always)]
            fn body($($arg: $kind),*) $(-> $out)? $body

            #[cfg(target_arch = "x86_64")]
            {
                #[target_feature(enable = "avx512f,avx512vl,avx512dq,avx512bw,avx2,fma")]
                fn wide($($arg: $kind),*) $(-> $out)? { body($($arg),*) }

                #[target_feature(enable = "avx2,fma")]
                fn medium($($arg: $kind),*) $(-> $out)? { body($($arg),*) }

                if is_x86_feature_detected!("avx512dq") && is_x86_feature_detected!("avx512vl") && is_x86_feature_detected!("avx512bw") {
                    // 바로 앞에서 명령 집합 지원을 확인함
                    return unsafe { wide($($arg),*) };
                }
                if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
                    return unsafe { medium($($arg),*) };
                }
            }
            body($($arg),*)
        }
    };
}

/// 합계를 나눠 쌓는 칸 수. 컴파일러가 부동소수점 덧셈을 벡터 명령으로 바꿀 수 있게 한다
const LANES: usize = 16;

#[inline(always)]
fn fold(
    values: &[f32],
    start: f32,
    step: impl Fn(f32, f32) -> f32,
    join: impl Fn(f32, f32) -> f32,
) -> f32 {
    let mut lanes = [start; LANES];
    let mut chunks = values.chunks_exact(LANES);
    for chunk in &mut chunks {
        for (lane, &value) in lanes.iter_mut().zip(chunk) {
            *lane = step(*lane, value);
        }
    }
    let rest = chunks
        .remainder()
        .iter()
        .fold(start, |sum, &value| step(sum, value));
    lanes.into_iter().fold(rest, join)
}

#[inline(always)]
fn larger(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// 상대 오차가 단정밀도 반올림 수준인 지수 함수
#[inline(always)]
fn exp(x: f32) -> f32 {
    const ROUNDING: f32 = 12_582_912.0;
    const LN2_HIGH: f32 = 0.693_359_4;
    const LN2_LOW: f32 = -2.121_944_4e-4;
    let x = if x < -87.0 { -87.0 } else { x };
    let x = if x > 88.0 { 88.0 } else { x };
    let shifted = x * std::f32::consts::LOG2_E + ROUNDING;
    let power = shifted - ROUNDING;
    let r = x - power * LN2_HIGH - power * LN2_LOW;
    let series = 1.0
        + r * (1.0
            + r * (0.5 + r * (1.0 / 6.0 + r * (1.0 / 24.0 + r * (1.0 / 120.0 + r / 720.0)))));
    let exponent = shifted
        .to_bits()
        .wrapping_sub(ROUNDING.to_bits())
        .wrapping_add(127)
        << 23;
    series * f32::from_bits(exponent)
}

/// 최대 오차 1.5e-7의 다항식 근사(Abramowitz, Stegun 7.1.26)
#[inline(always)]
fn erf(x: f32) -> f32 {
    let size = x.abs();
    let t = 1.0 / (1.0 + 0.327_591_1 * size);
    let series = t
        * (0.254_829_6
            + t * (-0.284_496_74 + t * (1.421_413_8 + t * (-1.453_152 + t * 1.061_405_4))));
    (1.0 - series * exp(-size * size)).copysign(x)
}

vectorized! {
    pub fn silu(values: &mut [f32]) {
        for v in values {
            *v /= 1.0 + exp(-*v);
        }
    }
}

vectorized! {
    pub fn gelu(values: &mut [f32]) {
        for v in values {
            *v *= 0.5 * (1.0 + erf(*v * std::f32::consts::FRAC_1_SQRT_2));
        }
    }
}

vectorized! {
    /// CLIP 텍스트 인코더가 쓰는 GELU 근사
    pub fn quick_gelu(values: &mut [f32]) {
        for v in values {
            *v /= 1.0 + exp(-1.702 * *v);
        }
    }
}

vectorized! {
    pub fn softmax(row: &mut [f32]) {
        let max = fold(row, f32::NEG_INFINITY, larger, larger);
        for v in row.iter_mut() {
            *v = exp(*v - max);
        }
        let scale = 1.0 / fold(row, 0.0, |sum, v| sum + v, |a, b| a + b);
        for v in row {
            *v *= scale;
        }
    }
}

vectorized! {
    pub fn sum(values: &[f32]) -> f32 {
        fold(values, 0.0, |sum, v| sum + v, |a, b| a + b)
    }
}

vectorized! {
    pub fn sum_squared_difference(values: &[f32], center: f32) -> f32 {
        fold(values, 0.0, |sum, v| sum + (v - center) * (v - center), |a, b| a + b)
    }
}

vectorized! {
    pub fn scale_shift(values: &mut [f32], scale: f32, shift: f32) {
        for v in values {
            *v = *v * scale + shift;
        }
    }
}

vectorized! {
    /// 제곱 평균이 1이 되도록 맞춘 뒤 값마다 `scale`을 곱한다
    pub fn rms_norm(row: &mut [f32], scale: &[f32], eps: f32) {
        let mean = fold(row, 0.0, |sum, v| sum + v * v, |a, b| a + b) / row.len() as f32;
        let size = 1.0 / (mean + eps).sqrt();
        for (v, scale) in row.iter_mut().zip(scale) {
            *v *= size * scale;
        }
    }
}

vectorized! {
    /// 평균 0, 분산 1로 맞춘 뒤 `(1 + scale)`을 곱하고 `shift`를 더한다
    pub fn modulated_norm(row: &mut [f32], scale: &[f32], shift: &[f32], eps: f32) {
        let mean = fold(row, 0.0, |sum, v| sum + v, |a, b| a + b) / row.len() as f32;
        let variance = fold(row, 0.0, |sum, v| sum + (v - mean) * (v - mean), |a, b| a + b) / row.len() as f32;
        let size = 1.0 / (variance + eps).sqrt();
        for ((v, scale), shift) in row.iter_mut().zip(scale).zip(shift) {
            *v = (*v - mean) * size * (1.0 + scale) + shift;
        }
    }
}

vectorized! {
    pub fn add_scaled(target: &mut [f32], change: &[f32], scale: &[f32]) {
        for ((v, change), scale) in target.iter_mut().zip(change).zip(scale) {
            *v += change * scale;
        }
    }
}

vectorized! {
    /// `out = silu(gate) * value`
    pub fn gated_silu(out: &mut [f32], gate: &[f32], value: &[f32]) {
        for ((out, gate), value) in out.iter_mut().zip(gate).zip(value) {
            *out = gate / (1.0 + exp(-*gate)) * value;
        }
    }
}

vectorized! {
    /// 두 값을 한 짝으로 보고 짝마다 정해진 각도만큼 돌린다
    pub fn rotate(left: &mut [f32], right: &mut [f32], cos: &[f32], sin: &[f32]) {
        for (((x, y), cos), sin) in left.iter_mut().zip(right).zip(cos).zip(sin) {
            (*x, *y) = (*x * cos - *y * sin, *x * sin + *y * cos);
        }
    }
}

/// 평균과 분산. 짧은 구간마다 배정밀도로 옮겨 큰 배열에서도 오차가 쌓이지 않게 한다
pub fn mean_variance(values: &[f32]) -> (f64, f64) {
    const BLOCK: usize = 4096;
    let count = values.len() as f64;
    let mean = values
        .chunks(BLOCK)
        .map(|block| sum(block) as f64)
        .sum::<f64>()
        / count;
    let squares: f64 = values
        .chunks(BLOCK)
        .map(|block| sum_squared_difference(block, mean as f32) as f64)
        .sum();
    (mean, squares / count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approximations_match_reference_functions() {
        let inputs: Vec<f32> = (-4000..=4000).map(|i| i as f32 / 200.0).collect();
        let (mut silu_values, mut gelu_values) = (inputs.clone(), inputs.clone());
        silu(&mut silu_values);
        gelu(&mut gelu_values);
        for ((x, s), g) in inputs
            .iter()
            .map(|&x| x as f64)
            .zip(silu_values)
            .zip(gelu_values)
        {
            assert!(
                (s as f64 - x / (1.0 + (-x).exp())).abs() < 3e-6,
                "silu({x}) = {s}"
            );
            let exact = x * 0.5 * (1.0 + libm::erf(x / std::f64::consts::SQRT_2));
            assert!((g as f64 - exact).abs() < 3e-6, "gelu({x}) = {g}");
        }
    }

    #[test]
    fn softmax_sums_to_one() {
        let mut row: Vec<f32> = (0..77).map(|i| (i % 7) as f32).collect();
        softmax(&mut row);
        assert!((row.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        assert!((row[6] / row[5] - std::f32::consts::E).abs() < 1e-5);
    }

    #[test]
    fn mean_variance_handles_uneven_lengths() {
        let values: Vec<f32> = (0..10_001).map(|i| i as f32).collect();
        let (mean, variance) = mean_variance(&values);
        assert!((mean - 5000.0).abs() < 1e-3 && (variance - 8_335_000.0).abs() < 10.0);
    }
}
