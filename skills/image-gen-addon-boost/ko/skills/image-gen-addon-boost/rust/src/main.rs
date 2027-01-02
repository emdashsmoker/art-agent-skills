use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde_json::{Value, json};

use imagegen::amx::{self, Precision};
use imagegen::generate::{Destination, Request, Saved, Source, generate};
use imagegen::imaging::{self, Picture, PixelBox, Size};
use imagegen::presets::{Keep, Preset, Quant, Setting, option_name};
use imagegen::{face, inpaint, probe, upscale};

/// 큰 배열을 반복해서 만들고 버리는 신경망 계산에서 운영체제 기본 할당기보다 빠르다
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// 이보다 빨리 끝난 명령은 소요 시간을 표시하지 않는다
const MIN_REPORTED_SECONDS: f64 = 1.0;
/// 결과 기록에 적는 실행 경로의 이름. 원본 스크립트의 기록과 구분한다
const RUNTIME_NAME: &str = "rust";
const DEVICE_NAME: &str = "cpu";
const OUTPUT_SUFFIXES: [&str; 3] = ["png", "jpg", "jpeg"];

/// image-gen 스킬의 이미지 생성, 얼굴 복원, 부위 다시 그리기, 화질 보정을 CPU에서 실행한다.
/// 결과는 표준 출력에 JSON으로, 진행 상황은 표준 오류에 쓴다
#[derive(Parser)]
#[command(version, max_term_width = 100)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 프롬프트로 이미지 생성
    Gen(Box<GenArgs>),
    /// 얼굴 복원
    Face(FaceArgs),
    /// 4배 화질 보정
    Upscale(UpscaleArgs),
    /// 지정한 부위만 다시 그리기
    Inpaint(InpaintArgs),
    /// 연산 속도를 수 초 동안 재고 기능별 예상 시간 출력
    Probe(ProbeArgs),
}

#[derive(Args)]
struct RuntimeArgs {
    /// CPU 스레드 수 [기본값: 전체]
    #[arg(long)]
    threads: Option<usize>,
    /// CPU 계산 정밀도
    #[arg(long, value_enum, default_value = "auto")]
    precision: Precision,
}

impl RuntimeArgs {
    fn apply(&self) {
        if let Some(threads) = self.threads.filter(|threads| *threads > 0) {
            // 이미 만들어진 스레드 풀이 있을 때만 실패하며 그때는 기존 설정을 유지함
            let _ = rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build_global();
        }
        amx::choose(self.precision);
    }
}

#[derive(Args)]
struct GenArgs {
    /// 영문 프롬프트
    #[arg(required = true)]
    prompt: Option<String>,
    /// 프롬프트를 옵션으로 전달하는 형식
    #[arg(long = "prompt", conflicts_with = "prompt")]
    prompt_option: Option<String>,
    /// 프롬프트를 담은 UTF-8 텍스트 파일. 레이아웃 JSON처럼 따옴표가 많은 프롬프트에 사용
    #[arg(long, value_name = "FILE", conflicts_with_all = ["prompt", "prompt_option"])]
    prompt_file: Option<PathBuf>,
    /// 부정 프롬프트. guidance가 1보다 클 때만 반영됨
    #[arg(short, long)]
    negative: Option<String>,

    /// 모델
    #[arg(
        short,
        long,
        value_enum,
        default_value = "dreamshaper-8-lcm",
        help_heading = "모델"
    )]
    preset: Preset,
    /// 스텝 수, guidance, 양자화 수준의 기본값 묶음. custom은 default에서 지정한 값만 바꿈
    #[arg(
        long,
        alias = "gen-setting",
        value_enum,
        default_value = "optimized",
        help_heading = "모델"
    )]
    setting: Setting,
    /// 스텝 수
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=150), help_heading = "모델")]
    steps: Option<u32>,
    /// 프롬프트 반영 강도(CFG)
    #[arg(long, help_heading = "모델")]
    guidance: Option<f32>,
    /// 양자화 수준. flux2-klein-4b, z-image-turbo, moss-image 전용
    #[arg(long, value_enum, help_heading = "모델")]
    quant: Option<Quant>,
    /// 텍스트 인코더의 양자화 수준 [기본값: quant와 같음]
    #[arg(long, value_enum, help_heading = "모델")]
    text_encoder: Option<Quant>,

    /// 모델이 그리는 화소 크기의 기본값 묶음. custom은 --gen-size와 함께 지정
    #[arg(long, value_enum, default_value = "optimized", help_heading = "크기")]
    resolution: Setting,
    /// 모델이 그리는 화소 크기를 직접 지정. 예: 768 또는 768x1024
    #[arg(
        long,
        aliases = ["resolution-custom", "resolution-size"],
        value_name = "WxH",
        value_parser = generation_size,
        help_heading = "크기"
    )]
    gen_size: Option<Size>,
    /// 결과 크기. 예: 1024x576
    #[arg(short, long, value_name = "WxH", conflicts_with_all = ["width", "height"], help_heading = "크기")]
    size: Option<Size>,
    /// 결과 너비. --height와 함께 지정
    #[arg(long, requires = "height", help_heading = "크기")]
    width: Option<u32>,
    /// 결과 높이. --width와 함께 지정
    #[arg(long, requires = "width", help_heading = "크기")]
    height: Option<u32>,
    /// 결과 크기 없이 생성 비율만 지정. flux2-klein-4b, z-image-turbo, moss-image 전용. 예: 16:9
    #[arg(long, value_name = "W:H", value_parser = ratio, conflicts_with_all = ["size", "width"], help_heading = "크기")]
    ratio: Option<Size>,
    /// 결과를 확대하지 않고 목표 비율만 맞춘 작업 크기로 저장. 화질 보정을 마지막에 한 번 적용하는 절차에 사용
    #[arg(long, help_heading = "크기")]
    working_size: bool,
    /// 잘라 낼 때의 가로 기준점. 0은 왼쪽, 1은 오른쪽
    #[arg(long, default_value_t = 0.5, value_parser = unit_interval, help_heading = "크기")]
    anchor_x: f64,
    /// 잘라 낼 때의 세로 기준점. 0은 위, 1은 아래
    #[arg(long, default_value_t = 0.5, value_parser = unit_interval, help_heading = "크기")]
    anchor_y: f64,

    /// 시드. -1은 무작위
    #[arg(
        long,
        default_value_t = 42,
        allow_hyphen_values = true,
        help_heading = "시드"
    )]
    seed: i64,
    /// 생성할 장수. 시드가 1씩 늘어남
    #[arg(short, long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..), help_heading = "시드")]
    count: u32,

    /// 입력 이미지. flux2-klein-4b와 moss-image는 프롬프트의 지시대로 새로 그리고(낙서 완성, 내용 변경, 화풍 변경),
    /// dreamshaper-8-lcm과 z-image-turbo는 잡음을 섞은 입력 이미지에서 출발함(화풍 변경). 결과는 입력 이미지의 비율을 따름
    #[arg(short, long, value_name = "FILE", help_heading = "이미지 입력")]
    image: Option<PathBuf>,
    /// 입력 이미지를 남기는 정도. dreamshaper-8-lcm과 z-image-turbo에 적용
    #[arg(
        long,
        alias = "source-keep",
        value_enum,
        default_value = "balanced",
        requires = "image",
        help_heading = "이미지 입력"
    )]
    keep: Keep,
    /// 입력 이미지에 잡음을 섞는 정도. 클수록 입력 이미지가 적게 남음 [기본값: keep에 맞는 값]
    #[arg(long, value_parser = strength_value, requires = "image", help_heading = "이미지 입력")]
    strength: Option<f64>,

    /// 저장 폴더 또는 파일 경로
    #[arg(short, long, default_value = "outputs", help_heading = "저장")]
    out: PathBuf,
    /// 파일 이름. 여러 장이면 뒤에 번호가 붙음
    #[arg(long, help_heading = "저장")]
    name: Option<String>,
    /// 파일 형식
    #[arg(long, value_enum, default_value = "png", help_heading = "저장")]
    format: Format,
    /// 같은 이름의 파일 덮어쓰기
    #[arg(long, help_heading = "저장")]
    overwrite: bool,

    #[command(flatten)]
    runtime: RuntimeArgs,
}

impl GenArgs {
    fn prompt(&self) -> Result<String> {
        if let Some(path) = &self.prompt_file {
            let text = std::fs::read_to_string(path)
                .with_context(|| format!("프롬프트 파일을 읽을 수 없음: {}", path.display()))?;
            return Ok(text.trim_end().to_owned());
        }
        let given = self.prompt.as_ref().or(self.prompt_option.as_ref());
        Ok(given.cloned().unwrap_or_default())
    }

    fn target(&self) -> Option<Size> {
        let sides = self.width.zip(self.height);
        self.size
            .or(sides.map(|(width, height)| Size { width, height }))
    }

    /// 기본값 묶음에서 바꾼 값이 있으면 custom으로 기록한다
    fn setting_name(&self) -> String {
        let changed = [
            self.steps.is_some(),
            self.guidance.is_some(),
            self.quant.is_some(),
            self.text_encoder.is_some(),
        ];
        if changed.contains(&true) {
            CUSTOM.into()
        } else {
            option_name(&self.setting)
        }
    }

    fn resolution_name(&self) -> String {
        if self.gen_size.is_some() {
            CUSTOM.into()
        } else {
            option_name(&self.resolution)
        }
    }

    /// `--out`이 이미지 파일 경로이면 그 폴더와 이름을 쓴다
    fn destination(&self) -> Destination {
        const DEFAULT_NAME: &str = "image";
        let extension = match self.format {
            Format::Png => "png",
            Format::Jpg => "jpg",
        };
        let is_file = self
            .out
            .extension()
            .and_then(|suffix| suffix.to_str())
            .is_some_and(|suffix| OUTPUT_SUFFIXES.contains(&suffix.to_lowercase().as_str()));
        let stem = self.out.file_stem().and_then(|stem| stem.to_str());
        let (folder, file_name) = match (is_file, stem) {
            (true, Some(stem)) => (
                self.out.parent().unwrap_or(Path::new("")).to_path_buf(),
                Some(stem.to_string()),
            ),
            _ => (self.out.clone(), None),
        };
        Destination {
            folder,
            name: self
                .name
                .clone()
                .or(file_name)
                .unwrap_or_else(|| DEFAULT_NAME.into()),
            extension,
            overwrite: self.overwrite,
        }
    }
}

/// 기본값 묶음에서 값을 바꿨을 때 기록하는 이름
const CUSTOM: &str = "custom";

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Png,
    Jpg,
}

#[derive(Args)]
struct FaceArgs {
    input: PathBuf,
    output: PathBuf,
    /// 복원 모델
    #[arg(short, long, value_enum, default_value = "gfpgan")]
    model: face::Model,
    /// 중심이 이 영역 안에 있는 얼굴만 복원. 여러 번 지정 가능
    #[arg(long, value_name = "X0,Y0,X1,Y1")]
    keep: Vec<PixelBox>,
    #[command(flatten)]
    runtime: RuntimeArgs,
}

#[derive(Args)]
struct UpscaleArgs {
    input: PathBuf,
    output: PathBuf,
    /// general은 대부분의 화풍, flat은 플랫 벡터 전용
    #[arg(short, long, value_enum, default_value = "general")]
    mode: upscale::Mode,
    /// 결과 크기. 비율이 다르면 기준점에 맞춰 잘라 냄 [기본값: 입력의 4배]
    #[arg(short, long, value_name = "WxH")]
    size: Option<Size>,
    /// 가로 기준점. 0은 왼쪽, 1은 오른쪽
    #[arg(long, default_value_t = 0.5, value_parser = unit_interval)]
    anchor_x: f64,
    /// 세로 기준점. 0은 위, 1은 아래
    #[arg(long, default_value_t = 0.5, value_parser = unit_interval)]
    anchor_y: f64,
    /// 크기를 맞추기 전의 4배 결과물도 이 경로에 저장
    #[arg(long, value_name = "FILE")]
    x4_out: Option<PathBuf>,
    #[command(flatten)]
    runtime: RuntimeArgs,
}

#[derive(Args)]
struct InpaintArgs {
    input: PathBuf,
    output: PathBuf,
    /// 그 부위에 그릴 내용(영문). 정밀과 그래픽 방식은 바꿀 내용을 지시문으로 작성
    prompt: String,
    /// 다시 그릴 영역
    #[arg(short = 'b', long = "box", value_name = "X0,Y0,X1,Y1")]
    area: PixelBox,
    /// 부정 프롬프트
    #[arg(short, long)]
    negative: Option<String>,
    /// 다시 그리는 방식
    #[arg(short, long, value_enum, default_value = "basic")]
    method: inpaint::Method,
    /// 다시 그리는 강도. 1에 가까울수록 원래 모양과 색을 무시. 기본 방식에 적용 [기본값: 0.65]
    #[arg(long, value_parser = unit_interval)]
    strength: Option<f64>,
    /// 영역이 다시 그린 그림보다 클 때 화질 보정으로 확대. 주변이 선명한 사진에 적합
    #[arg(long)]
    sharpen: bool,
    /// 시드. -1은 무작위
    #[arg(long, default_value_t = 42, allow_hyphen_values = true)]
    seed: i64,
    /// 다시 그릴 장수. 시드가 1씩 늘어나고 파일 이름 뒤에 번호가 붙음
    #[arg(short, long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    count: u32,
    /// 다시 그린 뒤 영역 안의 얼굴에 얼굴 복원을 이어서 적용. 얼굴을 다시 그린 결과를 선명하게 다듬을 때 사용
    #[arg(long, value_enum, value_name = "MODEL")]
    face: Option<face::Model>,
    /// 스텝 수 [기본값: 기본 방식 6, 정밀과 그래픽 방식 4]
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=150))]
    steps: Option<u32>,
    /// 프롬프트 반영 강도(CFG) [기본값: 기본 방식 1.5, 정밀과 그래픽 방식 1]
    #[arg(long)]
    guidance: Option<f32>,
    /// 정밀과 그래픽 방식의 양자화 수준 [기본값: q4]. 그래픽 방식은 q4만 지원
    #[arg(long, value_enum, help_heading = "정밀과 그래픽 방식")]
    quant: Option<Quant>,
    /// 정밀과 그래픽 방식이 영역을 그리는 화소 크기의 기본값 묶음
    #[arg(
        long,
        value_enum,
        default_value = "optimized",
        help_heading = "정밀과 그래픽 방식"
    )]
    resolution: Setting,
    /// 정밀과 그래픽 방식이 영역을 그리는 화소 크기를 직접 지정. 예: 768 또는 768x768
    #[arg(long, value_name = "WxH", value_parser = generation_size, help_heading = "정밀과 그래픽 방식")]
    gen_size: Option<Size>,
    #[command(flatten)]
    runtime: RuntimeArgs,
}

#[derive(Args)]
struct ProbeArgs {
    /// 스텝 수를 바꾼 예상 시간을 함께 계산할 모델. --steps와 함께 지정
    #[arg(short, long, value_enum, requires = "steps")]
    preset: Option<Preset>,
    /// 예상 시간을 계산할 스텝 수
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=150), requires = "preset")]
    steps: Option<u32>,
    #[command(flatten)]
    runtime: RuntimeArgs,
}

fn unit_interval(text: &str) -> Result<f64, String> {
    text.parse()
        .ok()
        .filter(|v| (0.0..=1.0).contains(v))
        .ok_or_else(|| "0에서 1 사이의 숫자로 입력".into())
}

fn strength_value(text: &str) -> Result<f64, String> {
    text.parse()
        .ok()
        .filter(|v| *v > 0.0 && *v <= 1.0)
        .ok_or_else(|| "0보다 크고 1 이하인 숫자로 입력".into())
}

/// 한 변만 적으면 정사각형으로 읽는다
fn generation_size(text: &str) -> Result<Size, String> {
    match text.parse::<u32>() {
        Ok(edge) if edge > 0 => Ok(Size {
            width: edge,
            height: edge,
        }),
        _ => text.parse(),
    }
}

/// 비율의 두 숫자를 크기처럼 담는다
fn ratio(text: &str) -> Result<Size, String> {
    let sides = text.split_once(':').and_then(|(width, height)| {
        Some((width.parse::<u32>().ok()?, height.parse::<u32>().ok()?))
    });
    match sides {
        Some((width, height)) if width > 0 && height > 0 => Ok(Size { width, height }),
        _ => Err("W:H 형식으로 입력. 예: 16:9".into()),
    }
}

/// 음수 시드는 무작위 시드로 바꾼다
fn resolve_seed(seed: i64) -> i64 {
    use std::hash::{BuildHasher, RandomState};
    if seed < 0 {
        (RandomState::new().hash_one(0) >> 33) as i64
    } else {
        seed
    }
}

fn rounded(seconds: f64) -> f64 {
    (seconds * 10.0).round() / 10.0
}

fn absolute(path: &Path) -> String {
    std::path::absolute(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string()
}

/// 결과 한 건을 한 줄로 쓴다. 명령을 실행한 프로그램이 줄마다 읽는다
fn report(mut record: Value) {
    record["runtime"] = json!(RUNTIME_NAME);
    record["device"] = json!(DEVICE_NAME);
    println!("{record}");
}

fn run_gen(args: GenArgs) -> Result<()> {
    args.runtime.apply();
    if args.ratio.is_some() && !args.preset.is_wide() {
        bail!(
            "--ratio는 flux2-klein-4b, z-image-turbo, moss-image 전용. 다른 모델은 --size로 결과 크기 지정"
        );
    }
    let image = args.image.as_ref().map(|path| {
        let name = path.file_name().unwrap_or(path.as_os_str());
        imaging::load(path).map(|picture| Source {
            image: picture.image,
            name: name.to_string_lossy().into_owned(),
            strength: args.strength,
            keep: args.keep,
        })
    });
    let request = Request {
        prompt: args.prompt()?,
        negative: args.negative.clone(),
        preset: args.preset,
        setting: args.setting,
        steps: args.steps,
        guidance: args.guidance,
        quant: args.quant,
        text_encoder: args.text_encoder,
        resolution: args.resolution,
        gen_size: args.gen_size,
        size: args.target(),
        ratio: args.ratio,
        working_size: args.working_size,
        anchor: (args.anchor_x, args.anchor_y),
        seed: resolve_seed(args.seed),
        count: args.count,
        image: image.transpose()?,
    };
    let input_image = args.image.as_deref().map(absolute);
    generate(&request, &args.destination(), |saved: &Saved| {
        let mut record = json!({
            "path": saved.path.display().to_string(),
            "prompt": request.prompt,
            "seed": saved.seed,
            "preset": option_name(&request.preset),
            "gen_setting": args.setting_name(),
            "steps": saved.steps,
            // 32비트 값을 그대로 쓰면 1.8이 1.7999999523162842로 기록된다
            "guidance": (f64::from(saved.guidance) * 100.0).round() / 100.0,
            "resolution": args.resolution_name(),
            "generation_size": saved.generation_size.to_string(),
            "size": saved.size.to_string(),
            "working_size": request.working_size,
            "seconds": rounded(saved.seconds),
        });
        match saved.quant {
            Some((quant, text_encoder)) => {
                record["quant"] = json!(option_name(&quant));
                record["text_encoder"] = json!(option_name(&text_encoder));
            }
            None => {
                let dtype = if saved.half_precision {
                    "bfloat16"
                } else {
                    "float32"
                };
                record["dtype"] = json!(dtype);
            }
        }
        if let Some(seconds) = saved.load_seconds {
            record["load_seconds"] = json!(rounded(seconds));
        }
        if let Some(path) = &input_image {
            record["input_image"] = json!(path);
            record["strength"] = json!(saved.strength);
        }
        report(record);
    })
}

/// 원본에 기록된 생성 설정 뒤에 적용한 후처리를 덧붙여 저장한다
fn save_processed(
    image: &image::RgbImage,
    output: &Path,
    note: Option<String>,
    step: &str,
) -> Result<()> {
    let note = note.map_or_else(|| step.to_string(), |note| format!("{note}, {step}"));
    imaging::save(image, output, Some(&note))
}

fn run_face(args: FaceArgs) -> Result<()> {
    args.runtime.apply();
    imaging::check_output(&args.output)?;
    let started = Instant::now();
    let Picture { image, note } = imaging::load(&args.input)?;
    let options = face::Options {
        model: args.model,
        keep: args.keep,
    };
    let (restored, detections) = face::restore(&image, &options)?;
    if detections.is_empty() {
        eprintln!("얼굴을 찾지 못해 원본 그대로 저장");
    }
    save_processed(
        &restored,
        &args.output,
        note,
        &format!("Face: {}", options.describe()),
    )?;
    let found: Vec<Value> = detections
        .iter()
        .map(|detection| {
            json!({
                "box": detection.area.0,
                "score": (detection.score as f64 * 1000.0).round() / 1000.0,
                "restored": detection.restored,
            })
        })
        .collect();
    report(json!({
        "path": absolute(&args.output),
        "faces": detections.iter().filter(|detection| detection.restored).count(),
        "detections": found,
        "seconds": rounded(started.elapsed().as_secs_f64()),
    }));
    Ok(())
}

fn run_upscale(args: UpscaleArgs) -> Result<()> {
    args.runtime.apply();
    imaging::check_output(&args.output)?;
    if let Some(path) = &args.x4_out {
        imaging::check_output(path)?;
    }
    let started = Instant::now();
    let Picture { image, note } = imaging::load(&args.input)?;
    let upscaled = upscale::upscale(&image, args.mode)?;
    let step = format!("Upscale: {}", option_name(&args.mode));
    if let Some(path) = &args.x4_out {
        save_processed(&upscaled, path, note.clone(), &step)?;
    }
    let result = match args.size {
        Some(size) => imaging::cover(&upscaled, size, (args.anchor_x, args.anchor_y)),
        None => upscaled,
    };
    save_processed(&result, &args.output, note, &step)?;
    report(json!({
        "path": absolute(&args.output),
        "mode": option_name(&args.mode),
        "size": imaging::size_of(&result).to_string(),
        "x4_path": args.x4_out.as_deref().map(absolute),
        "seconds": rounded(started.elapsed().as_secs_f64()),
    }));
    Ok(())
}

fn run_inpaint(args: InpaintArgs) -> Result<()> {
    args.runtime.apply();
    imaging::check_output(&args.output)?;
    let Picture { image, note } = imaging::load(&args.input)?;
    let options = inpaint::Options {
        area: args.area,
        prompt: args.prompt,
        negative: args.negative,
        seed: resolve_seed(args.seed),
        count: args.count,
        method: args.method,
        strength: args.strength,
        steps: args.steps,
        guidance: args.guidance,
        sharpen: args.sharpen,
        quant: args.quant,
        resolution: args.resolution,
        gen_size: args.gen_size,
    };
    let change = match options.method {
        inpaint::Method::Basic => format!("strength {}", options.strength()),
        method => format!("method {}", option_name(&method)),
    };
    let sharpen = if options.sharpen { " sharpen" } else { "" };
    // 중심이 다시 그린 영역 안에 있는 얼굴만 복원해 나머지 얼굴은 그대로 둠
    let face = args.face.map(|model| face::Options {
        model,
        keep: vec![options.area],
    });
    let mut started = Instant::now();
    inpaint::repaint(&image, &options, |index, mut painted| {
        let seed = options.seed + index as i64;
        let mut step = format!(
            "Inpaint: {} \"{}\" {change}{sharpen} seed {seed}",
            options.area, options.prompt
        );
        if let Some(face) = &face {
            painted = face::restore(&painted, face)?.0;
            step += &format!(", Face: {}", face.describe());
        }
        let output = imaging::numbered(&args.output, index, options.count);
        save_processed(&painted, &output, note.clone(), &step)?;
        // 첫 장의 시간에는 모델을 여는 시간이 들어간다
        report(json!({
            "path": absolute(&output),
            "box": options.area.0,
            "method": option_name(&options.method),
            "seed": seed,
            "size": imaging::size_of(&painted).to_string(),
            "seconds": rounded(started.elapsed().as_secs_f64()),
        }));
        started = Instant::now();
        Ok(())
    })
}

fn run_probe(args: ProbeArgs) -> Result<()> {
    args.runtime.apply();
    let custom = args.preset.zip(args.steps);
    let report = probe::report(custom)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

fn main() -> ExitCode {
    let started = Instant::now();
    let result = match Cli::parse().command {
        Command::Gen(args) => run_gen(*args),
        Command::Face(args) => run_face(args),
        Command::Upscale(args) => run_upscale(args),
        Command::Inpaint(args) => run_inpaint(args),
        Command::Probe(args) => run_probe(args),
    };
    match result {
        Ok(()) => {
            let seconds = started.elapsed().as_secs_f64();
            if seconds >= MIN_REPORTED_SECONDS {
                eprintln!("소요 시간: {seconds:.1}초");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("오류: {error:#}");
            ExitCode::FAILURE
        }
    }
}
