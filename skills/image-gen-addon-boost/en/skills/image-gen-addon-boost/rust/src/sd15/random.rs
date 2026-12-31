//! Normally distributed random numbers in the same order as the CPU generator of PyTorch (MT19937).

use crate::imaging::Size;
use crate::nn::Map;

const STATE_SIZE: usize = 624;
const SHIFT_SIZE: usize = 397;
/// Number of values PyTorch converts at once. The first half is used as magnitudes and the second half as angles
const BLOCK: usize = 16;

pub struct TorchRandom {
    state: [u32; STATE_SIZE],
    index: usize,
}

impl TorchRandom {
    pub fn new(seed: i64) -> Self {
        let mut state = [seed as u32; STATE_SIZE];
        for i in 1..STATE_SIZE {
            state[i] = 1_812_433_253u32
                .wrapping_mul(state[i - 1] ^ (state[i - 1] >> 30))
                .wrapping_add(i as u32);
        }
        Self {
            state,
            index: STATE_SIZE,
        }
    }

    fn refill(&mut self) {
        for i in 0..STATE_SIZE {
            let mixed =
                (self.state[i] & 0x8000_0000) | (self.state[(i + 1) % STATE_SIZE] & 0x7fff_ffff);
            let twist = if mixed & 1 == 1 { 0x9908_b0df } else { 0 };
            self.state[i] = self.state[(i + SHIFT_SIZE) % STATE_SIZE] ^ (mixed >> 1) ^ twist;
        }
        self.index = 0;
    }

    fn bits(&mut self) -> u32 {
        if self.index == STATE_SIZE {
            self.refill();
        }
        let mut y = self.state[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }

    /// A 24-bit random number of at least 0 and below 1
    fn uniform(&mut self) -> f32 {
        const MANTISSA_BITS: u32 = 24;
        (self.bits() & ((1 << MANTISSA_BITS) - 1)) as f32 / (1u32 << MANTISSA_BITS) as f32
    }

    /// Normally distributed random numbers with mean 0 and standard deviation 1. `count` is at least 16
    fn normal(&mut self, count: usize) -> Vec<f32> {
        let mut values: Vec<f32> = (0..count).map(|_| self.uniform()).collect();
        values.chunks_exact_mut(BLOCK).for_each(to_normal);
        if !count.is_multiple_of(BLOCK) {
            let tail = &mut values[count - BLOCK..];
            tail.iter_mut().for_each(|v| *v = self.uniform());
            to_normal(tail);
        }
        values
    }

    pub fn normal_map(&mut self, channels: usize, size: Size) -> Map {
        let (h, w) = (size.height as usize, size.width as usize);
        Map::new(channels, h, w, self.normal(channels * h * w))
    }
}

/// Box-Muller transform. The last digit of 32-bit functions differs by operating system, so it is computed in 64 bits
fn to_normal(block: &mut [f32]) {
    let (sizes, angles) = block.split_at_mut(BLOCK / 2);
    for (size, angle) in sizes.iter_mut().zip(angles) {
        let radius = (-2.0 * (1.0 - *size as f64).ln()).sqrt();
        let (sin, cos) = (std::f64::consts::TAU * *angle as f64).sin_cos();
        (*size, *angle) = ((radius * cos) as f32, (radius * sin) as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference values from torch.randn(count, generator=torch.Generator().manual_seed(seed))
    #[test]
    fn matches_torch_randn() {
        let mut random = TorchRandom::new(42);
        let first = random.normal(16_384);
        let next = random.normal(16_384)[0];
        for (value, expected) in [
            (first[0], 1.926_915_3),
            (first[2], 0.900_717_2),
            (first[16_383], -0.293_406_1),
            (next, -1.304_658_7),
        ] {
            assert!((value - expected).abs() < 1e-5, "{value} {expected}");
        }
        let uneven = TorchRandom::new(7).normal(20);
        for (value, expected) in [
            (uneven[0], -0.820_134_5),
            (uneven[4], 0.198_445_05),
            (uneven[19], -0.356_722_53),
        ] {
            assert!((value - expected).abs() < 1e-5, "{value} {expected}");
        }
    }
}
