//! Samplers that turn noise into a latent image. The order of computation matches the defaults of diffusers.

use anyhow::{Result, bail};

use super::random::TorchRandom;
use crate::imaging::Size;
use crate::nn::Map;
use crate::progress::{self, Progress};

const TRAINING_STEPS: usize = 1000;
const BETA_RANGE: (f64, f64) = (0.00085, 0.012);
/// Number of steps used when the LCM model was distilled
const LCM_ORIGINAL_STEPS: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sampler {
    Lcm,
    /// Second-order DPM-Solver++
    DpmPlusPlus,
    /// A first-order sampler that adds no random numbers
    Ddim,
}

pub struct Schedule {
    sampler: Sampler,
    /// Training step numbers to run. A larger number holds more noise
    timesteps: Vec<usize>,
    /// Share of the signal that remains at each training step
    signal: Vec<f64>,
}

impl Schedule {
    /// When `strength` is below 1, skips the first steps to keep the shapes of the original
    pub fn new(sampler: Sampler, steps: usize, strength: f64) -> Result<Self> {
        if steps == 0 || (sampler == Sampler::Lcm && steps > LCM_ORIGINAL_STEPS) {
            bail!("this model takes a step count from 1 to {LCM_ORIGINAL_STEPS}: {steps}");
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
            bail!("no step to run at strength {strength}. Raise the strength or the step count");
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

    /// Standard deviation of the noise relative to the signal
    fn sigma(&self, timestep: usize) -> f64 {
        ((1.0 - self.signal[timestep]) / self.signal[timestep]).sqrt()
    }

    /// Mixes noise into the latent image by the amount of the first step
    pub fn add_noise(&self, latents: &Map, noise: Map) -> Map {
        let signal = self.signal[self.timesteps[0]];
        blend(latents, signal.sqrt(), &noise, (1.0 - signal).sqrt())
    }

    /// `predict` takes the latent image and the training step number and predicts the noise mixed in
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

    /// Removes the predicted noise to estimate the latent image without noise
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
        // The last step ends at the training step with the least noise
        let (from, to) = (self.signal[timestep], self.signal[next.unwrap_or(0)]);
        let clean_scale = (to / from).sqrt();
        Ok(blend(
            x,
            clean_scale,
            &noise,
            (1.0 - to).sqrt() - clean_scale * (1.0 - from).sqrt(),
        ))
    }

    /// `previous` is the log signal-to-noise ratio and the estimated latent image of the step before
    fn dpm_step(
        &self,
        x: &Map,
        timestep: usize,
        next: Option<usize>,
        previous: &mut Option<(f64, Map)>,
        predict: &mut impl FnMut(&Map, f32) -> Result<Map>,
    ) -> Result<Map> {
        let clean = self.clean_estimate(x, timestep, predict)?;
        // The last step goes to the point where the noise is 0, so the estimate is the result as it is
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

    /// Reference values are the timesteps of the diffusers schedulers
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
