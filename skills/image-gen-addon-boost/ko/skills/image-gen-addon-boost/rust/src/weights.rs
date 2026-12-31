//! 이름으로 찾는 신경망 가중치와 가중치를 쓰는 층.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fs::File;
use std::ops::Range;
use std::path::Path;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, anyhow, bail};
use half::slice::HalfFloatSliceExt;
use half::{bf16, f16};
use memmap2::Mmap;
use rayon::prelude::*;
use safetensors::{Dtype, SafeTensors};

use crate::amx::{self, Columns, Kernel, Rows};
use crate::nn::{Map, Matrix, Padding, Param, conv2d, matmul};
use crate::{pth, simd};

/// 16비트 값을 한 번에 변환하는 단위
const CONVERSION_CHUNK: usize = 1 << 16;

struct Stored {
    shape: Vec<usize>,
    values: Values,
}

/// 큰 모델은 파일을 16비트 그대로 메모리에 연결해 두고 층을 계산할 때만 32비트로 푼다.
/// 메모리 사용량이 절반으로 줄고 불러오는 시간이 없어진다
enum Values {
    Single(Vec<f32>),
    Half(Vec<f16>),
    Mapped {
        file: Arc<Mmap>,
        range: Range<usize>,
        kind: Dtype,
    },
}

pub struct Weights(HashMap<String, Stored>, Packed);

/// bfloat16으로 옮겨 둔 가중치. 스텝마다 같은 층을 다시 계산하므로 한 번 옮긴 결과를 층 이름으로 보관한다
#[derive(Default)]
struct Packed {
    kernels: Mutex<HashMap<String, Arc<Kernel>>>,
    columns: Mutex<HashMap<String, Arc<Columns>>>,
}

/// 보관한 값이 있으면 꺼내고 없으면 만들어 보관한다
fn keep<T>(
    kept: &Mutex<HashMap<String, Arc<T>>>,
    name: &str,
    make: impl FnOnce() -> Result<T>,
) -> Result<Arc<T>> {
    if let Some(value) = kept.lock().expect("가중치 보관함").get(name) {
        return Ok(value.clone());
    }
    let value = Arc::new(make()?);
    let mut kept = kept.lock().expect("가중치 보관함");
    Ok(kept.entry(name.to_string()).or_insert(value).clone())
}

impl Weights {
    /// PyTorch .pth 파일을 읽는다. `key`는 가중치가 담긴 최상위 항목 이름
    pub fn load_pth(path: &Path, key: Option<&str>, strip_prefix: &str) -> Result<Self> {
        let tensors = pth::read(path, key)
            .with_context(|| format!("가중치를 읽을 수 없음: {}", path.display()))?;
        let entry = |(name, (shape, data)): (String, (Vec<usize>, Vec<f32>))| {
            let name = name
                .strip_prefix(strip_prefix)
                .map(str::to_string)
                .unwrap_or(name);
            (
                name,
                Stored {
                    shape,
                    values: Values::Single(data),
                },
            )
        };
        Ok(Self(
            tensors.into_iter().map(entry).collect(),
            Packed::default(),
        ))
    }

    /// safetensors 파일을 연결한다. `rename`이 None을 돌려준 항목은 제외한다
    pub fn map_safetensors(path: &Path, rename: impl Fn(&str) -> Option<String>) -> Result<Self> {
        let file =
            File::open(path).with_context(|| format!("모델을 열 수 없음: {}", path.display()))?;
        // 저장 폴더의 모델 파일은 실행 중에 바뀌지 않으므로 메모리에 연결해도 안전함
        let file = Arc::new(unsafe { Mmap::map(&file)? });
        let (header, metadata) = SafeTensors::read_metadata(&file)?;
        let data_start = size_of::<u64>() + header;
        let mut entries = HashMap::new();
        for (name, info) in metadata.tensors() {
            if !matches!(info.dtype, Dtype::F32 | Dtype::F16 | Dtype::BF16) {
                continue;
            }
            if let Some(name) = rename(&name) {
                let range = data_start + info.data_offsets.0..data_start + info.data_offsets.1;
                let values = Values::Mapped {
                    file: file.clone(),
                    range,
                    kind: info.dtype,
                };
                entries.insert(
                    name,
                    Stored {
                        shape: info.shape.clone(),
                        values,
                    },
                );
            }
        }
        Ok(Self(entries, Packed::default()))
    }

    pub fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.0.keys()
    }

    fn stored(&self, name: &str) -> Result<&Stored> {
        self.0
            .get(name)
            .ok_or_else(|| anyhow!("가중치 항목 없음: {name}"))
    }

    pub fn shape(&self, name: &str) -> Result<&[usize]> {
        Ok(&self.stored(name)?.shape)
    }

    pub fn get(&self, name: &str) -> Result<Param<'_>> {
        let stored = self.stored(name)?;
        let data = match &stored.values {
            Values::Single(values) => Cow::Borrowed(values.as_slice()),
            Values::Half(values) => Cow::Owned(widen(values)),
            Values::Mapped { file, range, kind } => {
                Cow::Owned(read_floats(&file[range.clone()], *kind))
            }
        };
        Ok(Param {
            shape: stored.shape.clone(),
            data,
        })
    }

    /// 값을 바꾼다. 메모리를 아끼려고 16비트로 보관한다
    pub fn replace(&mut self, name: &str, values: &[f32]) -> Result<()> {
        // 층 이름은 가중치 이름에서 끝의 ".weight"를 뺀 것
        let layer = name.strip_suffix(".weight").unwrap_or(name);
        self.1
            .kernels
            .get_mut()
            .expect("가중치 보관함")
            .remove(layer);
        self.1
            .columns
            .get_mut()
            .expect("가중치 보관함")
            .remove(layer);
        let stored = self
            .0
            .get_mut(name)
            .with_context(|| format!("가중치 항목 없음: {name}"))?;
        if stored.shape.iter().product::<usize>() != values.len() {
            bail!("가중치 크기 불일치: {name}");
        }
        let mut half = vec![f16::ZERO; values.len()];
        half.par_chunks_mut(CONVERSION_CHUNK)
            .zip(values.par_chunks(CONVERSION_CHUNK))
            .for_each(|(target, source)| target.convert_from_f32_slice(source));
        stored.values = Values::Half(half);
        Ok(())
    }

    fn optional(&self, name: &str) -> Result<Option<Param<'_>>> {
        if self.has(name) {
            self.get(name).map(Some)
        } else {
            Ok(None)
        }
    }

    /// `name.weight`와 `name.bias`(있을 때만)로 합성곱을 계산한다
    pub fn conv(&self, name: &str, x: &Map, stride: usize, padding: Padding) -> Result<Map> {
        let bias = self.optional(&format!("{name}.bias"))?;
        let pad = match padding {
            Padding::Zero(pad) => Some((pad, pad)),
            Padding::ZeroRightBottom(pad) => Some((0, pad)),
            Padding::Reflect(_) => None,
        };
        if let (true, Some(pad)) = (amx::is_active(), pad) {
            let kernel = keep(&self.1.kernels, name, || {
                let weight = self.get(&format!("{name}.weight"))?;
                Ok(unsafe { Kernel::pack(&weight.data, &weight.shape) })
            })?;
            let bias = bias.as_ref().map(|param| &*param.data);
            return Ok(unsafe { amx::convolve(x, &kernel, bias, stride, pad) });
        }
        let weight = self.get(&format!("{name}.weight"))?;
        Ok(conv2d(
            x,
            &weight.shape,
            &weight.data,
            bias.as_ref().map(|param| &*param.data),
            stride,
            padding,
        ))
    }

    /// 크기를 유지하는 합성곱. 채움 크기는 커널 크기에서 정해짐
    pub fn conv_same(&self, name: &str, x: &Map) -> Result<Map> {
        let kernel = self.shape(&format!("{name}.weight"))?[2];
        self.conv(name, x, 1, Padding::Zero(kernel / 2))
    }

    pub fn batch_norm(&self, name: &str, x: &mut Map) -> Result<()> {
        const EPS: f32 = 1e-5;
        let part = |suffix: &str| {
            self.get(&format!("{name}.{suffix}"))
                .map(|param| param.data)
        };
        let (weight, bias) = (part("weight")?, part("bias")?);
        let (mean, var) = (part("running_mean")?, part("running_var")?);
        x.for_each_channel(|c, plane| {
            let scale = weight[c] / (var[c] + EPS).sqrt();
            simd::scale_shift(plane, scale, bias[c] - mean[c] * scale);
        });
        Ok(())
    }

    pub fn group_norm(&self, name: &str, x: &mut Map, eps: f64) -> Result<()> {
        const GROUPS: usize = 32;
        let weight = self.get(&format!("{name}.weight"))?.data;
        let bias = self.get(&format!("{name}.bias"))?.data;
        let (per_group, plane_len) = (x.c / GROUPS, x.h * x.w);
        x.data
            .par_chunks_mut(per_group * plane_len)
            .enumerate()
            .for_each(|(group, values)| {
                let (mean, var) = simd::mean_variance(values);
                let inverse = 1.0 / (var + eps).sqrt();
                for (offset, plane) in values.chunks_mut(plane_len).enumerate() {
                    let c = group * per_group + offset;
                    let scale = (inverse * weight[c] as f64) as f32;
                    simd::scale_shift(plane, scale, bias[c] - mean as f32 * scale);
                }
            });
        Ok(())
    }

    /// 토큰마다 한 행인 행렬에 선형층을 적용한다. 커널이 1x1인 합성곱 가중치도 받는다
    pub fn linear(&self, name: &str, rows: &[f32]) -> Result<Vec<f32>> {
        let shape = self.shape(&format!("{name}.weight"))?;
        let (output, input) = (shape[0], shape[1]);
        let count = rows.len() / input;
        let mut out = if amx::is_used(count, output, input) {
            // 가중치는 (출력, 입력) 순서로 저장되어 있어 곱의 오른쪽에 전치로 들어간다
            let weight = keep(&self.1.columns, name, || {
                let weight = self.get(&format!("{name}.weight"))?;
                let transposed = Matrix::columns(&weight.data, input);
                Ok(unsafe { Columns::pack(transposed, input, output, true) })
            })?;
            let mut out = vec![0.0f32; count * output];
            unsafe {
                let rows = Rows::pack(Matrix::rows(rows, input), count, input, true);
                amx::product(&rows, &weight, Matrix::target(&mut out, output), 1.0, true);
            }
            out
        } else {
            let weight = self.get(&format!("{name}.weight"))?;
            matmul(
                rows,
                (count, input),
                false,
                &weight.data,
                (output, input),
                true,
            )
        };
        if let Some(bias) = self.optional(&format!("{name}.bias"))? {
            out.par_chunks_mut(output)
                .for_each(|row| row.iter_mut().zip(&*bias.data).for_each(|(v, b)| *v += b));
        }
        Ok(out)
    }

    pub fn layer_norm(&self, name: &str, rows: &[f32]) -> Result<Vec<f32>> {
        const EPS: f64 = 1e-5;
        let weight = self.get(&format!("{name}.weight"))?.data;
        let bias = self.get(&format!("{name}.bias"))?.data;
        let mut out = rows.to_vec();
        out.par_chunks_mut(weight.len()).for_each(|row| {
            let (mean, var) = simd::mean_variance(row);
            let inverse = 1.0 / (var + EPS).sqrt();
            simd::scale_shift(row, inverse as f32, (-mean * inverse) as f32);
            row.iter_mut()
                .zip(weight.iter().zip(&*bias))
                .for_each(|(v, (w, b))| *v = *v * w + b);
        });
        Ok(out)
    }
}

/// 파일에 적힌 형식 그대로인 값을 32비트로 읽는다
fn read_floats(bytes: &[u8], kind: Dtype) -> Vec<f32> {
    match kind {
        Dtype::F16 => widen(&half_values(bytes)),
        Dtype::BF16 => {
            let pairs = bytes.as_chunks::<2>().0;
            pairs
                .par_iter()
                .map(|pair| bf16::from_le_bytes(*pair).to_f32())
                .collect()
        }
        _ => bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|value| f32::from_le_bytes(*value))
            .collect(),
    }
}

/// 파일 안의 위치가 2의 배수가 아니면 복사해서 읽는다
fn half_values(bytes: &[u8]) -> Cow<'_, [f16]> {
    // f16은 모든 비트 조합이 유효한 2바이트 값
    match unsafe { bytes.align_to::<f16>() } {
        ([], values, []) => Cow::Borrowed(values),
        _ => Cow::Owned(
            bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|value| f16::from_le_bytes(*value))
                .collect(),
        ),
    }
}

fn widen(values: &[f16]) -> Vec<f32> {
    let mut out = vec![0.0; values.len()];
    out.par_chunks_mut(CONVERSION_CHUNK)
        .zip(values.par_chunks(CONVERSION_CHUNK))
        .for_each(|(target, source)| source.convert_to_f32_slice(target));
    out
}
