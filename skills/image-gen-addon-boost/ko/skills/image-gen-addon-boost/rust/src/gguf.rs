//! 양자화 모델 파일(GGUF)의 가중치를 계산용 행렬로 바꾼다.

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

/// Q4_K, Q5_K, Q6_K 형식이 배율을 묶는 값의 수
const SUPER_BLOCK: usize = 256;

pub struct Gguf {
    file: Mmap,
    content: Content,
}

/// 입력의 각 행에 가중치를 곱하고 편향을 더하는 층
pub struct Linear {
    weight: Weight,
    bias: Option<Vec<f32>>,
    adapter: Option<Adapter>,
}

/// 원래 층에 더하는 값이 작아 8비트로 바꿨을 때와 결과의 오차가 거의 같고 계산은 두 배 빠르다
const ADAPTER_BITS: Bits = Bits::Four;

/// 좁히는 행렬, 넓히는 행렬, 배율
pub type Pair<'a> = (Param<'a>, Param<'a>, f32);

/// 원래 층의 결과에 더하는 작은 행렬 쌍(LoRA). 쌍이 여럿이면 좁히는 행렬을 하나로 이어 한 번에 계산한다
pub struct Adapter {
    down: PackedMatrix,
    ups: Vec<PackedMatrix>,
}

impl Adapter {
    /// `parts`는 출력 열 순서대로 나눈 몫. 한 몫 안의 쌍들은 같은 열에 함께 더한다.
    /// 값을 양자화해 메모리를 줄이고 원래 층과 같은 정수 명령으로 계산한다
    pub fn new(parts: &[Vec<Pair>]) -> Result<Self> {
        let mut joined = Vec::new();
        let (mut rows, mut columns, mut ups) = (0, 0, Vec::new());
        for pairs in parts {
            let (mut ranks, mut outputs, mut scaled) = (0, 0, Vec::new());
            for (down, up, scale) in pairs {
                let ([rank, width], [out, inner]) = (matrix_shape(down)?, matrix_shape(up)?);
                if rank != inner || rank % BLOCK != 0 || width % BLOCK != 0 {
                    bail!("지원하지 않는 LoRA 크기: {rank}x{width}, {out}x{inner}");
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
            // 쌍이 하나면 그대로 쓰고 여럿이면 자기 몫의 열만 모은다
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
        .map_err(|_| anyhow!("행렬이 아닌 LoRA 항목: {:?}", param.shape))
}

fn quantized(rows: usize, columns: usize, values: &[f32]) -> PackedMatrix {
    let block = |row: usize, index: usize| {
        let start = row * columns + index * BLOCK;
        let values = values[start..].first_chunk();
        Block::from_values(values.expect("열 수는 묶음 크기의 배수"), ADAPTER_BITS)
    };
    PackedMatrix::new(rows, columns, ADAPTER_BITS, block)
}

enum Weight {
    Packed(PackedMatrix),
    /// 양자화하지 않은 작은 행렬
    Dense {
        rows: usize,
        columns: usize,
        values: Vec<f32>,
    },
}

impl Gguf {
    pub fn open(path: &Path) -> Result<Self> {
        let file =
            File::open(path).with_context(|| format!("모델을 열 수 없음: {}", path.display()))?;
        // 저장 폴더의 모델 파일은 실행 중에 바뀌지 않으므로 메모리에 연결해도 안전함
        let file = unsafe { Mmap::map(&file)? };
        let content = Content::read(&mut Cursor::new(&file[..]))
            .with_context(|| format!("모델 형식을 읽을 수 없음: {}", path.display()))?;
        Ok(Self { file, content })
    }

    /// 모델 정보에 기록된 문자열 목록
    pub fn texts(&self, key: &str) -> Result<Vec<&str>> {
        let value = self
            .content
            .metadata
            .get(key)
            .ok_or_else(|| anyhow!("모델 정보 없음: {key}"))?;
        value
            .to_vec()?
            .iter()
            .map(|text| Ok(text.to_string()?.as_str()))
            .collect()
    }

    /// 이름이 `이름틀.0`, `이름틀.1`처럼 이어지는 층의 수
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
            .ok_or_else(|| anyhow!("가중치 항목 없음: {name}"))?;
        let bytes =
            info.shape.elem_count() / info.ggml_dtype.block_size() * info.ggml_dtype.type_size();
        let start = (self.content.tensor_data_offset + info.offset) as usize;
        let data = self
            .file
            .get(start..start + bytes)
            .ok_or_else(|| anyhow!("모델 파일이 잘림: {name}"))?;
        Ok((info, data))
    }

    /// 양자화하지 않은 값을 모두 읽는다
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
            other => bail!("양자화한 가중치: {name} {other:?}"),
        })
    }

    /// 행렬에서 지정한 행만 읽어 이어 붙인다
    pub fn rows(&self, name: &str, rows: &[u32]) -> Result<Vec<f32>> {
        let (info, data) = self.tensor(name)?;
        let (_, columns) = info.shape.dims2()?;
        let format =
            Format::of(info.ggml_dtype).ok_or_else(|| anyhow!("지원하지 않는 형식: {name}"))?;
        let stride = format.row_bytes(columns);
        let blocks = rows
            .iter()
            .flat_map(|&row| (0..columns / BLOCK).map(move |index| (row, index)));
        Ok(blocks
            .flat_map(|(row, index)| format.values(&data[row as usize * stride..][..stride], index))
            .collect())
    }

    /// `name.weight`와 `name.bias`(있을 때만)로 층을 만든다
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
    /// 층의 결과에 LoRA를 더한다
    pub fn with_adapter(mut self, adapter: Option<Adapter>) -> Self {
        self.adapter = adapter;
        self
    }

    /// 결과 한 행의 값 수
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

/// 모델 파일이 쓰는 양자화 형식
#[derive(Clone, Copy)]
enum Format {
    /// 값 32개마다 배율 하나
    Q4Simple,
    Q8Simple,
    /// 값 256개마다 6비트로 적은 배율 묶음 하나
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

    /// (한 번에 적힌 값의 수, 바이트 수)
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

    /// 한 행에서 `index`번째 값 32개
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
                // 64개씩 32바이트에 적혀 있고 앞쪽 32개가 아래 4비트
                let mut levels = [0; BLOCK];
                levels.copy_from_slice(&unit[16 + inner / 2 * BLOCK..][..BLOCK]);
                Block {
                    levels: levels.map(|byte| nibble(byte, inner % 2)),
                    scale: half_at(unit, 0) * scale as f32,
                    offset: -half_at(unit, 2) * minimum as f32,
                }
            }
            Format::Q5Grouped => {
                // 배율은 Q4_K와 같고 위 1비트 32바이트, 아래 4비트 128바이트가 이어진다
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

/// Q4_K와 Q5_K가 12바이트에 나눠 적은 (배율, 최솟값) 8쌍 가운데 하나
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

/// Q6_K의 값: 아래 4비트 128바이트, 위 2비트 64바이트, 값 16개마다 배율 하나, 전체 배율
fn six_bit_values(unit: &[u8], index: usize) -> [f32; BLOCK] {
    const HIGH_START: usize = SUPER_BLOCK / 2;
    const SCALES_START: usize = HIGH_START + SUPER_BLOCK / 4;
    const TOTAL_START: usize = SCALES_START + SUPER_BLOCK / 16;
    let total = half_at(unit, TOTAL_START);
    // 128개씩 묶여 있고 그 안에서 32개씩 네 줄이 같은 바이트를 나눠 쓴다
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

    /// 형식 정의에 따라 값을 하나씩 푼 결과와 비교한다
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

    /// 출력 열을 나눠 맡은 두 쌍의 결과를 32비트 행렬 곱과 비교한다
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
            // 같은 쌍을 절반씩 두 번 더하면 한 번 더한 결과와 같아야 한다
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
