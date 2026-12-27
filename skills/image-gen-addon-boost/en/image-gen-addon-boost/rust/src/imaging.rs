//! Reading, saving and resizing images, and parsing coordinate arguments.

use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::{Mutex, MutexGuard, PoisonError};

use anyhow::{Context, Result, bail};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::{self, FilterType};
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageReader, Rgb, RgbImage};

use crate::nn::Map;

const JPEG_QUALITY: u8 = 92;
/// Name of the PNG text entry that holds the generation settings. Image viewers and generation tools commonly read this name
const NOTE_KEY: &str = "parameters";

/// An image and the generation settings recorded in its PNG
pub struct Picture {
    pub image: RgbImage,
    pub note: Option<String>,
}

/// Reads the image as picture viewers show it.
/// Phone photos give their orientation as rotation data, and transparent pixels can hold colors that are not visible
pub fn load(path: &Path) -> Result<Picture> {
    let image =
        read_as_shown(path).with_context(|| format!("cannot open image: {}", path.display()))?;
    Ok(Picture {
        image,
        note: read_note(path),
    })
}

/// Tells whether the stored pixels match what is shown. false when there is rotation data or transparency
pub fn is_stored_as_shown(path: &Path) -> Result<bool> {
    let mut decoder = ImageReader::open(path)?
        .with_guessed_format()?
        .into_decoder()?;
    let upright = decoder.orientation()? == Orientation::NoTransforms;
    Ok(upright && !decoder.color_type().has_alpha())
}

fn read_as_shown(path: &Path) -> Result<RgbImage> {
    let mut decoder = ImageReader::open(path)?
        .with_guessed_format()?
        .into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    if !image.color().has_alpha() {
        return Ok(image.to_rgb8());
    }
    let layer = image.to_rgba8();
    Ok(RgbImage::from_fn(layer.width(), layer.height(), |x, y| {
        let [red, green, blue, alpha] = layer.get_pixel(x, y).0;
        Rgb([red, green, blue].map(|value| over_white(value, alpha)))
    }))
}

/// Value of a translucent pixel over a white background. Rounds like alpha_composite of Pillow
fn over_white(value: u8, alpha: u8) -> u8 {
    const PRECISION_BITS: u32 = 7;
    let (value, alpha, white) = (value as u32, alpha as u32, u8::MAX as u32);
    let mixed = (value * alpha + white * (white - alpha)) << PRECISION_BITS;
    let rounded = mixed + (0x80 << PRECISION_BITS);
    ((((rounded >> 8) + rounded) >> 8) >> PRECISION_BITS) as u8
}

/// None when the file is not a PNG or holds no record
fn read_note(path: &Path) -> Option<String> {
    let reader = png::Decoder::new(BufReader::new(File::open(path).ok()?))
        .read_info()
        .ok()?;
    let info = reader.info();
    let texts = info
        .utf8_text
        .iter()
        .find(|chunk| chunk.keyword == NOTE_KEY);
    texts.and_then(|chunk| chunk.get_text().ok())
}

fn is_jpeg(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("jpg") || ext.eq_ignore_ascii_case("jpeg"))
}

/// The given path for one image, or a numbered path such as `name-01.png` for several
pub fn numbered(path: &Path, index: u32, count: u32) -> PathBuf {
    if count == 1 {
        return path.to_path_buf();
    }
    let mut name = path.file_stem().unwrap_or_default().to_os_string();
    name.push(format!("-{:02}.", index + 1));
    name.push(path.extension().unwrap_or_default());
    path.with_file_name(name)
}

/// Checks that the format can be saved before a long task starts
pub fn check_output(path: &Path) -> Result<()> {
    if is_jpeg(path)
        || path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
    {
        return Ok(());
    }
    bail!(
        "the output file extension must be png, jpg or jpeg: {}",
        path.display()
    )
}

/// A lock held while saving. It keeps the program from ending midway and leaving a broken file
pub fn saving() -> MutexGuard<'static, ()> {
    static SAVING: Mutex<()> = Mutex::new(());
    SAVING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Saves as JPEG when the extension is jpg or jpeg, and as PNG when it is png. Generation settings are recorded in PNG only
pub fn save(image: &RgbImage, path: &Path, note: Option<&str>) -> Result<()> {
    check_output(path)?;
    let _saving = saving();
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("cannot create folder: {}", parent.display()))?;
    }
    let file =
        File::create(path).with_context(|| format!("cannot create file: {}", path.display()))?;
    let mut writer = BufWriter::new(file);
    if is_jpeg(path) {
        JpegEncoder::new_with_quality(&mut writer, JPEG_QUALITY).encode_image(image)?;
        return Ok(());
    }
    let mut encoder = png::Encoder::new(writer, image.width(), image.height());
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    if let Some(note) = note {
        encoder.add_itxt_chunk(NOTE_KEY.to_string(), note.to_string())?;
    }
    let mut writer = encoder.write_header()?;
    writer.write_image_data(image.as_raw())?;
    writer.finish()?;
    Ok(())
}

pub fn resize(image: &RgbImage, size: Size) -> RgbImage {
    if (image.width(), image.height()) == (size.width, size.height) {
        return image.clone();
    }
    imageops::resize(image, size.width, size.height, FilterType::Lanczos3)
}

pub fn size_of(image: &RgbImage) -> Size {
    Size {
        width: image.width(),
        height: image.height(),
    }
}

/// Resizes to cover the target size without gaps and crops around the anchor. An anchor of 0 is left and top, 1 is right and bottom
pub fn cover(image: &RgbImage, size: Size, anchor: (f64, f64)) -> RgbImage {
    let scale = f64::max(
        size.width as f64 / image.width() as f64,
        size.height as f64 / image.height() as f64,
    );
    let resized = resize(image, size_of(image).scaled(scale));
    let left = ((resized.width() - size.width) as f64 * anchor.0).round_ties_even() as u32;
    let top = ((resized.height() - size.height) as f64 * anchor.1).round_ties_even() as u32;
    imageops::crop_imm(&resized, left, top, size.width, size.height).to_image()
}

pub fn crop(image: &RgbImage, area: PixelBox) -> RgbImage {
    let [x0, y0, x1, y1] = area.0.map(|v| v as u32);
    imageops::crop_imm(image, x0, y0, x1 - x0, y1 - y0).to_image()
}

/// Converts pixel values with `scale` and `shift` into plane arrays by channel
fn to_map(image: &RgbImage, scale: f32, shift: f32) -> Map {
    let data = (0..3)
        .flat_map(|c| image.pixels().map(move |p| p.0[c] as f32 * scale + shift))
        .collect();
    Map::new(3, image.height() as usize, image.width() as usize, data)
}

fn from_map(map: &Map, scale: f32, shift: f32) -> RgbImage {
    let plane = map.h * map.w;
    RgbImage::from_fn(map.w as u32, map.h as u32, |x, y| {
        let index = y as usize * map.w + x as usize;
        Rgb(std::array::from_fn(|c| {
            (map.data[c * plane + index] * scale + shift)
                .clamp(0.0, 255.0)
                .round_ties_even() as u8
        }))
    })
}

/// Pixel values from 0 to 1
pub fn to_unit_map(image: &RgbImage) -> Map {
    to_map(image, 1.0 / 255.0, 0.0)
}

pub fn from_unit_map(map: &Map) -> RgbImage {
    from_map(map, 255.0, 0.0)
}

/// Pixel values from -1 to 1
pub fn to_signed_map(image: &RgbImage) -> Map {
    to_map(image, 2.0 / 255.0, -1.0)
}

pub fn from_signed_map(map: &Map) -> RgbImage {
    from_map(map, 127.5, 127.5)
}

/// `WxH` on the command line
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl Size {
    pub fn pixels(self) -> u64 {
        self.width as u64 * self.height as u64
    }

    pub fn scaled(self, scale: f64) -> Size {
        let side = |v: u32| ((v as f64 * scale).round_ties_even() as u32).max(1);
        Size {
            width: side(self.width),
            height: side(self.height),
        }
    }
}

impl std::fmt::Display for Size {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}", self.width, self.height)
    }
}

impl FromStr for Size {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let parse = |part: &str| part.trim().parse::<u32>().ok().filter(|&v| v > 0);
        let lower = text.to_lowercase();
        let (width, height) = lower.split_once('x').unwrap_or((&lower, &lower));
        match (parse(width), parse(height)) {
            (Some(width), Some(height)) => Ok(Size { width, height }),
            _ => Err("enter the size as positive whole numbers, for example 1024x576".into()),
        }
    }
}

/// `x0,y0,x1,y1` on the command line. Includes the top left pixel and excludes the bottom right pixel
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelBox(pub [i64; 4]);

impl PixelBox {
    pub fn width(self) -> i64 {
        self.0[2] - self.0[0]
    }

    pub fn height(self) -> i64 {
        self.0[3] - self.0[1]
    }

    pub fn contains(self, other: PixelBox) -> bool {
        self.0[0] <= other.0[0]
            && self.0[1] <= other.0[1]
            && self.0[2] >= other.0[2]
            && self.0[3] >= other.0[3]
    }
}

impl std::fmt::Display for PixelBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [x0, y0, x1, y1] = self.0;
        write!(f, "{x0},{y0},{x1},{y1}")
    }
}

impl FromStr for PixelBox {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let values: Vec<i64> = text
            .split(',')
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        match values[..] {
            [x0, y0, x1, y1] if text.split(',').count() == 4 && x0 < x1 && y0 < y1 => {
                Ok(PixelBox([x0, y0, x1, y1]))
            }
            _ => Err("enter the area as whole numbers x0,y0,x1,y1 (x0<x1, y0<y1)".into()),
        }
    }
}
