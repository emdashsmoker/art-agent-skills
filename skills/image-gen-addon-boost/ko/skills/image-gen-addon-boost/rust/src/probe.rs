//! 이 컴퓨터의 연산 속도를 수 초 동안 재고 기능별 예상 시간을 계산한다.
//!
//! 모델 파일은 읽지 않는다. 신경망이 실제로 쓰는 합성곱과 양자화 행렬 곱을 임의의 값으로 실행해
//! 속도(GFLOPS)를 재고, 기능마다 미리 재 둔 작업량(GFLOP)을 그 속도로 나눈다.
//! 원본 스킬의 probe.py가 예상 시간을 계산하는 방식과 같으므로 두 결과를 기능별로 비교할 수 있다.

use std::hint::black_box;
use std::time::Instant;

use anyhow::Result;
use serde_json::{Map as Fields, Value, json};

use crate::amx;
use crate::nn::{Map, Padding, conv2d};
use crate::presets::{Preset, Quant, Setting, option_name};
use crate::quant::{BLOCK, Bits, Block, PackedMatrix};
use crate::store;

/// 측정 하나에 쓰는 시간
const BENCH_SECONDS: f64 = 0.6;
/// 합성곱 측정의 채널 수와 한 변. 512x512 이미지를 그리는 U-Net의 중간 층과 같은 크기
const CONV_CHANNELS: usize = 320;
const CONV_EDGE: usize = 32;
/// 양자화 행렬 곱 측정의 가중치 한 변과 입력 행 수. 트랜스포머 층과 비슷한 크기
const QUANT_SIDE: usize = 2048;
const QUANT_ROWS: usize = 256;
const BYTES_PER_GB: f64 = 1024.0 * 1024.0 * 1024.0;
/// 화질 보정의 예상 시간을 계산하는 입력 한 변
const UPSCALE_EDGE: u32 = 512;
/// 기본 방식의 부위 다시 그리기가 쓰는 스텝 수
const INPAINT_STEPS: u32 = 6;

/// 한 번 실행하는 작업량(GFLOP). 모델을 열고 프롬프트를 읽는 고정 부분과 스텝마다 반복하는 부분으로 나눈다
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

// 작업량 = (실제 소요 시간) x (같은 컴퓨터에서 잰 속도). AMX를 지원하는 CPU 한 대에서 스텝 수를 바꿔 가며
// 실행해 고정 부분과 반복 부분을 나눴다. 다시 맞추려면 같은 컴퓨터에서 probe 명령과 실제 명령을 실행해
// 결과 기록의 seconds에 측정 속도를 곱한다.
// 표준, 경량, 플랫 모델과 기본 방식의 부위 다시 그리기는 합성곱 속도를 기준으로 한다.
// 32비트 계산은 32비트 합성곱 속도로, bfloat16 계산은 bfloat16 합성곱 속도로 나누며 작업량도 따로 둔다.
// bfloat16은 일부 연산만 빨라져 두 계산의 작업량이 다르기 때문이다.
// 시간은 결과 기록의 seconds와 같은 범위다. 모델을 여는 시간은 넣지 않는다.

/// (32비트, bfloat16)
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
/// 한 스텝으로 생성하는 모델이라 반복 부분을 나누지 않았다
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
// 정밀과 고품질 모델은 4비트 양자화 행렬 곱의 속도를 기준으로 한다. 8비트는 같은 작업량을 8비트 속도로 나눈다.
// 고정 부분은 모델을 열고 프롬프트를 읽는 시간이므로 한 장의 전체 시간이 된다. 원본 스킬의 예상 시간과 같은 범위다.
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
/// 정밀 방식의 부위 다시 그리기. 영역을 참조 이미지로 함께 읽어 스텝마다 작업량이 더 크다
const INPAINT_PRECISE: Work = Work {
    fixed: 7350.0,
    per_step: 20200.0,
};
/// 그래픽 방식의 부위 다시 그리기. 고정 부분에 이미지 인코더와 편집 LoRA를 읽는 시간이 들어 있다
const INPAINT_GRAPHIC: Work = Work {
    fixed: 42000.0,
    per_step: 20500.0,
};
/// 얼굴 복원. 고정 부분은 얼굴 탐지, 반복 부분은 얼굴 하나의 복원. 32비트 합성곱 속도 기준
const FACE: Work = Work {
    fixed: 154.0,
    per_step: 998.0,
};
/// 화질 보정. 입력 100만 화소의 작업량. 32비트 합성곱 속도 기준
const UPSCALE_GENERAL_PER_MEGAPIXEL: f64 = 3840.0;
const UPSCALE_FLAT_PER_MEGAPIXEL: f64 = 2310.0;

/// 측정한 속도(GFLOPS)
struct Speeds {
    conv_f32: f64,
    /// AMX를 지원하는 CPU에서만 잰다
    conv_bf16: Option<f64>,
    quant_q4: f64,
    quant_q8: f64,
}

/// 준비 실행 한 번 뒤 정해진 시간 동안 반복해 초당 작업량을 잰다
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

/// 측정마다 같은 값을 쓰도록 고정한 난수열. -1에서 1 사이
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

/// 3x3 합성곱의 속도. `half`가 참이면 AMX로 계산하는 bfloat16 합성곱을 잰다
fn conv_gflops(half: bool) -> f64 {
    let (c, edge) = (CONV_CHANNELS, CONV_EDGE);
    let x = Map::new(c, edge, edge, noise(c * edge * edge));
    let weight = noise(c * c * 9);
    let shape = [c, c, 3, 3];
    let flop = 2.0 * (c * c * 9 * edge * edge) as f64;
    if half {
        // AMX를 지원하는 CPU에서만 호출한다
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

/// 초 단위 예상 시간. 10초 미만은 소수 첫째 자리까지 남긴다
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
    /// 표준, 경량, 플랫 모델이 쓰는 (작업량, 속도, 가중치 이름)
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

    /// 한 장의 예상 시간과 그 계산에 쓴 값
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
                // 그래픽 모델의 기본값 설정은 원본 스크립트가 실행한다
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

/// 실행 환경과 기능별 예상 시간. `custom`은 스텝 수를 바꿔 따로 계산할 (모델, 스텝 수)
pub fn report(custom: Option<(Preset, u32)>) -> Result<Value> {
    let speeds = measure();
    let memory = total_memory_gb();
    let root = store::root()?;
    let models = store::model_folder()?;
    // 모델 폴더가 아직 없으면 가장 가까운 상위 폴더의 여유 공간을 읽음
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
