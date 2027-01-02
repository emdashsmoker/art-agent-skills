//! Turns the weights of a quantized model file (GGUF) into matrices for computation.

use std::fs::File;
use std::io::Cursor;
use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};
use candle_core::quantized::GgmlDType;
use candle_core::quantized::gguf_file::{Content, TensorInfo};
use half::{bf16, f16};
use memmap2::Mmap;
use rayon::prelude::*;

use crate::nn::{Param, matmul};
use crate::quant::{BLOCK, Bits, Block, PackedMatrix};

/// Number of values that share a scale in the Q4_K, Q5_K and Q6_K formats
const SUPER_BLOCK: usize = 256;

pub struct Gguf {
    file: Mmap,
    content: Content,
}

/// A layer that multiplies each input row by the weights and adds a bias
pub struct Linear {
    weight: Weight,
    bias: Option<Vec<f32>>,
    adapter: Option<Adapter>,
}

/// The values added to the original layer are small, so the error is nearly the same as with 8 bits and the computation is twice as fast
const ADAPTER_BITS: Bits = Bits::Four;

/// Narrowing matrix, widening matrix and scale
pub type Pair<'a> = (Param<'a>, Param<'a>, f32);

/// Small pairs of matrices added to the result of the original layer (LoRA). With several pairs, the narrowing matrices are joined into one and computed at once
pub struct Adapter {
    down: PackedMatrix,
    ups: Vec<PackedMatrix>,
}

impl Adapter {
    /// `parts` are the shares divided in the order of the output columns. Pairs within one share are added to the same columns.
    /// The values are quantized to save memory and computed with the same integer instructions as the original layer
    pub fn new(parts: &[Vec<Pair>]) -> Result<Self> {
        let mut joined = Vec::new();
        let (mut rows, mut columns, mut ups) = (0, 0, Vec::new());
        for pairs in parts {
            let (mut ranks, mut outputs, mut scaled) = (0, 0, Vec::new());
            for (down, up, scale) in pairs {
                let ([rank, width], [out, inner]) = (matrix_shape(down)?, matrix_shape(up)?);
                if rank != inner || rank % BLOCK != 0 || width % BLOCK != 0 {
                    bail!("unsupported LoRA size: {rank}x{width}, {out}x{inner}");
                }
                scaled.push((rank, up.data.iter().map(|v| v * scale).collect::<Vec<_>>()));
                joined.extend_from_slice(&down.data);
                (ranks, outputs, columns) = (ranks + rank, out, width);
            }
            let values: Vec<f32> = (0..outputs)
                .flat_map(|row| {
                    let lines = scaled.iter();
                    lines.flat_map(move |(rank, values)| &values[row * rank..][..*rank])
                })
                .copied()
                .collect();
            ups.push(quantized(outputs, ranks, &values));
            rows += ranks;
        }
        Ok(Self {
            down: quantized(rows, columns, &joined),
            ups,
        })
    }

    fn add_to(&self, x: &[f32], out: &mut [f32]) {
        let narrow = self.down.multiply(x);
        let count = x.len() / self.down.columns();
        let (total, width) = (narrow.len() / count, out.len() / count);
        let (mut start, mut first) = (0, 0);
        for up in &self.ups {
            let rank = up.columns();
            // A single pair is used as it is. With several, only the columns of its own share are gathered
            let change = if rank == total {
                up.multiply(&narrow)
            } else {
                let part: Vec<f32> = narrow
                    .chunks(total)
                    .flat_map(|row| &row[start..start + rank])
                    .copied()
                    .collect();
                up.multiply(&part)
            };
            let columns = change.len() / count;
            out.par_chunks_mut(width)
                .zip(change.par_chunks(columns))
                .for_each(|(row, change)| {
                    row[first..first + columns]
                        .iter_mut()
                        .zip(change)
                        .for_each(|(v, change)| *v += change);
                });
            (start, first) = (start + rank, first + columns);
        }
    }
}

fn matrix_shape(param: &Param) -> Result<[usize; 2]> {
    param.shape[..]
        .try_into()
        .map_err(|_| anyhow!("LoRA entry that is not a matrix: {:?}", param.shape))
}

fn quantized(rows: usize, columns: usize, values: &[f32]) -> PackedMatrix {
    let block = |row: usize, index: usize| {
        let start = row * columns + index * BLOCK;
        let values = values[start..].first_chunk();
        Block::from_values(
            values.expect("the column count is a multiple of the group size"),
            ADAPTER_BITS,
        )
    };
    PackedMatrix::new(rows, columns, ADAPTER_BITS, block)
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

    pub fn has(&self, name: &str) -> bool {
        self.content.tensor_infos.contains_key(name)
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
        Ok(Linear {
            weight,
            bias,
            adapter: None,
        })
    }
}

impl Linear {
    /// Adds the LoRA to the result of the layer
    pub fn with_adapter(mut self, adapter: Option<Adapter>) -> Self {
        self.adapter = adapter;
        self
    }

    /// Number of values in one row of the result
    pub fn outputs(&self) -> usize {
        match &self.weight {
            Weight::Packed(matrix) => matrix.rows(),
            Weight::Dense { rows, .. } => *rows,
        }
    }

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
        if let Some(adapter) = &self.adapter {
            adapter.add_to(x, &mut out);
        }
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
    Q5Grouped,
    Q6Grouped,
}

impl Format {
    fn of(kind: GgmlDType) -> Option<Self> {
        match kind {
            GgmlDType::Q4_0 => Some(Format::Q4Simple),
            GgmlDType::Q8_0 => Some(Format::Q8Simple),
            GgmlDType::Q4K => Some(Format::Q4Grouped),
            GgmlDType::Q5K => Some(Format::Q5Grouped),
            GgmlDType::Q6K => Some(Format::Q6Grouped),
            _ => None,
        }
    }

    fn bits(self) -> Bits {
        match self {
            Format::Q4Simple | Format::Q4Grouped => Bits::Four,
            Format::Q8Simple | Format::Q5Grouped | Format::Q6Grouped => Bits::Eight,
        }
    }

    /// (number of values written at once, number of bytes)
    fn unit(self) -> (usize, usize) {
        match self {
            Format::Q4Simple => (BLOCK, 18),
            Format::Q8Simple => (BLOCK, 34),
            Format::Q4Grouped => (SUPER_BLOCK, 144),
            Format::Q5Grouped => (SUPER_BLOCK, 176),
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
            Format::Q5Grouped => {
                // The scales match Q4_K. 32 bytes of the upper bit and 128 bytes of the lower four bits follow in order
                const HIGH_START: usize = 16;
                const LOW_START: usize = HIGH_START + SUPER_BLOCK / 8;
                let (scale, minimum) = six_bit_scales(&unit[4..16], inner);
                let low = &unit[LOW_START + inner / 2 * BLOCK..][..BLOCK];
                Block {
                    levels: std::array::from_fn(|i| {
                        nibble(low[i], inner % 2) | (unit[HIGH_START + i] >> inner & 1) << 4
                    }),
                    scale: half_at(unit, 0) * scale as f32,
                    offset: -half_at(unit, 2) * minimum as f32,
                }
            }
            Format::Q6Grouped => Block::from_values(&six_bit_values(unit, inner), Bits::Eight),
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

/// One of the eight (scale, minimum) pairs that Q4_K and Q5_K spread over 12 bytes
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Compares with the result of unpacking the values one by one as the format defines
    #[test]
    fn five_bit_blocks_follow_the_format() {
        let mut unit = [0u8; 176];
        unit[..2].copy_from_slice(&f16::from_f32(0.5).to_le_bytes());
        unit[2..4].copy_from_slice(&f16::from_f32(0.25).to_le_bytes());
        for (i, byte) in unit[4..].iter_mut().enumerate() {
            *byte = (i * 73 + 41) as u8;
        }
        for index in 0..8 {
            let (scale, minimum) = six_bit_scales(&unit[4..16], index);
            let block = Format::Q5Grouped.block(&unit, index).values();
            for (i, value) in block.into_iter().enumerate() {
                let low = unit[48 + index / 2 * 32 + i] >> (index % 2 * 4) & 15;
                let high = unit[16 + i] >> index & 1;
                let level = (low + 16 * high) as f32;
                let expected = 0.5 * scale as f32 * level - 0.25 * minimum as f32;
                assert!((value - expected).abs() < 1e-4, "{index} {i}");
            }
        }
    }

    /// Compares the result of two pairs that divide the output columns with 32-bit matrix products
    #[test]
    fn adapter_adds_low_rank_product() {
        const WIDTH: usize = 64;
        const RANK: usize = 32;
        let noise = |count: usize, seed: usize| -> Vec<f32> {
            (0..count)
                .map(|i| ((i * 7919 + seed * 104_729) % 2003) as f32 / 2003.0 - 0.5)
                .collect()
        };
        let param = |rows: usize, columns: usize, seed: usize| Param {
            shape: vec![rows, columns],
            data: noise(rows * columns, seed).into(),
        };
        let outs = [48, 16];
        let parts = outs.iter().enumerate().map(|(i, &out)| {
            // Adding half of the same pair twice must equal adding it once
            let pair = || (param(RANK, WIDTH, i + 1), param(out, RANK, i + 5), 0.25);
            vec![pair(), pair()]
        });
        let adapter = Adapter::new(&parts.collect::<Vec<_>>()).unwrap();
        let x = noise(3 * WIDTH, 9);
        let mut out = vec![1.0; 3 * 64];
        adapter.add_to(&x, &mut out);
        for (row, out) in out.chunks(64).enumerate() {
            let x = &x[row * WIDTH..][..WIDTH];
            let mut first = 0;
            for (i, &count) in outs.iter().enumerate() {
                let (down, up) = (param(RANK, WIDTH, i + 1), param(count, RANK, i + 5));
                let sum = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
                let narrow: Vec<f32> = down.data.chunks(WIDTH).map(|line| sum(line, x)).collect();
                for (column, line) in up.data.chunks(RANK).enumerate() {
                    let expected = 1.0 + 0.5 * sum(line, &narrow);
                    let error = (out[first + column] - expected).abs();
                    assert!(error < 0.25, "{expected} {error}");
                }
                first += count;
            }
        }
    }
}
