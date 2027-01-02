//! Measures the computing speed of this computer for a few seconds and calculates the estimated time of each feature.
//!
//! No model file is read. It runs the convolutions and quantized matrix products that the networks really use on arbitrary values
//! to measure the speed (GFLOPS), and divides the workload (GFLOP) measured in advance for each feature by that speed.
//! probe.py of the original skill calculates its estimates in the same way, so the two results can be compared feature by feature.

use std::hint::black_box;
use std::time::Instant;

use anyhow::Result;
use serde_json::{Map as Fields, Value, json};

use crate::amx;
use crate::nn::{Map, Padding, conv2d};
use crate::presets::{Preset, Quant, Setting, option_name};
use crate::quant::{BLOCK, Bits, Block, PackedMatrix};
use crate::store;

/// Time spent on one measurement
const BENCH_SECONDS: f64 = 0.6;
/// Channels and side of the convolution measurement. The size of a middle layer of the U-Net that draws a 512x512 image
const CONV_CHANNELS: usize = 320;
const CONV_EDGE: usize = 32;
/// Side of the weights and number of input rows in the quantized product measurement. Close to the size of a transformer layer
const QUANT_SIDE: usize = 2048;
const QUANT_ROWS: usize = 256;
const BYTES_PER_GB: f64 = 1024.0 * 1024.0 * 1024.0;
/// Side of the input for which the time of upscaling is estimated
const UPSCALE_EDGE: u32 = 512;
/// Number of steps that region redrawing with the basic method uses
const INPAINT_STEPS: u32 = 6;

/// Workload of one run (GFLOP), split into a fixed part that opens the model and reads the prompt and a part repeated every step
#[derive(Clone, Copy)]
struct Work {
    fixed: f64,
    per_step: f64,
}

impl Work {
    fn seconds(self, steps: u32, gflops: f64) -> f64 {
        (self.fixed + self.per_step * steps as f64) / gflops
    }
}

// Workload = (actual time) x (speed measured on the same computer). The fixed and repeated parts were separated by runs with
// different step counts on one CPU that supports AMX. To recalibrate, run the probe command and the actual command on the same
// computer and multiply the seconds in the result record by the measured speed.
// The standard, light and flat models and region redrawing with the basic method are based on the convolution speed.
// 32-bit runs are divided by the 32-bit convolution speed and bfloat16 runs by the bfloat16 speed, each with its own workload,
// because bfloat16 speeds up only some of the operations and the two workloads differ.
// The time covers the same range as seconds in the result record. The time to open the model is left out.

/// (32-bit, bfloat16)
const STANDARD: (Work, Work) = (
    Work {
        fixed: 1550.0,
        per_step: 2000.0,
    },
    Work {
        fixed: 5280.0,
        per_step: 4930.0,
    },
);
/// This model generates in one step, so the repeated part is not separated
const SDXS: (Work, Work) = (
    Work {
        fixed: 610.0,
        per_step: 0.0,
    },
    Work {
        fixed: 1520.0,
        per_step: 0.0,
    },
);
const TINY_SD: (Work, Work) = (
    Work {
        fixed: 1160.0,
        per_step: 690.0,
    },
    Work {
        fixed: 4800.0,
        per_step: 1280.0,
    },
);
const INPAINT_BASIC: (Work, Work) = (
    Work {
        fixed: 2590.0,
        per_step: 1730.0,
    },
    Work {
        fixed: 9890.0,
        per_step: 4560.0,
    },
);
// The precise and high-quality models are based on the speed of the 4-bit quantized matrix product. For 8 bits, the same workload is divided by the 8-bit speed.
// The fixed part is the time to open the model and read the prompt, so the result is the full time of one image, the same range as the estimate of the original skill.
const FLUX2: Work = Work {
    fixed: 7390.0,
    per_step: 11500.0,
};
const Z_IMAGE: Work = Work {
    fixed: 4010.0,
    per_step: 11500.0,
};
const MOSS: Work = Work {
    fixed: 25900.0,
    per_step: 14800.0,
};
/// Region redrawing with the precise method. It also reads the area as a reference image, so each step has a larger workload
const INPAINT_PRECISE: Work = Work {
    fixed: 7350.0,
    per_step: 20200.0,
};
/// Redrawing an area with the graphic method. The fixed part includes the time to read the image encoder and the editing LoRA
const INPAINT_GRAPHIC: Work = Work {
    fixed: 42000.0,
    per_step: 20500.0,
};
/// Face restoration. The fixed part is face detection, and the repeated part is the restoration of one face. Based on the 32-bit convolution speed
const FACE: Work = Work {
    fixed: 154.0,
    per_step: 998.0,
};
/// Upscaling. Workload for an input of one million pixels. Based on the 32-bit convolution speed
const UPSCALE_GENERAL_PER_MEGAPIXEL: f64 = 3840.0;
const UPSCALE_FLAT_PER_MEGAPIXEL: f64 = 2310.0;

/// Measured speeds (GFLOPS)
struct Speeds {
    conv_f32: f64,
    /// Measured only on CPUs that support AMX
    conv_bf16: Option<f64>,
    quant_q4: f64,
    quant_q8: f64,
}

/// After one warm-up run, repeats for a fixed time and measures the work done per second
fn gflops(mut run: impl FnMut(), flop_per_run: f64) -> f64 {
    run();
    let started = Instant::now();
    let mut runs = 0u32;
    while started.elapsed().as_secs_f64() < BENCH_SECONDS {
        run();
        runs += 1;
    }
    flop_per_run * runs as f64 / started.elapsed().as_secs_f64() / 1e9
}

/// A fixed sequence of random numbers, so that every measurement uses the same values. From -1 to 1
fn noise(count: usize) -> Vec<f32> {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 40) as f32 / (1u64 << 23) as f32 - 1.0
        })
        .collect()
}

/// Speed of a 3x3 convolution. When `half` is true, measures the bfloat16 convolution computed with AMX
fn conv_gflops(half: bool) -> f64 {
    let (c, edge) = (CONV_CHANNELS, CONV_EDGE);
    let x = Map::new(c, edge, edge, noise(c * edge * edge));
    let weight = noise(c * c * 9);
    let shape = [c, c, 3, 3];
    let flop = 2.0 * (c * c * 9 * edge * edge) as f64;
    if half {
        // Called only on CPUs that support AMX
        let kernel = unsafe { amx::Kernel::pack(&weight, &shape) };
        let run = || {
            black_box(unsafe { amx::convolve(&x, &kernel, None, 1, (1, 1)) });
        };
        return gflops(run, flop);
    }
    let run = || {
        black_box(conv2d(&x, &shape, &weight, None, 1, Padding::Zero(1)));
    };
    gflops(run, flop)
}

fn quant_gflops(bits: Bits) -> f64 {
    let levels = if bits == Bits::Four { 16 } else { 256 };
    let block = |row: usize, index: usize| Block {
        levels: std::array::from_fn(|i| ((row * 31 + index * 17 + i * 7) % levels) as u8),
        scale: 0.16 / levels as f32,
        offset: -0.08,
    };
    debug_assert_eq!(QUANT_SIDE % BLOCK, 0);
    let matrix = PackedMatrix::new(QUANT_SIDE, QUANT_SIDE, bits, block);
    let x = noise(QUANT_ROWS * QUANT_SIDE);
    let run = || {
        black_box(matrix.multiply(&x));
    };
    gflops(run, 2.0 * (QUANT_SIDE * QUANT_SIDE * QUANT_ROWS) as f64)
}

fn measure() -> Speeds {
    let conv_f32 = conv_gflops(false);
    let conv_bf16 = amx::is_available().then(|| conv_gflops(true));
    Speeds {
        conv_f32,
        conv_bf16,
        quant_q4: quant_gflops(Bits::Four),
        quant_q8: quant_gflops(Bits::Eight),
    }
}

/// Estimated time in seconds. Below 10 seconds, keeps one decimal place
fn rounded(seconds: f64) -> Value {
    if seconds < 10.0 {
        json!((seconds * 10.0).round() / 10.0)
    } else {
        json!(seconds.round())
    }
}

fn gigabytes(bytes: u64) -> f64 {
    (bytes as f64 / BYTES_PER_GB * 10.0).round() / 10.0
}

fn total_memory_gb() -> f64 {
    let memory = sysinfo::MemoryRefreshKind::everything();
    let system =
        sysinfo::System::new_with_specifics(sysinfo::RefreshKind::nothing().with_memory(memory));
    system.total_memory() as f64 / BYTES_PER_GB
}

impl Speeds {
    /// (workload, speed, weight name) used by the standard, light and flat models
    fn sd15_basis(&self, work: (Work, Work)) -> (Work, f64, &'static str) {
        match self.conv_bf16 {
            Some(speed) => (work.1, speed, "bf16"),
            None => (work.0, self.conv_f32, "fp32"),
        }
    }

    fn quant(&self, quant: Quant) -> f64 {
        match quant {
            Quant::Q4 => self.quant_q4,
            Quant::Q8 => self.quant_q8,
        }
    }

    /// Estimated time of one image and the values used to calculate it
    fn image(&self, preset: Preset, setting: Setting, steps: Option<u32>, memory: f64) -> Value {
        let steps = steps.unwrap_or(preset.steps(setting));
        let sd15 = |work| {
            let (work, speed, weights) = self.sd15_basis(work);
            json!({"seconds": rounded(work.seconds(steps, speed)), "steps": steps, "weights": weights})
        };
        let flow = |work: Work| {
            let quant = preset.quant(setting);
            let fits = preset
                .cpu_memory_gb(quant)
                .is_none_or(|need| memory >= need);
            json!({
                "seconds": rounded(work.seconds(steps, self.quant(quant))),
                "steps": steps,
                "weights": option_name(&quant),
                "fits_memory": fits,
            })
        };
        match preset {
            Preset::Standard => sd15(STANDARD),
            Preset::Sdxs => sd15(SDXS),
            Preset::TinySd => sd15(TINY_SD),
            Preset::Flux2 => flow(FLUX2),
            Preset::ZImage => flow(Z_IMAGE),
            Preset::Moss => flow(MOSS),
        }
    }

    fn images(&self, memory: f64) -> Value {
        let presets = [
            Preset::Standard,
            Preset::Sdxs,
            Preset::TinySd,
            Preset::Flux2,
            Preset::ZImage,
            Preset::Moss,
        ];
        let mut all = Fields::new();
        for preset in presets {
            let mut settings = Fields::new();
            for setting in [Setting::Optimized, Setting::Default] {
                // The original script runs the default setting of the graphic model
                if (preset, setting) == (Preset::Moss, Setting::Default) {
                    continue;
                }
                settings.insert(
                    option_name(&setting),
                    self.image(preset, setting, None, memory),
                );
            }
            all.insert(option_name(&preset), Value::Object(settings));
        }
        Value::Object(all)
    }

    fn tasks(&self) -> Value {
        let megapixels = (UPSCALE_EDGE * UPSCALE_EDGE) as f64 / 1e6;
        let upscale = |per_megapixel: f64| rounded(per_megapixel * megapixels / self.conv_f32);
        let (basic, basic_speed, basic_weights) = self.sd15_basis(INPAINT_BASIC);
        let flow = |work: Work, preset: Preset| {
            json!({
                "seconds": rounded(work.seconds(preset.steps(Setting::Optimized), self.quant_q4)),
                "unit": "region at the optimized resolution",
                "weights": "q4",
            })
        };
        json!({
            "face": {
                "seconds": rounded(FACE.seconds(1, self.conv_f32)),
                "unit": "image with one face",
            },
            "inpaint_basic": {
                "seconds": rounded(basic.seconds(INPAINT_STEPS, basic_speed)),
                "unit": "region",
                "weights": basic_weights,
            },
            "inpaint_precise": flow(INPAINT_PRECISE, Preset::Flux2),
            "inpaint_graphic": flow(INPAINT_GRAPHIC, Preset::Moss),
            "upscale": {
                "general": upscale(UPSCALE_GENERAL_PER_MEGAPIXEL),
                "flat": upscale(UPSCALE_FLAT_PER_MEGAPIXEL),
                "unit": format!("seconds for a {UPSCALE_EDGE}x{UPSCALE_EDGE} input"),
            },
        })
    }
}

/// Runtime environment and estimated time of each feature. `custom` is a (model, step count) pair to estimate separately
pub fn report(custom: Option<(Preset, u32)>) -> Result<Value> {
    let speeds = measure();
    let memory = total_memory_gb();
    let root = store::root()?;
    let models = store::model_folder()?;
    // When the model folder does not exist yet, reads the free space of the nearest parent folder
    let free = models
        .ancestors()
        .find_map(|folder| fs4::available_space(folder).ok());
    let one_decimal = |value: f64| (value * 10.0).round() / 10.0;
    let mut estimate = json!({
        "seconds_per_image": speeds.images(memory),
        "seconds_per_task": speeds.tasks(),
        "note": "estimate only, at the optimized resolution. The standard, light and flat presets exclude model \
                 loading, the precise and quality presets include it. Report it as an estimate and replace it \
                 with the seconds of the first result",
    });
    if let Some((preset, steps)) = custom {
        let mut values = speeds.image(preset, Setting::Default, Some(steps), memory);
        values["preset"] = json!(option_name(&preset));
        estimate["custom_estimate"] = values;
    }
    Ok(json!({
        "runtime": "rust",
        "version": env!("CARGO_PKG_VERSION"),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "device": "cpu",
        "threads": rayon::current_num_threads(),
        "native_bf16": amx::is_available(),
        "memory": {"total_gb": one_decimal(memory)},
        "cache_root": root.display().to_string(),
        "model_cache": models.display().to_string(),
        "free_disk_gb": free.map(gigabytes),
        "benchmark_gflops": {
            "conv_fp32": one_decimal(speeds.conv_f32),
            "conv_bf16": speeds.conv_bf16.map(one_decimal),
            "quant_q4": one_decimal(speeds.quant_q4),
            "quant_q8": one_decimal(speeds.quant_q8),
        },
        "estimate": estimate,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seconds_grow_with_steps() {
        let work = Work {
            fixed: 100.0,
            per_step: 50.0,
        };
        assert_eq!(work.seconds(2, 10.0), 20.0);
        assert!(work.seconds(4, 10.0) > work.seconds(2, 10.0));
    }

    #[test]
    fn noise_stays_in_range() {
        let values = noise(1000);
        assert!(values.iter().all(|value| (-1.0..=1.0).contains(value)));
        assert!(
            values.iter().any(|value| *value > 0.5) && values.iter().any(|value| *value < -0.5)
        );
    }
}
