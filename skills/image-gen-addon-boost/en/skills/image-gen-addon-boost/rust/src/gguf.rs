//! Turns the weights of a quantized model file (GGUF) into matrices for computation.

use std::fs::File;
use std::io::Cursor;
use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};
use candle_core::quantized::GgmlDType;
use candle_core::quantized::gguf_file::{Content, TensorInfo};
use half::{bf16, f16};
use memmap2::Mmap;

use crate::nn::matmul;
use crate::quant::{BLOCK, Bits, Block, PackedMatrix};

/// Number of values over which the Q4_K and Q6_K formats group their scales
const SUPER_BLOCK: usize = 256;

pub struct Gguf {
    file: Mmap,
    content: Content,
}

/// A layer that multiplies each input row by the weights and adds a bias
pub struct Linear {
    weight: Weight,
    bias: Option<Vec<f32>>,
}

enum Weight {
    Packed(PackedMatrix),
    /// A small matrix that is not quantized
    Dense {
        rows: usize,
        columns: usize,
        values: Vec<f32>,
    },
}

impl Gguf {
    pub fn open(path: &Path) -> Result<Self> {
        let file =
            File::open(path).with_context(|| format!("cannot open model: {}", path.display()))?;
        // The model files in the cache folder do not change during a run, so mapping them into memory is safe
        let file = unsafe { Mmap::map(&file)? };
        let content = Content::read(&mut Cursor::new(&file[..]))
            .with_context(|| format!("cannot read model format: {}", path.display()))?;
        Ok(Self { file, content })
    }

    /// A list of strings recorded in the model metadata
    pub fn texts(&self, key: &str) -> Result<Vec<&str>> {
        let value = self
            .content
            .metadata
            .get(key)
            .ok_or_else(|| anyhow!("missing model metadata: {key}"))?;
        value
            .to_vec()?
            .iter()
            .map(|text| Ok(text.to_string()?.as_str()))
            .collect()
    }

    /// Number of layers whose names run on as `template.0`, `template.1` and so on
    pub fn layers(&self, name: &str, part: &str) -> usize {
        (0..)
            .take_while(|index| {
                self.content
                    .tensor_infos
                    .contains_key(&format!("{name}.{index}.{part}"))
            })
            .count()
    }

    fn tensor(&self, name: &str) -> Result<(&TensorInfo, &[u8])> {
        let info = self
            .content
            .tensor_infos
            .get(name)
            .ok_or_else(|| anyhow!("missing weight entry: {name}"))?;
        let bytes =
            info.shape.elem_count() / info.ggml_dtype.block_size() * info.ggml_dtype.type_size();
        let start = (self.content.tensor_data_offset + info.offset) as usize;
        let data = self
            .file
            .get(start..start + bytes)
            .ok_or_else(|| anyhow!("model file is truncated: {name}"))?;
        Ok((info, data))
    }

    /// Reads all values that are not quantized
    pub fn values(&self, name: &str) -> Result<Vec<f32>> {
        let (info, data) = self.tensor(name)?;
        Ok(match info.ggml_dtype {
            GgmlDType::F32 => data
                .as_chunks()
                .0
                .iter()
                .map(|v| f32::from_le_bytes(*v))
                .collect(),
            GgmlDType::F16 => data
                .as_chunks()
                .0
                .iter()
                .map(|v| f16::from_le_bytes(*v).to_f32())
                .collect(),
            GgmlDType::BF16 => data
                .as_chunks()
                .0
                .iter()
                .map(|v| bf16::from_le_bytes(*v).to_f32())
                .collect(),
            other => bail!("quantized weights: {name} {other:?}"),
        })
    }

    /// Reads only the given rows of a matrix and joins them
    pub fn rows(&self, name: &str, rows: &[u32]) -> Result<Vec<f32>> {
        let (info, data) = self.tensor(name)?;
        let (_, columns) = info.shape.dims2()?;
        let format =
            Format::of(info.ggml_dtype).ok_or_else(|| anyhow!("unsupported format: {name}"))?;
        let stride = format.row_bytes(columns);
        let blocks = rows
            .iter()
            .flat_map(|&row| (0..columns / BLOCK).map(move |index| (row, index)));
        Ok(blocks
            .flat_map(|(row, index)| format.values(&data[row as usize * stride..][..stride], index))
            .collect())
    }

    /// Builds a layer from `name.weight` and `name.bias` (only when present)
    pub fn linear(&self, name: &str) -> Result<Linear> {
        let weight = format!("{name}.weight");
        let (info, data) = self.tensor(&weight)?;
        let (rows, columns) = info.shape.dims2()?;
        let weight = match Format::of(info.ggml_dtype) {
            Some(format) => {
                let stride = format.row_bytes(columns);
                let block =
                    |row: usize, index: usize| format.block(&data[row * stride..][..stride], index);
                Weight::Packed(PackedMatrix::new(rows, columns, format.bits(), block))
            }
            None => Weight::Dense {
                rows,
                columns,
                values: self.values(&weight)?,
            },
        };
        let bias = format!("{name}.bias");
        let bias = if self.content.tensor_infos.contains_key(&bias) {
            Some(self.values(&bias)?)
        } else {
            None
        };
        Ok(Linear { weight, bias })
    }
}

impl Linear {
    pub fn apply(&self, x: &[f32]) -> Vec<f32> {
        let mut out = match &self.weight {
            Weight::Packed(matrix) => matrix.multiply(x),
            Weight::Dense {
                rows,
                columns,
                values,
            } => matmul(
                x,
                (x.len() / columns, *columns),
                false,
                values,
                (*rows, *columns),
                true,
            ),
        };
        if let Some(bias) = &self.bias {
            out.chunks_mut(bias.len())
                .for_each(|row| row.iter_mut().zip(bias).for_each(|(v, bias)| *v += bias));
        }
        out
    }
}

/// Quantization formats the model files use
#[derive(Clone, Copy)]
enum Format {
    /// One scale for every 32 values
    Q4Simple,
    Q8Simple,
    /// One group of 6-bit scales for every 256 values
    Q4Grouped,
    Q6Grouped,
}

impl Format {
    fn of(kind: GgmlDType) -> Option<Self> {
        match kind {
            GgmlDType::Q4_0 => Some(Format::Q4Simple),
            GgmlDType::Q8_0 => Some(Format::Q8Simple),
            GgmlDType::Q4K => Some(Format::Q4Grouped),
            GgmlDType::Q6K => Some(Format::Q6Grouped),
            _ => None,
        }
    }

    fn bits(self) -> Bits {
        match self {
            Format::Q4Simple | Format::Q4Grouped => Bits::Four,
            Format::Q8Simple | Format::Q6Grouped => Bits::Eight,
        }
    }

    /// (number of values written at once, number of bytes)
    fn unit(self) -> (usize, usize) {
        match self {
            Format::Q4Simple => (BLOCK, 18),
            Format::Q8Simple => (BLOCK, 34),
            Format::Q4Grouped => (SUPER_BLOCK, 144),
            Format::Q6Grouped => (SUPER_BLOCK, 210),
        }
    }

    fn row_bytes(self, columns: usize) -> usize {
        let (values, bytes) = self.unit();
        columns / values * bytes
    }

    /// The `index`th group of 32 values in a row
    fn block(self, row: &[u8], index: usize) -> Block {
        let (values, bytes) = self.unit();
        let blocks = values / BLOCK;
        let (unit, inner) = (&row[index / blocks * bytes..][..bytes], index % blocks);
        match self {
            Format::Q4Simple => {
                let scale = half_at(unit, 0);
                let mut levels = [0; BLOCK];
                let (front, back) = levels.split_at_mut(BLOCK / 2);
                for ((front, back), byte) in front.iter_mut().zip(back).zip(&unit[2..]) {
                    (*front, *back) = (byte & 15, byte >> 4);
                }
                Block {
                    levels,
                    scale,
                    offset: -8.0 * scale,
                }
            }
            Format::Q8Simple => {
                let scale = half_at(unit, 0);
                let levels = std::array::from_fn(|i| (unit[2 + i] as i8 as i32 + 128) as u8);
                Block {
                    levels,
                    scale,
                    offset: -128.0 * scale,
                }
            }
            Format::Q4Grouped => {
                let (scale, minimum) = six_bit_scales(&unit[4..16], inner);
                // Every 64 values take 32 bytes, and the first 32 are the lower 4 bits
                let mut levels = [0; BLOCK];
                levels.copy_from_slice(&unit[16 + inner / 2 * BLOCK..][..BLOCK]);
                Block {
                    levels: levels.map(|byte| nibble(byte, inner % 2)),
                    scale: half_at(unit, 0) * scale as f32,
                    offset: -half_at(unit, 2) * minimum as f32,
                }
            }
            Format::Q6Grouped => Block::from_values(&six_bit_values(unit, inner)),
        }
    }

    fn values(self, row: &[u8], index: usize) -> [f32; BLOCK] {
        let (values, bytes) = self.unit();
        let blocks = values / BLOCK;
        match self {
            Format::Q6Grouped => {
                six_bit_values(&row[index / blocks * bytes..][..bytes], index % blocks)
            }
            _ => self.block(row, index).values(),
        }
    }
}

fn half_at(bytes: &[u8], start: usize) -> f32 {
    f16::from_le_bytes([bytes[start], bytes[start + 1]]).to_f32()
}

fn nibble(byte: u8, position: usize) -> u8 {
    byte >> (position * 4) & 15
}

/// One of the 8 (scale, minimum) pairs that Q4_K spreads over 12 bytes
fn six_bit_scales(bytes: &[u8], index: usize) -> (u8, u8) {
    if index < 4 {
        (bytes[index] & 63, bytes[index + 4] & 63)
    } else {
        let low = bytes[index + 4];
        (
            (low & 15) | (bytes[index - 4] >> 6) << 4,
            (low >> 4) | (bytes[index] >> 6) << 4,
        )
    }
}

/// Q6_K values: 128 bytes of lower 4 bits, 64 bytes of upper 2 bits, one scale for every 16 values, and an overall scale
fn six_bit_values(unit: &[u8], index: usize) -> [f32; BLOCK] {
    const HIGH_START: usize = SUPER_BLOCK / 2;
    const SCALES_START: usize = HIGH_START + SUPER_BLOCK / 4;
    const TOTAL_START: usize = SCALES_START + SUPER_BLOCK / 16;
    let total = half_at(unit, TOTAL_START);
    // Values are grouped by 128, and within a group four lines of 32 share the same bytes
    let (half, line) = (index / 4, index % 4);
    std::array::from_fn(|i| {
        let low = nibble(unit[half * 64 + line % 2 * BLOCK + i], line / 2);
        let high = unit[HIGH_START + half * BLOCK + i] >> (line * 2) & 3;
        let scale = unit[SCALES_START + (index * BLOCK + i) / 16] as i8;
        total * scale as f32 * ((low | high << 4) as f32 - 32.0)
    })
}
