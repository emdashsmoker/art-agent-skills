//! 프롬프트로 이미지를 생성하고 선택한 후처리를 이어서 적용한다.

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Result, bail};
use image::RgbImage;

use crate::imaging::{self, Size};
use crate::presets::{CpuModel, ImageInput, Keep, ModelFiles, Preset, Quant, Setting, option_name};
use crate::sd15::{self, Settings};
use crate::{amx, flow, pillow};

/// 정사각형 프리셋의 기본 생성 크기가 이보다 작으면 결과를 이 크기로 확대한다
const MIN_SHORT_SIDE: u32 = 512;

/// 사용자가 준 입력 이미지
pub struct Source {
    pub image: RgbImage,
    /// 재현 정보에 적을 파일 이름
    pub name: String,
    /// 잡음을 섞는 정도. 지정하지 않으면 `keep`에 맞는 값을 쓴다
    pub strength: Option<f64>,
    pub keep: Keep,
}

/// 모델이 읽는 크기에 맞춘 입력 이미지
struct Input {
    image: RgbImage,
    /// 입력 이미지를 참조로 읽는 모델은 None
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
    /// 결과 크기 없이 생성 비율만 정할 때의 가로와 세로 비
    pub ratio: Option<Size>,
    /// 참이면 결과를 확대하지 않고 목표 비율만 맞춘 작업 크기로 남긴다.
    /// 화질 보정을 모든 보정이 끝난 뒤 한 번만 적용하는 절차에 쓴다
    pub working_size: bool,
    pub anchor: (f64, f64),
    pub seed: i64,
    pub count: u32,
    pub image: Option<Source>,
}

/// 몇 번째 장인지 받아 그림을 만드는 함수
type Painter<'a> = Box<dyn FnMut(u32) -> Result<RgbImage> + 'a>;

pub struct Destination {
    pub folder: PathBuf,
    pub name: String,
    pub extension: &'static str,
    pub overwrite: bool,
}

/// 저장한 파일 하나와 그 파일을 만든 값
pub struct Saved {
    pub path: PathBuf,
    pub size: Size,
    pub seed: i64,
    pub steps: u32,
    pub guidance: f32,
    /// 여러 화면 비율로 생성하는 모델의 (확산모델, 텍스트 인코더) 양자화 수준
    pub quant: Option<(Quant, Quant)>,
    pub generation_size: Size,
    /// bfloat16으로 계산했는지 여부
    pub half_precision: bool,
    /// 입력 이미지에 잡음을 섞은 정도
    pub strength: Option<f64>,
    /// 이 장을 그리고 후처리한 시간
    pub seconds: f64,
    /// 모델을 여는 시간. 첫 장에만 있다
    pub load_seconds: Option<f64>,
}

/// 사용자가 지정한 값과 프리셋 기본값을 합친 결과
struct Resolved {
    steps: u32,
    guidance: f32,
    quant: Quant,
    text_encoder: Quant,
    size: Size,
    /// 입력 이미지에 잡음을 섞는 정도. 입력 이미지가 없거나 참조로 읽는 모델은 None
    strength: Option<f64>,
}

impl Request {
    fn resolve(&self) -> Result<Resolved> {
        let quant = self.quant.unwrap_or(self.preset.quant(self.setting));
        let text_encoder = self.text_encoder.unwrap_or(quant);
        if self.preset == Preset::Moss && (quant, text_encoder) != (Quant::Q4, Quant::Q4) {
            bail!(
                "moss-image는 4비트 모델 파일만 지원함. --quant와 --text-encoder는 q4로 지정 필요"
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
                "moss-image는 스텝 LoRA로만 생성함(1에서 8스텝, guidance 1). 모델 배포처의 기본값 설정은 원본 스크립트로 실행 필요"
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

    /// 입력 이미지를 생성 크기에 맞춘다. 넘치는 부분은 양쪽에서 같은 만큼 잘라낸다
    fn input(&self, values: &Resolved) -> Option<Input> {
        self.image.as_ref().map(|source| Input {
            image: pillow::fit(&source.image, self.preset.reference_size(values.size)),
            strength: values.strength,
        })
    }

    /// 입력 이미지에 잡음을 섞는 정도. 입력 이미지를 참조로 읽는 모델은 None
    fn input_strength(&self, source: &Source, steps: u32) -> Result<Option<f64>> {
        let preset = option_name(&self.preset);
        let strengths = match (self.preset.image_input(), source.strength) {
            (None, _) => bail!(
                "{preset} 모델은 입력 이미지를 받지 않음. dreamshaper-8-lcm, flux2-klein-4b, z-image-turbo, moss-image 가운데 선택 필요"
            ),
            (Some(ImageInput::Reference), Some(_)) => {
                bail!("{preset} 모델은 입력 이미지를 참조로 읽어 --strength를 받지 않음")
            }
            (Some(ImageInput::Reference), None) => return Ok(None),
            (Some(ImageInput::Initial { strengths }), _) => strengths,
        };
        let strength = source.strength.unwrap_or(strengths[source.keep as usize]);
        // 표준 모델은 강도에 스텝 수를 곱해 내림한 수만큼만 실행함
        if self.preset == Preset::Standard && ((steps as f64 * strength) as u32) < 1 {
            bail!(
                "스텝 수 {steps}와 강도 {strength}로는 실행할 스텝이 없음. --setting default나 더 높은 강도 필요"
            );
        }
        Ok(Some(strength))
    }

    /// 시드를 받아 그림을 만드는 함수. 모델은 한 번만 연다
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

    /// 이미지에 기록할 재현 정보. 널리 쓰이는 생성 정보 형식을 따른다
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
        // 같은 시드도 장치에 따라 세부 묘사가 달라질 수 있음
        note += &format!(", Device: {device}");
        note
    }

    /// 결과 크기를 맞춘다. 작업 크기로 남길 때는 목표 비율로 자르기만 한다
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

/// 확대 없이 목표 비율만 맞춘 크기
fn working_size(image: &RgbImage, target: Size) -> Size {
    let shrink = (image.width() as f64 / target.width as f64)
        .min(image.height() as f64 / target.height as f64);
    target.scaled(shrink.min(1.0))
}

impl Destination {
    /// 여러 장이면 순번을 붙이고 기존 파일이 있으면 그 뒤에 번호를 더 붙인다. 원본 스킬의 이름 규칙과 같다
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

/// 그린 그림 한 장과 그 그림을 만든 값
struct Drawn<'a> {
    index: u32,
    image: RgbImage,
    values: &'a Resolved,
    half_precision: bool,
    seconds: f64,
    load_seconds: Option<f64>,
}

/// 요청대로 한 장씩 그려 `each`에 넘긴다
fn render(request: &Request, mut each: impl FnMut(Drawn) -> Result<()>) -> Result<()> {
    let values = request.resolve()?;
    // bfloat16으로 계산하면 같은 시드에서도 세부 묘사가 달라지므로 정밀도를 함께 남김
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

/// 후처리와 저장 없이 그린 그림만 순번과 함께 넘긴다. 그림을 이어서 가공하는 명령이 쓴다
pub fn draw(request: &Request, mut each: impl FnMut(u32, RgbImage) -> Result<()>) -> Result<()> {
    render(request, |drawn| each(drawn.index, drawn.image))
}

fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

/// 메모리가 부족하면 디스크를 메모리처럼 써서 크게 느려지거나 중단된다
fn warn_if_memory_is_short(preset: Preset, quant: Quant) {
    let total = sysinfo::System::new_with_specifics(
        sysinfo::RefreshKind::nothing().with_memory(sysinfo::MemoryRefreshKind::everything()),
    )
    .total_memory() as f64
        / 1024f64.powi(3);
    if let Some(need) = preset.cpu_memory_gb(quant).filter(|need| total < *need) {
        let advice = if quant == Quant::Q8 {
            ". --quant q4 권장"
        } else {
            ""
        };
        eprintln!("경고: 전체 메모리 {total:.1}GB, 권장 {need:.1}GB{advice}");
    }
}
