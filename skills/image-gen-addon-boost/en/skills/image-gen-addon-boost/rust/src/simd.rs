//! Element-wise operations called often in neural network inference.

/// Compiles the same body for each instruction set and picks one at run time, so that older CPUs can run it too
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
                    // Support for the instruction set was checked just above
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

/// Number of lanes that share a sum. It lets the compiler turn floating-point additions into vector instructions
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

/// Exponential function with a relative error at the level of single-precision rounding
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

/// Polynomial approximation with a maximum error of 1.5e-7 (Abramowitz, Stegun 7.1.26)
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
    /// GELU approximation computed with the hyperbolic tangent
    pub fn gelu_tanh(values: &mut [f32]) {
        const CUBE: f32 = 0.044_715;
        const SCALE: f32 = std::f32::consts::FRAC_2_SQRT_PI * std::f32::consts::FRAC_1_SQRT_2;
        for v in values {
            *v *= 0.5 * (1.0 + tanh(SCALE * (*v + CUBE * *v * *v * *v)));
        }
    }
}

vectorized! {
    /// GELU approximation used by the CLIP text encoder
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
    /// Scales the row so that its mean square becomes 1 and then multiplies each value by `scale`
    pub fn rms_norm(row: &mut [f32], scale: &[f32], eps: f32) {
        let mean = fold(row, 0.0, |sum, v| sum + v * v, |a, b| a + b) / row.len() as f32;
        let size = 1.0 / (mean + eps).sqrt();
        for (v, scale) in row.iter_mut().zip(scale) {
            *v *= size * scale;
        }
    }
}

vectorized! {
    /// Normalizes to mean 0 and variance 1, multiplies by `(1 + scale)` and adds `shift`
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

/// Hyperbolic tangent written with the exponential function
#[inline(always)]
fn tanh(x: f32) -> f32 {
    1.0 - 2.0 / (1.0 + exp(2.0 * x))
}

vectorized! {
    /// `out = 4 tanh(gate / 4) sigmoid(gate) * 25 tanh(value / 25)`. An activation function whose large values stay within an upper limit
    pub fn gated_situ(out: &mut [f32], gate: &[f32], value: &[f32]) {
        const GATE_LIMIT: f32 = 4.0;
        const VALUE_LIMIT: f32 = 25.0;
        for ((out, gate), value) in out.iter_mut().zip(gate).zip(value) {
            let opening = GATE_LIMIT * tanh(gate / GATE_LIMIT) / (1.0 + exp(-*gate));
            *out = opening * VALUE_LIMIT * tanh(value / VALUE_LIMIT);
        }
    }
}

vectorized! {
    /// `values = sigmoid(gate) * values`
    pub fn sigmoid_gate(values: &mut [f32], gate: &[f32]) {
        for (value, gate) in values.iter_mut().zip(gate) {
            *value /= 1.0 + exp(-*gate);
        }
    }
}

#[inline(always)]
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut lanes = [0.0f32; LANES];
    let (a, b) = (a.as_chunks::<LANES>().0, b.as_chunks::<LANES>().0);
    for (a, b) in a.iter().zip(b) {
        for ((lane, a), b) in lanes.iter_mut().zip(a).zip(b) {
            *lane += a * b;
        }
    }
    lanes.into_iter().sum()
}

vectorized! {
    /// Updates the memory matrix of the linear attention by one token and writes the answer to the query into `out`.
    /// The memory is reduced by `decay`, then the difference between the new value and the value the key pointed to is applied by `rate`.
    /// The width is a multiple of 16
    pub fn update_memory(memory: &mut [f32], query: &[f32], key: &[f32], value: &[f32], decay: f32, rate: f32, out: &mut [f32]) {
        for ((row, value), out) in memory.chunks_exact_mut(key.len()).zip(value).zip(out) {
            for v in row.iter_mut() {
                *v *= decay;
            }
            let change = (value - dot(row, key)) * rate;
            for (v, key) in row.iter_mut().zip(key) {
                *v += change * key;
            }
            *out = dot(row, query);
        }
    }
}

vectorized! {
    /// Scales the root mean square to 1, multiplies by `weight`, multiplies by `(1 + scale)` and adds `shift`
    pub fn modulated_rms_norm(row: &mut [f32], weight: &[f32], scale: &[f32], shift: &[f32], eps: f32) {
        let mean = fold(row, 0.0, |sum, v| sum + v * v, |a, b| a + b) / row.len() as f32;
        let size = 1.0 / (mean + eps).sqrt();
        for (((v, weight), scale), shift) in row.iter_mut().zip(weight).zip(scale).zip(shift) {
            *v = *v * size * weight * (1.0 + scale) + shift;
        }
    }
}

vectorized! {
    /// Takes two values as a pair and rotates each pair by its own angle
    pub fn rotate(left: &mut [f32], right: &mut [f32], cos: &[f32], sin: &[f32]) {
        for (((x, y), cos), sin) in left.iter_mut().zip(right).zip(cos).zip(sin) {
            (*x, *y) = (*x * cos - *y * sin, *x * sin + *y * cos);
        }
    }
}

/// Mean and variance. Moves short sections to double precision so that errors do not build up in large arrays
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
    fn bounded_activation_matches_reference() {
        let gates: Vec<f32> = (-300..=300).map(|i| i as f32 / 10.0).collect();
        let values: Vec<f32> = gates.iter().rev().map(|v| v * 3.0).collect();
        let mut out = vec![0.0; gates.len()];
        gated_situ(&mut out, &gates, &values);
        for ((gate, value), out) in gates.iter().zip(&values).zip(out) {
            let (gate, value) = (*gate as f64, *value as f64);
            let exact =
                4.0 * (gate / 4.0).tanh() / (1.0 + (-gate).exp()) * 25.0 * (value / 25.0).tanh();
            let allowed = 1e-5 + 1e-6 * exact.abs();
            assert!(
                (out as f64 - exact).abs() < allowed,
                "{gate} {value} {out} {exact}"
            );
        }
    }

    /// The reference is a double-precision computation that follows the definition literally
    #[test]
    fn memory_update_matches_definition() {
        const WIDTH: usize = 32;
        let noise = |seed: usize| -> Vec<f32> {
            (0..WIDTH)
                .map(|i| ((i * 37 + seed * 91) % 101) as f32 / 101.0 - 0.5)
                .collect()
        };
        let mut memory = vec![0.0f32; WIDTH * WIDTH];
        let mut exact = vec![0.0f64; WIDTH * WIDTH];
        for token in 0..5 {
            let (query, key, value) = (noise(token), noise(token + 7), noise(token + 13));
            let (decay, rate) = (0.9, 0.6);
            let mut out = vec![0.0; WIDTH];
            update_memory(&mut memory, &query, &key, &value, decay, rate, &mut out);
            for (row, line) in exact.chunks_mut(WIDTH).enumerate() {
                line.iter_mut().for_each(|v| *v *= decay as f64);
                let product = |line: &[f64], other: &[f32]| -> f64 {
                    line.iter().zip(other).map(|(a, b)| a * *b as f64).sum()
                };
                let change = (value[row] as f64 - product(line, &key)) * rate as f64;
                line.iter_mut()
                    .zip(&key)
                    .for_each(|(v, key)| *v += change * *key as f64);
                assert!((product(line, &query) - out[row] as f64).abs() < 1e-5);
            }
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
