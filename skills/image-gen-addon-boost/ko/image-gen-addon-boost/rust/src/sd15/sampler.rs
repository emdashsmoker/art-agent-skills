//! 잡음에서 잠재 이미지를 만드는 샘플러. 계산 순서는 diffusers의 기본 설정과 같다.

use anyhow::{Result, bail};

use super::random::TorchRandom;
use crate::imaging::Size;
use crate::nn::Map;
use crate::progress::{self, Progress};

const TRAINING_STEPS: usize = 1000;
const BETA_RANGE: (f64, f64) = (0.00085, 0.012);
/// LCM 모델이 증류될 때 쓰인 스텝 수
const LCM_ORIGINAL_STEPS: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sampler {
    Lcm,
    /// DPM-Solver++ 2차
    DpmPlusPlus,
    /// 난수를 더하지 않는 1차 샘플러
    Ddim,
}

pub struct Schedule {
    sampler: Sampler,
    /// 실행할 학습 스텝 번호. 큰 번호일수록 잡음이 많다
    timesteps: Vec<usize>,
    /// 학습 스텝마다 남아 있는 신호의 비율
    signal: Vec<f64>,
}

impl Schedule {
    /// `strength`가 1보다 작으면 앞쪽 스텝을 건너뛰어 원본의 모양을 남긴다
    pub fn new(sampler: Sampler, steps: usize, strength: f64) -> Result<Self> {
        if steps == 0 || (sampler == Sampler::Lcm && steps > LCM_ORIGINAL_STEPS) {
            bail!("이 모델의 스텝 수는 1에서 {LCM_ORIGINAL_STEPS} 사이로 지정 필요: {steps}");
        }
        let position = |i: usize| match sampler {
            Sampler::Lcm => {
                let stride = TRAINING_STEPS / LCM_ORIGINAL_STEPS;
                (LCM_ORIGINAL_STEPS - i * LCM_ORIGINAL_STEPS / steps) * stride - 1
            }
            Sampler::DpmPlusPlus => ((TRAINING_STEPS - 1) as f64 * (steps - i) as f64
                / steps as f64)
                .round_ties_even() as usize,
            Sampler::Ddim => {
                (TRAINING_STEPS as f64 - i as f64 * TRAINING_STEPS as f64 / steps as f64)
                    .round_ties_even() as usize
                    - 1
            }
        };
        let kept = ((steps as f64 * strength) as usize).min(steps);
        if kept == 0 {
            bail!("강도 {strength}에서는 실행할 스텝이 없음. 강도나 스텝 수를 늘려야 함");
        }
        let timesteps = (steps - kept..steps).map(position).collect();
        let (start, end) = (BETA_RANGE.0.sqrt(), BETA_RANGE.1.sqrt());
        let beta =
            |i: usize| (start + (end - start) * i as f64 / (TRAINING_STEPS - 1) as f64).powi(2);
        let signal = (0..TRAINING_STEPS).scan(1.0, |product, i| {
            *product *= 1.0 - beta(i);
            Some(*product)
        });
        Ok(Self {
            sampler,
            timesteps,
            signal: signal.collect(),
        })
    }

    /// 신호 대비 잡음의 표준편차
    fn sigma(&self, timestep: usize) -> f64 {
        ((1.0 - self.signal[timestep]) / self.signal[timestep]).sqrt()
    }

    /// 잠재 이미지에 첫 스텝만큼 잡음을 섞는다
    pub fn add_noise(&self, latents: &Map, noise: Map) -> Map {
        let signal = self.signal[self.timesteps[0]];
        blend(latents, signal.sqrt(), &noise, (1.0 - signal).sqrt())
    }

    /// `predict`는 잠재 이미지와 학습 스텝 번호를 받아 섞인 잡음을 예측한다
    pub fn run(
        &self,
        start: Map,
        random: &mut TorchRandom,
        mut predict: impl FnMut(&Map, f32) -> Result<Map>,
    ) -> Result<Map> {
        let mut x = start;
        let mut previous: Option<(f64, Map)> = None;
        for (i, &timestep) in self.timesteps.iter().enumerate() {
            progress::show(Progress::Step {
                current: i as u64 + 1,
                total: self.timesteps.len() as u64,
            });
            let next = self.timesteps.get(i + 1).copied();
            x = match self.sampler {
                Sampler::Lcm => self.lcm_step(&x, timestep, next, random, &mut predict)?,
                Sampler::Ddim => self.ddim_step(&x, timestep, next, &mut predict)?,
                Sampler::DpmPlusPlus => {
                    self.dpm_step(&x, timestep, next, &mut previous, &mut predict)?
                }
            };
        }
        progress::show(Progress::Finished);
        Ok(x)
    }

    fn lcm_step(
        &self,
        x: &Map,
        timestep: usize,
        next: Option<usize>,
        random: &mut TorchRandom,
        predict: &mut impl FnMut(&Map, f32) -> Result<Map>,
    ) -> Result<Map> {
        const SIGMA_DATA: f64 = 0.5;
        const TIMESTEP_SCALING: f64 = 10.0;
        let clean = self.clean_estimate(x, timestep, predict)?;
        let position = timestep as f64 * TIMESTEP_SCALING;
        let norm = position * position + SIGMA_DATA * SIGMA_DATA;
        let denoised = blend(
            &clean,
            position / norm.sqrt(),
            x,
            SIGMA_DATA * SIGMA_DATA / norm,
        );
        let Some(next) = next else {
            return Ok(denoised);
        };
        let noise = random.normal_map(
            x.c,
            Size {
                width: x.w as u32,
                height: x.h as u32,
            },
        );
        let signal = self.signal[next];
        Ok(blend(
            &denoised,
            signal.sqrt(),
            &noise,
            (1.0 - signal).sqrt(),
        ))
    }

    /// 예측한 잡음을 빼 잡음이 없는 잠재 이미지를 추정한다
    fn clean_estimate(
        &self,
        x: &Map,
        timestep: usize,
        predict: &mut impl FnMut(&Map, f32) -> Result<Map>,
    ) -> Result<Map> {
        let signal = self.signal[timestep];
        let noise = predict(x, timestep as f32)?;
        Ok(blend(
            x,
            signal.sqrt().recip(),
            &noise,
            -((1.0 - signal) / signal).sqrt(),
        ))
    }

    fn ddim_step(
        &self,
        x: &Map,
        timestep: usize,
        next: Option<usize>,
        predict: &mut impl FnMut(&Map, f32) -> Result<Map>,
    ) -> Result<Map> {
        let noise = predict(x, timestep as f32)?;
        // 마지막 스텝의 도착점은 잡음이 가장 적은 학습 스텝
        let (from, to) = (self.signal[timestep], self.signal[next.unwrap_or(0)]);
        let clean_scale = (to / from).sqrt();
        Ok(blend(
            x,
            clean_scale,
            &noise,
            (1.0 - to).sqrt() - clean_scale * (1.0 - from).sqrt(),
        ))
    }

    /// `previous`는 직전 스텝의 로그 신호 대 잡음비와 추정한 잠재 이미지
    fn dpm_step(
        &self,
        x: &Map,
        timestep: usize,
        next: Option<usize>,
        previous: &mut Option<(f64, Map)>,
        predict: &mut impl FnMut(&Map, f32) -> Result<Map>,
    ) -> Result<Map> {
        let clean = self.clean_estimate(x, timestep, predict)?;
        // 마지막 스텝은 잡음이 0인 지점까지 가므로 추정값이 그대로 결과가 됨
        let Some(next) = next else { return Ok(clean) };
        let log_ratio = |timestep: usize| -self.sigma(timestep).ln();
        let (current, target) = (log_ratio(timestep), log_ratio(next));
        let step = target - current;
        let noise_scale = |timestep: usize| (1.0 - self.signal[timestep]).sqrt();
        let weight = -self.signal[next].sqrt() * (-step).exp_m1();
        let mut out = blend(x, noise_scale(next) / noise_scale(timestep), &clean, weight);
        if let Some((before, earlier)) = previous.take() {
            let slope = 0.5 * weight * step / (current - before);
            out = blend(&out, 1.0, &blend(&clean, 1.0, &earlier, -1.0), slope);
        }
        *previous = Some((current, clean));
        Ok(out)
    }
}

fn blend(a: &Map, a_scale: f64, b: &Map, b_scale: f64) -> Map {
    let (a_scale, b_scale) = (a_scale as f32, b_scale as f32);
    a.clone().zip(b, |a, b| a * a_scale + b * b_scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 기준값은 diffusers 스케줄러의 timesteps
    #[test]
    fn timesteps_match_diffusers() {
        let timesteps =
            |sampler, steps, strength| Schedule::new(sampler, steps, strength).unwrap().timesteps;
        assert_eq!(timesteps(Sampler::Lcm, 3, 1.0), [999, 679, 339]);
        assert_eq!(timesteps(Sampler::Lcm, 6, 0.65), [499, 339, 179]);
        assert_eq!(timesteps(Sampler::Ddim, 3, 1.0), [999, 666, 332]);
        assert_eq!(
            timesteps(Sampler::DpmPlusPlus, 4, 1.0),
            [999, 749, 500, 250]
        );
    }

    #[test]
    fn invalid_step_counts_are_rejected() {
        assert!(Schedule::new(Sampler::Lcm, 51, 1.0).is_err());
        assert!(Schedule::new(Sampler::Lcm, 6, 0.1).is_err());
    }
}
