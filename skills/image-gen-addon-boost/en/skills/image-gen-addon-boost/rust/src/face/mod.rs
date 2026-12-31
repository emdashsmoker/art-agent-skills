//! Face restoration. Finds faces, aligns them to 512x512, restores them and pastes them back in place. Outside the face the original is kept.

mod align;
mod detect;
mod gfpgan;
mod parse;

use anyhow::Result;
use image::RgbImage;

use crate::imaging::{PixelBox, from_signed_map, resize, size_of, to_signed_map};
use crate::store;
use crate::weights::Weights;
use align::{Affine, Plane};

const FACE_SIZE: usize = 512;
/// Gray that fills the part of an aligned face that lies outside the image
const BORDER_GRAY: [u8; 3] = [132, 133, 135];
/// A face with eyes closer together than this is too small and is skipped
const MIN_EYE_DISTANCE: f32 = 5.0;
const MASK_BLUR: (usize, f64) = (101, 11.0);
const MASK_BORDER: usize = 10;

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Model {
    /// Sharpens blurry faces
    Gfpgan,
}

pub struct Options {
    pub model: Model,
    /// When not empty, restores only faces whose center lies inside these areas
    pub keep: Vec<PixelBox>,
}

impl Options {
    /// Restoration settings to record in the image
    pub fn describe(&self) -> String {
        match self.model {
            Model::Gfpgan => "gfpgan".into(),
        }
    }
}

pub struct Detection {
    pub area: PixelBox,
    pub score: f32,
    pub restored: bool,
}

/// Detections with a score below this do not count as faces. The threshold the original package uses
const MIN_SCORE: f32 = 0.97;

fn load_restorer(options: &Options) -> Result<gfpgan::Gfpgan> {
    match options.model {
        Model::Gfpgan => Ok(gfpgan::Gfpgan(Weights::load_pth(
            &store::fetch(&store::GFPGAN)?,
            Some("params_ema"),
            "",
        )?)),
    }
}

pub fn restore(image: &RgbImage, options: &Options) -> Result<(RgbImage, Vec<Detection>)> {
    let original = size_of(image);
    let mut detections = Vec::new();
    let mut faces = Vec::new();
    for face in find_faces(image)? {
        let area = PixelBox(face.bbox.map(|v| v.round() as i64));
        let restored =
            options.keep.is_empty() || options.keep.iter().any(|keep| center_inside(area, *keep));
        detections.push(Detection {
            area,
            score: face.score,
            restored,
        });
        if restored {
            faces.push(face);
        }
    }
    if faces.is_empty() {
        return Ok((image.clone(), detections));
    }
    let restorer = load_restorer(options)?;
    let parser = parse::Parser(Weights::load_pth(
        &store::fetch(&store::FACE_PARSER)?,
        None,
        "",
    )?);
    let mut canvas = Canvas::new(image);
    for face in &faces {
        let transform = align::alignment(&face.landmarks);
        let aligned = align::warp_image(image, &transform, (FACE_SIZE, FACE_SIZE), BORDER_GRAY);
        let restored = from_signed_map(&restorer.restore(&to_signed_map(&aligned))?);
        let mask = parsed_mask(&parser, &restored)?;
        canvas.paste(&restored, mask, &transform.inverse());
    }
    Ok((resize(&canvas.finish(), original), detections))
}

fn center_inside(area: PixelBox, keep: PixelBox) -> bool {
    let ([x0, y0, x1, y1], [kx0, ky0, kx1, ky1]) = (area.0, keep.0);
    // Compares both sides doubled, to keep the 0.5 of the center coordinates
    (2 * kx0..=2 * kx1).contains(&(x0 + x1)) && (2 * ky0..=2 * ky1).contains(&(y0 + y1))
}

fn find_faces(image: &RgbImage) -> Result<Vec<detect::Face>> {
    let detector = detect::Detector(Weights::load_pth(
        &store::fetch(&store::FACE_DETECTOR)?,
        None,
        "module.",
    )?);
    let mut faces = detector.detect(image, MIN_SCORE)?;
    faces.retain(|face| {
        let [left, right, ..] = face.landmarks;
        (left[0] - right[0]).hypot(left[1] - right[1]) >= MIN_EYE_DISTANCE
    });
    Ok(faces)
}

/// A mask that keeps only the skin, eyes, nose, mouth and hair, with soft edges
fn parsed_mask(parser: &parse::Parser, face: &RgbImage) -> Result<Plane> {
    let data = parser.face_mask(&to_signed_map(face))?;
    let mask = Plane {
        width: FACE_SIZE,
        height: FACE_SIZE,
        data,
    };
    let mut mask = mask
        .blurred(MASK_BLUR.0, Some(MASK_BLUR.1))
        .blurred(MASK_BLUR.0, Some(MASK_BLUR.1));
    mask.clear_border(MASK_BORDER);
    Ok(mask)
}

/// An image kept in floating point so that rounding errors do not build up while several faces are pasted in turn
struct Canvas {
    size: (usize, usize),
    pixels: Vec<f32>,
}

impl Canvas {
    fn new(image: &RgbImage) -> Self {
        let size = (image.width() as usize, image.height() as usize);
        Self {
            size,
            pixels: image.as_raw().iter().map(|&v| v as f32).collect(),
        }
    }

    fn paste(&mut self, face: &RgbImage, mask: Plane, inverse: &Affine) {
        let placed = align::warp_image(face, inverse, self.size, [0; 3]);
        let parsed = align::warp_plane(&mask, inverse, self.size);
        for (i, pixel) in self.pixels.chunks_mut(3).enumerate() {
            let opacity = parsed.data[i];
            for (value, &new) in pixel.iter_mut().zip(&placed.as_raw()[i * 3..]) {
                *value = opacity * new as f32 + (1.0 - opacity) * *value;
            }
        }
    }

    fn finish(self) -> RgbImage {
        let data = self.pixels.iter().map(|&v| v as u8).collect();
        RgbImage::from_raw(self.size.0 as u32, self.size.1 as u32, data)
            .expect("the pixel count equals that of the first image")
    }
}
