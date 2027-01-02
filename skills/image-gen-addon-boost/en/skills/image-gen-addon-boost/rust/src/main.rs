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

/// Faster than the default allocator of the operating system for network computations that keep creating and dropping large arrays
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Commands that finish sooner than this do not show their time
const MIN_REPORTED_SECONDS: f64 = 1.0;
/// Name of the runtime in the result record. It tells the record apart from that of the original scripts
const RUNTIME_NAME: &str = "rust";
const DEVICE_NAME: &str = "cpu";
const OUTPUT_SUFFIXES: [&str; 3] = ["png", "jpg", "jpeg"];

/// Runs the image generation, face restoration, region redrawing and final upscaling of the image-gen skill on the CPU.
/// Results go to standard output as JSON, and progress goes to standard error
#[derive(Parser)]
#[command(version, max_term_width = 100)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Generate images from a prompt
    Gen(Box<GenArgs>),
    /// Restore faces
    Face(FaceArgs),
    /// Upscale 4x
    Upscale(UpscaleArgs),
    /// Redraw only the given part
    Inpaint(InpaintArgs),
    /// Measure the computing speed for a few seconds and print the estimated time of each feature
    Probe(ProbeArgs),
}

#[derive(Args)]
struct RuntimeArgs {
    /// Number of CPU threads [default: all]
    #[arg(long)]
    threads: Option<usize>,
    /// Precision of the CPU computation
    #[arg(long, value_enum, default_value = "auto")]
    precision: Precision,
}

impl RuntimeArgs {
    fn apply(&self) {
        if let Some(threads) = self.threads.filter(|threads| *threads > 0) {
            // Fails only when a thread pool already exists, and the existing settings are kept in that case
            let _ = rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build_global();
        }
        amx::choose(self.precision);
    }
}

#[derive(Args)]
struct GenArgs {
    /// English prompt
    #[arg(required = true)]
    prompt: Option<String>,
    /// Passes the prompt as an option
    #[arg(long = "prompt", conflicts_with = "prompt")]
    prompt_option: Option<String>,
    /// UTF-8 text file that holds the prompt. Used for prompts with many quotation marks, such as layout JSON
    #[arg(long, value_name = "FILE", conflicts_with_all = ["prompt", "prompt_option"])]
    prompt_file: Option<PathBuf>,
    /// Negative prompt. Reflected only when guidance is above 1
    #[arg(short, long)]
    negative: Option<String>,

    /// Model
    #[arg(
        short,
        long,
        value_enum,
        default_value = "dreamshaper-8-lcm",
        help_heading = "Model"
    )]
    preset: Preset,
    /// Set of defaults for the step count, guidance and quantization level. custom changes only the named values of default
    #[arg(
        long,
        alias = "gen-setting",
        value_enum,
        default_value = "optimized",
        help_heading = "Model"
    )]
    setting: Setting,
    /// Step count
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=150), help_heading = "Model")]
    steps: Option<u32>,
    /// How strongly the prompt is reflected (CFG)
    #[arg(long, help_heading = "Model")]
    guidance: Option<f32>,
    /// Quantization level. flux2-klein-4b, z-image-turbo and moss-image only
    #[arg(long, value_enum, help_heading = "Model")]
    quant: Option<Quant>,
    /// Quantization level of the text encoder [default: same as quant]
    #[arg(long, value_enum, help_heading = "Model")]
    text_encoder: Option<Quant>,

    /// Set of defaults for the pixel size the model draws. custom goes with --gen-size
    #[arg(long, value_enum, default_value = "optimized", help_heading = "Size")]
    resolution: Setting,
    /// Pixel size the model draws, for example 768 or 768x1024
    #[arg(
        long,
        aliases = ["resolution-custom", "resolution-size"],
        value_name = "WxH",
        value_parser = generation_size,
        help_heading = "Size"
    )]
    gen_size: Option<Size>,
    /// Result size, for example 1024x576
    #[arg(short, long, value_name = "WxH", conflicts_with_all = ["width", "height"], help_heading = "Size")]
    size: Option<Size>,
    /// Result width. Goes with --height
    #[arg(long, requires = "height", help_heading = "Size")]
    width: Option<u32>,
    /// Result height. Goes with --width
    #[arg(long, requires = "width", help_heading = "Size")]
    height: Option<u32>,
    /// Sets only the generation ratio, without a result size. flux2-klein-4b, z-image-turbo and moss-image only. Example: 16:9
    #[arg(long, value_name = "W:H", value_parser = ratio, conflicts_with_all = ["size", "width"], help_heading = "Size")]
    ratio: Option<Size>,
    /// Save at a working size with only the target ratio, without enlargement. For procedures that apply final upscaling once at the end
    #[arg(long, help_heading = "Size")]
    working_size: bool,
    /// Horizontal crop anchor. 0 is left, 1 is right
    #[arg(long, default_value_t = 0.5, value_parser = unit_interval, help_heading = "Size")]
    anchor_x: f64,
    /// Vertical crop anchor. 0 is top, 1 is bottom
    #[arg(long, default_value_t = 0.5, value_parser = unit_interval, help_heading = "Size")]
    anchor_y: f64,

    /// Seed. -1 is random
    #[arg(
        long,
        default_value_t = 42,
        allow_hyphen_values = true,
        help_heading = "Seed"
    )]
    seed: i64,
    /// Number of images. The seed increases by 1 each time
    #[arg(short, long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..), help_heading = "Seed")]
    count: u32,

    /// Input image. flux2-klein-4b and moss-image redraw it as the prompt instructs (finishing a doodle, changing the content, changing the style),
    /// and dreamshaper-8-lcm and z-image-turbo start from the input image mixed with noise (changing the style). The result keeps the ratio of the input image
    #[arg(short, long, value_name = "FILE", help_heading = "Image input")]
    image: Option<PathBuf>,
    /// How much of the input image to keep. Applies to dreamshaper-8-lcm and z-image-turbo
    #[arg(
        long,
        alias = "source-keep",
        value_enum,
        default_value = "balanced",
        requires = "image",
        help_heading = "Image input"
    )]
    keep: Keep,
    /// How much noise is mixed into the input image. A larger value keeps less of it [default: the value that fits keep]
    #[arg(long, value_parser = strength_value, requires = "image", help_heading = "Image input")]
    strength: Option<f64>,

    /// Output folder or file path
    #[arg(short, long, default_value = "outputs", help_heading = "Output")]
    out: PathBuf,
    /// File name. Several images get a number at the end
    #[arg(long, help_heading = "Output")]
    name: Option<String>,
    /// File format
    #[arg(long, value_enum, default_value = "png", help_heading = "Output")]
    format: Format,
    /// Overwrite a file with the same name
    #[arg(long, help_heading = "Output")]
    overwrite: bool,

    #[command(flatten)]
    runtime: RuntimeArgs,
}

impl GenArgs {
    fn prompt(&self) -> Result<String> {
        if let Some(path) = &self.prompt_file {
            let text = std::fs::read_to_string(path)
                .with_context(|| format!("cannot read the prompt file: {}", path.display()))?;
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

    /// Recorded as custom when a value of the default set was changed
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

    /// When `--out` is an image file path, uses its folder and name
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

/// Name recorded when a value of the default set was changed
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
    /// Restoration model
    #[arg(short, long, value_enum, default_value = "gfpgan")]
    model: face::Model,
    /// Restore only faces whose center lies inside this area. Can be given several times
    #[arg(long, value_name = "X0,Y0,X1,Y1")]
    keep: Vec<PixelBox>,
    #[command(flatten)]
    runtime: RuntimeArgs,
}

#[derive(Args)]
struct UpscaleArgs {
    input: PathBuf,
    output: PathBuf,
    /// general suits most styles, flat is for flat vector art only
    #[arg(short, long, value_enum, default_value = "general")]
    mode: upscale::Mode,
    /// Result size. With a different ratio it is cropped around the anchor [default: 4 times the input]
    #[arg(short, long, value_name = "WxH")]
    size: Option<Size>,
    /// Horizontal anchor. 0 is left, 1 is right
    #[arg(long, default_value_t = 0.5, value_parser = unit_interval)]
    anchor_x: f64,
    /// Vertical anchor. 0 is top, 1 is bottom
    #[arg(long, default_value_t = 0.5, value_parser = unit_interval)]
    anchor_y: f64,
    /// Also save the 4x result before it is fitted to the size at this path
    #[arg(long, value_name = "FILE")]
    x4_out: Option<PathBuf>,
    #[command(flatten)]
    runtime: RuntimeArgs,
}

#[derive(Args)]
struct InpaintArgs {
    input: PathBuf,
    output: PathBuf,
    /// What to draw in that area (English). For the precise and graphic methods, write the change as an instruction
    prompt: String,
    /// Area to redraw
    #[arg(short = 'b', long = "box", value_name = "X0,Y0,X1,Y1")]
    area: PixelBox,
    /// Negative prompt
    #[arg(short, long)]
    negative: Option<String>,
    /// Redrawing method
    #[arg(short, long, value_enum, default_value = "basic")]
    method: inpaint::Method,
    /// Redrawing strength. Closer to 1 ignores the original shape and color more. Applies to the basic method [default: 0.65]
    #[arg(long, value_parser = unit_interval)]
    strength: Option<f64>,
    /// Enlarge with upscaling when the area is larger than the redrawn picture. Suits photos that are sharp around the area
    #[arg(long)]
    sharpen: bool,
    /// Seed. -1 is random
    #[arg(long, default_value_t = 42, allow_hyphen_values = true)]
    seed: i64,
    /// Number of redraws. The seed increases by 1 each time, and the file names get a number at the end
    #[arg(short, long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    count: u32,
    /// Restore the faces inside the area after redrawing. Sharpens the result of redrawing a face
    #[arg(long, value_enum, value_name = "MODEL")]
    face: Option<face::Model>,
    /// Number of steps [default: 6 for the basic method, 4 for the precise and graphic methods]
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=150))]
    steps: Option<u32>,
    /// How strongly the prompt is followed (CFG) [default: 1.5 for the basic method, 1 for the precise and graphic methods]
    #[arg(long)]
    guidance: Option<f32>,
    /// Quantization level of the precise and graphic methods [default: q4]. The graphic method supports only q4
    #[arg(long, value_enum, help_heading = "Precise and graphic methods")]
    quant: Option<Quant>,
    /// Set of default pixel sizes the precise and graphic methods draw the area at
    #[arg(
        long,
        value_enum,
        default_value = "optimized",
        help_heading = "Precise and graphic methods"
    )]
    resolution: Setting,
    /// Names the pixel size the precise and graphic methods draw the area at. Example: 768 or 768x768
    #[arg(long, value_name = "WxH", value_parser = generation_size, help_heading = "Precise and graphic methods")]
    gen_size: Option<Size>,
    #[command(flatten)]
    runtime: RuntimeArgs,
}

#[derive(Args)]
struct ProbeArgs {
    /// Model for an extra estimate with another step count. Goes with --steps
    #[arg(short, long, value_enum, requires = "steps")]
    preset: Option<Preset>,
    /// Step count to estimate
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=150), requires = "preset")]
    steps: Option<u32>,
    #[command(flatten)]
    runtime: RuntimeArgs,
}

fn unit_interval(text: &str) -> Result<f64, String> {
    text.parse()
        .ok()
        .filter(|v| (0.0..=1.0).contains(v))
        .ok_or_else(|| "enter a number from 0 to 1".into())
}

fn strength_value(text: &str) -> Result<f64, String> {
    text.parse()
        .ok()
        .filter(|v| *v > 0.0 && *v <= 1.0)
        .ok_or_else(|| "enter a number above 0 and up to 1".into())
}

/// A single number is read as a square
fn generation_size(text: &str) -> Result<Size, String> {
    match text.parse::<u32>() {
        Ok(edge) if edge > 0 => Ok(Size {
            width: edge,
            height: edge,
        }),
        _ => text.parse(),
    }
}

/// Holds the two numbers of a ratio like a size
fn ratio(text: &str) -> Result<Size, String> {
    let sides = text.split_once(':').and_then(|(width, height)| {
        Some((width.parse::<u32>().ok()?, height.parse::<u32>().ok()?))
    });
    match sides {
        Some((width, height)) if width > 0 && height > 0 => Ok(Size { width, height }),
        _ => Err("enter the ratio as W:H, for example 16:9".into()),
    }
}

/// A negative seed becomes a random seed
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

/// Writes one result on one line. The program that ran the command reads it line by line
fn report(mut record: Value) {
    record["runtime"] = json!(RUNTIME_NAME);
    record["device"] = json!(DEVICE_NAME);
    println!("{record}");
}

fn run_gen(args: GenArgs) -> Result<()> {
    args.runtime.apply();
    if args.ratio.is_some() && !args.preset.is_wide() {
        bail!(
            "--ratio is only for flux2-klein-4b, z-image-turbo and moss-image. For other models, set the result size with --size"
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
            // Writing the 32-bit value as it is would record 1.8 as 1.7999999523162842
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

/// Saves the image with the applied post-processing appended to the generation settings recorded in the original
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
        eprintln!("No face was found, saving the original as it is");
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
    // Restores only faces whose center lies inside the redrawn area, and leaves the other faces as they are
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
        // The time of the first image includes the time to open the model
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
                eprintln!("Time: {seconds:.1}s");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
