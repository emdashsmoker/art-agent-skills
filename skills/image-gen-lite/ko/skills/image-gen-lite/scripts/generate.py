"""image-gen-lite: local text-to-image in one script, raw model output.

WHY: the skill promises the model's own result with no repair pass, so the script does
     exactly one job per image: load the preset, render, fit the requested size, save, check.
HOW: SD 1.5 family presets run through diffusers. The engine presets (FLUX.2 [klein] 4B, Z-Image Turbo, and
     MOSS-Image) run quantized files through a pinned stable-diffusion.cpp binary (one
     prebuilt archive per supported platform) and share the engine and the run code.
     Both backends yield plain PIL images, so size fitting, saving and checks are shared. Both run on
     the CPU, and a supported GPU speeds them up. --device cpu keeps the run on the CPU.
     --gen-setting picks the tuned values that shorten CPU time (optimized), the model publisher's
     default steps with 8-bit files (default), or custom values given with --steps, --guidance,
     --dtype, --quant, --mmap, --text-encoder, and --step-lora on top of the default setting (custom). --check measures this machine and
     prints the setting and the generation resolution recommended for each preset without generating.
     --resolution picks the tuned size (optimized), the training resolution of the model (default), or the size
     given with --resolution-size (custom). The SD 1.5 family generates square images because it was trained on
     square crops; the engine presets generate at the ratio of --width/--height because they were trained on
     several ratios. A different --width/--height is met by cropping to that ratio and resizing, which adds no detail.
     --image gives an input image and --task what to do with it. Precise and Graphic read it as a reference, Standard and
     High quality start from it at a strength, and every result keeps the ratio of the input image.
     --layout gives Graphic a draft with a box for each text and object in place of a prompt (layout_prompt.py).
     text_overlay.py replaces the text of a finished image.
"""
import argparse
import hashlib
import json
import math
import os
import platform
import re
import shutil
import subprocess
import sys
import time
import urllib.request
import zipfile
from contextlib import contextmanager
from pathlib import Path

# WHY: one root for every download, overridable for shared machines
CACHE_ROOT = Path(os.environ.get("IMAGE_GEN_LITE_HOME", str(Path.home() / ".cache" / "image-gen-lite"))).expanduser().absolute()
# WHY: a user may keep the models of all Hugging Face tools in one folder, and that choice holds here too. A folder named
#      for this skill is the more specific choice and comes first, without either the models stay below the cache root
MODEL_FOLDER_VARIABLES = ("HF_HUB_CACHE", "HUGGINGFACE_HUB_CACHE", "HF_HOME")
SHARED_MODEL_CACHE = not os.environ.get("IMAGE_GEN_LITE_HOME") and any(map(os.environ.get, MODEL_FOLDER_VARIABLES))
# WHY: must be set before huggingface_hub or diffusers is imported, they read it once at import
if not SHARED_MODEL_CACHE:
    os.environ["HF_HOME"] = str(CACHE_ROOT / "hf")
    os.environ["HF_HUB_CACHE"] = str(CACHE_ROOT / "hf" / "hub")
# WHY: the same order as huggingface_hub, so the disk check looks at the disk that holds the models
MODEL_CACHE = Path(os.path.expandvars(os.path.expanduser(
    os.environ.get("HF_HUB_CACHE") or os.environ.get("HUGGINGFACE_HUB_CACHE")
    or os.path.join(os.environ["HF_HOME"], "hub")))).absolute()
os.environ.setdefault("HF_HUB_DISABLE_TELEMETRY", "1")
# WHY: read once when torch is imported, an operation Apple GPUs do not have yet then runs on the CPU
os.environ.setdefault("PYTORCH_ENABLE_MPS_FALLBACK", "1")
# WHY: Windows prints in the legacy code page, and a path or a reply in another language then ends the script with
#      an encoding error after its work is done
for stream in (sys.stdout, sys.stderr):
    if hasattr(stream, "reconfigure"):
        stream.reconfigure(encoding="utf-8")

EXIT_ARGUMENT = 2
EXIT_DOWNLOAD = 3
EXIT_DEPENDENCY = 4
EXIT_WRITE = 5
EXIT_RESOURCE = 6
EXIT_INVALID_OUTPUT = 7
EXIT_INTEGRITY = 8
EXIT_PLATFORM = 9

DEFAULT_PRESET = "dreamshaper-8-lcm"
# WHY: every preset runs on the CPU, auto adds the speed of a supported GPU, cpu keeps the run on the CPU for sizes
#      larger than the GPU memory holds or a CPU that is faster than an integrated GPU
DEVICE_CHOICES = ("auto", "cpu")
AUTO, CPU = DEVICE_CHOICES
GPU = "gpu"
# WHY: the optimized setting keeps the tuned values that shorten CPU time and fit small memory, the default
#      setting uses the model publisher's default steps with 8-bit files, and the custom setting changes only
#      the values the user names and takes the rest from the default setting
GEN_SETTINGS = ("optimized", "default", "custom")
OPTIMIZED, MODEL_DEFAULT, CUSTOM = GEN_SETTINGS
# WHY: the engine presets pin 4-bit and 8-bit files, the optimized setting loads 4-bit and the default setting 8-bit
QUANT_LEVELS = ("q4", "q8")
SETTING_QUANT = {OPTIMIZED: "q4", MODEL_DEFAULT: "q8"}
QUANT_SETTING = {quant: setting for setting, quant in SETTING_QUANT.items()}
# WHY: bounds that stop a typo such as an extra zero from starting a run of hours
MAX_CUSTOM_STEPS = 50
MAX_CUSTOM_GUIDANCE = 20.0
# WHY: the generation resolution is chosen apart from the generation setting because it changes the composition
#      as well as the time, the same seed at another size gives another picture. Its choices use the same three
#      names: optimized keeps the tuned size, default is the training resolution of the model, custom is the
#      size the user names.
RESOLUTIONS = GEN_SETTINGS
# WHY: objects come out incomplete below the training edge and repeat above it, the range keeps custom edges
#      of the SD 1.5 family near it. Multiples of 64 keep the latent divisible through every down-sampling.
DIFFUSERS_EDGE_RANGE = (256, 768)
DIFFUSERS_EDGE_MULTIPLE = 64
# WHY: the DreamShaper model card states that versions from 6 on generate directly at a height of 1024, so Standard
#      takes a custom portrait size up to that height as it is. Other shapes and presets follow the square rule.
PORTRAIT_PRESETS = ("dreamshaper-8-lcm",)
PORTRAIT_MAX_HEIGHT = 1024
# Pixel count of the engine presets: optimized keeps 384x512, default is the 1024x1024 of the model card examples
ENGINE_PIXELS = {OPTIMIZED: 384 * 512, MODEL_DEFAULT: 1024 * 1024}
ENGINE_SIDE_MULTIPLE = 16
ENGINE_MIN_SIDE = 256
# WHY: the largest pixel count each model document states, independent of the machine: the FLUX.2 documents state
#      output up to 4MP, the Z-Image technical report states generation up to the 1k-1.5k range. Time and memory
#      on a given machine are judged by --check and the memory check, not by this bound.
ENGINE_MAX_PIXELS = {"flux2-klein-4b": 2048 * 2048, "z-image-turbo": 1536 * 1536, "moss-image": 2048 * 2048}
# WHY: the model documents give no ratio range, so generation stays within 1:2-2:1 and wider targets are cut
ENGINE_MAX_RATIO = 2.0
# WHY: the ratio used before the resolution choice existed, kept when the request has no target size
ENGINE_DEFAULT_RATIO = (3, 4)
CUSTOM_MIN_PIXELS = 256 * 256
CUSTOM_MAX_PIXELS = max(ENGINE_MAX_PIXELS.values())
MEMORY_STEP_GB = 0.5
# What the user wants done with an input image: a line drawing turned into a picture, an edit told in words,
# another art style over the same composition, or one part changed while the rest stays. A text request has no task.
IMAGE_TASKS = ("sketch", "edit", "style", "region")
SKETCH, EDIT, STYLE, REGION = IMAGE_TASKS
# WHY: a reference image is read next to the prompt, so the model redraws from it as the words ask. An initial image
#      is noised and denoised again, so the strength decides how much of it remains. Each model takes one of the two.
REFERENCE, INITIAL = "reference", "initial"
IMAGE_INPUT_MODES = {"flux2-klein-4b": REFERENCE, "moss-image": REFERENCE, "dreamshaper-8-lcm": INITIAL,
                     "z-image-turbo": INITIAL}
# Presets that carry out each task, the recommended one first.
# WHY: an initial image keeps its colours and shapes together, a strength high enough to paint over blank paper or to
#      follow an edit also loses the composition. Light runs a single step, which leaves nothing for a strength to share.
IMAGE_TASK_PRESETS = {
    SKETCH: ("moss-image", "flux2-klein-4b"),
    EDIT: ("flux2-klein-4b", "moss-image"),
    STYLE: ("flux2-klein-4b", "moss-image", "z-image-turbo", "dreamshaper-8-lcm"),
    REGION: ("flux2-klein-4b", "moss-image"),
}
# Strength of the initial image per answer on how much of the original to keep.
# WHY: compared on the same input image, the lowest value keeps small objects in place, the highest one is the most that
#      still keeps the overall composition.
SOURCE_KEEPS = ("source", "balanced", "style")
IMAGE_STRENGTHS = {
    "dreamshaper-8-lcm": {"source": 0.4, "balanced": 0.55, "style": 0.8},
    "z-image-turbo": {"source": 0.4, "balanced": 0.6, "style": 0.7},
}
# WHY: the U-Net takes any multiple of 8, finer steps than the square sizes keep the ratio of the input image
DIFFUSERS_INPUT_MULTIPLE = 8
INPUT_BACKGROUND = (255, 255, 255)
DEFAULT_SOURCE_KEEP = "balanced"
DEFAULT_SEED = 42
JPEG_QUALITY = 92
SAFE_NAME_PATTERN = re.compile(r"[^a-z0-9]+")
ON_OFF = ("on", "off")
# Presets that place letters in an image, the answer on text in the image goes only with them
TEXT_PRESETS = ("moss-image", "z-image-turbo", "flux2-klein-4b")
# WHY: only MOSS-Image was trained on prompts that place each text and object in a box
LAYOUT_PRESETS = ("moss-image",)
# WHY: the generation size is rounded to multiples of 16, which moves the ratio of a draft by a few percent
LAYOUT_RATIO_TOLERANCE = 0.06
# The noise schedule of the published MOSS-Image pipeline: evenly spaced times, shifted, and snapped to its 1000 levels
MOSS_SHIFT, MOSS_LEVELS = 5.0, 1000
# WHY: the card of the step LoRA asks for more steps above the 1024x1024 it was trained at, here (pixel count, steps)
STEP_LORA_LADDER = ((1024 * 1024, 4), (1536 * 1024, 6), (2048 * 2048, 8))
# WHY: the engine reads these as prompt weights and drops them, a layout written as JSON needs them as they are
PROMPT_WEIGHT_MARKS = re.compile(r"([\\()\[\]])")
# Model files of an input image only: the vision part of the text encoder and the LoRA that teaches editing
IMAGE_INPUT_ROLES = ("vision", "edit_lora")


def model_file(repository, name, revision, size_gb):
    """One file from its official publisher at a pinned revision, with its download size."""
    return {"repository": repository, "name": name, "revision": revision, "size_gb": size_gb}


# WHY: Precise and High quality were trained on the text features of Qwen3-4B, so one file per setting serves both.
#      Lean uses 4-bit files to fit small memory, reference uses 8-bit files that stay closer to the
#      published weights.
TEXT_ENCODER_REVISION = "22c9fc8a8c7700b76a1789366280a6a5a1ad1120"
TEXT_ENCODERS = {
    "q4": model_file("unsloth/Qwen3-4B-GGUF", "Qwen3-4B-Q4_K_M.gguf", TEXT_ENCODER_REVISION, 2.5),
    "q8": model_file("unsloth/Qwen3-4B-GGUF", "Qwen3-4B-Q8_0.gguf", TEXT_ENCODER_REVISION, 4.3),
}
FLUX2_REVISION = "0084d1df98e2e2137fe776d55170bc4792ec1d66"
Z_IMAGE_REVISION = "c61c0e422dc8b541b7548cf33a4ef8302b0f8085"
MOSS_REVISION = "2df0cb525ccf55467c6f8a9ee52fa8310db23b34"
QWEN35_REVISION = "3885219b6810b007914f3a7950a8d1b469d598a5"
# WHY: FLUX.2 klein and MOSS-Image decode with the same autoencoder, so one file serves both
FLUX2_VAE = model_file("black-forest-labs/FLUX.2-klein-4B", "vae/diffusion_pytorch_model.safetensors",
                       "e7b7dc27f91deacad38e78976d1f2b499d76a294", 0.2)

# Values come from each model card or from tuning on the CPU, see the preset section of SKILL.md.
# "settings" holds the steps and guidance of the optimized and default settings. "edges" holds the square edge of
# the optimized and default resolutions of the SD 1.5 family: the training images were square 512x512 crops. "ram_gb" is the total RAM
# needed in float32 and in bfloat16 (diffusers), or with the 8-bit files of an engine preset: the peak memory
# of one image plus 0.5GB, rounded up. 4-bit files are read through memory mapping and keep running below
# their peak, more slowly, so they have no minimum. "ram_gb_no_mmap" is the total RAM an engine preset needs
# with memory mapping turned off, by quantization level, measured the same way. "ram_gb_per_megapixel" is the
# extra total RAM per megapixel above the optimized resolution, the growth of the peak memory of generation
# between sizes. "time_scale" holds (pixel count, seconds per image relative to the optimized resolution) from one
# calibration CPU, applied to every weight column and generation setting, linear between the points and along the
# nearest segment beyond. Points timed in separate runs are scaled to meet
# at a size both runs timed, because the speed of one machine drifts between runs.
# "llm" and "diffusion" of an engine preset hold its files by quantization level, a preset without q8 runs 4-bit files in
# every setting. "optimized_pixels" replaces the optimized pixel count of the engine presets, and "custom_keys" the values
# its custom setting takes.
PRESETS = {
    "dreamshaper-8-lcm": {
        "backend": "diffusers", "model_id": "Lykon/dreamshaper-8-lcm",
        "edges": {OPTIMIZED: 512, MODEL_DEFAULT: 512}, "scheduler": "lcm",
        # WHY: optimized uses 3 steps to shorten CPU time, LCM still converges there because it is distilled
        #      for few steps; default is the model card example
        "settings": {OPTIMIZED: {"steps": 3, "guidance": 1.5}, MODEL_DEFAULT: {"steps": 15, "guidance": 2.0}},
        "ram_gb": {"fp32": 6.0, "bf16": 3.5},
        "ram_gb_per_megapixel": {"fp32": 3.9, "bf16": 2.78},
        "time_scale": ((384 * 384, 0.55), (512 * 512, 1.0), (640 * 640, 1.64), (768 * 768, 2.53), (768 * 1024, 3.92)),
    },
    "sdxs": {
        # WHY: one-step distilled model, the model card requires 1 step and guidance 0 in both settings
        "backend": "diffusers", "model_id": "IDKiro/sdxs-512-dreamshaper",
        "edges": {OPTIMIZED: 512, MODEL_DEFAULT: 512}, "scheduler": None,
        "settings": {OPTIMIZED: {"steps": 1, "guidance": 0.0}, MODEL_DEFAULT: {"steps": 1, "guidance": 0.0}},
        "ram_gb": {"fp32": 3.5, "bf16": 2.5},
        "ram_gb_per_megapixel": {"fp32": 1.11, "bf16": 0.93},
        "time_scale": ((384 * 384, 0.61), (512 * 512, 1.0), (640 * 640, 1.6), (768 * 768, 2.25)),
    },
    "tiny-sd": {
        # WHY: the LCM scheduler collapses shapes on this model, DPM-Solver keeps them stable.
        #      The model card gives no inference values, so both settings keep the tuned values.
        "backend": "diffusers", "model_id": "segmind/tiny-sd",
        # WHY: the model card trains at 512, the optimized edge keeps the tuned CPU time
        "edges": {OPTIMIZED: 384, MODEL_DEFAULT: 512}, "scheduler": "dpm",
        "settings": {OPTIMIZED: {"steps": 16, "guidance": 7.5}, MODEL_DEFAULT: {"steps": 16, "guidance": 7.5}},
        "ram_gb": {"fp32": 4.0, "bf16": 3.0},
        "ram_gb_per_megapixel": {"fp32": 4.05, "bf16": 2.6},
        "time_scale": ((384 * 384, 1.0), (512 * 512, 1.74), (640 * 640, 2.81), (768 * 768, 4.59)),
    },
    # WHY: both engine models were trained on several aspect ratios, so they generate at the ratio of the target
    #      and the resolution sets the pixel count (ENGINE_PIXELS)
    "flux2-klein-4b": {
        # WHY: distilled to run without guidance, the upstream example uses 4 steps and cfg 1.0 in both settings
        "backend": "sdcpp", "llm": TEXT_ENCODERS,
        "settings": {OPTIMIZED: {"steps": 4, "guidance": 1.0}, MODEL_DEFAULT: {"steps": 4, "guidance": 1.0}},
        "diffusion": {
            "q4": model_file("unsloth/FLUX.2-klein-4B-GGUF", "flux-2-klein-4b-Q4_0.gguf", FLUX2_REVISION, 2.5),
            "q8": model_file("unsloth/FLUX.2-klein-4B-GGUF", "flux-2-klein-4b-Q8_0.gguf", FLUX2_REVISION, 4.3),
        },
        "ram_gb": {"q8": 7.0},
        "ram_gb_no_mmap": {"q4": 7.0, "q8": 10.0},
        "ram_gb_per_megapixel": 0.64,
        "time_scale": ((384 * 512, 1.0), (720 * 720, 2.37), (1024 * 1024, 4.65), (1440 * 1440, 10.22), (2048 * 2048, 25.5)),
        "vae": FLUX2_VAE,
    },
    "z-image-turbo": {
        # WHY: distilled to run without guidance, the model card asks for 8 evaluations and the upstream example uses
        #      8 steps and cfg 1.0 in both settings
        "backend": "sdcpp", "llm": TEXT_ENCODERS,
        "settings": {OPTIMIZED: {"steps": 8, "guidance": 1.0}, MODEL_DEFAULT: {"steps": 8, "guidance": 1.0}},
        "diffusion": {
            "q4": model_file("leejet/Z-Image-Turbo-GGUF", "z_image_turbo-Q4_0.gguf", Z_IMAGE_REVISION, 3.7),
            "q8": model_file("leejet/Z-Image-Turbo-GGUF", "z_image_turbo-Q8_0.gguf", Z_IMAGE_REVISION, 6.6),
        },
        "ram_gb": {"q8": 8.0},
        "ram_gb_no_mmap": {"q4": 7.0, "q8": 12.0},
        "ram_gb_per_megapixel": 0.46,
        "time_scale": ((384 * 512, 1.0), (720 * 720, 2.67), (1024 * 1024, 6.65), (1280 * 1280, 11.01), (1536 * 1536, 19.75)),
        "vae": model_file("Tongyi-MAI/Z-Image-Turbo", "vae/diffusion_pytorch_model.safetensors",
                          "f332072aa78be7aecdf3ee76d5c247082da564a6", 0.2),
    },
    "moss-image": {
        # WHY: the default setting holds the model card values, the optimized one adds a distillation LoRA (step_lora) that
        #      needs four steps and no guidance. The 8-bit files were never run, so both settings load 4-bit files.
        "backend": "sdcpp", "custom_keys": ("steps", "guidance", "step_lora", "mmap"),
        "settings": {OPTIMIZED: {"steps": 4, "guidance": 1.0, "step_lora": "on"},
                     MODEL_DEFAULT: {"steps": 50, "guidance": 3.0, "step_lora": "off"}},
        # WHY: the user guide supports output from 512x512 on, so the optimized resolution and the smallest custom size
        #      start there
        "optimized_pixels": 512 * 512,
        # WHY: the card of the edit LoRA trains on references up to this edge, larger ones only add time
        "reference_edge": 384,
        "diffusion": {"q4": model_file("leejet/MOSS-Image-SFT-GGUF", "MOSS-Image-SFT-Q4_0.gguf", MOSS_REVISION, 3.4)},
        "llm": {"q4": model_file("unsloth/Qwen3.5-9B-GGUF", "Qwen3.5-9B-Q4_K_M.gguf", QWEN35_REVISION, 5.7)},
        "vae": FLUX2_VAE,
        # WHY: the engine has the vocabulary of Qwen3 built in, Qwen3.5 uses another one
        "tokenizer": model_file("OpenMOSS-Team/MOSS-Image-SFT", "tokenizer/tokenizer.json",
                                "f972bd4b4b9e3852133cc5da954d87bc32cd8fb9", 0.1),
        "step_lora": model_file("akhaliq/MOSS-Image-SFT-4-steps", "lora.safetensors",
                                "2ded95c37a029360245926fe72e475e30039bbfb", 1.2),
        "vision": model_file("unsloth/Qwen3.5-9B-GGUF", "mmproj-BF16.gguf", QWEN35_REVISION, 1.0),
        "edit_lora": model_file("akhaliq/MOSS-Image-Edit-HQ", "armV5-moss-edit-lora.safetensors",
                                "ee1493ba577437e70b88bc4499b85cc7aa4594ca", 0.5),
        "ram_gb": {},
        # WHY: not run without memory mapping, the sum of its generation files stands for the peak
        "ram_gb_no_mmap": {"q4": 11.0},
        "ram_gb_per_megapixel": 1.03,
        # WHY: timed up to 1024x1024, the larger sizes follow the curve of Precise and the steps the step LoRA needs there
        "time_scale": ((512 * 512, 1.0), (1024 * 1024, 4.55), (1536 * 1024, 11.0), (2048 * 2048, 49.9)),
    },
}

# Pinned stable-diffusion.cpp release for the engine presets, one prebuilt archive per
# platform, each checked by SHA-256 before use. Keys are (platform.system(), platform.machine()).
# WHY: every archive runs on the CPU. The Linux and Windows archives add one Vulkan module that speeds up NVIDIA,
#      AMD, and Intel GPUs, the macOS archive has Metal built in, so one archive per platform is enough.
ENGINE_TAG = "master-1352-400a530"
ENGINE_RELEASE_URL = "https://github.com/leejet/stable-diffusion.cpp/releases/download/" + ENGINE_TAG + "/"
ENGINE_ASSETS = {
    ("Linux", "x86_64"): {
        "asset": "sd-master-400a530-bin-Linux-Ubuntu-24.04-x86_64-vulkan.zip",
        "sha256": "62a5d3f3913ec80cda499c2d2bd52e6d2e49eff6aa021dfbb2a5aa2bb8193d61",
        "binary": "sd-cli", "library_path_variable": "LD_LIBRARY_PATH",
    },
    ("Darwin", "arm64"): {
        "asset": "sd-master-400a530-bin-Darwin-macOS-26.7.3-arm64.zip",
        "sha256": "102e391f5a3cebfba1c31aa78d00bf3f26a6f5fcb013e5100797234af396a904",
        "binary": "sd-cli", "library_path_variable": "DYLD_LIBRARY_PATH",
    },
    ("Windows", "AMD64"): {
        "asset": "sd-master-400a530-bin-win-vulkan-x64.zip",
        "sha256": "8deed846e8ca3d3aff009f64bbde37b23719b9484e8fd091382640bfecce694a",
        # WHY: Windows resolves the DLLs next to the executable through PATH
        "binary": "sd-cli.exe", "library_path_variable": "PATH",
    },
}
# WHY: the engine also lists the CPU and, on macOS, the CPU math library as devices, only these names are GPUs
ENGINE_GPU_PREFIXES = ("Vulkan", "MTL")
DISK_MARGIN_GB = 0.3

# WHY: a saved file under 10KB or with wrong magic bytes means a failed write or an empty image
MIN_OUTPUT_BYTES = 10 * 1024
MAGIC_BYTES = {"png": b"\x89PNG", "jpg": b"\xff\xd8\xff"}
SIZE_TOLERANCE_PIXELS = 8
# WHY: mismatched quantized files can silently return a flat single-colour image
MIN_PIXEL_STDDEV = 5.0


def log(message):
    """Progress goes to stderr so stdout stays machine readable."""
    print(message, file=sys.stderr, flush=True)


def fail(exit_code, message):
    log("ERROR: " + message)
    sys.exit(exit_code)


# ---- environment -----------------------------------------------------------------------------

def total_ram_gb():
    """Total memory in GB, or None where the platform does not expose it this way."""
    if hasattr(os, "sysconf") and "SC_PHYS_PAGES" in os.sysconf_names:
        return os.sysconf("SC_PHYS_PAGES") * os.sysconf("SC_PAGE_SIZE") / 1024 ** 3
    if sys.platform == "darwin":
        return int(subprocess.check_output(["sysctl", "-n", "hw.memsize"])) / 1024 ** 3
    if sys.platform == "win32":
        import ctypes

        class MemoryStatus(ctypes.Structure):
            _fields_ = [("length", ctypes.c_ulong), ("load", ctypes.c_ulong)] + [
                (name, ctypes.c_ulonglong) for name in ("total_phys", "avail_phys", "total_page", "avail_page",
                                                        "total_virtual", "avail_virtual", "avail_ext")]
        status = MemoryStatus()
        status.length = ctypes.sizeof(MemoryStatus)
        if ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status)):
            return status.total_phys / 1024 ** 3
    return None


def pick_device(requested=AUTO):
    """Device type torch runs on: 'cpu', or the type of a supported GPU ('cuda', 'mps', 'xpu') that speeds it up.

    WHY: torch reports every supported GPU maker through one interface, so no maker is named here. A torch build
         may list a GPU it no longer has code for, so one small calculation confirms the speed-up.
    """
    try:
        import torch
    except ImportError:
        fail(EXIT_DEPENDENCY, "torch missing, install the dependencies in the skill environment")
    accelerator = getattr(torch, "accelerator", None)  # WHY: old torch releases have no such interface
    if requested == CPU or accelerator is None or not accelerator.is_available():
        return CPU
    device = accelerator.current_accelerator().type
    try:
        (torch.ones(1, device=device) + 1).item()
    except RuntimeError as error:
        log("running on the CPU, this torch build is made for other GPU models (%s)" % error)
        return CPU
    return device


def torch_device_label(device):
    """The device of torch for the report: cpu, or the name of the GPU that speeds it up."""
    import torch

    return torch.cuda.get_device_name() if device == "cuda" else device


def engine_device_label(supported, gpus):
    """The device of the engine for the report: cpu, or the names of the GPUs that speed it up.

    WHY: a plain device name reads as ready to run, an empty value could be taken for a missing requirement.
    """
    if not supported:
        return None
    if gpus is None:
        return "decided at the first run"
    return ", ".join(gpus) or CPU


def torch_dtype(name):
    import torch

    return {"fp32": torch.float32, "bf16": torch.bfloat16, "fp16": torch.float16}[name]


@contextmanager
def gpu_memory_guard(device):
    """Turn a GPU memory error into the resource exit code and point to the CPU run.

    WHY: every GPU type raises its own error for this, the wording is what they share.
    """
    try:
        yield
    except RuntimeError as error:
        if device == CPU or "out of memory" not in str(error).lower():
            raise
        fail(EXIT_RESOURCE, "this size is larger than the GPU memory holds, rerun with --device cpu to generate it "
             "on the CPU")


def native_bf16_supported():
    """True when the CPU executes bfloat16 matrix multiplies in hardware (AVX512_BF16 or AMX)."""
    cpuinfo = Path("/proc/cpuinfo")
    if not cpuinfo.is_file():
        return False
    flags = cpuinfo.read_text(errors="ignore")
    return "avx512_bf16" in flags or "amx_bf16" in flags


def pick_dtype(preset, requested, pixels=None, device=CPU):
    """bfloat16 halves weight memory but is emulated, and several times slower, on CPUs without
    native bfloat16 instructions. Use it when the CPU has them, or when float32 does not fit at this size.
    bfloat16 keeps the exponent range of float32 and lowers only the mantissa precision, so images differ
    little and both generation settings follow the machine. With a GPU, float16 halves the GPU memory of the
    weights, and every supported GPU type calculates it in hardware."""
    if requested in ("fp32", "bf16"):
        return requested
    if device != CPU:
        return "fp16"
    if native_bf16_supported():
        return "bf16"
    ram = total_ram_gb()
    need = memory_need_gb(preset, "fp32", pixels or optimized_pixels(preset))
    return "fp32" if ram is None or ram >= need else "bf16"


def higher_quant(*levels):
    """The higher quantization level, used where a mixed combination has no measured memory requirement."""
    return max(levels, key=QUANT_LEVELS.index)


def optimized_pixels(preset):
    if preset["backend"] == "diffusers":
        return preset["edges"][OPTIMIZED] ** 2
    return preset.get("optimized_pixels", ENGINE_PIXELS[OPTIMIZED])


def setting_quant(preset, gen_setting):
    """Quantization level a generation setting loads, 4-bit where the preset pins no 8-bit files."""
    return SETTING_QUANT[gen_setting] if SETTING_QUANT[gen_setting] in preset["diffusion"] else QUANT_LEVELS[0]


def step_lora_steps(pixels):
    """Steps the step LoRA needs at this pixel count."""
    return next((steps for limit, steps in STEP_LORA_LADDER if pixels <= limit), STEP_LORA_LADDER[-1][1])


def memory_need_gb(preset, weights, pixels, mmap="on", text_encoder=None):
    """Total RAM (GB) at this pixel count, 0.0 where no minimum applies.

    weights is a dtype of the SD 1.5 family or a quantization level of an engine preset. 4-bit files with memory
    mapping keep running below their peak, more slowly, so only the working memory added by a larger size counts.
    """
    if preset["backend"] == "diffusers":
        # WHY: fp16, the GPU precision, passes through RAM at the same size as bf16
        column = "fp32" if weights == "fp32" else "bf16"
        base, per_megapixel = preset["ram_gb"][column], preset["ram_gb_per_megapixel"][column]
    elif mmap == "off":
        base, per_megapixel = (preset["ram_gb_no_mmap"][higher_quant(weights, text_encoder or weights)],
                               preset["ram_gb_per_megapixel"])
    else:
        base, per_megapixel = preset["ram_gb"].get(weights, 0.0), preset["ram_gb_per_megapixel"]
    need = base + max(0, pixels - optimized_pixels(preset)) / 1e6 * per_megapixel
    return math.ceil(round(need, 3) / MEMORY_STEP_GB) * MEMORY_STEP_GB if need else 0.0


def check_memory(preset, weights, pixels, mmap="on", text_encoder=None):
    ram, need = total_ram_gb(), memory_need_gb(preset, weights, pixels, mmap, text_encoder)
    if ram is not None and ram < need:
        advice = "keep --mmap on or choose a smaller resolution" if mmap == "off" else "choose a lighter setting or resolution"
        fail(EXIT_RESOURCE, "total RAM %.1fGB is below %.1fGB for this preset, setting, and resolution, %s"
             % (ram, need, advice))


def free_disk_gb():
    """Free space on the disk that holds the models, whose folder may not exist yet."""
    path = MODEL_CACHE
    while not path.exists():
        path = path.parent
    return shutil.disk_usage(path).free / 1024 ** 3


# ---- machine check ---------------------------------------------------------------------------

BENCH_MATRIX = 1024
# WHY: a small matrix leaves a GPU waiting between operations and understates its speed
GPU_BENCH_MATRIX = 4096
BENCH_SECONDS = 1.5
# WHY: effective work per image in GFLOP = (seconds per image) x (benchmark GFLOPS), per generation setting.
#      "fp32" and "bf16" come from one calibration CPU without native bfloat16 instructions ("bf16" is the
#      emulated case, used only when bfloat16 is picked for lack of memory). "bf16_native" comes from one
#      calibration CPU with native bfloat16 instructions, against the bfloat16 benchmark. Default values scale the optimized values by the measured
#      ratio of the two settings. The engine presets run quantized in their own engine, the float32
#      benchmark is the closest proxy. To recalibrate, multiply one image's seconds by the matching benchmark.
#      A run with GPU acceleration is approximated by the "fp32" values against the float16 benchmark of the GPU.
WORK_GFLOP_PER_IMAGE = {
    "dreamshaper-8-lcm": {OPTIMIZED: {"fp32": 10600, "bf16": 6400, "bf16_native": 22600},
                          MODEL_DEFAULT: {"fp32": 39800, "bf16": 24100, "bf16_native": 65700}},
    "sdxs": {OPTIMIZED: {"fp32": 850, "bf16": 510, "bf16_native": 2690},
             MODEL_DEFAULT: {"fp32": 850, "bf16": 510, "bf16_native": 2690}},
    "tiny-sd": {OPTIMIZED: {"fp32": 14500, "bf16": 8760, "bf16_native": 21400},
                MODEL_DEFAULT: {"fp32": 14500, "bf16": 8760, "bf16_native": 21400}},
    "flux2-klein-4b": {OPTIMIZED: {"fp32": 152500}, MODEL_DEFAULT: {"fp32": 145600}},
    "z-image-turbo": {OPTIMIZED: {"fp32": 340000}, MODEL_DEFAULT: {"fp32": 316600}},
    # WHY: the default setting of MOSS-Image was not timed, its value counts 50 steps run twice each from the step time
    #      of the optimized setting
    "moss-image": {OPTIMIZED: {"fp32": 205400}, MODEL_DEFAULT: {"fp32": 4600000}},
}
# WHY: the default setting is recommended when it fits memory and keeps the wait short: at most this many
#      seconds per image, so a request with extra candidates and regenerations still ends within minutes,
#      or at most this many times the optimized estimate, so a preset that is slow in both settings is not held back
RECOMMEND_MAX_SECONDS = 60
RECOMMEND_MAX_TIME_RATIO = 1.5
# WHY: text encoding and VAE decoding do not repeat per step. Their share of one image, taken from the stage
#      timings the engine logs for the default setting of Precise, is applied to both engine presets because
#      they share the text encoder and decode the same image size
ENGINE_FIXED_GFLOP = 25600
# WHY: a reference image adds its own tokens to every step, so a step takes this many times as long as a text step.
#      MOSS-Image reads a smaller reference than Precise.
REFERENCE_STEP_RATIO = {"flux2-klein-4b": 1.7, "moss-image": 1.5}
# WHY: the reference image is read at the size of the result, so a larger size costs more than the curve of a text
#      request says. The share grows by this much per megapixel above the optimized size, timed at 1024x1024.
#      MOSS-Image reads its reference at one fixed size, so its share stays.
REFERENCE_GROWTH_PER_MEGAPIXEL = {"flux2-klein-4b": 0.24, "moss-image": 0.0}


def matmul_gflops(dtype_name, device=CPU):
    """Sustained matrix-multiply throughput for one dtype on all logical cores, or on the GPU given as device."""
    import torch

    torch.set_num_threads(os.cpu_count() or 1)
    edge = BENCH_MATRIX if device == CPU else GPU_BENCH_MATRIX
    a = torch.randn(edge, edge).to(device, torch_dtype(dtype_name))
    b = torch.randn(edge, edge).to(device, torch_dtype(dtype_name))
    torch.matmul(a, b)[0, 0].item()  # warm-up
    runs, started = 0, time.time()
    while time.time() - started < BENCH_SECONDS:
        # WHY: a GPU call returns before the work is done, reading one value waits for it
        torch.matmul(a, b)[0, 0].item()
        runs += 1
    return 2 * edge ** 3 * runs / (time.time() - started) / 1e9


def engine_state():
    """Whether the engine presets can run here, and the GPUs that speed them up (None before the first download)."""
    engine = platform_engine()
    if engine is None:
        return False, None
    if not (engine_directory(engine) / engine["binary"]).is_file():
        return True, None
    try:
        return True, engine_gpus(engine)
    except (OSError, subprocess.CalledProcessError) as error:
        log("the engine cannot start on this system (%s)" % error)
        return False, None


def preset_machines(native, device, engine_gpu_names):
    """The device, its benchmark, and the bfloat16 support that each preset runs with.

    WHY: torch and the engine reach a GPU through different drivers, so each has its own device. The engine has no
         benchmark of its own, so its GPU estimates borrow the GPU benchmark of torch. With a CPU build of torch
         they use the CPU benchmark.
    """
    cpu = {"device": CPU, "native_bf16": native, "gflops": {name: matmul_gflops(name) for name in ("fp32", "bf16")}}
    if device == CPU:
        return {name: cpu for name in PRESETS}
    gpu = {"device": device, "native_bf16": False, "gflops": {"fp16": matmul_gflops("fp16", device)}}
    engine = cpu if engine_gpu_names == [] else gpu
    return {name: gpu if preset["backend"] == "diffusers" else engine for name, preset in PRESETS.items()}


def rounded_seconds(seconds):
    """WHY: a GPU finishes both settings within a second, whole seconds would make them look equal."""
    return round(seconds, 1) if seconds < 10 else round(seconds)


def setting_steps(name, gen_setting):
    return PRESETS[name]["settings"][gen_setting]["steps"]


def work_basis(weights, machine):
    """The work column and the benchmark that match the device and the weights being loaded."""
    if machine["device"] != CPU:
        return "fp32", "fp16"
    if weights != "bf16":
        return "fp32", "fp32"
    return ("bf16_native" if machine["native_bf16"] else "bf16"), "bf16"


def fits_memory(name, weights, mmap="on", text_encoder=None, pixels=None):
    """WHY: unknown memory counts as too small, so a heavier setting is never recommended blindly."""
    preset, ram = PRESETS[name], total_ram_gb()
    need = memory_need_gb(preset, weights, pixels or optimized_pixels(preset), mmap, text_encoder)
    return ram is not None and ram >= need


def timed_steps(name, steps, image_request):
    """The step count one image takes as long as, with an input image counted in. image_request is (task, source_keep).

    WHY: a reference image makes each step longer. An initial image skips the steps its strength leaves out,
         diffusers rounds the rest down and the engine runs one step more.
    """
    if image_request is None:
        return steps
    if IMAGE_INPUT_MODES[name] == REFERENCE:
        return steps * REFERENCE_STEP_RATIO[name]
    share = int(steps * IMAGE_STRENGTHS[name][image_request[1]])
    return max(1, share if PRESETS[name]["backend"] == "diffusers" else min(share + 1, steps))


def setting_estimate(name, gen_setting, machine, image_request=None):
    """Seconds per image and the weights this script would load for one preset and setting."""
    preset = PRESETS[name]
    weights = (pick_dtype(preset, "auto", device=machine["device"]) if preset["backend"] == "diffusers"
               else setting_quant(preset, gen_setting))
    basis, speed = work_basis(weights, machine)
    seconds = WORK_GFLOP_PER_IMAGE[name][gen_setting][basis] / machine["gflops"][speed]
    if image_request:
        # WHY: the setting values tell the estimate whether the step LoRA is on
        named = ({"dtype": weights, "steps": setting_steps(name, gen_setting)} if preset["backend"] == "diffusers"
                 else dict(preset["settings"][gen_setting], quant=weights))
        seconds = custom_estimate(name, named, machine, image_request)["seconds"]
    result = {"seconds": rounded_seconds(seconds), "weights": weights,
              "fits_memory": fits_memory(name, weights)}
    if preset["backend"] == "sdcpp":
        # WHY: tells whether a custom input with --mmap off is reasonable on this machine
        result["mmap_off_fits_memory"] = fits_memory(name, weights, "off")
    return result


def guidance_passes(guidance):
    """WHY: guidance above 1 runs the model twice per step"""
    return 2 if guidance > 1 else 1


def custom_estimate(name, custom, machine, image_request=None):
    """Seconds per image of a custom setting: the default setting changed by the named values.

    WHY: one image takes a fixed part plus a part per step. Presets whose two settings differ in steps
         give both parts, the engine presets use ENGINE_FIXED_GFLOP, and the rest scale with the step count.
    """
    preset = PRESETS[name]
    if preset["backend"] == "diffusers":
        weights = custom.get("dtype") or pick_dtype(preset, "auto", device=machine["device"])
        settings = (OPTIMIZED, MODEL_DEFAULT)
        default_guidance = preset["settings"][MODEL_DEFAULT]["guidance"]
        pass_ratio = guidance_passes(custom.get("guidance", default_guidance)) / guidance_passes(default_guidance)
    else:
        # WHY: the step LoRA changes the base of a custom setting, the quantization level changes the timed column
        base = OPTIMIZED if custom.get("step_lora") == "on" else MODEL_DEFAULT
        weights = custom.get("quant", setting_quant(preset, base))
        settings = (QUANT_SETTING[weights] if "q8" in preset["diffusion"] else base,)
        # WHY: the work of a setting was timed with its own guidance, the named values count from there
        guidance = custom.get("guidance", preset["settings"][base]["guidance"])
        pass_ratio = guidance_passes(guidance) / guidance_passes(preset["settings"][settings[0]]["guidance"])
    basis, speed = work_basis(weights, machine)
    (low_steps, low_work), (high_steps, high_work) = [
        (setting_steps(name, setting), WORK_GFLOP_PER_IMAGE[name][setting][basis]) for setting in (settings[0], settings[-1])]
    if high_steps != low_steps:
        per_step = (high_work - low_work) / (high_steps - low_steps)
        fixed = max(0.0, high_work - per_step * high_steps)
    else:
        fixed = 0.0 if preset["backend"] == "diffusers" else min(ENGINE_FIXED_GFLOP, high_work)
        per_step = (high_work - fixed) / high_steps
    work = fixed + per_step * timed_steps(name, custom.get("steps", high_steps), image_request) * pass_ratio
    return {"seconds": rounded_seconds(work / machine["gflops"][speed]), "weights": weights,
            "fits_memory": fits_memory(name, weights, custom.get("mmap", "on"), custom.get("text_encoder"))}


def recommended_setting(optimized, default):
    # WHY: Light and Flat run the same values in both settings, optimized is used for them without a question
    if not default["fits_memory"] or optimized == default:
        return OPTIMIZED
    affordable = (default["seconds"] <= RECOMMEND_MAX_SECONDS
                  or default["seconds"] <= optimized["seconds"] * RECOMMEND_MAX_TIME_RATIO)
    return MODEL_DEFAULT if affordable else OPTIMIZED


def custom_suggestion(name, settings, machine, image_request=None):
    """The most steps between the two settings that keep the time limit, when only the optimized setting keeps it.

    WHY: a machine too slow for the default steps may still afford more steps than the optimized setting
    """
    # WHY: the two settings of MOSS-Image differ by the step LoRA. Steps between them run without it and stay below the 50
    #      its user guide asks for, so they take longer than the optimized setting without a better picture.
    if "step_lora" in PRESETS[name]:
        return None
    low, high = setting_steps(name, OPTIMIZED), setting_steps(name, MODEL_DEFAULT)
    if (settings["recommended"] != OPTIMIZED or high - low < 2 or not settings[MODEL_DEFAULT]["fits_memory"]
            or settings[OPTIMIZED]["seconds"] > RECOMMEND_MAX_SECONDS):
        return None
    for steps in range(high - 1, low, -1):
        estimate = custom_estimate(name, {"steps": steps}, machine, image_request)
        if estimate["seconds"] <= RECOMMEND_MAX_SECONDS:
            return {"custom": {"steps": steps}, "seconds": estimate["seconds"]}
    return None


# ---- generation resolution -------------------------------------------------------------------

# WHY: a custom suggestion walks from the default size toward the optimized size in these steps of edge length
SUGGESTION_EDGE_STEP = 64


def parse_resolution_size(text):
    """'768' or '1024x576' -> (width, height) for --resolution-size."""
    parts = text.lower().replace(" ", "").split("x")
    try:
        width, height = (int(parts[0]), int(parts[0])) if len(parts) == 1 else (int(parts[0]), int(parts[1]))
    except (ValueError, IndexError):
        raise argparse.ArgumentTypeError("use one number such as 768 or WxH such as 1024x576")
    if len(parts) > 2 or width <= 0 or height <= 0:
        raise argparse.ArgumentTypeError("use one number such as 768 or WxH such as 1024x576")
    if not CUSTOM_MIN_PIXELS <= width * height <= CUSTOM_MAX_PIXELS:
        raise argparse.ArgumentTypeError("size %dx%d is outside %d-%d pixels in total"
                                         % (width, height, CUSTOM_MIN_PIXELS, CUSTOM_MAX_PIXELS))
    return width, height


def diffusers_size(name, resolution, custom_size):
    """Width and height of an SD 1.5 family preset: a square edge, or a custom portrait size of PORTRAIT_PRESETS.
    A custom size of another shape keeps its pixel count in a square."""
    preset = PRESETS[name]
    if resolution != CUSTOM:
        edge = preset["edges"][resolution]
        return edge, edge
    width, height = custom_size
    step = DIFFUSERS_EDGE_MULTIPLE
    low, high = DIFFUSERS_EDGE_RANGE
    if name in PORTRAIT_PRESETS and height > width:
        size = (round(width / step) * step, round(height / step) * step)
        if not (low <= size[0] <= high and size[0] <= size[1] <= PORTRAIT_MAX_HEIGHT):
            fail(EXIT_ARGUMENT, "%s takes portrait sizes with a width of %d-%d and a height up to %d, %dx%d gives %dx%d"
                 % (name, low, high, PORTRAIT_MAX_HEIGHT, width, height, size[0], size[1]))
        return size
    edge = round((width * height) ** 0.5 / step) * step
    if not low <= edge <= high:
        fail(EXIT_ARGUMENT, "%s generates square images with an edge of %d-%d, %dx%d gives an edge of %d"
             % (name, low, high, width, height, edge))
    return edge, edge


def engine_size(pixels, ratio, max_pixels):
    """Width and height in multiples of 16 near the pixel count at the ratio, the ratio within 1:2-2:1."""
    value = min(max(ratio[0] / ratio[1], 1 / ENGINE_MAX_RATIO), ENGINE_MAX_RATIO)
    step = ENGINE_SIDE_MULTIPLE
    width = max(ENGINE_MIN_SIDE, round((pixels * value) ** 0.5 / step) * step)
    height = max(ENGINE_MIN_SIDE, round((pixels / value) ** 0.5 / step) * step)
    while width * height > max_pixels:
        if width >= height:
            width -= step
        else:
            height -= step
    return width, height


def input_image_size(pixels, source_size, step, max_pixels):
    """Width and height in multiples of step near the pixel count, at the ratio of the input image.

    WHY: the shorter side is tried one step around its exact length and the size closest to the ratio wins,
         so fitting the input cuts only a sliver of it. Several sizes can match equally, then the pixel count decides.
    """
    ratio = max(source_size) / min(source_size)
    nearest = max(1, round((pixels / ratio) ** 0.5 / step))
    sizes = [(short * step, round(short * ratio) * step) for short in range(max(1, nearest - 1), nearest + 2)]
    allowed = [size for size in sizes if size[0] * size[1] <= max_pixels] or sizes[:1]
    short, long = min(allowed, key=lambda size: (round(abs(size[1] / size[0] / ratio - 1), 6),
                                                 abs(size[0] * size[1] - pixels)))
    return (long, short) if source_size[0] >= source_size[1] else (short, long)


def image_generation_size(name, resolution, custom_size, source_size):
    """Width and height a resolution choice generates for an input image, at the ratio of that image."""
    # WHY: a text size gives the pixel count after its range checks, the shape comes from the input image
    width, height = generation_size(name, resolution, custom_size, ENGINE_DEFAULT_RATIO)
    if PRESETS[name]["backend"] == "diffusers":
        return input_image_size(width * height, source_size, DIFFUSERS_INPUT_MULTIPLE, width * height)
    return input_image_size(width * height, source_size, ENGINE_SIDE_MULTIPLE, ENGINE_MAX_PIXELS[name])


def generation_size(name, resolution, custom_size, ratio):
    """Width and height a resolution choice generates. ratio applies to the engine presets only."""
    if PRESETS[name]["backend"] == "diffusers":
        return diffusers_size(name, resolution, custom_size)
    preset = PRESETS[name]
    pixels = (custom_size[0] * custom_size[1] if resolution == CUSTOM
              else optimized_pixels(preset) if resolution == OPTIMIZED else ENGINE_PIXELS[resolution])
    if pixels < preset.get("optimized_pixels", 0):
        fail(EXIT_ARGUMENT, "%s takes %d pixels in total or more, %dx%d has %d"
             % (name, preset["optimized_pixels"], custom_size[0], custom_size[1], pixels))
    if pixels > ENGINE_MAX_PIXELS[name]:
        fail(EXIT_ARGUMENT, "%s takes up to %d pixels in total, %dx%d has %d"
             % (name, ENGINE_MAX_PIXELS[name], custom_size[0], custom_size[1], pixels))
    return engine_size(pixels, ratio, ENGINE_MAX_PIXELS[name])


def time_scale(name, pixels, with_image=False):
    """Seconds per image at this pixel count relative to the optimized resolution, for an input image or text."""
    points = PRESETS[name]["time_scale"]
    index = 1
    while index < len(points) - 1 and pixels > points[index][0]:
        index += 1
    (low_pixels, low_scale), (high_pixels, high_scale) = points[index - 1], points[index]
    scale = low_scale + (high_scale - low_scale) * (pixels - low_pixels) / (high_pixels - low_pixels)
    if with_image and IMAGE_INPUT_MODES[name] == REFERENCE:
        scale *= 1 + REFERENCE_GROWTH_PER_MEGAPIXEL[name] * max(pixels - points[0][0], 0) / 1e6
    return max(scale, 0.0)


def resolution_estimate(name, base, size, with_image=False):
    """Seconds per image and memory at this size, for the generation setting values in base."""
    pixels = size[0] * size[1]
    scale = time_scale(name, pixels, with_image)
    return {"size": "%dx%d" % size, "pixels": pixels, "time_scale": round(scale, 2),
            "seconds": rounded_seconds(base["seconds"] * scale),
            "fits_memory": fits_memory(name, base["weights"], base.get("mmap", "on"), base.get("text_encoder"), pixels)}


def recommended_base(settings):
    """Estimate of the recommended generation setting, which the resolution estimates assume."""
    choice = settings["recommended"]
    if choice == CUSTOM:
        return dict(settings[MODEL_DEFAULT], seconds=settings["custom_suggestion"]["seconds"])
    return settings[choice]


def resolution_suggestion(name, block, base, size_for, with_image=False):
    """The largest size between the two resolutions that keeps the time limit, when only the optimized one keeps it.

    WHY: a machine too slow for the training resolution may still afford more pixels than the optimized size.
         Sizes are given as squares because the ratio of each image comes from its target.
    """
    low, high = block[OPTIMIZED]["pixels"], block[MODEL_DEFAULT]["pixels"]
    if (block["recommended"] != OPTIMIZED or high <= low or not block[MODEL_DEFAULT]["fits_memory"]
            or block[OPTIMIZED]["seconds"] > RECOMMEND_MAX_SECONDS):
        return None
    step = DIFFUSERS_EDGE_MULTIPLE if PRESETS[name]["backend"] == "diffusers" else SUGGESTION_EDGE_STEP
    edge = round(high ** 0.5) - step
    while edge * edge > low:
        estimate = resolution_estimate(name, base, size_for(name, CUSTOM, (edge, edge)), with_image)
        if estimate["seconds"] <= RECOMMEND_MAX_SECONDS and estimate["fits_memory"]:
            return {"custom": {"width": edge, "height": edge}, "size": estimate["size"], "seconds": estimate["seconds"]}
        edge -= step
    return None


def resolution_block(name, settings, size_for, with_image=False):
    """Both resolutions with the recommended generation setting, the recommended resolution, a custom suggestion."""
    base = recommended_base(settings)
    block = {resolution: resolution_estimate(name, base, size_for(name, resolution, None), with_image)
             for resolution in (OPTIMIZED, MODEL_DEFAULT)}
    block["recommended"] = recommended_setting(block[OPTIMIZED], block[MODEL_DEFAULT])
    block["custom_suggestion"] = resolution_suggestion(name, block, base, size_for, with_image)
    if block["custom_suggestion"]:
        block["recommended"] = CUSTOM
    return block


def check_machine(custom_request=None, resolution_request=None, ratio=ENGINE_DEFAULT_RATIO, image_request=None,
                  source_size=None):
    """Print memory, CPU speed, per-preset estimates with the recommended generation setting and generation
    resolution, and the estimates of the custom values given on the command line. An input image, given as its
    (task, source_keep) and its size, leaves the presets that carry out the task."""
    device = pick_device()
    native = native_bf16_supported()
    engine_supported, engine_gpu_names = engine_state()
    machines = preset_machines(native, device, engine_gpu_names)
    if image_request:
        machines = {name: machines[name] for name in IMAGE_TASK_PRESETS[image_request[0]]}

    def size_for(name, resolution, custom_size):
        if image_request:
            return image_generation_size(name, resolution, custom_size, source_size)
        return generation_size(name, resolution, custom_size, ratio)

    presets = {}
    for name, machine in machines.items():
        settings = {setting: setting_estimate(name, setting, machine, image_request) for setting in (OPTIMIZED, MODEL_DEFAULT)}
        settings["device"] = machine["device"]
        settings["recommended"] = recommended_setting(settings[OPTIMIZED], settings[MODEL_DEFAULT])
        settings["custom_suggestion"] = custom_suggestion(name, settings, machine, image_request)
        if settings["custom_suggestion"]:
            settings["recommended"] = CUSTOM
        settings["resolution"] = resolution_block(name, settings, size_for, bool(image_request))
        presets[name] = settings
    ram = total_ram_gb()
    report = {"memory_total_gb": round(ram, 1) if ram else None, "native_bf16": native,
              "model_cache": str(MODEL_CACHE), "shared_model_cache": SHARED_MODEL_CACHE,
              "torch_device": torch_device_label(device),
              "engine_supported": engine_supported,
              "engine_device": engine_device_label(engine_supported, engine_gpu_names),
              "benchmark_gflops": {machine["device"]: {name: round(speed, 1) for name, speed in machine["gflops"].items()}
                                   for machine in machines.values()},
              "seconds_per_image": presets}
    if custom_request:
        name, custom = custom_request
        report["custom_estimate"] = dict(custom_estimate(name, custom, machines[name], image_request), preset=name, values=custom)
    if resolution_request:
        # WHY: the custom size is estimated with the custom setting values when both are given
        name, size = resolution_request
        base = recommended_base(presets[name])
        if custom_request:
            base = dict(report["custom_estimate"], mmap=custom_request[1].get("mmap", "on"),
                        text_encoder=custom_request[1].get("text_encoder"))
        report["custom_resolution_estimate"] = dict(
            resolution_estimate(name, base, size_for(name, CUSTOM, size), bool(image_request)), preset=name)
    report["note"] = "estimate only, report it as an estimate and replace it with the measured time of the first image"
    print(json.dumps(report, ensure_ascii=False, indent=1))


def custom_values(preset, args):
    """Values named on the command line for --gen-setting custom; stops when a value does not fit the preset."""
    named = {"steps": args.steps, "guidance": args.guidance, "quant": args.quant, "mmap": args.mmap,
             "text_encoder": args.text_encoder, "step_lora": args.step_lora,
             "dtype": None if args.dtype == "auto" else args.dtype}
    named = {key: value for key, value in named.items() if value is not None}
    allowed = (("steps", "guidance", "dtype") if preset["backend"] == "diffusers"
               else preset.get("custom_keys", ("steps", "quant", "mmap", "text_encoder")))
    unused = sorted(key for key in named if key not in allowed)
    if unused:
        fail(EXIT_ARGUMENT, "%s does not take %s in a custom setting, it takes %s"
             % (args.preset, ", ".join(unused), ", ".join(allowed)))
    if args.gen_setting == CUSTOM and not named:
        fail(EXIT_ARGUMENT, "--gen-setting custom needs at least one of --steps, --guidance, --dtype, --quant, "
             "--mmap, --text-encoder, --step-lora")
    return named


def resolve_values(preset, args):
    """Steps, guidance or quantization, and requested dtype of the chosen generation setting."""
    custom = custom_values(preset, args) if args.gen_setting == CUSTOM else {}
    # WHY: a custom setting changes only the values the user named, the rest follow the default setting, or the optimized
    #      one when the user turns on the step LoRA that belongs to it
    custom_base = OPTIMIZED if custom.get("step_lora") == "on" else MODEL_DEFAULT
    base = custom_base if args.gen_setting == CUSTOM else args.gen_setting
    if preset["backend"] == "diffusers":
        values = dict(preset["settings"][base], dtype=args.dtype)
    else:
        values = dict(preset["settings"][base], quant=setting_quant(preset, base), mmap="on")
    values.update(custom)
    if preset["backend"] == "sdcpp":
        # WHY: the text encoder follows the quantization level unless the user names it
        values.setdefault("text_encoder", values["quant"])
    return values


# ---- input image -----------------------------------------------------------------------------

def read_input_image(path):
    """The input image upright and opaque, as a copy in memory. The file itself stays as it is.

    WHY: phones store photos sideways with a rotation tag, and a plain RGB conversion turns transparent areas black.
         Drawing programs show both the way this copy does.
    """
    from PIL import Image, ImageOps, UnidentifiedImageError

    try:
        with Image.open(Path(path).expanduser()) as opened:
            image = ImageOps.exif_transpose(opened)
            if "A" in image.getbands() or "transparency" in image.info:
                layer = image.convert("RGBA")
                image = Image.new("RGBA", layer.size, INPUT_BACKGROUND + (255,))
                image.alpha_composite(layer)
            return image.convert("RGB")
    except (UnidentifiedImageError, OSError) as error:
        fail(EXIT_ARGUMENT, "cannot read the input image (%s), give a PNG or JPEG file" % error)


def check_image_flags(args, preset_named=True):
    """Stop when the input image and its flags do not belong together.

    WHY: a preset that cannot carry out the task still returns a picture, so the pair is checked before the run.
    """
    if args.image is None:
        named = [flag for flag, value in (("--task", args.task), ("--source-keep", args.source_keep),
                                          ("--strength", args.strength)) if value is not None]
        if named:
            fail(EXIT_ARGUMENT, "%s goes only with --image" % ", ".join(named))
        return
    if args.task is None:
        fail(EXIT_ARGUMENT, "--image needs --task, one of %s" % ", ".join(IMAGE_TASKS))
    if args.source_keep and args.task != STYLE:
        fail(EXIT_ARGUMENT, "--source-keep goes only with --task %s" % STYLE)
    if args.source_keep and preset_named and IMAGE_INPUT_MODES.get(args.preset) == REFERENCE:
        fail(EXIT_ARGUMENT, "%s reads the input image as a reference and takes no --source-keep" % args.preset)
    if preset_named and args.preset not in IMAGE_TASK_PRESETS[args.task]:
        fail(EXIT_ARGUMENT, "%s does not carry out the task %s, it takes %s"
             % (args.preset, args.task, ", ".join(IMAGE_TASK_PRESETS[args.task])))


def load_image_input(args):
    """Task, strength, and cleaned copy of the input image, None for a text request."""
    check_image_flags(args)
    if args.image is None:
        return None
    strength = args.strength
    if IMAGE_INPUT_MODES[args.preset] == REFERENCE:
        if strength is not None:
            fail(EXIT_ARGUMENT, "%s reads the input image as a reference and takes no --strength" % args.preset)
    elif strength is None:
        strength = IMAGE_STRENGTHS[args.preset][args.source_keep or DEFAULT_SOURCE_KEEP]
    return {"task": args.task, "path": args.image, "strength": strength, "image": read_input_image(args.image)}


def fit_input_image(image, size):
    """The input image at the generation size: scaled to cover it, the sliver beyond it cut evenly."""
    from PIL import Image, ImageOps

    return ImageOps.fit(image, size, Image.LANCZOS)


def check_steps(steps, strength):
    """WHY: an initial image runs only the share of the steps its strength names, rounded down, and may run none."""
    if int(steps * strength) < 1:
        fail(EXIT_ARGUMENT, "%d steps at strength %g run no step, use the default setting or a higher strength"
             % (steps, strength))


def image_input_report(image_input):
    """Fields an image-input run adds to the result JSON, none for a text request."""
    if image_input is None:
        return {}
    return {"task": image_input["task"], "input_image": image_input["path"], "strength": image_input["strength"]}


# ---- diffusers backend -----------------------------------------------------------------------

def load_pipeline(preset, dtype, threads, device, from_image=False):
    try:
        import torch
        from diffusers import (DPMSolverMultistepScheduler, LCMScheduler, StableDiffusionImg2ImgPipeline,
                               StableDiffusionPipeline)
    except ImportError:
        fail(EXIT_DEPENDENCY, "torch or diffusers missing, install the dependencies in the skill environment")
    torch.set_num_threads(threads or os.cpu_count() or 1)
    pipeline = StableDiffusionImg2ImgPipeline if from_image else StableDiffusionPipeline
    try:
        pipe = pipeline.from_pretrained(preset["model_id"], torch_dtype=torch_dtype(dtype), safety_checker=None)
    except OSError as error:
        fail(EXIT_DOWNLOAD, "could not load %s (%s)" % (preset["model_id"], error))
    if preset["scheduler"] == "lcm":
        pipe.scheduler = LCMScheduler.from_config(pipe.scheduler.config)
    elif preset["scheduler"] == "dpm":
        pipe.scheduler = DPMSolverMultistepScheduler.from_config(pipe.scheduler.config)
    pipe.set_progress_bar_config(disable=True)
    return pipe.to(device)


def warn_if_truncated(pipe, prompt):
    """The CLIP text encoder reads 77 tokens, later text is ignored without an error."""
    token_ids = pipe.tokenizer(prompt).input_ids
    limit = pipe.tokenizer.model_max_length
    if len(token_ids) > limit:
        dropped = pipe.tokenizer.decode(token_ids[limit - 1:-1])
        log("WARNING: prompt has %d tokens, limit %d, ignored text: %s" % (len(token_ids), limit, dropped))


def render_with_diffusers(preset, args, values, size, image_input):
    """Yield (seed, image, seconds, device) for each requested image from one model load."""
    device = pick_device(args.device)
    dtype = pick_dtype(preset, values["dtype"], size[0] * size[1], device)
    check_memory(preset, dtype, size[0] * size[1])
    started = time.time()
    with gpu_memory_guard(device):
        pipe = load_pipeline(preset, dtype, args.threads, device, from_image=image_input is not None)
    log("preset=%s setting=%s steps=%d guidance=%g device=%s dtype=%s resolution=%s %dx%d loaded in %.1fs, prompts "
        "stay on this machine" % (args.preset, args.gen_setting, values["steps"], values["guidance"], device, dtype,
                                  args.resolution, size[0], size[1], time.time() - started))
    warn_if_truncated(pipe, args.prompt)
    import torch

    # WHY: the text pipeline takes the size, the image pipeline takes it from the fitted input image
    canvas = ({"image": fit_input_image(image_input["image"], size), "strength": image_input["strength"]}
              if image_input else {"width": size[0], "height": size[1]})
    for index in range(args.count):
        seed = args.seed + index
        started = time.time()
        # WHY: the noise comes from the CPU on every device, so one seed starts from the same noise
        with gpu_memory_guard(device):
            image = pipe(args.prompt, num_inference_steps=values["steps"], guidance_scale=values["guidance"],
                         generator=torch.Generator().manual_seed(seed), **canvas).images[0]
        yield seed, image, time.time() - started, device


# ---- stable-diffusion.cpp backend ------------------------------------------------------------

def sha256_of(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def platform_engine():
    """The pinned engine archive of this platform, None where no prebuilt engine exists."""
    return ENGINE_ASSETS.get((platform.system(), platform.machine()))


def engine_directory(engine):
    # WHY: named after the archive, so another build of the same release never reuses these files
    return CACHE_ROOT / "sdcpp" / Path(engine["asset"]).stem


def engine_environment(engine):
    variable = engine["library_path_variable"]
    path = str(engine_directory(engine)) + os.pathsep + os.environ.get(variable, "")
    return dict(os.environ, **{variable: path})


def engine_path(path):
    """A path below the cache root as the engine gets it, relative to the cache root, its working folder.

    WHY: the Windows engine reads path text in the legacy code page, so a full path with a non-English folder,
         such as the user name, does not open. The part below the cache root is always English.
    """
    path = Path(path)
    return str(path.relative_to(CACHE_ROOT)) if CACHE_ROOT in path.parents else str(path)


def engine_gpus(engine):
    """Names of the GPUs that speed up the downloaded engine, an empty list for a plain CPU run.

    Raises OSError or subprocess.CalledProcessError when the engine cannot start on this system.
    """
    binary = engine_directory(engine) / engine["binary"]
    listing = subprocess.run([str(binary), "--list-devices"], env=engine_environment(engine), check=True,
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout.decode("utf-8", "replace")
    rows = [line.strip().split("\t") for line in listing.splitlines() if "\t" in line]
    return [row[-1] for row in rows if row[0].startswith(ENGINE_GPU_PREFIXES)]


def engine_device(engine, requested):
    """'gpu' or 'cpu' for this run, stop when the engine cannot start on this system.

    WHY: a system older than the one the engine was built on fails at the first start, so the check runs before
         gigabytes of model files are downloaded.
    """
    try:
        gpus = engine_gpus(engine)
    except (OSError, subprocess.CalledProcessError) as error:
        detail = (getattr(error, "stderr", None) or b"").decode("utf-8", "replace").strip()
        fail(EXIT_PLATFORM, "the engine cannot start on this system (%s) %s" % (error, detail))
    device = GPU if gpus and requested == AUTO else CPU
    log("engine device: %s" % (", ".join(gpus) if device == GPU else CPU))
    return device


def ensure_engine(engine):
    directory = engine_directory(engine)
    binary = directory / engine["binary"]
    if binary.is_file():
        return binary
    directory.mkdir(parents=True, exist_ok=True)
    archive = directory / engine["asset"]
    log("downloading engine %s" % engine["asset"])
    try:
        urllib.request.urlretrieve(ENGINE_RELEASE_URL + engine["asset"], archive)
    except OSError as error:
        fail(EXIT_DOWNLOAD, "engine download failed (%s)" % error)
    if sha256_of(archive) != engine["sha256"]:
        archive.unlink()
        fail(EXIT_INTEGRITY, "engine archive SHA-256 mismatch, file removed")
    with zipfile.ZipFile(archive) as bundle:
        bundle.extractall(directory)
    archive.unlink()
    binary.chmod(0o755)
    return binary


def ensure_engine_models(preset, values, with_image):
    """Paths of the model files by engine role, downloaded when missing."""
    try:
        from huggingface_hub import hf_hub_download, try_to_load_from_cache
    except ImportError:
        fail(EXIT_DEPENDENCY, "huggingface_hub missing in the skill environment")
    files = {"diffusion": preset["diffusion"][values["quant"]], "llm": preset["llm"][values["text_encoder"]],
             "vae": preset["vae"]}
    roles = ["tokenizer"] + ["step_lora"] * (values.get("step_lora") == "on") + list(IMAGE_INPUT_ROLES) * with_image
    files.update({role: preset[role] for role in roles if role in preset})
    # WHY: a file shared with another preset may be cached already, only missing files need disk space
    missing_gb = sum(item["size_gb"] for item in files.values()
                     if not isinstance(try_to_load_from_cache(item["repository"], item["name"],
                                                              revision=item["revision"]), str))
    if missing_gb and free_disk_gb() < missing_gb + DISK_MARGIN_GB:
        fail(EXIT_RESOURCE, "free disk %.1fGB, this preset still needs about %.1fGB" % (free_disk_gb(), missing_gb))
    try:
        return {role: hf_hub_download(item["repository"], item["name"], revision=item["revision"])
                for role, item in files.items()}
    except OSError as error:
        fail(EXIT_DOWNLOAD, "model download failed (%s)" % error)


def check_not_blank(image, advice):
    from PIL import ImageStat

    spread = max(ImageStat.Stat(image.convert("RGB")).stddev)
    if spread < MIN_PIXEL_STDDEV:
        fail(EXIT_INVALID_OUTPUT, "output is a flat colour (pixel stddev %.1f), model files may not match%s"
             % (spread, advice))


def image_input_arguments(name, image_input, copy_name):
    """Engine arguments that hand over the input image, none for a text request."""
    if image_input is None:
        return []
    if IMAGE_INPUT_MODES[name] == REFERENCE:
        return ["-r", copy_name]
    return ["-i", copy_name, "--strength", str(image_input["strength"])]


def reference_size(preset, size):
    """The size the input image is read at: the generation size, or the limit of the preset at the same ratio."""
    edge = preset.get("reference_edge")
    if edge is None or max(size) <= edge:
        return size
    return tuple(max(ENGINE_SIDE_MULTIPLE, round(side * edge / max(size) / ENGINE_SIDE_MULTIPLE) * ENGINE_SIDE_MULTIPLE)
                 for side in size)


def moss_sigmas(steps):
    """Noise levels of a MOSS-Image run, the closing 0 included.

    WHY: the step LoRA was trained at the levels this schedule gives for four steps, and the engine's own schedule ends at
         another level, so the levels are handed over for every step count.
    """
    last = MOSS_SHIFT / (MOSS_LEVELS + MOSS_SHIFT - 1)
    times = [1 - (1 - last) * index / max(steps - 1, 1) for index in range(steps)]
    return [round(MOSS_SHIFT * time / (1 + (MOSS_SHIFT - 1) * time), 3) for time in times] + [0.0]


def model_arguments(models, steps):
    """Engine arguments of the files only some presets have."""
    arguments = []
    for role, option in (("tokenizer", "--tokenizer"), ("vision", "--llm_vision")):
        if role in models:
            arguments += [option, engine_path(models[role])]
    if "step_lora" in models or "edit_lora" in models:
        arguments += ["--lora-model-dir", engine_path(MODEL_CACHE)]
    if "tokenizer" in models:
        arguments += ["--sampling-method", "euler", "--sigmas", ",".join("%g" % level for level in moss_sigmas(steps))]
    return arguments


def engine_prompt(name, prompt, models):
    """The prompt as the engine reads it: literal brackets for MOSS-Image, then the tags of its LoRA files.

    WHY: the engine takes LoRA files from tags inside the prompt, as paths below --lora-model-dir.
    """
    if name != "moss-image":
        return prompt
    tags = "".join("<lora:%s:1.0>" % Path(models[role]).relative_to(MODEL_CACHE).as_posix()
                   for role in ("edit_lora", "step_lora") if role in models)
    return PROMPT_WEIGHT_MARKS.sub(r"\\\1", prompt) + tags


def render_with_sdcpp(preset, args, values, size, image_input):
    """Yield (seed, image, seconds, device); the engine renders one image per process."""
    from PIL import Image

    # WHY: without memory mapping the weights are copied into RAM and the run is ended when they do not fit.
    #      8-bit files that cannot stay in memory are read from disk again at every step, which slows generation
    #      sharply. Larger sizes add working memory to every combination.
    check_memory(preset, values["quant"], size[0] * size[1], values["mmap"], values["text_encoder"])
    engine = platform_engine()
    if engine is None:
        fail(EXIT_PLATFORM, "no pinned engine for %s %s (supported: %s), choose another preset"
             % (platform.system(), platform.machine(), ", ".join("%s %s" % key for key in ENGINE_ASSETS)))
    binary = ensure_engine(engine)
    device = engine_device(engine, args.device)
    # WHY: a size larger than the GPU memory holds ends without an image there, the CPU completes the same request
    advice = ", rerun with --device cpu" if device == GPU else ""
    models = ensure_engine_models(preset, values, image_input is not None)
    # WHY: the engine writes into its working folder, a full path may hold a folder name it cannot read
    scratch = CACHE_ROOT / ("engine-%d.png" % os.getpid())
    input_copy = CACHE_ROOT / ("engine-input-%d.png" % os.getpid())
    for index in range(args.count):
        seed = args.seed + index
        command = [str(binary), "--diffusion-model", engine_path(models["diffusion"]),
                   "--llm", engine_path(models["llm"]), "--vae", engine_path(models["vae"]),
                   "-p", engine_prompt(args.preset, args.prompt, models), "--cfg-scale", str(values["guidance"]),
                   "--steps", str(values["steps"]),
                   "-W", str(size[0]), "-H", str(size[1]), "--seed", str(seed),
                   "--diffusion-fa", "--vae-tiling",
                   "-t", str(args.threads or os.cpu_count() or 1), "-o", scratch.name]
        command += model_arguments(models, values["steps"])
        if values["mmap"] == "on":
            # WHY: without --mmap the weights are copied into RAM and small machines run out of memory
            command.append("--mmap")
        if device == CPU:
            command += ["--backend", CPU]
        command += image_input_arguments(args.preset, image_input, input_copy.name)
        started = time.time()
        try:
            if image_input:
                fit_input_image(image_input["image"], reference_size(preset, size)).save(input_copy)
            finished = subprocess.call(command, env=engine_environment(engine), cwd=CACHE_ROOT) == 0
        finally:
            input_copy.unlink(missing_ok=True)
        if not finished or not scratch.is_file():
            fail(EXIT_INVALID_OUTPUT, "engine run failed on the %s%s" % (device, advice))
        with Image.open(scratch) as rendered:
            image = rendered.convert("RGB")
        scratch.unlink()
        check_not_blank(image, advice)
        yield seed, image, time.time() - started, device


# ---- output ----------------------------------------------------------------------------------

def fit_to_size(image, width, height, anchor_x, anchor_y):
    """Cover the target box, cut at the anchor (0.0 left or top, 1.0 right or bottom), resize to the exact size."""
    from PIL import Image

    scale = max(width / image.width, height / image.height)
    resized = image.resize((round(image.width * scale), round(image.height * scale)), Image.LANCZOS)
    left = round((resized.width - width) * anchor_x)
    top = round((resized.height - height) * anchor_y)
    return resized.crop((left, top, left + width, top + height))


def output_path(out_argument, basename, image_format, index, count, overwrite):
    target = Path(out_argument).expanduser()
    if target.suffix.lower() in (".png", ".jpg", ".jpeg"):
        directory, stem = target.parent, target.stem
    else:
        directory, stem = target, basename
    directory.mkdir(parents=True, exist_ok=True)
    suffix = "" if count == 1 else "_%02d" % (index + 1)
    candidate = directory / ("%s%s.%s" % (stem, suffix, image_format))
    serial = 2
    # WHY: never overwrite an earlier result unless asked
    while candidate.exists() and not overwrite:
        candidate = directory / ("%s%s_%d.%s" % (stem, suffix, serial, image_format))
        serial += 1
    return candidate


def save(image, destination, image_format):
    try:
        if image_format == "jpg":
            image.convert("RGB").save(destination, "JPEG", quality=JPEG_QUALITY)
        else:
            image.convert("RGB").save(destination, "PNG")
    except OSError as error:
        fail(EXIT_WRITE, "could not save %s (%s)" % (destination, error))


def verify_image(path, image_format, expected_size):
    """Check file size, magic bytes, and pixel size right after saving."""
    from PIL import Image

    size_bytes = path.stat().st_size
    if size_bytes < MIN_OUTPUT_BYTES:
        fail(EXIT_INVALID_OUTPUT, "%s is %d bytes, below %d" % (path, size_bytes, MIN_OUTPUT_BYTES))
    with open(path, "rb") as handle:
        head = handle.read(8)
    if not head.startswith(MAGIC_BYTES[image_format]):
        fail(EXIT_INVALID_OUTPUT, "%s has magic bytes %s, expected %s" % (path, head[:4].hex(), MAGIC_BYTES[image_format].hex()))
    with Image.open(path) as saved:
        actual = saved.size
    if max(abs(actual[0] - expected_size[0]), abs(actual[1] - expected_size[1])) > SIZE_TOLERANCE_PIXELS:
        fail(EXIT_INVALID_OUTPUT, "%s is %dx%d, expected %dx%d" % (path, actual[0], actual[1], *expected_size))


# ---- entry point -----------------------------------------------------------------------------

def custom_steps(text):
    value = int(text)
    if not 1 <= value <= MAX_CUSTOM_STEPS:
        raise argparse.ArgumentTypeError("steps must be within 1-%d" % MAX_CUSTOM_STEPS)
    return value


def custom_guidance(text):
    value = float(text)
    if not 0.0 <= value <= MAX_CUSTOM_GUIDANCE:
        raise argparse.ArgumentTypeError("guidance must be within 0-%g" % MAX_CUSTOM_GUIDANCE)
    return value


def image_strength(text):
    value = float(text)
    if not 0.0 < value <= 1.0:
        raise argparse.ArgumentTypeError("strength must be above 0 and up to 1")
    return value


def parse_arguments(argv):
    parser = argparse.ArgumentParser(description="local text-to-image, raw model output")
    parser.add_argument("--check", action="store_true",
                        help="measure this machine and print the recommended generation setting, no image")
    parser.add_argument("--prompt", help="English prompt, required unless --check or --layout")
    parser.add_argument("--layout", help="layout draft JSON of moss-image, takes the place of --prompt and sets the ratio")
    parser.add_argument("--text-render", dest="text_render", choices=("off", "on"),
                        help="the answer on text in the image, recorded in the result JSON (off: text_overlay.py draws the "
                             "text, on: the model draws it)")
    parser.add_argument("--out", help="output directory or file path, required unless --check")
    parser.add_argument("--name", help="base file name (default: first words of the prompt)")
    parser.add_argument("--format", default="png", choices=["png", "jpg"])
    parser.add_argument("--width", type=int, help="final width; with --height, crops to the ratio then resizes")
    parser.add_argument("--height", type=int)
    parser.add_argument("--anchor-x", dest="anchor_x", type=float, default=0.5, help="crop anchor 0.0 left to 1.0 right")
    parser.add_argument("--anchor-y", dest="anchor_y", type=float, default=0.5, help="crop anchor 0.0 top to 1.0 bottom")
    parser.add_argument("--seed", type=int, default=DEFAULT_SEED)
    parser.add_argument("--count", type=int, default=1, help="images from one model load, seed +1 each")
    parser.add_argument("--preset", default=DEFAULT_PRESET, choices=sorted(PRESETS))
    parser.add_argument("--gen-setting", dest="gen_setting", default=OPTIMIZED, choices=GEN_SETTINGS,
                        help="optimized (used when omitted): tuned steps and 4-bit files, default: the model "
                             "publisher's default steps and 8-bit files, custom: the default setting changed by "
                             "--steps, --guidance, --dtype, --quant, --mmap, --text-encoder, --step-lora")
    parser.add_argument("--steps", type=custom_steps, help="custom setting: step count")
    parser.add_argument("--guidance", type=custom_guidance, help="custom setting: guidance, SD 1.5 family presets and moss-image")
    parser.add_argument("--step-lora", dest="step_lora", choices=ON_OFF,
                        help="custom setting: 4-step LoRA of moss-image, on starts from its optimized setting")
    parser.add_argument("--quant", choices=QUANT_LEVELS, help="custom setting: quantization level, engine presets")
    parser.add_argument("--mmap", choices=("on", "off"), help="custom setting: memory mapping, engine presets (on when omitted)")
    parser.add_argument("--text-encoder", dest="text_encoder", choices=QUANT_LEVELS,
                        help="custom setting: text encoder quantization, engine presets (follows --quant when omitted)")
    parser.add_argument("--dtype", default="auto", choices=["auto", "fp32", "bf16"],
                        help="SD 1.5 family presets, a custom value in the custom setting")
    parser.add_argument("--resolution", default=OPTIMIZED, choices=RESOLUTIONS,
                        help="optimized (used when omitted): the tuned size, default: the training resolution of the "
                             "model, custom: the size given with --resolution-size")
    parser.add_argument("--resolution-size", dest="resolution_size", type=parse_resolution_size,
                        help="custom resolution: one number or WxH, its pixel count is kept (square for the "
                             "SD 1.5 family, the target ratio for the engine presets)")
    parser.add_argument("--image", help="input image, needs --task; the result keeps its ratio")
    parser.add_argument("--task", choices=IMAGE_TASKS, help="what to do with the input image, required with --image")
    parser.add_argument("--source-keep", dest="source_keep", choices=SOURCE_KEEPS,
                        help="with --task style on Standard and High quality: how much of the original to keep "
                             "(%s when omitted)" % DEFAULT_SOURCE_KEEP)
    parser.add_argument("--strength", type=image_strength,
                        help="with --image on Standard and High quality: 0-1, replaces the --source-keep value")
    parser.add_argument("--threads", type=int, default=0, help="0 uses all logical cores")
    parser.add_argument("--device", default=AUTO, choices=DEVICE_CHOICES,
                        help="auto runs on the CPU and speeds up with a supported GPU, cpu always runs on the CPU")
    parser.add_argument("--overwrite", action="store_true")
    return parser.parse_args(argv)


def validate(args):
    if not ((args.prompt or args.layout) and args.out):
        fail(EXIT_ARGUMENT, "--prompt or --layout, and --out are required unless --check")
    if args.layout and (args.preset not in LAYOUT_PRESETS or args.prompt or args.image):
        fail(EXIT_ARGUMENT, "--layout goes only with --preset %s and without --prompt or --image" % ", ".join(LAYOUT_PRESETS))
    if args.text_render and args.preset not in TEXT_PRESETS:
        fail(EXIT_ARGUMENT, "--text-render needs --preset, one of %s" % ", ".join(TEXT_PRESETS))
    if bool(args.width) != bool(args.height):
        fail(EXIT_ARGUMENT, "--width and --height go together")
    if args.width and (args.width <= 0 or args.height <= 0):
        fail(EXIT_ARGUMENT, "--width and --height must be positive")
    if args.count < 1:
        fail(EXIT_ARGUMENT, "--count must be 1 or more")
    if args.gen_setting != CUSTOM and (args.steps or args.guidance is not None or args.quant or args.mmap
                                       or args.text_encoder or args.step_lora):
        fail(EXIT_ARGUMENT, "--steps, --guidance, --quant, --mmap, --text-encoder, and --step-lora go with "
             "--gen-setting custom")
    if not (0.0 <= args.anchor_x <= 1.0 and 0.0 <= args.anchor_y <= 1.0):
        fail(EXIT_ARGUMENT, "--anchor-x and --anchor-y must be within 0.0-1.0")
    validate_resolution(args)


def validate_resolution(args):
    if args.resolution == CUSTOM and not args.resolution_size:
        fail(EXIT_ARGUMENT, "--resolution custom needs --resolution-size, the size the user named")
    if args.resolution != CUSTOM and args.resolution_size:
        fail(EXIT_ARGUMENT, "--resolution-size goes with --resolution custom")


def load_draft(args):
    """The layout draft, checked against the target size.

    WHY: a target of another ratio would cut the picture after generation, and the boxes of the draft would no longer
         lie where text_overlay.py looks for them.
    """
    # WHY: layout_prompt.py takes its helpers from this file, so it is imported only where a draft is used
    from layout_prompt import read_draft

    draft = read_draft(args.layout)
    ratio = draft["width"] / draft["height"]
    if args.width and abs(args.width / args.height / ratio - 1) > LAYOUT_RATIO_TOLERANCE:
        fail(EXIT_ARGUMENT, "--width and --height need the ratio of the layout draft, %dx%d" % (draft["width"], draft["height"]))
    return draft


def target_ratio(args):
    """Ratio of the engine presets: the target size, the custom size the user named, then the default ratio."""
    if args.width:
        return args.width, args.height
    return args.resolution_size or ENGINE_DEFAULT_RATIO


def main(argv=None):
    args = parse_arguments(argv)
    preset = PRESETS[args.preset]
    if args.check:
        validate_resolution(args)
        custom = custom_values(preset, args) if args.gen_setting == CUSTOM else None
        # WHY: --preset names the preset of the custom values only, a check without them covers every preset of the task
        check_image_flags(args, preset_named=bool(custom or args.resolution == CUSTOM))
        sizes = (args.preset, args.resolution_size) if args.resolution == CUSTOM else None
        if sizes:
            # WHY: an SD 1.5 family edge out of range is reported here, before a long run
            generation_size(args.preset, CUSTOM, args.resolution_size, target_ratio(args))
        check_machine((args.preset, custom) if custom else None, sizes, target_ratio(args),
                      (args.task, args.source_keep or DEFAULT_SOURCE_KEEP) if args.image else None,
                      read_input_image(args.image).size if args.image else None)
        return 0
    validate(args)
    draft = load_draft(args) if args.layout else None
    values = resolve_values(preset, args)
    image_input = load_image_input(args)
    if image_input:
        size = image_generation_size(args.preset, args.resolution, args.resolution_size, image_input["image"].size)
        if image_input["strength"] and preset["backend"] == "diffusers":
            check_steps(values["steps"], image_input["strength"])
    else:
        ratio = (draft["width"], draft["height"]) if draft else target_ratio(args)
        size = generation_size(args.preset, args.resolution, args.resolution_size, ratio)
    if draft:
        from layout_prompt import prompt_at

        args.prompt, args.name = prompt_at(draft, size), args.name or Path(args.layout).stem
    if values.get("step_lora") == "on" and args.steps is None:
        values["steps"] = step_lora_steps(size[0] * size[1])
    render = render_with_sdcpp if preset["backend"] == "sdcpp" else render_with_diffusers
    basename = args.name or SAFE_NAME_PATTERN.sub("_", " ".join(args.prompt.split()[:6]).lower()).strip("_")[:60] or "image"
    for index, (seed, image, seconds, device) in enumerate(render(preset, args, values, size, image_input)):
        if args.width:
            image = fit_to_size(image, args.width, args.height, args.anchor_x, args.anchor_y)
        destination = output_path(args.out, basename, args.format, index, args.count, args.overwrite)
        save(image, destination, args.format)
        verify_image(destination, args.format, image.size)
        print(json.dumps({"path": str(destination), "prompt": args.prompt, "seed": seed, "preset": args.preset,
                          "gen_setting": args.gen_setting, "steps": values["steps"], "guidance": values["guidance"],
                          **{key: value for key, value in (("step_lora", values.get("step_lora")),
                                                           ("text_render", args.text_render), ("layout", args.layout))
                             if value is not None},
                          "device": device,
                          "resolution": args.resolution,
                          "generation_size": "%dx%d" % size, "size": "%dx%d" % image.size,
                          "seconds": round(seconds, 1), **image_input_report(image_input)}, ensure_ascii=False), flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
