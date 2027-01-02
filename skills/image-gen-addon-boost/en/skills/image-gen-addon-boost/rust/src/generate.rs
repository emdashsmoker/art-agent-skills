//! Generates images from a prompt and applies the chosen post-processing.

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Result, bail};
use image::RgbImage;

use crate::imaging::{self, Size};
use crate::presets::{CpuModel, ImageInput, Keep, ModelFiles, Preset, Quant, Setting, option_name};
use crate::sd15::{self, Settings};
use crate::{amx, flow, pillow};

/// When the default generation size of a square preset is smaller than this, the result is enlarged to this size
const MIN_SHORT_SIDE: u32 = 512;

/// An input image given by the user
pub struct Source {
    pub image: RgbImage,
    /// File name to write in the reproduction details
    pub name: String,
    /// How much noise is mixed in. When it is not given, the value that fits `keep` is used
    pub strength: Option<f64>,
    pub keep: Keep,
}

/// An input image fitted to the size the model reads
struct Input {
    image: RgbImage,
    /// None for models that read the input image as a reference
    strength: Option<f64>,
}

pub struct Request {
    pub prompt: String,
    pub negative: Option<String>,
    pub preset: Preset,
    pub setting: Setting,
    pub steps: Option<u32>,
    pub guidance: Option<f32>,
    pub quant: Option<Quant>,
    pub text_encoder: Option<Quant>,
    pub resolution: Setting,
    pub gen_size: Option<Size>,
    pub size: Option<Size>,
    /// Width and height ratio, when only the generation ratio is given without a result size
    pub ratio: Option<Size>,
    /// When true, keeps the result at a working size with only the target ratio, without enlargement.
    /// Used by procedures that apply upscaling only once after all corrections are done
    pub working_size: bool,
    pub anchor: (f64, f64),
    pub seed: i64,
    pub count: u32,
    pub image: Option<Source>,
}

/// A function that takes the index of an image and makes the picture
type Painter<'a> = Box<dyn FnMut(u32) -> Result<RgbImage> + 'a>;

pub struct Destination {
    pub folder: PathBuf,
    pub name: String,
    pub extension: &'static str,
    pub overwrite: bool,
}

/// One saved file and the values that made it
pub struct Saved {
    pub path: PathBuf,
    pub size: Size,
    pub seed: i64,
    pub steps: u32,
    pub guidance: f32,
    /// Quantization levels (diffusion model, text encoder) of a model that generates several aspect ratios
    pub quant: Option<(Quant, Quant)>,
    pub generation_size: Size,
    /// Whether it was computed in bfloat16
    pub half_precision: bool,
    /// How much noise was mixed into the input image
    pub strength: Option<f64>,
    /// Time taken to draw and post-process this image
    pub seconds: f64,
    /// Time to open the model. Present for the first image only
    pub load_seconds: Option<f64>,
}

/// Values the user gave, combined with the defaults of the preset
struct Resolved {
    steps: u32,
    guidance: f32,
    quant: Quant,
    text_encoder: Quant,
    size: Size,
    /// How much noise is mixed into the input image. None without an input image or for models that read it as a reference
    strength: Option<f64>,
}

impl Request {
    fn resolve(&self) -> Result<Resolved> {
        let quant = self.quant.unwrap_or(self.preset.quant(self.setting));
        let text_encoder = self.text_encoder.unwrap_or(quant);
        if self.preset == Preset::Moss && (quant, text_encoder) != (Quant::Q4, Quant::Q4) {
            bail!(
                "moss-image supports the 4-bit model files only. Set --quant and --text-encoder to q4"
            );
        }
        let size = match &self.image {
            None => self.preset.generation_size(
                self.resolution,
                self.gen_size,
                self.size.or(self.ratio),
            )?,
            Some(source) => self.preset.image_input_size(
                self.resolution,
                self.gen_size,
                imaging::size_of(&source.image),
            )?,
        };
        let steps = self
            .steps
            .unwrap_or(self.preset.steps_at(self.setting, size.pixels()));
        let guidance = self.guidance.unwrap_or(self.preset.guidance(self.setting));
        if self.preset == Preset::Moss
            && (self.setting == Setting::Default || guidance != 1.0 || !(1..=8).contains(&steps))
        {
            bail!(
                "moss-image generates with the step LoRA only (1 to 8 steps, guidance 1). Run the default setting of the model distributor with the original script"
            );
        }
        let strength = match &self.image {
            None => None,
            Some(source) => self.input_strength(source, steps)?,
        };
        Ok(Resolved {
            steps,
            guidance,
            quant,
            text_encoder,
            size,
            strength,
        })
    }

    /// Fits the input image to the generation size. The excess is cut equally from both sides
    fn input(&self, values: &Resolved) -> Option<Input> {
        self.image.as_ref().map(|source| Input {
            image: pillow::fit(&source.image, self.preset.reference_size(values.size)),
            strength: values.strength,
        })
    }

    /// How much noise is mixed into the input image. None for models that read it as a reference
    fn input_strength(&self, source: &Source, steps: u32) -> Result<Option<f64>> {
        let preset = option_name(&self.preset);
        let strengths = match (self.preset.image_input(), source.strength) {
            (None, _) => bail!(
                "{preset} takes no input image. Choose dreamshaper-8-lcm, flux2-klein-4b, z-image-turbo or moss-image"
            ),
            (Some(ImageInput::Reference), Some(_)) => {
                bail!("{preset} reads the input image as a reference and takes no --strength")
            }
            (Some(ImageInput::Reference), None) => return Ok(None),
            (Some(ImageInput::Initial { strengths }), _) => strengths,
        };
        let strength = source.strength.unwrap_or(strengths[source.keep as usize]);
        // The standard model runs only as many steps as the strength times the step count, rounded down
        if self.preset == Preset::Standard && ((steps as f64 * strength) as u32) < 1 {
            bail!(
                "{steps} steps at strength {strength} leave no step to run. Use --setting default or a higher strength"
            );
        }
        Ok(Some(strength))
    }

    /// A function that takes a seed and makes a picture. The model is opened only once
    fn cpu_painter<'a>(
        &'a self,
        files: &ModelFiles,
        values: &'a Resolved,
        input: Option<&'a Input>,
    ) -> Result<Painter<'a>> {
        Ok(match self.preset.cpu_model() {
            CpuModel::StableDiffusion(sampler) => {
                let pipeline = sd15::Pipeline::open(files, sampler)?;
                Box::new(move |index| {
                    let settings = self.cpu_settings(values, index);
                    match input {
                        Some(Input { image, strength }) => {
                            pipeline.transform(&settings, image, strength.unwrap_or(1.0))
                        }
                        None => pipeline.generate(&settings, values.size),
                    }
                })
            }
            CpuModel::Flow(family) => {
                let input = input.map(|input| flow::Input {
                    image: &input.image,
                    strength: input.strength.unwrap_or(1.0) as f32,
                });
                let settings = self.cpu_settings(values, 0);
                let mut pipeline = flow::Pipeline::open(files, family, &settings, input.as_ref())?;
                Box::new(move |index| {
                    let is_last = index + 1 == self.count;
                    pipeline.generate(&self.cpu_settings(values, index), values.size, is_last)
                })
            }
        })
    }

    fn cpu_settings(&self, values: &Resolved, index: u32) -> Settings<'_> {
        Settings {
            prompt: &self.prompt,
            negative: self.negative.as_deref().unwrap_or_default(),
            steps: values.steps as usize,
            guidance: values.guidance,
            seed: self.seed + index as i64,
        }
    }

    /// Reproduction details to record in the image. Follows the widely used format of generation parameters
    fn note(&self, values: &Resolved, seed: i64, device: &str) -> String {
        let mut note = self.prompt.clone();
        if let Some(negative) = &self.negative {
            note += &format!("\nNegative prompt: {negative}");
        }
        note += &format!(
            "\nSteps: {}, CFG scale: {}, Seed: {seed}, Size: {}, Model: {}",
            values.steps,
            values.guidance,
            values.size,
            option_name(&self.preset)
        );
        if self.preset.is_wide() {
            let quant = option_name(&values.quant);
            note += &format!(
                ", Quant: {quant}, Text encoder: {}",
                option_name(&values.text_encoder)
            );
        }
        if let Some(source) = &self.image {
            note += &format!(", Input image: {}", source.name);
            if let Some(strength) = values.strength {
                note += &format!(", Denoising strength: {strength}");
            }
        }
        // The same seed can give different fine details on another device
        note += &format!(", Device: {device}");
        note
    }

    /// Fits the result size. When it stays at the working size, it is only cropped to the target ratio
    fn finish(&self, image: RgbImage) -> RgbImage {
        match (self.size, self.working_size) {
            (Some(target), true) => {
                imaging::cover(&image, working_size(&image, target), self.anchor)
            }
            (Some(target), false) => imaging::cover(&image, target, self.anchor),
            (None, true) => image,
            (None, false) => {
                let short = image.width().min(image.height());
                if short < MIN_SHORT_SIDE && self.gen_size.is_none() && !self.preset.is_wide() {
                    let scale = MIN_SHORT_SIDE as f64 / short as f64;
                    imaging::resize(&image, imaging::size_of(&image).scaled(scale))
                } else {
                    image
                }
            }
        }
    }
}

/// A size with only the target ratio, without enlargement
fn working_size(image: &RgbImage, target: Size) -> Size {
    let shrink = (image.width() as f64 / target.width as f64)
        .min(image.height() as f64 / target.height as f64);
    target.scaled(shrink.min(1.0))
}

impl Destination {
    /// Adds an index for several images, and a further number when a file already exists. Same as the naming rule of the original skill
    fn path(&self, index: u32, count: u32) -> PathBuf {
        let stem = if count == 1 {
            self.name.clone()
        } else {
            format!("{}-{:02}", self.name, index + 1)
        };
        let candidate = |suffix: &str| {
            self.folder
                .join(format!("{stem}{suffix}.{}", self.extension))
        };
        let first = candidate("");
        if self.overwrite || !first.exists() {
            return first;
        }
        (2..)
            .map(|serial| candidate(&format!("-{serial}")))
            .find(|path| !path.exists())
            .unwrap_or(first)
    }
}

/// One drawn picture and the values that made it
struct Drawn<'a> {
    index: u32,
    image: RgbImage,
    values: &'a Resolved,
    half_precision: bool,
    seconds: f64,
    load_seconds: Option<f64>,
}

/// Draws images one by one as requested and passes them to `each`
fn render(request: &Request, mut each: impl FnMut(Drawn) -> Result<()>) -> Result<()> {
    let values = request.resolve()?;
    // bfloat16 gives different fine details even with the same seed, so the precision is recorded as well
    let half_precision = !request.preset.is_wide() && amx::is_available();
    warn_if_memory_is_short(request.preset, values.quant);
    let files = request.preset.files(values.quant, values.text_encoder);
    let input = request.input(&values);
    let started = Instant::now();
    let mut painter = request.cpu_painter(&files, &values, input.as_ref())?;
    let mut load_seconds = Some(started.elapsed().as_secs_f64());
    for index in 0..request.count {
        let started = Instant::now();
        let image = painter(index)?;
        each(Drawn {
            index,
            image,
            values: &values,
            half_precision,
            seconds: started.elapsed().as_secs_f64(),
            load_seconds: load_seconds.take(),
        })?;
    }
    Ok(())
}

pub fn generate(
    request: &Request,
    destination: &Destination,
    mut report: impl FnMut(&Saved),
) -> Result<()> {
    render(request, |drawn| {
        let started = Instant::now();
        let seed = request.seed + drawn.index as i64;
        let image = request.finish(drawn.image);
        let path = destination.path(drawn.index, request.count);
        let device = if drawn.half_precision {
            "CPU, Precision: bf16"
        } else {
            "CPU"
        };
        let note = request.note(drawn.values, seed, device);
        imaging::save(&image, &path, Some(&note))?;
        let values = drawn.values;
        report(&Saved {
            path: absolute(&path),
            size: imaging::size_of(&image),
            seed,
            steps: values.steps,
            guidance: values.guidance,
            quant: request
                .preset
                .is_wide()
                .then_some((values.quant, values.text_encoder)),
            generation_size: values.size,
            half_precision: drawn.half_precision,
            strength: values.strength,
            seconds: drawn.seconds + started.elapsed().as_secs_f64(),
            load_seconds: drawn.load_seconds,
        });
        Ok(())
    })
}

/// Passes on only the drawn pictures with their index, without post-processing or saving. Used by commands that process the picture further
pub fn draw(request: &Request, mut each: impl FnMut(u32, RgbImage) -> Result<()>) -> Result<()> {
    render(request, |drawn| each(drawn.index, drawn.image))
}

fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

/// When memory runs short, the disk stands in for memory, and the run slows down a lot or stops
fn warn_if_memory_is_short(preset: Preset, quant: Quant) {
    let total = sysinfo::System::new_with_specifics(
        sysinfo::RefreshKind::nothing().with_memory(sysinfo::MemoryRefreshKind::everything()),
    )
    .total_memory() as f64
        / 1024f64.powi(3);
    if let Some(need) = preset.cpu_memory_gb(quant).filter(|need| total < *need) {
        let advice = if quant == Quant::Q8 {
            ". --quant q4 is recommended"
        } else {
            ""
        };
        eprintln!("Warning: total memory {total:.1}GB, recommended {need:.1}GB{advice}");
    }
}
