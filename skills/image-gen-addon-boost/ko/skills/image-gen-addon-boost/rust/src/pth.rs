//! PyTorch 가중치 파일(.pth, .bin) 읽기. 압축 형식과 1.6 이전 버전의 옛 형식을 모두 지원한다.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

use anyhow::{Context, Result, bail};
use candle_core::pickle::{self, Object, Stack, TensorInfo};
use candle_core::{DType, Device, Tensor};

const ZIP_MAGIC: &[u8] = b"PK";
/// 옛 형식은 고정된 식별 번호를 담은 피클로 시작한다
const LEGACY_HEADER: [u8; 15] = [
    0x80, 0x02, 0x8a, 0x0a, 0x6c, 0xfc, 0x9c, 0x46, 0xf9, 0x20, 0x6a, 0xa8, 0x50, 0x19, 0x2e,
];

/// 텐서 하나의 정보와 연속 배치로 정리한 내용
struct Entry {
    info: TensorInfo,
    bytes: Vec<u8>,
}

/// 이름마다 텐서의 모양과 값
pub type Tensors = HashMap<String, (Vec<usize>, Vec<f32>)>;

/// 실수(f32) 항목만 읽는다. `key`는 가중치가 담긴 최상위 항목 이름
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

/// 엔진은 메모리 배치가 연속적이지 않은 PyTorch 텐서를 읽지 못하므로 연속 배치로 다시 저장한다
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

/// 옛 형식은 식별 번호, 버전, 시스템 정보, 텐서 목록, 저장소 번호 목록, 저장소 내용이 차례로 이어진다
fn read_legacy(file: &mut impl BufRead, key: Option<&str>) -> Result<Vec<Entry>> {
    let mut header = [0; LEGACY_HEADER.len()];
    file.read_exact(&mut header)?;
    if header != LEGACY_HEADER {
        bail!("PyTorch 가중치 형식이 아님");
    }
    let _version = read_object(file)?;
    let _system = read_object(file)?;
    let infos = tensor_infos(read_object(file)?, key)?;
    let Object::List(keys) = read_object(file)? else {
        bail!("저장소 목록을 읽을 수 없음")
    };
    let types: HashMap<&str, DType> = infos
        .iter()
        .map(|info| (storage_key(info), info.dtype))
        .collect();
    let mut storages = HashMap::new();
    for key in keys {
        let Ok(key) = key.unicode() else {
            bail!("저장소 번호를 읽을 수 없음")
        };
        let dtype = types
            .get(key.as_str())
            .context("쓰이지 않는 저장소가 섞여 있음")?;
        let mut length = [0; 8];
        file.read_exact(&mut length)?;
        let mut storage = vec![0; u64::from_le_bytes(length) as usize * dtype.size_in_bytes()];
        file.read_exact(&mut storage)?;
        storages.insert(key, storage);
    }
    let entry = |info: TensorInfo| {
        let bytes = contiguous_bytes(
            &info,
            storages.get(storage_key(&info)).context("저장소가 없음")?,
        )?;
        Ok(Entry { info, bytes })
    };
    infos.iter().cloned().map(entry).collect()
}

/// 저장소에서 텐서의 원소를 행 우선 순서로 모은다
fn contiguous_bytes(info: &TensorInfo, storage: &[u8]) -> Result<Vec<u8>> {
    let size = info.dtype.size_in_bytes();
    let count = info.layout.shape().elem_count();
    let start = info.layout.start_offset();
    if info.layout.is_contiguous() {
        return Ok(storage
            .get(start..start + count * size)
            .context("저장소가 텐서보다 짧음")?
            .to_vec());
    }
    let mut bytes = Vec::with_capacity(count * size);
    for index in 0..count {
        let position = start + stored_index(index, info.layout.dims(), info.layout.stride()) * size;
        bytes.extend_from_slice(
            storage
                .get(position..position + size)
                .context("저장소가 텐서보다 짧음")?,
        );
    }
    Ok(bytes)
}

/// 행 우선 순서의 `index`번째 원소가 저장소에서 놓인 위치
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
                .swap_remove(position.with_context(|| format!("항목 없음: {key}"))?)
                .1,
        )?;
    }
    let mut infos = Vec::new();
    for (name, value) in entries {
        infos.extend(value.into_tensor_info(name, Path::new(""))?);
    }
    Ok(infos)
}

/// 사전은 일반 dict이거나 속성이 덧붙은 OrderedDict로 저장된다
fn dictionary(object: Object) -> Result<Vec<(Object, Object)>> {
    match object {
        Object::Dict(entries) => Ok(entries),
        Object::Build { callable, .. } => dictionary(*callable),
        other => bail!("가중치 사전이 아님: {other:?}"),
    }
}

/// 저장소 번호는 candle이 만든 경로의 마지막 부분
fn storage_key(info: &TensorInfo) -> &str {
    info.path.rsplit('/').next().unwrap_or(&info.path)
}

#[cfg(test)]
mod tests {
    use super::stored_index;

    #[test]
    fn channels_last_layout_is_reordered() {
        // 채널이 마지막에 오는 (1, 2, 2, 2) 배치
        let positions: Vec<usize> = (0..8)
            .map(|i| stored_index(i, &[1, 2, 2, 2], &[8, 1, 4, 2]))
            .collect();
        assert_eq!(positions, [0, 2, 4, 6, 1, 3, 5, 7]);
    }
}
