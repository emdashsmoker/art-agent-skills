//! Reads PyTorch weight files (.pth, .bin). Supports both the zip format and the legacy format used before version 1.6.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

use anyhow::{Context, Result, bail};
use candle_core::pickle::{self, Object, Stack, TensorInfo};
use candle_core::{DType, Device, Tensor};

const ZIP_MAGIC: &[u8] = b"PK";
/// The legacy format starts with a pickle that holds a fixed magic number
const LEGACY_HEADER: [u8; 15] = [
    0x80, 0x02, 0x8a, 0x0a, 0x6c, 0xfc, 0x9c, 0x46, 0xf9, 0x20, 0x6a, 0xa8, 0x50, 0x19, 0x2e,
];

/// Information of one tensor and its contents arranged contiguously
struct Entry {
    info: TensorInfo,
    bytes: Vec<u8>,
}

/// Shape and values of the tensor under each name
pub type Tensors = HashMap<String, (Vec<usize>, Vec<f32>)>;

/// Reads only floating-point (f32) entries. `key` is the name of the top-level entry that holds the weights
pub fn read(path: &Path, key: Option<&str>) -> Result<Tensors> {
    let entries = read_entries(path, key)?
        .into_iter()
        .filter(|entry| entry.info.dtype == DType::F32);
    let param = |entry: Entry| {
        let data = entry
            .bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|value| f32::from_le_bytes(*value))
            .collect();
        (entry.info.name, (entry.info.layout.dims().to_vec(), data))
    };
    Ok(entries.map(param).collect())
}

/// The engine cannot read PyTorch tensors whose memory layout is not contiguous, so they are saved again contiguously
pub fn convert_to_safetensors(source: &Path, target: &Path) -> Result<()> {
    let mut tensors = HashMap::new();
    for Entry { info, bytes } in read_entries(source, None)? {
        let tensor = Tensor::from_raw_buffer(&bytes, info.dtype, info.layout.dims(), &Device::Cpu)?;
        tensors.insert(info.name, tensor);
    }
    let partial = target.with_extension("converting");
    candle_core::safetensors::save(&tensors, &partial)?;
    fs::rename(partial, target)?;
    Ok(())
}

fn read_entries(path: &Path, key: Option<&str>) -> Result<Vec<Entry>> {
    let mut file = BufReader::new(File::open(path)?);
    if file.fill_buf()?.starts_with(ZIP_MAGIC) {
        read_zip(path, key)
    } else {
        read_legacy(&mut file, key)
    }
}

fn read_zip(path: &Path, key: Option<&str>) -> Result<Vec<Entry>> {
    let mut archive = zip::ZipArchive::new(BufReader::new(File::open(path)?))?;
    let mut entries = Vec::new();
    for info in pickle::read_pth_tensor_info(path, false, key)? {
        let mut storage = Vec::new();
        archive.by_name(&info.path)?.read_to_end(&mut storage)?;
        entries.push(Entry {
            bytes: contiguous_bytes(&info, &storage)?,
            info,
        });
    }
    Ok(entries)
}

/// The legacy format holds a magic number, a version, system information, a tensor list, a list of storage numbers and the storage contents, in this order
fn read_legacy(file: &mut impl BufRead, key: Option<&str>) -> Result<Vec<Entry>> {
    let mut header = [0; LEGACY_HEADER.len()];
    file.read_exact(&mut header)?;
    if header != LEGACY_HEADER {
        bail!("not a PyTorch weight format");
    }
    let _version = read_object(file)?;
    let _system = read_object(file)?;
    let infos = tensor_infos(read_object(file)?, key)?;
    let Object::List(keys) = read_object(file)? else {
        bail!("cannot read the storage list")
    };
    let types: HashMap<&str, DType> = infos
        .iter()
        .map(|info| (storage_key(info), info.dtype))
        .collect();
    let mut storages = HashMap::new();
    for key in keys {
        let Ok(key) = key.unicode() else {
            bail!("cannot read a storage number")
        };
        let dtype = types
            .get(key.as_str())
            .context("the file contains an unused storage")?;
        let mut length = [0; 8];
        file.read_exact(&mut length)?;
        let mut storage = vec![0; u64::from_le_bytes(length) as usize * dtype.size_in_bytes()];
        file.read_exact(&mut storage)?;
        storages.insert(key, storage);
    }
    let entry = |info: TensorInfo| {
        let bytes = contiguous_bytes(
            &info,
            storages
                .get(storage_key(&info))
                .context("missing storage")?,
        )?;
        Ok(Entry { info, bytes })
    };
    infos.iter().cloned().map(entry).collect()
}

/// Gathers the elements of a tensor from its storage in row-major order
fn contiguous_bytes(info: &TensorInfo, storage: &[u8]) -> Result<Vec<u8>> {
    let size = info.dtype.size_in_bytes();
    let count = info.layout.shape().elem_count();
    let start = info.layout.start_offset();
    if info.layout.is_contiguous() {
        return Ok(storage
            .get(start..start + count * size)
            .context("storage is shorter than the tensor")?
            .to_vec());
    }
    let mut bytes = Vec::with_capacity(count * size);
    for index in 0..count {
        let position = start + stored_index(index, info.layout.dims(), info.layout.stride()) * size;
        bytes.extend_from_slice(
            storage
                .get(position..position + size)
                .context("storage is shorter than the tensor")?,
        );
    }
    Ok(bytes)
}

/// Position in the storage of element `index` in row-major order
fn stored_index(mut index: usize, dims: &[usize], strides: &[usize]) -> usize {
    let mut position = 0;
    for (dim, stride) in dims.iter().zip(strides).rev() {
        position += index % dim * stride;
        index /= dim;
    }
    position
}

fn read_object(file: &mut impl BufRead) -> Result<Object> {
    let mut stack = Stack::empty();
    stack.read_loop(file)?;
    Ok(stack.finalize()?)
}

fn tensor_infos(object: Object, key: Option<&str>) -> Result<Vec<TensorInfo>> {
    let mut entries = dictionary(object)?;
    if let Some(key) = key {
        let position = entries
            .iter()
            .position(|(name, _)| matches!(name, Object::Unicode(name) if name == key));
        entries = dictionary(
            entries
                .swap_remove(position.with_context(|| format!("missing entry: {key}"))?)
                .1,
        )?;
    }
    let mut infos = Vec::new();
    for (name, value) in entries {
        infos.extend(value.into_tensor_info(name, Path::new(""))?);
    }
    Ok(infos)
}

/// A dictionary is stored as a plain dict or as an OrderedDict with attributes attached
fn dictionary(object: Object) -> Result<Vec<(Object, Object)>> {
    match object {
        Object::Dict(entries) => Ok(entries),
        Object::Build { callable, .. } => dictionary(*callable),
        other => bail!("not a dictionary of weights: {other:?}"),
    }
}

/// The storage number is the last part of the path that candle builds
fn storage_key(info: &TensorInfo) -> &str {
    info.path.rsplit('/').next().unwrap_or(&info.path)
}

#[cfg(test)]
mod tests {
    use super::stored_index;

    #[test]
    fn channels_last_layout_is_reordered() {
        // (1, 2, 2, 2) layout with the channel last
        let positions: Vec<usize> = (0..8)
            .map(|i| stored_index(i, &[1, 2, 2, 2], &[8, 1, 4, 2]))
            .collect();
        assert_eq!(positions, [0, 2, 4, 6, 1, 3, 5, 7]);
    }
}
