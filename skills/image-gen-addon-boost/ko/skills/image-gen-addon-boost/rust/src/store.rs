//! 내려받는 모든 파일의 목록, 저장 위치, 무결성 확인.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use ureq::tls::{RootCerts, TlsConfig};

use crate::progress;
use crate::pth;

/// 애드온 캐시 폴더를 바꾸는 환경변수
pub const HOME_VARIABLE: &str = "IMAGE_GEN_BOOST_HOME";
/// 사용자 폴더의 `.cache` 안에 두는 애드온 캐시 폴더의 이름
const HOME_FOLDER: &str = "image-gen-boost";
/// 변환한 파일을 두는 애드온 캐시 안의 폴더
const CONVERTED_FOLDER: &str = "converted";
/// 원본 스킬의 캐시 폴더를 바꾸는 환경변수와 사용자 폴더의 `.cache` 안에 두는 기본 폴더의 이름.
/// 모델 파일은 원본 스킬과 같은 자리에 두며 앞에 있는 스킬의 폴더에 먼저 내려받는다
const ORIGIN_CACHES: [(&str, &str); 2] = [
    ("IMAGE_GEN_HOME", "image-gen"),
    ("IMAGE_GEN_LITE_HOME", "image-gen-lite"),
];
/// 원본 스킬이 공용 Hugging Face 모델 폴더를 정할 때 읽는 환경변수
const HUB_VARIABLES: [&str; 2] = ["HF_HUB_CACHE", "HUGGINGFACE_HUB_CACHE"];
/// 원본 스킬의 캐시 폴더에서 파일 이름으로 찾을 때 내려가는 폴더 단계의 한도
const SEARCH_DEPTH: usize = 4;
/// 모델 파일이 없는 폴더. 파일이 많아 찾는 시간만 늘린다
const SKIPPED_FOLDERS: [&str; 3] = ["venv", "hf", "sdcpp"];
/// Hugging Face 주소에서 저장소 이름이 시작하는 자리
const HUB_PREFIX: &str = "https://huggingface.co/";
/// 여유 공간이 내려받을 크기에 이만큼을 더한 값보다 작으면 시작하지 않는다
const DISK_MARGIN: u64 = 300 * 1024 * 1024;
const BUFFER_SIZE: usize = 1 << 20;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(500);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);

/// 내려받을 파일 하나. 주소의 버전과 SHA-256을 고정해 같은 결과를 재현한다
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Asset {
    pub url: &'static str,
    /// Hugging Face 파일은 표시 이름과 변환한 파일의 상대 경로.
    /// 그 밖의 파일은 원본 스킬의 캐시 폴더 안의 상대 경로
    pub path: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

macro_rules! assets {
    ($($name:ident = $bytes:literal, $path:literal, $url:expr, $sha:literal;)*) => {
        $(pub const $name: Asset = Asset { url: $url, path: $path, bytes: $bytes, sha256: $sha };)*
    };
}

assets! {
    // 표준과 경량은 원본 스킬(image-gen, image-gen-lite)이 내려받는 파일과 같은 파일을 쓴다.
    // 원본 스킬이 이미 내려받았으면 그 파일을 그대로 쓰기 위해서다
    STANDARD_UNET = 3_438_167_536, "models/dreamshaper-8-lcm/unet/diffusion_pytorch_model.safetensors",
        "https://huggingface.co/Lykon/dreamshaper-8-lcm/resolve/4645d8bc6a8e6b106d21606d63e8460cdad4f1a6/unet/diffusion_pytorch_model.safetensors",
        "7cb0780cd0ee8d9ad2761f2b21c1c6c1a35ef9b620c49c1cd10b0abd1d96d476";
    STANDARD_VAE = 334_643_268, "models/dreamshaper-8-lcm/vae/diffusion_pytorch_model.safetensors",
        "https://huggingface.co/Lykon/dreamshaper-8-lcm/resolve/4645d8bc6a8e6b106d21606d63e8460cdad4f1a6/vae/diffusion_pytorch_model.safetensors",
        "a1a2d24a0b96eb5985b33938dc00f73c056cb219f7e1f4c61f67653208479033";
    STANDARD_TEXT = 492_265_168, "models/dreamshaper-8-lcm/text_encoder/model.safetensors",
        "https://huggingface.co/Lykon/dreamshaper-8-lcm/resolve/4645d8bc6a8e6b106d21606d63e8460cdad4f1a6/text_encoder/model.safetensors",
        "557fd4e4149790a7c409eccc24aab99825b85257b81eeb23c26b2521ed281b05";

    SDXS_UNET = 1_263_018_648, "models/sdxs/unet/diffusion_pytorch_model.safetensors",
        "https://huggingface.co/IDKiro/sdxs-512-dreamshaper/resolve/76f720262bb051da75666b22c902a78c8e16c763/unet/diffusion_pytorch_model.safetensors",
        "a9cb7932239b22d318f20d80c0062be5f06c9e96b620d3719db49b31f23927cf";
    // 작은 디코더(TAESD 구조)
    SDXS_VAE = 9_793_292, "models/sdxs/vae/diffusion_pytorch_model.safetensors",
        "https://huggingface.co/IDKiro/sdxs-512-dreamshaper/resolve/76f720262bb051da75666b22c902a78c8e16c763/vae/diffusion_pytorch_model.safetensors",
        "d7956d561b1efbd861ad9b03fd8f01510f9e87eddc07bdfd20837009433f6ee5";
    SDXS_TEXT = 492_265_168, "models/sdxs/text_encoder/model.safetensors",
        "https://huggingface.co/IDKiro/sdxs-512-dreamshaper/resolve/76f720262bb051da75666b22c902a78c8e16c763/text_encoder/model.safetensors",
        "5cd76eb3ed326974cfd66795384e890742dfdb5a80f5f4e4cb1547d51ec75d86";

    TINY_UNET = 646_923_637, "models/tiny-sd/unet/diffusion_pytorch_model.bin",
        "https://huggingface.co/segmind/tiny-sd/resolve/cad0bd7495fa6c4bcca01b19a723dc91627fe84f/unet/diffusion_pytorch_model.bin",
        "c9b63e57cb1479c946c73bf5484bc1a823dbe565158ea0ee40015a18844d9f29";
    TINY_VAE = 167_407_857, "models/tiny-sd/vae/diffusion_pytorch_model.bin",
        "https://huggingface.co/segmind/tiny-sd/resolve/cad0bd7495fa6c4bcca01b19a723dc91627fe84f/vae/diffusion_pytorch_model.bin",
        "279228e5296858f5d330db506ff6a51fdcad0d69f87634b5e9133406110af9bf";
    TINY_TEXT = 246_187_869, "models/tiny-sd/text_encoder/pytorch_model.bin",
        "https://huggingface.co/segmind/tiny-sd/resolve/cad0bd7495fa6c4bcca01b19a723dc91627fe84f/text_encoder/pytorch_model.bin",
        "f99d8915149c782551f7d14aae5ca0b6e76a6e94d30e5dc86a349b228fbf92ad";

    // 정밀과 고품질 프리셋은 같은 텍스트 인코더로 학습되어 파일을 함께 쓴다
    QWEN_Q4 = 2_497_281_312, "models/qwen3-4b/q4.gguf",
        "https://huggingface.co/unsloth/Qwen3-4B-GGUF/resolve/22c9fc8a8c7700b76a1789366280a6a5a1ad1120/Qwen3-4B-Q4_K_M.gguf",
        "f6f851777709861056efcdad3af01da38b31223a3ba26e61a4f8bf3a2195813a";
    QWEN_Q8 = 4_280_405_792, "models/qwen3-4b/q8.gguf",
        "https://huggingface.co/unsloth/Qwen3-4B-GGUF/resolve/22c9fc8a8c7700b76a1789366280a6a5a1ad1120/Qwen3-4B-Q8_0.gguf",
        "eed555233267a33c7e8ee31682762cc7751b3f6d224039086e0e846f05fffa5d";
    FLUX2_Q4 = 2_460_394_048, "models/flux2-klein-4b/q4.gguf",
        "https://huggingface.co/unsloth/FLUX.2-klein-4B-GGUF/resolve/0084d1df98e2e2137fe776d55170bc4792ec1d66/flux-2-klein-4b-Q4_0.gguf",
        "6b00d254ded73de7e40be79e0682dc8a5e9bd61e5eebe97199ed33615a52ba62";
    FLUX2_Q8 = 4_300_644_928, "models/flux2-klein-4b/q8.gguf",
        "https://huggingface.co/unsloth/FLUX.2-klein-4B-GGUF/resolve/0084d1df98e2e2137fe776d55170bc4792ec1d66/flux-2-klein-4b-Q8_0.gguf",
        "24a812e8f9b640e21c784164ea48571d8017ca22873696f4badeeabb006d509c";
    FLUX2_VAE = 168_120_878, "models/flux2-klein-4b/vae.safetensors",
        "https://huggingface.co/black-forest-labs/FLUX.2-klein-4B/resolve/e7b7dc27f91deacad38e78976d1f2b499d76a294/vae/diffusion_pytorch_model.safetensors",
        "ca70d2202afe6415bdbcb8793ba8cd99fd159cfe6192381504d6c4d3036e0f04";
    ZIMAGE_Q4 = 3_683_370_944, "models/z-image-turbo/q4.gguf",
        "https://huggingface.co/leejet/Z-Image-Turbo-GGUF/resolve/c61c0e422dc8b541b7548cf33a4ef8302b0f8085/z_image_turbo-Q4_0.gguf",
        "2bc57986874c84f7ec6d02d9d7070a53b0029954a0e38a6e1342eb91095572f5";
    ZIMAGE_Q8 = 6_577_440_704, "models/z-image-turbo/q8.gguf",
        "https://huggingface.co/leejet/Z-Image-Turbo-GGUF/resolve/c61c0e422dc8b541b7548cf33a4ef8302b0f8085/z_image_turbo-Q8_0.gguf",
        "df1c5baa86d1398c979495a6072dbcee79444fdb884a2445582ba0769c44e9a1";
    ZIMAGE_VAE = 167_666_902, "models/z-image-turbo/vae.safetensors",
        "https://huggingface.co/Tongyi-MAI/Z-Image-Turbo/resolve/f332072aa78be7aecdf3ee76d5c247082da564a6/vae/diffusion_pytorch_model.safetensors",
        "f5b59a26851551b67ae1fe58d32e76486e1e812def4696a4bea97f16604d40a3";

    MOSS_Q4 = 3_327_400_800, "models/moss-image/q4.gguf",
        "https://huggingface.co/leejet/MOSS-Image-SFT-GGUF/resolve/2df0cb525ccf55467c6f8a9ee52fa8310db23b34/MOSS-Image-SFT-Q4_0.gguf",
        "b59d2461fa431d670471f74ab54fd90a0bfb36799fd3ffbec1cf103568a883b8";
    MOSS_STEPS_LORA = 1_189_176_752, "models/moss-image/four-steps.safetensors",
        "https://huggingface.co/akhaliq/MOSS-Image-SFT-4-steps/resolve/2ded95c37a029360245926fe72e475e30039bbfb/lora.safetensors",
        "154c7f1455c3bf9925945c2f1ea2e4f09d0d0c67256081384a094b2b585f913f";
    MOSS_EDIT_LORA = 495_529_280, "models/moss-image/edit.safetensors",
        "https://huggingface.co/akhaliq/MOSS-Image-Edit-HQ/resolve/ee1493ba577437e70b88bc4499b85cc7aa4594ca/armV5-moss-edit-lora.safetensors",
        "5f17fd0a8e7ef3080601e5cd161b70288a635659a5f9afb6b27aaf3d1b895273";
    QWEN35_VISION = 921_705_024, "models/qwen3.5-9b/vision.gguf",
        "https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/resolve/3885219b6810b007914f3a7950a8d1b469d598a5/mmproj-BF16.gguf",
        "853698ce7aa6c7ba732478bad280240969ddf7b0fcbf93900046f63903a83383";
    QWEN35_Q4 = 5_680_522_464, "models/qwen3.5-9b/q4.gguf",
        "https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/resolve/3885219b6810b007914f3a7950a8d1b469d598a5/Qwen3.5-9B-Q4_K_M.gguf",
        "03b74727a860a56338e042c4420bb3f04b2fec5734175f4cb9fa853daf52b7e8";

    INPAINT_UNET = 1_719_154_104, "models/inpaint/unet/diffusion_pytorch_model.safetensors",
        "https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-inpainting/resolve/8a4288a76071f7280aedbdb3253bdb9e9d5d84bb/unet/diffusion_pytorch_model.fp16.safetensors",
        "24b788b4a777748377cc20364eea4ae113c8c42f4468c16bc8c02fdae5492af9";
    INPAINT_VAE = 167_335_342, "models/inpaint/vae/diffusion_pytorch_model.safetensors",
        "https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-inpainting/resolve/8a4288a76071f7280aedbdb3253bdb9e9d5d84bb/vae/diffusion_pytorch_model.fp16.safetensors",
        "4fbcf0ebe55a0984f5a5e00d8c4521d52359af7229bb4d81890039d2aa16dd7c";
    INPAINT_TEXT = 246_144_864, "models/inpaint/text_encoder/model.safetensors",
        "https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-inpainting/resolve/8a4288a76071f7280aedbdb3253bdb9e9d5d84bb/text_encoder/model.fp16.safetensors",
        "77795e2023adcf39bc29a884661950380bd093cf0750a966d473d1718dc9ef4e";
    LCM_LORA = 134_621_556, "models/lora/lcm-lora-sdv1-5.safetensors",
        "https://huggingface.co/latent-consistency/lcm-lora-sdv1-5/resolve/cf2fced511dbe7e26c8d1d397e728fbab875db4b/pytorch_lora_weights.safetensors",
        "8f90d840e075ff588a58e22c6586e2ae9a6f7922996ee6649a7f01072333afe4";

    GFPGAN = 348_632_874, "face/GFPGANv1.3.pth",
        "https://github.com/TencentARC/GFPGAN/releases/download/v1.3.0/GFPGANv1.3.pth",
        "c953a88f2727c85c3d9ae72e2bd4846bbaf59fe6972ad94130e23e7017524a70";
    FACE_DETECTOR = 109_497_761, "face/gfpgan/weights/detection_Resnet50_Final.pth",
        "https://github.com/xinntao/facexlib/releases/download/v0.1.0/detection_Resnet50_Final.pth",
        "6d1de9c2944f2ccddca5f5e010ea5ae64a39845a86311af6fdf30841b0a5a16d";
    FACE_PARSER = 85_331_193, "face/gfpgan/weights/parsing_parsenet.pth",
        "https://github.com/xinntao/facexlib/releases/download/v0.2.2/parsing_parsenet.pth",
        "3d558d8d0e42c20224f13cf5a29c79eba2d59913419f945545d8cf7b72920de2";

    UPSCALE_GENERAL = 4_885_111, "sr/realesr-general-x4v3.pth",
        "https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesr-general-x4v3.pth",
        "8dc7edb9ac80ccdc30c3a5dca6616509367f05fbc184ad95b731f05bece96292";
    UPSCALE_FLAT = 2_504_012, "sr/realesr-animevideov3.pth",
        "https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesr-animevideov3.pth",
        "b8a8376811077954d82ca3fcf476f1ac3da3e8a68a4f4d71363008000a18b75d";
}

/// 애드온 캐시 폴더. 변환한 파일을 둔다. 모델 파일은 원본 스킬의 캐시에 둔다
pub fn root() -> Result<PathBuf> {
    if let Some(custom) = variable(HOME_VARIABLE) {
        return std::path::absolute(custom).context("저장 폴더 경로가 올바르지 않음");
    }
    let home = std::env::home_dir().context("사용자 폴더를 찾을 수 없음")?;
    Ok(home.join(".cache").join(HOME_FOLDER))
}

fn variable(name: &str) -> Option<std::ffi::OsString> {
    std::env::var_os(name).filter(|value| !value.is_empty())
}

/// 원본 스킬 하나의 캐시 폴더와 Hugging Face 모델 폴더
struct Origin {
    root: PathBuf,
    hub: PathBuf,
}

/// 준비된 원본 스킬의 폴더. 하나도 없으면 첫 원본 스킬의 기본 폴더를 돌려준다.
/// 모델 폴더는 원본 스킬과 같은 규칙으로 정한다.
/// 캐시 폴더 변수가 없고 공용 폴더 변수가 있으면 공용 폴더, 그 밖에는 캐시 폴더 안의 hf/hub
fn origins() -> Result<Vec<Origin>> {
    let shared = HUB_VARIABLES
        .iter()
        .find_map(|name| variable(name))
        .map(PathBuf::from)
        .or_else(|| variable("HF_HOME").map(|home| PathBuf::from(home).join("hub")));
    let home = std::env::home_dir();
    let all = ORIGIN_CACHES.iter().filter_map(|(custom, name)| {
        let custom = variable(custom).map(PathBuf::from);
        let hub = shared.clone().filter(|_| custom.is_none());
        let root = custom.or_else(|| home.as_ref().map(|home| home.join(".cache").join(name)))?;
        Some(Origin {
            hub: hub.unwrap_or_else(|| root.join("hf").join("hub")),
            root,
        })
    });
    let (ready, absent): (Vec<Origin>, Vec<Origin>) = all.partition(|origin| origin.root.is_dir());
    if !ready.is_empty() {
        return Ok(ready);
    }
    let first = absent
        .into_iter()
        .next()
        .context("사용자 폴더를 찾을 수 없음")?;
    Ok(vec![first])
}

/// 모델을 내려받는 Hugging Face 모델 폴더
pub fn model_folder() -> Result<PathBuf> {
    let first = origins()?
        .into_iter()
        .next()
        .context("모델 폴더를 정할 수 없음")?;
    Ok(first.hub)
}

/// Hugging Face 주소를 모델 폴더 안의 저장소 폴더 이름, 고정한 버전, 저장소 안의 경로로 나눈다
fn hub_location(asset: &Asset) -> Option<(String, &'static str, &'static str)> {
    let mut parts = asset.url.strip_prefix(HUB_PREFIX)?.splitn(5, '/');
    let repository = format!("models--{}--{}", parts.next()?, parts.next()?);
    parts.next().filter(|marker| *marker == "resolve")?;
    Some((repository, parts.next()?, parts.next()?))
}

/// 원본 스킬이 파일을 두는 자리. 첫 자리에 내려받는다.
/// Hugging Face 파일은 준비된 원본 스킬마다 하나이며 huggingface_hub이 고정한 버전의 파일을 찾는 자리(snapshots/버전/경로)다.
/// 그 밖의 파일은 첫 원본 스킬의 캐시 폴더 안의 한 자리다
fn places(asset: &Asset) -> Result<Vec<PathBuf>> {
    let origins = origins()?;
    let mut places: Vec<PathBuf> = Vec::new();
    for origin in &origins {
        let place = match hub_location(asset) {
            Some((repository, revision, relative)) => origin
                .hub
                .join(repository)
                .join("snapshots")
                .join(revision)
                .join(relative),
            None => origin.root.join(asset.path),
        };
        if !places.contains(&place) {
            places.push(place);
        }
        if hub_location(asset).is_none() {
            break;
        }
    }
    Ok(places)
}

/// 폴더 아래에서 이름이 같은 파일을 찾는다
fn find_named(folder: &Path, name: &str, depth: usize) -> Option<PathBuf> {
    let direct = folder.join(name);
    if direct.is_file() {
        return Some(direct);
    }
    if depth == 0 {
        return None;
    }
    fs::read_dir(folder)
        .ok()?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.is_dir()
                && path
                    .file_name()
                    .is_some_and(|name| !SKIPPED_FOLDERS.iter().any(|skipped| name == *skipped))
        })
        .find_map(|path| find_named(&path, name, depth - 1))
}

/// 이미 있는 파일을 찾는다. 원본 스킬이 내려받은 파일과 이 프로그램이 내려받은 파일을 구분하지 않는다
fn existing(asset: &Asset, places: &[PathBuf]) -> Result<Option<PathBuf>> {
    let origins = origins()?;
    let mut candidates = places.to_vec();
    match hub_location(asset) {
        // huggingface_hub이 내려받은 파일은 SHA-256 이름으로도 놓인다
        Some((repository, ..)) => candidates.extend(origins.iter().map(|origin| {
            origin
                .hub
                .join(&repository)
                .join("blobs")
                .join(asset.sha256)
        })),
        None => {
            let name = asset.url.rsplit('/').next().unwrap_or_default();
            candidates.extend(
                origins
                    .iter()
                    .filter_map(|origin| find_named(&origin.root, name, SEARCH_DEPTH)),
            );
        }
    }
    Ok(candidates
        .iter()
        // 모델 폴더의 파일이 공용 폴더를 가리키는 링크일 수 있어 실제 파일의 경로로 바꾼다
        .filter_map(|path| fs::canonicalize(path).ok())
        .find(|file| {
            file.metadata()
                .is_ok_and(|meta| meta.is_file() && meta.len() == asset.bytes)
        }))
}

/// 파일이 없으면 원본 스킬의 캐시에 내려받고 무결성을 확인한 뒤 경로를 돌려준다
pub fn fetch(asset: &Asset) -> Result<PathBuf> {
    let places = places(asset)?;
    if let Some(found) = existing(asset, &places)? {
        return Ok(found);
    }
    let path = places.first().context("저장 위치를 정할 수 없음")?;
    let folder = path.parent().context("저장 경로에 상위 폴더가 없음")?;
    fs::create_dir_all(folder)
        .with_context(|| format!("폴더를 만들 수 없음: {}", folder.display()))?;
    let mut partial = path.clone().into_os_string();
    partial.push(".part");
    let partial = PathBuf::from(partial);
    ensure_disk_space(
        folder,
        asset,
        partial.metadata().map_or(0, |meta| meta.len()),
    )?;
    download(asset, &partial)?;
    if sha256_of(&partial)? != asset.sha256 {
        fs::remove_file(&partial)?;
        bail!(
            "내려받은 파일이 손상되어 삭제함. 다시 실행 필요: {}",
            asset.path
        );
    }
    // 완성된 파일만 최종 이름을 가지므로 중단된 내려받기를 정상 파일로 오인하지 않음
    fs::rename(&partial, path)?;
    // 준비된 다른 원본 스킬도 같은 파일을 쓰도록 하드 링크를 놓는다.
    // 디스크가 달라 하드 링크를 만들 수 없으면 건너뛴다. 복사는 디스크 공간을 한 번 더 쓰기 때문이다
    for other in places.iter().skip(1).filter(|other| !other.exists()) {
        if let Some(folder) = other.parent() {
            let _ = fs::create_dir_all(folder).and_then(|()| fs::hard_link(path, other));
        }
    }
    Ok(path.clone())
}

fn ensure_disk_space(folder: &Path, asset: &Asset, received: u64) -> Result<()> {
    let free = fs4::available_space(folder)?;
    let needed = asset.bytes.saturating_sub(received) + DISK_MARGIN;
    if free < needed {
        bail!(
            "디스크 여유 공간 부족: {} 필요, {} 남음",
            human_size(needed),
            human_size(free)
        );
    }
    Ok(())
}

/// 중단된 지점부터 이어 받는다
fn download(asset: &Asset, partial: &Path) -> Result<()> {
    let mut received = partial.metadata().map_or(0, |meta| meta.len());
    if received >= asset.bytes {
        return Ok(());
    }
    // 회사망처럼 별도 인증서를 쓰는 환경을 위해 운영체제의 인증서 저장소를 사용함
    let tls = TlsConfig::builder()
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .build()
        .into();
    let mut response = agent
        .get(asset.url)
        .header("Range", format!("bytes={received}-"))
        .call()
        .with_context(|| format!("내려받기 실패: {}", asset.url))?;
    // 서버가 이어받기를 지원하지 않으면 처음부터 다시 받음
    if response.status() != 206 {
        received = 0;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(received > 0)
        .truncate(received == 0)
        .open(partial)?;
    let mut progress = Progress::new(asset, received);
    let mut reader = response.body_mut().as_reader();
    let mut buffer = vec![0; BUFFER_SIZE];
    loop {
        let count = reader
            .read(&mut buffer)
            .context("내려받기가 중단됨. 다시 실행하면 이어서 받음")?;
        if count == 0 {
            break;
        }
        file.write_all(&buffer[..count])?;
        progress.advance(count as u64);
    }
    progress.finish();
    if progress.received < asset.bytes {
        bail!(
            "내려받기가 중단됨. 다시 실행하면 이어서 받음: {}",
            asset.path
        );
    }
    Ok(())
}

struct Progress<'a> {
    asset: &'a Asset,
    received: u64,
    started: Instant,
    session: u64,
    shown: Instant,
}

impl<'a> Progress<'a> {
    fn new(asset: &'a Asset, received: u64) -> Self {
        eprintln!("내려받기: {} ({})", asset.path, human_size(asset.bytes));
        Self {
            asset,
            received,
            started: Instant::now(),
            session: 0,
            shown: Instant::now(),
        }
    }

    fn advance(&mut self, count: u64) {
        self.received += count;
        self.session += count;
        if self.shown.elapsed() >= PROGRESS_INTERVAL {
            self.shown = Instant::now();
            let speed = self.session as f64 / self.started.elapsed().as_secs_f64();
            progress::show(progress::Progress::Download {
                received: self.received,
                total: self.asset.bytes,
                speed: speed as u64,
            });
        }
    }

    fn finish(&self) {
        progress::show(progress::Progress::Finished);
    }
}

fn sha256_of(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
    let mut digest = Sha256::new();
    let mut buffer = vec![0; BUFFER_SIZE];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
    }
    Ok(digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

pub fn human_size(bytes: u64) -> String {
    const MEGABYTE: f64 = 1e6;
    let megabytes = bytes as f64 / MEGABYTE;
    if megabytes >= 1000.0 {
        format!("{:.1}GB", megabytes / 1000.0)
    } else {
        format!("{megabytes:.1}MB")
    }
}

/// 신경망이 읽는 파일의 상대 경로. PyTorch 형식(.bin)은 safetensors로 바꾼 파일을 쓴다
fn converted_path(asset: &Asset) -> String {
    asset
        .path
        .replace("/pytorch_model.bin", "/model.safetensors")
        .replace(".bin", ".safetensors")
}

/// 파일을 준비하고 신경망이 읽을 경로를 돌려준다.
/// PyTorch 형식 파일은 한 번 변환해 애드온 캐시에 두고 원본 스킬의 파일은 그대로 둔다
pub fn fetch_converted(asset: &Asset) -> Result<PathBuf> {
    let relative = converted_path(asset);
    if relative == asset.path {
        return fetch(asset);
    }
    let converted = root()?.join(CONVERTED_FOLDER).join(relative);
    if converted.is_file() {
        return Ok(converted);
    }
    let source = fetch(asset)?;
    let folder = converted.parent().context("저장 경로에 상위 폴더가 없음")?;
    fs::create_dir_all(folder)
        .with_context(|| format!("폴더를 만들 수 없음: {}", folder.display()))?;
    pth::convert_to_safetensors(&source, &converted)
        .with_context(|| format!("모델을 변환할 수 없음: {}", source.display()))?;
    Ok(converted)
}
