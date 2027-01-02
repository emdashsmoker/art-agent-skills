//! Model files and generation values fixed for each preset.

use anyhow::{Result, bail};
use clap::ValueEnum;

use crate::flow;
use crate::imaging::Size;
use crate::sd15;
use crate::store::{self, Asset};

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Preset {
    /// Standard: photographic, illustration, painting, watercolor
    #[value(name = "dreamshaper-8-lcm", alias = "standard")]
    Standard,
    /// Light: generates in one step, the fastest
    #[value(name = "sdxs", alias = "light")]
    Sdxs,
    /// Flat: vector art with solid fills, watercolor with paint bleed
    #[value(name = "tiny-sd", alias = "flat")]
    TinySd,
    /// Precise: follows natural-language instructions and renders shapes most accurately
    #[value(name = "flux2-klein-4b", alias = "precise")]
    Flux2,
    /// High quality: the most realistic texture and fine detail
    #[value(name = "z-image-turbo", alias = "quality")]
    ZImage,
    /// Graphic: text placement in diagrams and posters, photos and pictures
    #[value(name = "moss-image", alias = "graphic")]
    Moss,
}

/// Choice name used on the command line
pub fn option_name(value: &impl ValueEnum) -> String {
    value
        .to_possible_value()
        .map_or(String::new(), |name| name.get_name().to_string())
}

/// A set of defaults for the step count, the quantization level and the resolution
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Setting {
    /// Values that cut generation time and memory
    Optimized,
    /// Values given by the publisher of the model
    #[value(alias = "custom")]
    Default,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum Quant {
    Q4,
    Q8,
}

/// How a model reads an input image
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ImageInput {
    /// Reads it together with the prompt and redraws it as the prompt instructs
    Reference,
    /// Starts from the input image mixed with noise. The more noise is mixed in, the less of the input image remains
    Initial { strengths: [f64; 3] },
}

/// How much of the input image to keep
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Keep {
    /// Keeps even the positions of small objects
    Source,
    /// Changes the style and keeps the composition and the shapes
    Balanced,
    /// Keeps only the overall composition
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

/// How the model files are organized
pub enum ModelFiles {
    /// The diffusers folder layout. PyTorch files are converted to safetensors once
    Folder {
        /// UNet, VAE and text encoder, in this order
        parts: [Asset; 3],
    },
    /// A quantized model split into a diffusion model, a text encoder and a VAE
    Split {
        diffusion: Asset,
        text_encoder: Asset,
        vae: Asset,
        /// A LoRA added to the diffusion model
        adapter: Option<Asset>,
        /// Files used only with an input image
        editor: Option<Editor>,
    },
}

/// Model files that editing needs in addition
#[derive(Clone, Copy)]
pub struct Editor {
    /// The LoRA that makes the model read the input image as a reference
    pub adapter: Asset,
    /// The network with which the text encoder reads the image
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

/// Kinds of CPU-only implementation
#[derive(Clone, Copy)]
pub enum CpuModel {
    StableDiffusion(sd15::Sampler),
    Flow(flow::Family),
}

const SQUARE_STEP: u32 = 64;
/// Unit of the sizes the U-Net takes. It is finer than for square sizes, so the ratio of the input image can be kept
const INPUT_STEP: u32 = 8;
const SQUARE_EDGE_RANGE: (u32, u32) = (256, 768);
const PORTRAIT_MAX_HEIGHT: u32 = 1024;
const WIDE_STEP: u32 = 16;
const WIDE_MIN_SIDE: u32 = 256;
const WIDE_MAX_RATIO: f64 = 2.0;
const WIDE_DEFAULT_RATIO: f64 = 3.0 / 4.0;

impl Preset {
    /// Whether the model was trained on several aspect ratios and generates directly at the target ratio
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

    /// Default step count, which also depends on the generation size. The step LoRA of the graphic model uses more steps for pictures larger than 1024x1024
    pub fn steps_at(self, setting: Setting, pixels: u64) -> u32 {
        match (self, pixels) {
            (Preset::Moss, 0..=1_048_576) => 4,
            (Preset::Moss, 1_048_577..=1_572_864) => 6,
            (Preset::Moss, _) => 8,
            _ => self.steps(setting),
        }
    }

    /// Quantization level of the setting. The graphic model uses only 4-bit files
    pub fn quant(self, setting: Setting) -> Quant {
        match self {
            Preset::Moss => Quant::Q4,
            _ => setting.quant(),
        }
    }

    /// 1 means that no guidance is used
    pub fn guidance(self, setting: Setting) -> f32 {
        match (self, setting) {
            (Preset::Standard, Setting::Optimized) => 1.5,
            (Preset::Standard, Setting::Default) => 2.0,
            (Preset::TinySd, _) => 7.5,
            (Preset::Sdxs | Preset::Flux2 | Preset::ZImage | Preset::Moss, _) => 1.0,
        }
    }

    /// (sampler, sigma array). When it is not given, the engine picks one that fits the model
    pub fn sampler(self) -> Option<(&'static str, &'static str)> {
        match self {
            Preset::Standard => Some(("lcm", "lcm")),
            // Shapes break down with the LCM sampler, so DPM-Solver++ is used
            Preset::TinySd => Some(("dpm++2m", "discrete")),
            Preset::Sdxs | Preset::Flux2 | Preset::ZImage | Preset::Moss => None,
        }
    }

    /// How the CPU-only implementation computes this model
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
            // The VAE holds the same values as that of FLUX.2, so the file is shared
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

    /// Total memory (GB) needed to generate one image on the CPU. None for small models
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

    /// How an input image is read. None for models that take none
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

    /// Size of the input image passed to the model when the generation size is `generation`.
    /// The editing LoRA of the graphic model was trained on references with a long side of 384 pixels, so a larger reference only adds time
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

    /// Generation size with an input image. The pixel count follows the generation resolution, and the ratio follows the input image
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

    /// Largest pixel count stated in the documents of the model
    fn max_pixels(self) -> u64 {
        match self {
            Preset::Flux2 => 2048 * 2048,
            Preset::ZImage => 1536 * 1536,
            Preset::Moss => 2048 * 2048,
            Preset::Standard | Preset::Sdxs | Preset::TinySd => (SQUARE_EDGE_RANGE.1 as u64).pow(2),
        }
    }

    /// Decides the pixel size the model draws.
    /// `custom` is the generation size the user named, and `target` is the size of the final result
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

    /// Models trained on square images must generate squares so that the subject does not repeat or stretch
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
        // The publisher of the standard model describes portrait generation up to a height of 1024
        if self == Preset::Standard && custom.height > custom.width {
            let size = Size {
                width: snap(custom.width as f64, SQUARE_STEP),
                height: snap(custom.height as f64, SQUARE_STEP),
            };
            if size.width < low || size.width > high || size.height > PORTRAIT_MAX_HEIGHT {
                bail!(
                    "a portrait generation size needs a width from {low} to {high} and a height of up to {PORTRAIT_MAX_HEIGHT}: {size}"
                );
            }
            return Ok(size);
        }
        let edge = snap((custom.pixels() as f64).sqrt(), SQUARE_STEP);
        if edge < low || edge > high {
            bail!(
                "this preset generates squares with a side from {low} to {high}: {custom} corresponds to a side of {edge}"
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
            // The smallest size the guide of the graphic model supports
            (None, Setting::Optimized) if self == Preset::Moss => 512 * 512,
            (None, Setting::Optimized) => 384 * 512,
            (None, Setting::Default) => 1024 * 1024,
        };
        if pixels > self.max_pixels() {
            bail!(
                "the generation size exceeds the limit of the model: {pixels} pixels, limit {} pixels",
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

/// A size in multiples of `step` with a pixel count near `pixels` and the ratio of `source`.
/// It tries the short side one step at a time and picks the size with the nearest ratio, so that little of the input image is cut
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
    // When several sizes match the ratio equally well, the one with the nearer pixel count is picked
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

/// The nearest multiple of `step`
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

    /// Reference values computed with the input_image_size function of the original skill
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
