//! 이미지 읽기, 저장, 크기 변경, 좌표 인자 해석.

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
/// 생성 설정을 담는 PNG 텍스트 항목 이름. 이미지 뷰어와 생성 도구가 널리 읽는 이름
const NOTE_KEY: &str = "parameters";

/// 이미지와 PNG에 기록된 생성 설정
pub struct Picture {
    pub image: RgbImage,
    pub note: Option<String>,
}

/// 그림 프로그램에 보이는 모습대로 읽는다.
/// 휴대전화 사진은 방향을 회전 정보로 나타내고, 투명한 화소에는 보이지 않는 색이 남아 있을 수 있다
pub fn load(path: &Path) -> Result<Picture> {
    let image =
        read_as_shown(path).with_context(|| format!("이미지를 열 수 없음: {}", path.display()))?;
    Ok(Picture {
        image,
        note: read_note(path),
    })
}

/// 파일에 담긴 화소가 보이는 모습과 같은지 알려 준다. 회전 정보나 투명도가 있으면 false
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

/// 흰 바탕 위에 반투명 화소를 올린 값. 반올림은 Pillow의 alpha_composite와 같다
fn over_white(value: u8, alpha: u8) -> u8 {
    const PRECISION_BITS: u32 = 7;
    let (value, alpha, white) = (value as u32, alpha as u32, u8::MAX as u32);
    let mixed = (value * alpha + white * (white - alpha)) << PRECISION_BITS;
    let rounded = mixed + (0x80 << PRECISION_BITS);
    ((((rounded >> 8) + rounded) >> 8) >> PRECISION_BITS) as u8
}

/// PNG가 아니거나 기록이 없으면 None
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

/// 한 장이면 지정한 경로, 여러 장이면 `name-01.png`처럼 번호를 붙인 경로
pub fn numbered(path: &Path, index: u32, count: u32) -> PathBuf {
    if count == 1 {
        return path.to_path_buf();
    }
    let mut name = path.file_stem().unwrap_or_default().to_os_string();
    name.push(format!("-{:02}.", index + 1));
    name.push(path.extension().unwrap_or_default());
    path.with_file_name(name)
}

/// 오래 걸리는 작업을 시작하기 전에 저장할 수 있는 형식인지 확인한다
pub fn check_output(path: &Path) -> Result<()> {
    if is_jpeg(path)
        || path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
    {
        return Ok(());
    }
    bail!(
        "출력 파일의 확장자는 png, jpg, jpeg 가운데 하나여야 함: {}",
        path.display()
    )
}

/// 저장하는 동안 쥐는 잠금. 저장 도중에 프로그램이 끝나 깨진 파일이 남지 않게 한다
pub fn saving() -> MutexGuard<'static, ()> {
    static SAVING: Mutex<()> = Mutex::new(());
    SAVING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// 확장자가 jpg 또는 jpeg면 JPEG, png면 PNG로 저장한다. 생성 설정은 PNG에만 기록된다
pub fn save(image: &RgbImage, path: &Path, note: Option<&str>) -> Result<()> {
    check_output(path)?;
    let _saving = saving();
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("폴더를 만들 수 없음: {}", parent.display()))?;
    }
    let file =
        File::create(path).with_context(|| format!("파일을 만들 수 없음: {}", path.display()))?;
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

/// 목표 크기를 빈틈없이 덮도록 크기를 바꾼 뒤 기준점에 맞춰 잘라낸다. 기준점 0은 왼쪽과 위, 1은 오른쪽과 아래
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

/// 화소 값을 `scale`과 `shift`로 바꿔 채널별 평면 배열로 만든다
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

/// 화소 값 범위 0에서 1
pub fn to_unit_map(image: &RgbImage) -> Map {
    to_map(image, 1.0 / 255.0, 0.0)
}

pub fn from_unit_map(map: &Map) -> RgbImage {
    from_map(map, 255.0, 0.0)
}

/// 화소 값 범위 -1에서 1
pub fn to_signed_map(image: &RgbImage) -> Map {
    to_map(image, 2.0 / 255.0, -1.0)
}

pub fn from_signed_map(map: &Map) -> RgbImage {
    from_map(map, 127.5, 127.5)
}

/// 명령행의 `가로x세로`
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
            _ => Err("크기는 1024x576 형식의 양의 정수로 입력".into()),
        }
    }
}

/// 명령행의 `x0,y0,x1,y1`. 왼쪽 위 화소를 포함하고 오른쪽 아래 화소를 제외한다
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
            _ => Err("영역은 x0,y0,x1,y1 형식의 정수로 입력(x0<x1, y0<y1)".into()),
        }
    }
}
