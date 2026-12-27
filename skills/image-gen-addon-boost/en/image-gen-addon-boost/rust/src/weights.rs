//! Neural network weights looked up by name, and the layers that use them.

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

/// Unit in which 16-bit values are converted at once
const CONVERSION_CHUNK: usize = 1 << 16;

struct Stored {
    shape: Vec<usize>,
    values: Values,
}

/// For large models the file stays mapped in memory in 16 bits and is unpacked to 32 bits only when a layer is computed.
/// This halves memory use and removes the loading time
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

/// Weights converted to bfloat16. Every step computes the same layers again, so a converted result is kept under its layer name
#[derive(Default)]
struct Packed {
    kernels: Mutex<HashMap<String, Arc<Kernel>>>,
    columns: Mutex<HashMap<String, Arc<Columns>>>,
}

/// Takes the kept value if there is one, or makes it and keeps it
fn keep<T>(
    kept: &Mutex<HashMap<String, Arc<T>>>,
    name: &str,
    make: impl FnOnce() -> Result<T>,
) -> Result<Arc<T>> {
    if let Some(value) = kept.lock().expect("weight store").get(name) {
        return Ok(value.clone());
    }
    let value = Arc::new(make()?);
    let mut kept = kept.lock().expect("weight store");
    Ok(kept.entry(name.to_string()).or_insert(value).clone())
}

impl Weights {
    /// Reads a PyTorch .pth file. `key` is the name of the top-level entry that holds the weights
    pub fn load_pth(path: &Path, key: Option<&str>, strip_prefix: &str) -> Result<Self> {
        let tensors = pth::read(path, key)
            .with_context(|| format!("cannot read weights: {}", path.display()))?;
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

    /// Maps a safetensors file. Entries for which `rename` returns None are left out
    pub fn map_safetensors(path: &Path, rename: impl Fn(&str) -> Option<String>) -> Result<Self> {
        let file =
            File::open(path).with_context(|| format!("cannot open model: {}", path.display()))?;
        // The model files in the cache folder do not change during a run, so mapping them into memory is safe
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
            .ok_or_else(|| anyhow!("missing weight entry: {name}"))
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

    /// Replaces a value. It is kept in 16 bits to save memory
    pub fn replace(&mut self, name: &str, values: &[f32]) -> Result<()> {
        // A layer name is the weight name without the trailing ".weight"
        let layer = name.strip_suffix(".weight").unwrap_or(name);
        self.1
            .kernels
            .get_mut()
            .expect("weight store")
            .remove(layer);
        self.1
            .columns
            .get_mut()
            .expect("weight store")
            .remove(layer);
        let stored = self
            .0
            .get_mut(name)
            .with_context(|| format!("missing weight entry: {name}"))?;
        if stored.shape.iter().product::<usize>() != values.len() {
            bail!("weight size does not match: {name}");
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

    /// Computes a convolution with `name.weight` and `name.bias` (only when present)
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

    /// Convolution that preserves the size. The padding follows from the kernel size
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

    /// Applies a linear layer to a matrix with one row per token. Also accepts the weights of a convolution with a 1x1 kernel
    pub fn linear(&self, name: &str, rows: &[f32]) -> Result<Vec<f32>> {
        let shape = self.shape(&format!("{name}.weight"))?;
        let (output, input) = (shape[0], shape[1]);
        let count = rows.len() / input;
        let mut out = if amx::is_used(count, output, input) {
            // Weights are stored in (output, input) order, so they enter the right side of the product transposed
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

/// Reads values that stay in the format of the file as 32-bit values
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

/// Reads through a copy when the position in the file is not a multiple of 2
fn half_values(bytes: &[u8]) -> Cow<'_, [f16]> {
    // f16 is a 2-byte value for which every bit pattern is valid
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
