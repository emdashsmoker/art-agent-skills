//! 프리셋마다 고정된 모델 파일과 생성 값.

use anyhow::{Result, bail};
use clap::ValueEnum;

use crate::flow;
use crate::imaging::Size;
use crate::sd15;
use crate::store::{self, Asset};

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Preset {
    /// 표준: 사진풍, 일러스트, 회화, 수채화
    #[value(name = "dreamshaper-8-lcm", alias = "standard")]
    Standard,
    /// 경량: 한 스텝으로 생성해 가장 빠름
    #[value(name = "sdxs", alias = "light")]
    Sdxs,
    /// 플랫: 단색 면 벡터 그림, 물감 번짐 수채화
    #[value(name = "tiny-sd", alias = "flat")]
    TinySd,
    /// 정밀: 자연어 지시 반영과 형태 정확도가 가장 높음
    #[value(name = "flux2-klein-4b", alias = "precise")]
    Flux2,
    /// 고품질: 질감과 세부 묘사가 가장 사실적
    #[value(name = "z-image-turbo", alias = "quality")]
    ZImage,
    /// 그래픽: 도해와 포스터의 글자 배치, 사진과 그림 생성
    #[value(name = "moss-image", alias = "graphic")]
    Moss,
}

/// 명령행에서 쓰는 선택지 이름
pub fn option_name(value: &impl ValueEnum) -> String {
    value
        .to_possible_value()
        .map_or(String::new(), |name| name.get_name().to_string())
}

/// 스텝 수, 양자화 수준, 해상도의 기본값 묶음
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Setting {
    /// 생성 시간과 메모리를 줄인 값
    Optimized,
    /// 모델 배포처가 제시한 값
    #[value(alias = "custom")]
    Default,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum Quant {
    Q4,
    Q8,
}

/// 모델이 입력 이미지를 읽는 방식
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ImageInput {
    /// 프롬프트와 함께 읽고 프롬프트의 지시대로 새로 그린다
    Reference,
    /// 잡음을 섞은 입력 이미지에서 출발한다. 잡음을 섞는 정도가 클수록 입력 이미지가 적게 남는다
    Initial { strengths: [f64; 3] },
}

/// 입력 이미지를 남기는 정도
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Keep {
    /// 작은 사물의 위치까지 유지
    Source,
    /// 구도와 형태를 유지하면서 화풍을 변경
    Balanced,
    /// 전체 구도만 유지
    Style,
}

impl Setting {
    pub fn quant(self) -> Quant {
        match self {
            Setting::Optimized => Quant::Q4,
            Setting::Default => Quant::Q8,
        }
    }
}

/// 모델 파일의 구성
pub enum ModelFiles {
    /// diffusers 폴더 구조. PyTorch 형식이면 safetensors로 한 번 변환해 쓴다
    Folder {
        /// UNet, VAE, 텍스트 인코더 순서
        parts: [Asset; 3],
    },
    /// 확산모델, 텍스트 인코더, VAE가 나뉜 양자화 모델
    Split {
        diffusion: Asset,
        text_encoder: Asset,
        vae: Asset,
        /// 확산모델에 더하는 LoRA
        adapter: Option<Asset>,
        /// 입력 이미지가 있을 때만 쓰는 파일
        editor: Option<Editor>,
    },
}

/// 편집에 추가로 필요한 모델 파일
#[derive(Clone, Copy)]
pub struct Editor {
    /// 입력 이미지를 참조로 읽게 하는 LoRA
    pub adapter: Asset,
    /// 텍스트 인코더가 이미지를 읽는 신경망
    pub vision: Asset,
}

impl ModelFiles {
    pub fn assets(&self) -> Vec<Asset> {
        match self {
            ModelFiles::Folder { parts, .. } => parts.to_vec(),
            ModelFiles::Split {
                diffusion,
                text_encoder,
                vae,
                adapter,
                editor,
            } => [*diffusion, *text_encoder, *vae]
                .into_iter()
                .chain(*adapter)
                .chain(
                    editor
                        .iter()
                        .flat_map(|editor| [editor.adapter, editor.vision]),
                )
                .collect(),
        }
    }
}

/// CPU 전용 구현의 종류
#[derive(Clone, Copy)]
pub enum CpuModel {
    StableDiffusion(sd15::Sampler),
    Flow(flow::Family),
}

const SQUARE_STEP: u32 = 64;
/// U-Net이 받는 크기의 단위. 정사각형 크기보다 촘촘해 입력 이미지의 비율을 지킬 수 있다
const INPUT_STEP: u32 = 8;
const SQUARE_EDGE_RANGE: (u32, u32) = (256, 768);
const PORTRAIT_MAX_HEIGHT: u32 = 1024;
const WIDE_STEP: u32 = 16;
const WIDE_MIN_SIDE: u32 = 256;
const WIDE_MAX_RATIO: f64 = 2.0;
const WIDE_DEFAULT_RATIO: f64 = 3.0 / 4.0;

impl Preset {
    /// 여러 화면 비율로 학습되어 목표 비율로 바로 생성하는 모델인지 여부
    pub fn is_wide(self) -> bool {
        matches!(self, Preset::Flux2 | Preset::ZImage | Preset::Moss)
    }

    pub fn steps(self, setting: Setting) -> u32 {
        match (self, setting) {
            (Preset::Standard, Setting::Optimized) => 3,
            (Preset::Standard, Setting::Default) => 15,
            (Preset::Sdxs, _) => 1,
            (Preset::TinySd, _) => 16,
            (Preset::Flux2 | Preset::Moss, _) => 4,
            (Preset::ZImage, _) => 8,
        }
    }

    /// 생성 크기까지 반영한 기본 스텝 수. 그래픽 모델의 스텝 LoRA는 1024x1024보다 큰 그림에 스텝을 더 쓴다
    pub fn steps_at(self, setting: Setting, pixels: u64) -> u32 {
        match (self, pixels) {
            (Preset::Moss, 0..=1_048_576) => 4,
            (Preset::Moss, 1_048_577..=1_572_864) => 6,
            (Preset::Moss, _) => 8,
            _ => self.steps(setting),
        }
    }

    /// 설정에 맞는 양자화 수준. 그래픽 모델은 4비트 파일만 쓴다
    pub fn quant(self, setting: Setting) -> Quant {
        match self {
            Preset::Moss => Quant::Q4,
            _ => setting.quant(),
        }
    }

    /// 1은 guidance를 쓰지 않는 값
    pub fn guidance(self, setting: Setting) -> f32 {
        match (self, setting) {
            (Preset::Standard, Setting::Optimized) => 1.5,
            (Preset::Standard, Setting::Default) => 2.0,
            (Preset::TinySd, _) => 7.5,
            (Preset::Sdxs | Preset::Flux2 | Preset::ZImage | Preset::Moss, _) => 1.0,
        }
    }

    /// (샘플러, 시그마 배열). 지정하지 않으면 엔진이 모델에 맞춰 고른다
    pub fn sampler(self) -> Option<(&'static str, &'static str)> {
        match self {
            Preset::Standard => Some(("lcm", "lcm")),
            // LCM 샘플러에서는 형태가 무너져 DPM-Solver++를 사용함
            Preset::TinySd => Some(("dpm++2m", "discrete")),
            Preset::Sdxs | Preset::Flux2 | Preset::ZImage | Preset::Moss => None,
        }
    }

    /// CPU 전용 구현이 이 모델을 계산하는 방식
    pub fn cpu_model(self) -> CpuModel {
        match self {
            Preset::Standard => CpuModel::StableDiffusion(sd15::Sampler::Lcm),
            Preset::Sdxs => CpuModel::StableDiffusion(sd15::Sampler::Ddim),
            Preset::TinySd => CpuModel::StableDiffusion(sd15::Sampler::DpmPlusPlus),
            Preset::Flux2 => CpuModel::Flow(flow::Family::Flux2),
            Preset::ZImage => CpuModel::Flow(flow::Family::ZImage),
            Preset::Moss => CpuModel::Flow(flow::Family::Moss),
        }
    }

    pub fn files(self, quant: Quant, text_encoder: Quant) -> ModelFiles {
        let text_encoder = match text_encoder {
            Quant::Q4 => store::QWEN_Q4,
            Quant::Q8 => store::QWEN_Q8,
        };
        match self {
            Preset::Standard => ModelFiles::Folder {
                parts: [
                    store::STANDARD_UNET,
                    store::STANDARD_VAE,
                    store::STANDARD_TEXT,
                ],
            },
            Preset::Sdxs => ModelFiles::Folder {
                parts: [store::SDXS_UNET, store::SDXS_VAE, store::SDXS_TEXT],
            },
            Preset::TinySd => ModelFiles::Folder {
                parts: [store::TINY_UNET, store::TINY_VAE, store::TINY_TEXT],
            },
            Preset::Flux2 => ModelFiles::Split {
                diffusion: if quant == Quant::Q4 {
                    store::FLUX2_Q4
                } else {
                    store::FLUX2_Q8
                },
                text_encoder,
                vae: store::FLUX2_VAE,
                adapter: None,
                editor: None,
            },
            Preset::ZImage => ModelFiles::Split {
                diffusion: if quant == Quant::Q4 {
                    store::ZIMAGE_Q4
                } else {
                    store::ZIMAGE_Q8
                },
                text_encoder,
                vae: store::ZIMAGE_VAE,
                adapter: None,
                editor: None,
            },
            // VAE는 FLUX.2와 값이 같은 파일이라 함께 쓴다
            Preset::Moss => ModelFiles::Split {
                diffusion: store::MOSS_Q4,
                text_encoder: store::QWEN35_Q4,
                vae: store::FLUX2_VAE,
                adapter: Some(store::MOSS_STEPS_LORA),
                editor: Some(Editor {
                    adapter: store::MOSS_EDIT_LORA,
                    vision: store::QWEN35_VISION,
                }),
            },
        }
    }

    /// CPU로 한 장을 생성할 때 필요한 전체 메모리(GB). 작은 모델은 None
    pub fn cpu_memory_gb(self, quant: Quant) -> Option<f64> {
        match (self, quant) {
            (Preset::Flux2, Quant::Q4) => Some(6.0),
            (Preset::Flux2, Quant::Q8) => Some(9.0),
            (Preset::ZImage, Quant::Q4) => Some(7.5),
            (Preset::ZImage, Quant::Q8) => Some(12.0),
            (Preset::Moss, _) => Some(7.5),
            (Preset::Standard | Preset::Sdxs | Preset::TinySd, _) => None,
        }
    }

    /// 입력 이미지를 읽는 방식. 받지 않는 모델은 None
    pub fn image_input(self) -> Option<ImageInput> {
        match self {
            Preset::Flux2 | Preset::Moss => Some(ImageInput::Reference),
            Preset::Standard => Some(ImageInput::Initial {
                strengths: [0.4, 0.55, 0.8],
            }),
            Preset::ZImage => Some(ImageInput::Initial {
                strengths: [0.4, 0.6, 0.7],
            }),
            Preset::Sdxs | Preset::TinySd => None,
        }
    }

    /// 생성 크기가 `generation`일 때 모델에 넘길 입력 이미지의 크기.
    /// 그래픽 모델의 편집 LoRA는 긴 변이 384화소인 참조로 학습되어 더 큰 참조는 시간만 늘린다
    pub fn reference_size(self, generation: Size) -> Size {
        const LONGEST: f64 = 384.0;
        if self != Preset::Moss {
            return generation;
        }
        let longer = generation.width.max(generation.height) as f64;
        let scale = (LONGEST / longer).min(1.0);
        let side = |length: u32| snap(length as f64 * scale, WIDE_STEP).max(WIDE_STEP);
        Size {
            width: side(generation.width),
            height: side(generation.height),
        }
    }

    /// 입력 이미지가 있을 때의 생성 크기. 화소 수는 생성 해상도를 따르고 비율은 입력 이미지를 따른다
    pub fn image_input_size(
        self,
        resolution: Setting,
        custom: Option<Size>,
        source: Size,
    ) -> Result<Size> {
        if self.is_wide() {
            let pixels = self.wide_pixels(resolution, custom)?;
            return Ok(input_size(pixels, source, WIDE_STEP, self.max_pixels()));
        }
        let pixels = self.square_size(resolution, custom)?.pixels();
        Ok(input_size(pixels, source, INPUT_STEP, pixels))
    }

    /// 모델 문서가 밝힌 최대 화소 수
    fn max_pixels(self) -> u64 {
        match self {
            Preset::Flux2 => 2048 * 2048,
            Preset::ZImage => 1536 * 1536,
            Preset::Moss => 2048 * 2048,
            Preset::Standard | Preset::Sdxs | Preset::TinySd => (SQUARE_EDGE_RANGE.1 as u64).pow(2),
        }
    }

    /// 모델이 그릴 화소 크기를 정한다.
    /// `custom`은 사용자가 지정한 생성 크기, `target`은 최종 결과 크기
    pub fn generation_size(
        self,
        resolution: Setting,
        custom: Option<Size>,
        target: Option<Size>,
    ) -> Result<Size> {
        if self.is_wide() {
            self.wide_size(resolution, custom, target)
        } else {
            self.square_size(resolution, custom)
        }
    }

    /// 정사각형 이미지로 학습된 모델은 정사각형으로 생성해야 피사체가 반복되거나 늘어나지 않는다
    fn square_size(self, resolution: Setting, custom: Option<Size>) -> Result<Size> {
        let Some(custom) = custom else {
            let edge = if (self, resolution) == (Preset::TinySd, Setting::Optimized) {
                384
            } else {
                512
            };
            return Ok(Size {
                width: edge,
                height: edge,
            });
        };
        let (low, high) = SQUARE_EDGE_RANGE;
        // 표준 모델은 배포처가 세로 1024까지의 세로형 생성을 안내함
        if self == Preset::Standard && custom.height > custom.width {
            let size = Size {
                width: snap(custom.width as f64, SQUARE_STEP),
                height: snap(custom.height as f64, SQUARE_STEP),
            };
            if size.width < low || size.width > high || size.height > PORTRAIT_MAX_HEIGHT {
                bail!(
                    "세로형 생성 크기는 너비 {low}에서 {high}, 높이 {PORTRAIT_MAX_HEIGHT} 이하로 지정 필요: {size}"
                );
            }
            return Ok(size);
        }
        let edge = snap((custom.pixels() as f64).sqrt(), SQUARE_STEP);
        if edge < low || edge > high {
            bail!(
                "이 프리셋은 한 변이 {low}에서 {high}인 정사각형으로 생성함: {custom}은 한 변 {edge}에 해당"
            );
        }
        Ok(Size {
            width: edge,
            height: edge,
        })
    }

    fn wide_pixels(self, resolution: Setting, custom: Option<Size>) -> Result<u64> {
        let pixels = match (custom, resolution) {
            (Some(size), _) => size.pixels(),
            // 그래픽 모델의 안내서가 지원하는 가장 작은 크기
            (None, Setting::Optimized) if self == Preset::Moss => 512 * 512,
            (None, Setting::Optimized) => 384 * 512,
            (None, Setting::Default) => 1024 * 1024,
        };
        if pixels > self.max_pixels() {
            bail!(
                "생성 크기가 모델 한도를 넘음: {pixels}화소, 한도 {}화소",
                self.max_pixels()
            );
        }
        Ok(pixels)
    }

    fn wide_size(
        self,
        resolution: Setting,
        custom: Option<Size>,
        target: Option<Size>,
    ) -> Result<Size> {
        let pixels = self.wide_pixels(resolution, custom)?;
        let ratio = target.or(custom).map_or(WIDE_DEFAULT_RATIO, |size| {
            size.width as f64 / size.height as f64
        });
        let ratio = ratio.clamp(1.0 / WIDE_MAX_RATIO, WIDE_MAX_RATIO);
        let side = |length: f64| snap(length, WIDE_STEP).max(WIDE_MIN_SIDE);
        let mut size = Size {
            width: side((pixels as f64 * ratio).sqrt()),
            height: side((pixels as f64 / ratio).sqrt()),
        };
        while size.pixels() > self.max_pixels() {
            let longer = if size.width >= size.height {
                &mut size.width
            } else {
                &mut size.height
            };
            *longer -= WIDE_STEP;
        }
        Ok(size)
    }
}

/// `pixels`에 가까운 화소 수와 `source`의 비율을 가진 `step` 배수 크기.
/// 짧은 변을 한 단계씩 바꿔 보고 비율이 가장 가까운 크기를 골라 입력 이미지가 조금만 잘리게 한다
fn input_size(pixels: u64, source: Size, step: u32, max_pixels: u64) -> Size {
    let (long, short) = (
        source.width.max(source.height) as f64,
        source.width.min(source.height) as f64,
    );
    let ratio = long / short;
    let nearest = ((pixels as f64 / ratio).sqrt() / step as f64).round_ties_even() as u32;
    let nearest = nearest.max(1);
    let sizes: Vec<(u32, u32)> = ((nearest - 1).max(1)..=nearest + 1)
        .map(|short| {
            let long = (short as f64 * ratio).round_ties_even() as u32;
            (short * step, long * step)
        })
        .collect();
    let area = |size: &(u32, u32)| size.0 as u64 * size.1 as u64;
    let allowed = sizes.iter().filter(|size| area(size) <= max_pixels);
    // 비율이 똑같이 맞는 크기가 여럿이면 화소 수가 가까운 쪽을 고름
    let closeness = |size: &(u32, u32)| {
        const RATIO_DIGITS: f64 = 1e6;
        let ratio_error = (size.1 as f64 / size.0 as f64 / ratio - 1.0).abs();
        (
            (ratio_error * RATIO_DIGITS).round_ties_even() as u64,
            area(size).abs_diff(pixels),
        )
    };
    let (short, long) = allowed
        .min_by_key(|size| closeness(size))
        .unwrap_or(&sizes[0]);
    if source.width >= source.height {
        Size {
            width: *long,
            height: *short,
        }
    } else {
        Size {
            width: *short,
            height: *long,
        }
    }
}

/// `step`의 배수 가운데 가장 가까운 값
fn snap(length: f64, step: u32) -> u32 {
    (length / step as f64).round_ties_even() as u32 * step
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(width: u32, height: u32) -> Size {
        Size { width, height }
    }

    #[test]
    fn square_presets_ignore_target_ratio() {
        let target = Some(size(1024, 576));
        assert_eq!(
            Preset::Standard
                .generation_size(Setting::Optimized, None, target)
                .unwrap(),
            size(512, 512)
        );
        assert_eq!(
            Preset::TinySd
                .generation_size(Setting::Optimized, None, None)
                .unwrap(),
            size(384, 384)
        );
        assert_eq!(
            Preset::Sdxs
                .generation_size(Setting::Default, Some(size(640, 480)), None)
                .unwrap(),
            size(576, 576)
        );
    }

    #[test]
    fn standard_accepts_portrait_up_to_1024() {
        assert_eq!(
            Preset::Standard
                .generation_size(Setting::Default, Some(size(512, 1024)), None)
                .unwrap(),
            size(512, 1024)
        );
        assert!(
            Preset::Standard
                .generation_size(Setting::Default, Some(size(512, 1100)), None)
                .is_err()
        );
        assert!(
            Preset::Standard
                .generation_size(Setting::Default, Some(size(1024, 1024)), None)
                .is_err()
        );
    }

    /// 기준값은 원본 스킬의 input_image_size 함수로 계산한 결과
    #[test]
    fn image_input_keeps_the_source_ratio() {
        let cases = [
            (512 * 512, size(1200, 800), 8, 512 * 512, size(624, 416)),
            (512 * 512, size(800, 1200), 8, 512 * 512, size(416, 624)),
            (512 * 512, size(640, 640), 8, 512 * 512, size(512, 512)),
            (384 * 512, size(4032, 3024), 16, 2048 * 2048, size(512, 384)),
            (
                1024 * 1024,
                size(1080, 1920),
                16,
                1536 * 1536,
                size(784, 1392),
            ),
            (384 * 512, size(300, 1000), 16, 2048 * 2048, size(240, 800)),
            (
                1536 * 1536,
                size(1000, 1003),
                16,
                1536 * 1536,
                size(1536, 1536),
            ),
            (512 * 512, size(1000, 37), 8, 512 * 512, size(2592, 96)),
            (384 * 384, size(500, 333), 8, 384 * 384, size(456, 304)),
        ];
        for (pixels, source, step, max_pixels, expected) in cases {
            assert_eq!(input_size(pixels, source, step, max_pixels), expected);
        }
        assert_eq!(
            Preset::Standard
                .image_input_size(Setting::Optimized, None, size(1200, 800))
                .unwrap(),
            size(624, 416)
        );
        assert_eq!(
            Preset::Flux2
                .image_input_size(Setting::Optimized, None, size(4032, 3024))
                .unwrap(),
            size(512, 384)
        );
        assert!(Preset::Sdxs.image_input().is_none());
    }

    #[test]
    fn wide_presets_follow_target_ratio() {
        assert_eq!(
            Preset::Flux2
                .generation_size(Setting::Optimized, None, None)
                .unwrap(),
            size(384, 512)
        );
        assert_eq!(
            Preset::Flux2
                .generation_size(Setting::Default, None, Some(size(1, 1)))
                .unwrap(),
            size(1024, 1024)
        );
        let wide = Preset::ZImage
            .generation_size(Setting::Optimized, None, Some(size(3000, 1000)))
            .unwrap();
        assert_eq!(wide, size(624, 320));
        assert!(
            Preset::ZImage
                .generation_size(Setting::Default, Some(size(2048, 2048)), None)
                .is_err()
        );
    }
}
