//! 지정한 사각형 부위만 다시 그린다. 나머지 영역은 원본을 유지한다.
//!
//! 기본 방식은 Stable Diffusion 1.5 인페인팅이 상자 안을 채운다.
//! 정밀 방식은 FLUX.2 klein이, 그래픽 방식은 MOSS-Image가 상자 주변 영역 전체를 지시대로 새로 그리고
//! 상자 부분만 원본에 가져온다.
//! 합성 순서와 반올림은 원본 스킬(Pillow)과 같다.

use anyhow::{Result, bail};
use clap::ValueEnum;
use image::{GrayImage, Luma, Rgb, RgbImage};

use crate::generate::{self, Request, Source};
use crate::imaging::{PixelBox, Size, crop};
use crate::pillow::{self, Filter};
use crate::presets::{Keep, ModelFiles, Preset, Quant, Setting};
use crate::sd15::{Pipeline, Repaint, Sampler, Settings};
use crate::{store, upscale};

const STEPS: u32 = 6;
const GUIDANCE: f32 = 1.5;
/// 원래 모양을 서로 겹치지 않게 이어 그리는 값. 맨살 위에 옷감을 덮는 변경은 원래 색이 남지 않는 1이 필요하다
pub const DEFAULT_STRENGTH: f64 = 0.65;
/// 인페인팅 모델이 처리하는 정사각형의 한 변
const EDGE: u32 = 512;
/// 주변 색과 주름을 참고하도록 상자보다 넓게 잘라 낸다
const CONTEXT_RATIO: f64 = 0.6;
const MASK_PAD_RATIO: f64 = 0.15;
const MASK_BLUR: f32 = 8.0;
const NEGATIVE: &str = "deformed, tangled, broken, blurry";
/// 색 맞춤에서 색 차이를 평균하는 격자의 칸 수. 성긴 격자에서 촘촘한 격자 순서
const SHIFT_GRIDS: [usize; 5] = [2, 4, 8, 16, 32];
/// 색 차이(0에서 255)가 이보다 크면 일부러 바꾼 화소로 본다
const SHIFT_LIMIT: f64 = 40.0;
const SHIFT_BLUR: f32 = 2.0;
/// 격자 칸에 바뀌지 않은 화소가 이 비율의 역수만큼 있으면 그 칸의 평균을 그대로 믿는다
const SHIFT_CONFIDENCE: f32 = 8.0;
const MIN_SHARE: f32 = 1e-3;
const FILES: ModelFiles = ModelFiles::Folder {
    parts: [store::INPAINT_UNET, store::INPAINT_VAE, store::INPAINT_TEXT],
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Method {
    /// 상자 안을 프롬프트의 내용으로 채움
    Basic,
    /// flux2-klein-4b가 프롬프트의 지시대로 새로 그림. 몇 분이 걸림
    Precise,
    /// moss-image가 프롬프트의 지시대로 새로 그림. 글자 수정에도 사용하며 몇 분이 걸림
    Graphic,
}

impl Method {
    /// 영역을 지시대로 새로 그리는 모델. 기본 방식은 상자 안만 채우므로 None
    fn redrawing_preset(self) -> Option<Preset> {
        match self {
            Method::Basic => None,
            Method::Precise => Some(Preset::Flux2),
            Method::Graphic => Some(Preset::Moss),
        }
    }
}

pub struct Options {
    pub area: PixelBox,
    pub prompt: String,
    pub negative: Option<String>,
    pub seed: i64,
    pub count: u32,
    pub method: Method,
    /// 기본 방식에서 원래 모양과 색을 바꾸는 정도
    pub strength: Option<f64>,
    pub steps: Option<u32>,
    pub guidance: Option<f32>,
    /// 영역이 다시 그린 그림보다 크면 화질 보정으로 확대한다
    pub sharpen: bool,
    /// 정밀과 그래픽 방식의 양자화 수준
    pub quant: Option<Quant>,
    /// 정밀과 그래픽 방식이 그리는 화소 크기
    pub resolution: Setting,
    pub gen_size: Option<Size>,
}

impl Options {
    pub fn strength(&self) -> f64 {
        self.strength.unwrap_or(DEFAULT_STRENGTH)
    }
}

fn square(side: u32) -> Size {
    Size {
        width: side,
        height: side,
    }
}

/// 상자 주변에서 잘라 낸 정사각형 영역과 그 영역에 쓰는 마스크
struct Site {
    window: PixelBox,
    /// 원본에서 잘라 낸 영역
    source: RgbImage,
    /// 모델에 넘기는 크기의 부드러운 마스크. 다시 그릴 부위가 흰색
    mask: GrayImage,
    /// 영역 크기로 옮긴 마스크
    spread: GrayImage,
    /// 정밀과 그래픽 방식의 붙여 넣기 마스크
    fade: GrayImage,
}

impl Site {
    fn new(image: &RgbImage, area: PixelBox) -> Result<Self> {
        let window = context_window(area, image)?;
        let mask = pillow::blur_gray(&mask(area, window), MASK_BLUR);
        let side = window.width() as u32;
        Ok(Self {
            window,
            source: crop(image, window),
            spread: pillow::resize_gray(&mask, square(side), Filter::Bicubic),
            mask,
            fade: fade(area, window),
        })
    }

    /// 기본 방식의 결과를 부드러운 마스크로 원본에 덮는다
    fn place_painted(
        &self,
        image: &RgbImage,
        painted: RgbImage,
        sharpen: bool,
    ) -> Result<RgbImage> {
        let patch = enlarge(painted, self.window.width() as u32, sharpen)?;
        Ok(pillow::paste(image, &patch, self.window, &self.spread))
    }

    /// 정밀과 그래픽 방식이 새로 그린 영역에서 색 변화를 빼고 상자와 그 둘레만 원본에 덮는다
    fn place_drawn(&self, image: &RgbImage, drawn: RgbImage, sharpen: bool) -> Result<RgbImage> {
        let patch = enlarge(drawn, self.window.width() as u32, sharpen)?;
        let outside: Vec<bool> = self.spread.pixels().map(|pixel| pixel.0[0] == 0).collect();
        let patch = match_colors(patch, &self.source, &outside);
        Ok(pillow::paste(image, &patch, self.window, &self.fade))
    }
}

/// 시드마다 부위를 다시 그린 이미지를 순번과 함께 `each`에 넘긴다. 모델은 한 번만 연다
pub fn repaint(
    image: &RgbImage,
    options: &Options,
    mut each: impl FnMut(u32, RgbImage) -> Result<()>,
) -> Result<()> {
    let preset = options.method.redrawing_preset();
    if preset.is_some() && options.strength.is_some() {
        bail!("정밀과 그래픽 방식은 영역을 참조로 읽어 --strength를 받지 않음");
    }
    let site = Site::new(image, options.area)?;
    match preset {
        None => {
            let input = pillow::resize(&site.source, square(EDGE), Filter::Lanczos);
            paint(&input, &site.mask, options, |index, painted| {
                each(index, site.place_painted(image, painted, options.sharpen)?)
            })
        }
        Some(preset) => {
            let request = redraw_request(preset, &site.source, options);
            generate::draw(&request, |index, drawn| {
                each(index, site.place_drawn(image, drawn, options.sharpen)?)
            })
        }
    }
}

/// 영역만 따로 넘기므로 큰 사진에서도 상자가 생성 크기의 화소를 모두 받는다
fn redraw_request(preset: Preset, source: &RgbImage, options: &Options) -> Request {
    Request {
        prompt: options.prompt.clone(),
        negative: options.negative.clone(),
        preset,
        setting: Setting::Optimized,
        steps: options.steps,
        guidance: options.guidance,
        quant: options.quant,
        text_encoder: None,
        resolution: options.resolution,
        gen_size: options.gen_size,
        size: None,
        ratio: None,
        working_size: false,
        anchor: (0.5, 0.5),
        seed: options.seed,
        count: options.count,
        image: Some(Source {
            image: source.clone(),
            name: String::new(),
            strength: None,
            keep: Keep::Balanced,
        }),
    }
}

/// 부드러운 마스크의 절반을 넘는 화소를 다시 그린다
fn is_repainted(mask: &GrayImage, x: u32, y: u32) -> bool {
    mask.get_pixel(x, y).0[0] > u8::MAX / 2
}

fn paint(
    input: &RgbImage,
    mask: &GrayImage,
    options: &Options,
    mut each: impl FnMut(u32, RgbImage) -> Result<()>,
) -> Result<()> {
    let mut pipeline = Pipeline::open(&FILES, Sampler::Lcm)?;
    pipeline.merge_lora(&store::fetch(&store::LCM_LORA)?)?;
    let hidden: Vec<bool> = mask
        .enumerate_pixels()
        .map(|(x, y, _)| is_repainted(mask, x, y))
        .collect();
    for index in 0..options.count {
        let settings = Settings {
            prompt: &options.prompt,
            negative: options.negative.as_deref().unwrap_or(NEGATIVE),
            steps: options.steps.unwrap_or(STEPS) as usize,
            guidance: options.guidance.unwrap_or(GUIDANCE),
            seed: options.seed + index as i64,
        };
        let repaint = Repaint {
            image: input,
            mask: &hidden,
            strength: options.strength(),
        };
        each(index, pipeline.repaint(&settings, &repaint)?)?;
    }
    Ok(())
}

/// 상자를 가운데에 두고 이미지 안에 들어가는 정사각형
fn context_window(area: PixelBox, image: &RgbImage) -> Result<PixelBox> {
    let (width, height) = (image.width() as i64, image.height() as i64);
    let longer = area.width().max(area.height());
    let side = ((longer as f64 * (1.0 + CONTEXT_RATIO)) as i64)
        .min(width)
        .min(height);
    let start =
        |low: i64, high: i64, limit: i64| ((low + high) / 2 - side / 2).clamp(0, limit - side);
    let [x0, y0, x1, y1] = area.0;
    let (left, top) = (start(x0, x1, width), start(y0, y1, height));
    let window = PixelBox([left, top, left + side, top + side]);
    if !window.contains(area) {
        bail!(
            "영역 {area}이 이미지 밖으로 나가거나 이미지의 짧은 변보다 김. 짧은 변보다 작은 영역으로 나누어 실행 필요"
        );
    }
    Ok(window)
}

/// 다시 그릴 부위가 흰색인 마스크. 상자보다 조금 넓게 잡아 경계가 자연스럽게 이어지게 한다.
/// 여백을 방향마다 따로 잡아 가로로 긴 상자가 위아래의 멀쩡한 영역까지 넓어지지 않게 한다
fn mask(area: PixelBox, window: PixelBox) -> GrayImage {
    let scale = EDGE as f64 / window.width() as f64;
    let pad = |length: i64| (length as f64 * MASK_PAD_RATIO) as i64;
    let (pad_x, pad_y) = (pad(area.width()), pad(area.height()));
    // 소수 좌표는 0쪽으로 버리고 양 끝 화소를 포함해 채움
    let place = |v: i64, origin: i64| ((v - origin) as f64 * scale) as i64;
    let [x0, y0, x1, y1] = area.0;
    let across = place(x0 - pad_x, window.0[0])..=place(x1 + pad_x, window.0[0]);
    let down = place(y0 - pad_y, window.0[1])..=place(y1 + pad_y, window.0[1]);
    GrayImage::from_fn(EDGE, EDGE, |x, y| {
        let inside = across.contains(&(x as i64)) && down.contains(&(y as i64));
        Luma([if inside { u8::MAX } else { 0 }])
    })
}

/// 다시 그린 그림을 원본 영역의 크기로 맞춘다.
/// 단순 확대는 주변의 선명한 사진보다 흐려 보이므로 선택하면 화질 보정을 먼저 거친다
fn enlarge(painted: RgbImage, side: u32, sharpen: bool) -> Result<RgbImage> {
    let painted = if sharpen && side > painted.width() {
        upscale::upscale(&painted, upscale::Mode::General)?
    } else {
        painted
    };
    Ok(pillow::resize(&painted, square(side), Filter::Lanczos))
}

/// 정밀과 그래픽 방식의 붙여 넣기 마스크. 상자 안은 불투명하고 상자의 긴 변에 비례한 폭에 걸쳐 흐려진다.
/// 새로 그린 팔이나 머리카락은 원본과 몇 화소 어긋나므로 넓은 폭에서 서로 이어지게 한다
fn fade(area: PixelBox, window: PixelBox) -> GrayImage {
    let side = window.width();
    let width = area.width().max(area.height()) as f64 * CONTEXT_RATIO / 2.0;
    // `start`와 `end` 사이는 1, 바깥은 폭 안에서 0으로 내려간다. 영역의 가장자리에 닿은 상자는 불투명하게 남는다
    let line = |start: i64, end: i64| -> Vec<f64> {
        let (before, after) = (
            width.min(start as f64).max(1.0),
            width.min((side - end) as f64).max(1.0),
        );
        let (rise_from, fall_from) = (
            (start as f64 - before).max(0.0),
            ((side - end) as f64 - after).max(0.0),
        );
        (0..side)
            .map(|i| {
                let rising = ((i + 1) as f64 - rise_from) / before;
                let falling = ((side - i) as f64 - fall_from) / after;
                rising.min(falling).clamp(0.0, 1.0)
            })
            .collect()
    };
    let [x0, y0, x1, y1] = area.0;
    let across = line(x0 - window.0[0], x1 - window.0[0]);
    let down = line(y0 - window.0[1], y1 - window.0[1]);
    GrayImage::from_fn(side as u32, side as u32, |x, y| {
        let level = across[x as usize].min(down[y as usize]);
        let smooth = level * level * (3.0 - 2.0 * level);
        Luma([(smooth * 255.0).round_ties_even() as u8])
    })
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        values[middle]
    } else {
        (values[middle - 1] + values[middle]) / 2.0
    }
}

/// `known`이 참인 화소의 값만 모은다
fn chosen(values: &[f64], known: &[bool]) -> Vec<f64> {
    let pairs = values.iter().zip(known);
    pairs
        .filter(|(_, known)| **known)
        .map(|(v, _)| *v)
        .collect()
}

/// 정밀과 그래픽 방식이 영역 전체에 더한 색 변화를 뺀다.
/// 마스크 밖의 화소는 그대로였어야 하므로 상자 옆에서 색 변화를 읽어 상자 안까지 이어 간다.
/// 색 변화는 파란 하늘과 피부에서 서로 달라 영역 전체에 값 하나를 쓰면 매끈한 배경에 사각형이 남는다
fn match_colors(patch: RgbImage, source: &RgbImage, outside: &[bool]) -> RgbImage {
    if !outside.contains(&true) {
        return patch;
    }
    let (soft_patch, soft_source) = (
        pillow::blur(&patch, SHIFT_BLUR),
        pillow::blur(source, SHIFT_BLUR),
    );
    let difference: [Vec<f64>; 3] = [0, 1, 2].map(|channel| {
        let pairs = soft_patch.pixels().zip(soft_source.pixels());
        pairs
            .map(|(new, old)| new.0[channel] as f64 - old.0[channel] as f64)
            .collect()
    });
    let typical = [0, 1, 2].map(|channel| median(chosen(&difference[channel], outside)));
    // 상자 위로 뻗은 사물처럼 일부러 바꾼 화소는 색 변화를 읽는 데서 제외함
    let known: Vec<bool> = (0..outside.len())
        .map(|i| {
            let distance = |channel: usize| (difference[channel][i] - typical[channel]).abs();
            outside[i] && [0, 1, 2].into_iter().map(distance).fold(0.0, f64::max) < SHIFT_LIMIT
        })
        .collect();
    if !known.contains(&true) {
        return patch;
    }
    let size = (patch.width() as usize, patch.height() as usize);
    let shift = [0, 1, 2].map(|channel| local_shift(&difference[channel], &known, size));
    RgbImage::from_fn(patch.width(), patch.height(), |x, y| {
        let index = y as usize * size.0 + x as usize;
        let pixel = patch.get_pixel(x, y).0;
        Rgb([0, 1, 2].map(|channel| {
            let value = pixel[channel] as f64 - shift[channel][index];
            value.clamp(0.0, 255.0).round_ties_even() as u8
        }))
    })
}

/// 화소마다의 색 차이. 아는 화소의 값을 모르는 화소까지 매끄럽게 이어 간다.
/// 성긴 격자에서 아는 화소를 평균하고, 아는 화소가 가까운 곳은 촘촘한 격자로 다듬는다
fn local_shift(difference: &[f64], known: &[bool], full: (usize, usize)) -> Vec<f64> {
    let mut shift = vec![median(chosen(difference, known)); difference.len()];
    let presence: Vec<f32> = known.iter().map(|&known| known as u8 as f32).collect();
    let weighted: Vec<f32> = difference
        .iter()
        .zip(known)
        .map(|(&value, &known)| if known { value as f32 } else { 0.0 })
        .collect();
    for cells in SHIFT_GRIDS {
        let grid = (cells, cells);
        let to_grid = |values: &[f32]| pillow::resize_values(values, full, grid, Filter::Box);
        let to_full = |values: &[f32]| pillow::resize_values(values, grid, full, Filter::Bilinear);
        let share = to_grid(&presence);
        let trust: Vec<f32> = share
            .iter()
            .map(|share| (share * SHIFT_CONFIDENCE).clamp(0.0, 1.0))
            .collect();
        let near = to_full(&trust);
        let total = to_grid(&weighted);
        let current: Vec<f32> = shift.iter().map(|&value| value as f32).collect();
        let coarse = to_grid(&current);
        let average: Vec<f32> = (0..cells * cells)
            .map(|cell| {
                if share[cell] > MIN_SHARE {
                    total[cell] / share[cell].max(MIN_SHARE)
                } else {
                    coarse[cell]
                }
            })
            .collect();
        let fine = to_full(&average);
        for ((shift, fine), near) in shift.iter_mut().zip(&fine).zip(&near) {
            *shift += (*fine as f64 - *shift) * *near as f64;
        }
    }
    shift
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(name: &str) -> image::DynamicImage {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/inpaint");
        image::open(format!("{folder}/{name}")).unwrap()
    }

    /// (가장 큰 화소 값 차이, 값이 다른 화소 수)
    fn difference(ours: &[u8], theirs: &[u8]) -> (u8, usize) {
        assert_eq!(ours.len(), theirs.len());
        let gaps = ours.iter().zip(theirs).map(|(a, b)| a.abs_diff(*b));
        gaps.fold((0, 0), |(max, count), gap| {
            (max.max(gap), count + (gap > 0) as usize)
        })
    }

    /// 기준 파일은 원본 스킬의 region_fix.py가 쓰는 함수로 만든 결과(tests/data/inpaint/reference.py).
    /// 모델이 그린 그림 자리에는 두 쪽이 같은 계산으로 만든 그림을 쓴다
    #[test]
    fn compositing_matches_the_original_skill() {
        const SAME: (u8, usize) = (0, 0);
        let image = reference("image.png").to_rgb8();
        let site = Site::new(&image, PixelBox([70, 60, 130, 100])).unwrap();
        assert_eq!(site.window, PixelBox([52, 32, 148, 128]));
        assert_eq!(
            difference(&site.mask, &reference("mask.png").to_luma8()),
            SAME
        );
        assert_eq!(
            difference(&site.fade, &reference("fade.png").to_luma8()),
            SAME
        );

        let mut painted = pillow::resize(&site.source, square(EDGE), Filter::Lanczos);
        painted
            .iter_mut()
            .for_each(|value| *value = u8::MAX - *value);
        let placed = site.place_painted(&image, painted, false).unwrap();
        let expected = reference("basic.png").to_rgb8();
        assert_eq!(difference(&crop(&placed, site.window), &expected), SAME);

        let mut drawn = pillow::resize(&site.source, square(64), Filter::Lanczos);
        drawn
            .iter_mut()
            .for_each(|value| *value = (*value as u32 * 9 / 10 + 20) as u8);
        for (x, y) in (26..36).flat_map(|y| (28..40).map(move |x| (x, y))) {
            drawn.put_pixel(x, y, Rgb([30, 200, 90]));
        }
        let placed = site.place_drawn(&image, drawn, false).unwrap();
        let expected = reference("precise.png").to_rgb8();
        assert_eq!(difference(&crop(&placed, site.window), &expected), SAME);

        // 영역 밖은 화소 하나도 바뀌지 않는다
        let mut restored = placed;
        image::imageops::replace(&mut restored, &site.source, 52, 32);
        assert_eq!(difference(&restored, &image), SAME);
    }

    /// 기준값은 원본 스킬의 build_mask와 build_fade가 흐림 전에 만드는 값
    #[test]
    fn mask_pads_each_direction_by_its_own_length() {
        let (area, window) = (
            PixelBox([330, 400, 470, 440]),
            PixelBox([288, 308, 512, 532]),
        );
        let mask = mask(area, window);
        let filled = |x: u32, y: u32| mask.get_pixel(x, y).0[0] == u8::MAX;
        // 가로 여백 21, 세로 여백 6을 512/224배로 옮긴 범위
        assert!(filled(48, 196) && filled(464, 315));
        assert!(!filled(47, 196) && !filled(465, 315) && !filled(48, 195) && !filled(464, 316));
    }

    #[test]
    fn fade_is_opaque_in_the_box_and_clear_at_the_window_edge() {
        let (area, window) = (
            PixelBox([330, 400, 470, 440]),
            PixelBox([288, 308, 512, 532]),
        );
        let fade = fade(area, window);
        let level = |x: u32, y: u32| fade.get_pixel(x, y).0[0];
        assert_eq!(level(100, 110), u8::MAX);
        assert_eq!(level(42, 92), u8::MAX);
        assert_eq!(level(0, 110), 0);
        assert_eq!(level(100, 0), 0);
    }
}
