"""Shared paths, exit codes, and checks for the image-gen scripts.

WHY: every script must use the same cache root, the same preflight rule, and the same
     output checks, otherwise one script could write where another one deletes.
HOW: import this module first. It points the Hugging Face cache at a folder owned by
     this skill, unless the user named a folder for the models of all Hugging Face tools.
"""
import argparse
import json
import math
import os
import platform
import shutil
import subprocess
import sys
from contextlib import contextmanager
from pathlib import Path

# WHY: one root for everything this skill downloads, overridable for shared machines
CACHE_ROOT = Path(os.environ.get("IMAGE_GEN_HOME", str(Path.home() / ".cache" / "image-gen"))).expanduser().absolute()
# WHY: a user may keep the models of all Hugging Face tools in one folder, and that choice holds here too. A folder named
#      for this skill is the more specific choice and comes first, without either the models stay below the cache root
MODEL_FOLDER_VARIABLES = ("HF_HUB_CACHE", "HUGGINGFACE_HUB_CACHE", "HF_HOME")
SHARED_MODEL_CACHE = not os.environ.get("IMAGE_GEN_HOME") and any(map(os.environ.get, MODEL_FOLDER_VARIABLES))
# WHY: must be set before huggingface_hub or diffusers is imported, they read it once at import
if not SHARED_MODEL_CACHE:
    os.environ["HF_HOME"] = str(CACHE_ROOT / "hf")
    os.environ["HF_HUB_CACHE"] = str(CACHE_ROOT / "hf" / "hub")
# WHY: the same order as huggingface_hub, so the disk check and cache.py look where the models are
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

PREFLIGHT_FILENAME = "preflight.json"
IMAGE_SUFFIXES = (".png", ".jpg", ".jpeg")

EXIT_OK = 0
EXIT_QUERY_OR_ARGUMENT = 2
EXIT_NETWORK_FAILURE = 3
EXIT_MISSING_DEPENDENCY = 4
EXIT_WRITE_FAILURE = 5
EXIT_RESOURCE_SHORTAGE = 6
EXIT_INVALID_OUTPUT = 7
EXIT_INTEGRITY_FAILURE = 8
EXIT_UNSUPPORTED_PLATFORM = 9

# WHY: a saved file under 10KB or with wrong magic bytes means a failed write or an empty image
MIN_OUTPUT_BYTES = 10 * 1024
MAGIC_BYTES = {"png": b"\x89PNG", "jpg": b"\xff\xd8\xff"}
SIZE_TOLERANCE_PIXELS = 8

# WHY: every step runs on the CPU, auto adds the speed of a supported GPU, cpu keeps the run on the CPU for sizes
#      larger than the GPU memory holds or a CPU that is faster than an integrated GPU
DEVICE_CHOICES = ("auto", "cpu")
AUTO, CPU = DEVICE_CHOICES
GPU = "gpu"

# Pinned stable-diffusion.cpp release of the engine presets, one prebuilt archive per platform, each checked by
# SHA-256 before use. Keys are (platform.system(), platform.machine()).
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


# Total RAM (GB) needed per preset in float32 and in bfloat16:
# float32 weight files plus working memory during generation. Shared by generate.py and probe.py.
MEMORY_REQUIREMENTS_GB = {
    "dreamshaper-8-lcm": {"fp32": 6.0, "bf16": 3.5},
    "sdxs": {"fp32": 3.5, "bf16": 2.5},
    "tiny-sd": {"fp32": 4.0, "bf16": 3.0},
}

# WHY: the optimized setting keeps the tuned values that shorten CPU time and fit small memory, the default
#      setting uses the model publisher's default steps with 8-bit files, and the custom setting changes only
#      the values the user names and takes the rest from the default setting
GEN_SETTINGS = ("optimized", "default", "custom")
OPTIMIZED, MODEL_DEFAULT, CUSTOM = GEN_SETTINGS

# Steps and guidance of the SD 1.5 family presets in the optimized and default settings, shared by
# generate.py and probe.py so the estimate and the run use the same values. Sources: references/models.md.
DIFFUSERS_SETTING_VALUES = {
    # WHY: optimized uses 3 steps to shorten CPU time, LCM still converges there because it is distilled
    #      for few steps; default is the model card example
    "dreamshaper-8-lcm": {OPTIMIZED: {"steps": 3, "guidance": 1.5}, MODEL_DEFAULT: {"steps": 15, "guidance": 2.0}},
    # WHY: one-step distilled model, the model card requires 1 step and guidance 0
    "sdxs": {OPTIMIZED: {"steps": 1, "guidance": 0.0}, MODEL_DEFAULT: {"steps": 1, "guidance": 0.0}},
    # WHY: the model card gives no inference values, both settings keep the values tuned for stable shapes
    "tiny-sd": {OPTIMIZED: {"steps": 16, "guidance": 7.5}, MODEL_DEFAULT: {"steps": 16, "guidance": 7.5}},
}
# Steps and guidance of the engine presets in the optimized and default settings, shared like the values above.
ENGINE_SETTING_VALUES = {
    # WHY: FLUX.2 klein (upstream example) and Z-Image Turbo (the evaluation count in the model card) are distilled
    #      for these step counts without guidance, so both settings keep them
    "flux2-klein-4b": {OPTIMIZED: {"steps": 4, "guidance": 1.0}, MODEL_DEFAULT: {"steps": 4, "guidance": 1.0}},
    "z-image-turbo": {OPTIMIZED: {"steps": 8, "guidance": 1.0}, MODEL_DEFAULT: {"steps": 8, "guidance": 1.0}},
    # WHY: the default setting holds the model card values, the optimized one adds a distillation LoRA (step_lora) that
    #      needs four steps and no guidance
    "moss-image": {OPTIMIZED: {"steps": 4, "guidance": 1.0, "step_lora": "on"},
                   MODEL_DEFAULT: {"steps": 50, "guidance": 3.0, "step_lora": "off"}},
}
# WHY: the card of the step LoRA asks for more steps above the 1024x1024 it was trained at, here (pixel count, steps)
STEP_LORA_LADDER = ((1024 * 1024, 4), (1536 * 1024, 6), (2048 * 2048, 8))
# WHY: the engine presets pin 4-bit and 8-bit files, the optimized setting loads 4-bit and the default setting 8-bit
QUANT_LEVELS = ("q4", "q8")
SETTING_QUANT = {OPTIMIZED: "q4", MODEL_DEFAULT: "q8"}
# Total RAM (GB) the engine presets need with the 8-bit files: the peak memory of one image plus 0.5GB, rounded up.
# 4-bit files are read through memory mapping and keep running below their peak, more slowly, so they have no minimum.
ENGINE_8BIT_MEMORY_GB = {
    "flux2-klein-4b": 7.0,
    "z-image-turbo": 8.0,
}
# WHY: the 8-bit files of MOSS-Image were never run, so both settings load its 4-bit files
ENGINE_4BIT_ONLY = ("moss-image",)

# Values the custom setting may change. Memory mapping (engine presets) stays on unless the user turns it off.
DIFFUSERS_CUSTOM_KEYS = ("steps", "guidance", "dtype")
ENGINE_CUSTOM_KEYS = ("steps", "quant", "mmap", "text_encoder")
# WHY: the other engine presets are distilled for fixed steps without guidance. MOSS-Image takes both values itself,
#      step_lora=on starts from its optimized setting, off from the model card values
MOSS_CUSTOM_KEYS = ("steps", "guidance", "step_lora", "mmap")
ON_OFF = ("on", "off")
DTYPES = ("fp32", "bf16")
MMAP_CHOICES = ("on", "off")
# Total RAM (GB) the engine presets need with memory mapping turned off, by quantization level: the peak memory
# of one image with the weights copied into RAM plus 0.5GB, rounded up.
# WHY: a text encoder level different from quant was not measured, so the higher of the two levels applies
ENGINE_NO_MMAP_MEMORY_GB = {
    "flux2-klein-4b": {"q4": 7.0, "q8": 10.0},
    "z-image-turbo": {"q4": 7.0, "q8": 12.0},
    # WHY: MOSS-Image was not run without memory mapping, the sum of its generation files stands for the peak
    "moss-image": {"q4": 11.0},
}
# WHY: bounds that stop a typo such as an extra zero from starting a run of hours
MAX_CUSTOM_STEPS = 50
MAX_CUSTOM_GUIDANCE = 20.0

# WHY: the generation resolution is asked apart from the generation setting because it changes the composition
#      as well as the time, the same seed at another size gives another picture. Its answers use the same three
#      names: optimized keeps the tuned size, default is the training resolution of the model, custom is the
#      size the user names.
RESOLUTIONS = GEN_SETTINGS
# Square edge of the SD 1.5 family presets. Their training images were square 512x512 crops, so they generate
# square images and other ratios are cut from the square. Sources: references/models.md.
DIFFUSERS_EDGES = {
    "dreamshaper-8-lcm": {OPTIMIZED: 512, MODEL_DEFAULT: 512},
    "sdxs": {OPTIMIZED: 512, MODEL_DEFAULT: 512},
    # WHY: the model card trains at 512, the optimized edge keeps the tuned CPU time
    "tiny-sd": {OPTIMIZED: 384, MODEL_DEFAULT: 512},
}
# WHY: objects come out incomplete below the training edge and repeat above it, the range keeps custom edges
#      near it. Multiples of 64 keep the latent divisible through every down-sampling of the U-Net.
DIFFUSERS_EDGE_RANGE = (256, 768)
DIFFUSERS_EDGE_MULTIPLE = 64
# WHY: the DreamShaper model card states that versions from 6 on generate directly at a height of 1024, so Standard
#      takes a custom portrait size up to that height as it is. Other shapes and presets follow the square rule.
PORTRAIT_PRESETS = ("dreamshaper-8-lcm",)
PORTRAIT_MAX_HEIGHT = 1024
# Pixel count of the engine presets. Both models were trained on several aspect ratios, so they generate at the
# ratio of the target and the resolution sets only the pixel count. Optimized keeps the pixel count of 384x512,
# default is the 1024x1024 of the model card examples.
ENGINE_PIXELS = {OPTIMIZED: 384 * 512, MODEL_DEFAULT: 1024 * 1024}
# WHY: the MOSS-Image user guide supports output from 512x512 on, so its optimized resolution and its smallest custom size
#      start there
ENGINE_OPTIMIZED_PIXELS = {"moss-image": 512 * 512}
ENGINE_SIDE_MULTIPLE = 16
ENGINE_MIN_SIDE = 256
# WHY: the largest pixel count each model document states, independent of the machine: the FLUX.2 documents state
#      output up to 4MP, the Z-Image technical report states generation up to the 1k-1.5k range. Time and memory
#      on a given machine are judged by the estimates and the memory check, not by this bound.
ENGINE_MAX_PIXELS = {"flux2-klein-4b": 2048 * 2048, "z-image-turbo": 1536 * 1536, "moss-image": 2048 * 2048}
# WHY: the model documents give no ratio range, so generation stays within 1:2-2:1 and wider targets are cut
ENGINE_MAX_RATIO = 2.0
# WHY: the ratio used before the resolution answer existed, kept when the request has no target ratio
ENGINE_DEFAULT_RATIO = (3, 4)
CUSTOM_MIN_PIXELS = 256 * 256
CUSTOM_MAX_PIXELS = max(ENGINE_MAX_PIXELS.values())
# Extra total RAM (GB) per megapixel above the optimized resolution: the growth of the peak memory of generation
# between sizes, applied on top of each requirement above. Below the optimized resolution the requirement stays.
DIFFUSERS_MEMORY_GB_PER_MEGAPIXEL = {
    "dreamshaper-8-lcm": {"fp32": 3.9, "bf16": 2.78},
    "sdxs": {"fp32": 1.11, "bf16": 0.93},
    "tiny-sd": {"fp32": 4.05, "bf16": 2.6},
}
# WHY: the engine keeps working memory small with flash attention and tiled VAE decoding, the measured growth
#      applies to every quantization level and memory mapping choice. The largest growth measured up to the
#      document limit of each model is used, growth is uneven between sizes
ENGINE_MEMORY_GB_PER_MEGAPIXEL = {"flux2-klein-4b": 0.64, "z-image-turbo": 0.46, "moss-image": 1.03}
MEMORY_STEP_GB = 0.5

# What the user wants done with an input image: a line drawing turned into a picture, an edit told in words,
# another art style over the same composition, or one part changed while the rest stays. Read only for a request
# with an input image, a text request has no task.
IMAGE_TASKS = ("sketch", "edit", "style", "region")
SKETCH, EDIT, STYLE, REGION = IMAGE_TASKS
# WHY: a reference image is read next to the prompt, so the model redraws from it as the words ask. An initial image
#      is noised and denoised again, so the strength decides how much of it remains. Each model takes one of the two.
REFERENCE, INITIAL = "reference", "initial"
IMAGE_INPUT_MODES = {"flux2-klein-4b": REFERENCE, "moss-image": REFERENCE, "dreamshaper-8-lcm": INITIAL,
                     "z-image-turbo": INITIAL}
# Presets that carry out each task, the recommended one first. region_fix.py carries out a region task without a preset.
# WHY: an initial image keeps its colours and shapes together, a strength high enough to paint over blank paper or to
#      follow an edit also loses the composition. Light runs a single step, which leaves nothing for a strength to share.
IMAGE_TASK_PRESETS = {
    SKETCH: ("moss-image", "flux2-klein-4b"),
    EDIT: ("flux2-klein-4b", "moss-image"),
    STYLE: ("flux2-klein-4b", "moss-image", "z-image-turbo", "dreamshaper-8-lcm"),
    REGION: ("flux2-klein-4b", "moss-image"),
}
# Answers on face restoration and region redrawing that hand the area to an engine preset, by the preset that runs
PRESET_METHODS = {"precise": "flux2-klein-4b", "graphic": "moss-image"}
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


def log(message):
    """Progress goes to stderr so stdout stays machine readable."""
    print(message, file=sys.stderr, flush=True)


def fail(exit_code, message):
    log("ERROR: " + message)
    sys.exit(exit_code)


def free_disk_gb(path):
    """Free space on the disk that holds this folder, which may not exist yet."""
    while not path.exists():
        path = path.parent
    return shutil.disk_usage(path).free / 1024 ** 3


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
        fail(EXIT_RESOURCE_SHORTAGE, "this size is larger than the GPU memory holds, rerun with --device cpu "
             "to generate it on the CPU")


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


def output_directory(out_argument):
    """--out may be a directory or a file path, the preflight record lives in the directory."""
    target = Path(out_argument).expanduser()
    return target.parent if target.suffix.lower() in IMAGE_SUFFIXES else target


def load_preflight(out_argument):
    """Stop when the pre-generation answers were never recorded.

    WHY: post-processing choices are not generation arguments, so a skipped question would
         still produce an image. A missing record file turns the skipped question into an exit code.
    """
    record_path = output_directory(out_argument) / PREFLIGHT_FILENAME
    if not record_path.is_file():
        fail(EXIT_QUERY_OR_ARGUMENT,
             "%s not found. Ask the pre-generation questions, record the answers with "
             "scripts/preflight.py, then generate." % record_path)
    return json.loads(record_path.read_text(encoding="utf-8"))


def parse_gen_custom(text):
    """'steps=6,guidance=2' -> {"steps": 6, "guidance": 2.0}. Raises ValueError that names the problem."""
    values = {}
    for item in filter(None, (part.strip() for part in text.split(","))):
        key, separator, raw = (piece.strip() for piece in item.partition("="))
        if not separator or key not in DIFFUSERS_CUSTOM_KEYS + ENGINE_CUSTOM_KEYS + MOSS_CUSTOM_KEYS:
            raise ValueError("unknown item %r, use key=value with steps, guidance, dtype, quant, mmap, text_encoder, "
                             "or step_lora" % item)
        if key in values:
            raise ValueError("%s is given twice" % key)
        values[key] = parse_custom_value(key, raw)
    if not values:
        raise ValueError("name at least one value, for example steps=6")
    return values


def parse_custom_value(key, raw):
    try:
        if key == "steps":
            value = int(raw)
            if 1 <= value <= MAX_CUSTOM_STEPS:
                return value
        elif key == "guidance":
            value = float(raw)
            if 0.0 <= value <= MAX_CUSTOM_GUIDANCE:
                return value
        elif raw in {"dtype": DTYPES, "quant": QUANT_LEVELS, "mmap": MMAP_CHOICES, "text_encoder": QUANT_LEVELS,
                      "step_lora": ON_OFF}[key]:
            return raw
    except ValueError:
        pass
    limits = {"steps": "a whole number within 1-%d" % MAX_CUSTOM_STEPS,
              "guidance": "a number within 0-%g" % MAX_CUSTOM_GUIDANCE,
              "dtype": " or ".join(DTYPES), "quant": " or ".join(QUANT_LEVELS), "mmap": " or ".join(MMAP_CHOICES),
              "text_encoder": " or ".join(QUANT_LEVELS), "step_lora": " or ".join(ON_OFF)}
    raise ValueError("%s=%s is invalid, use %s" % (key, raw, limits[key]))


def engine_custom_keys(preset_name):
    """The values the custom setting may change on this engine preset."""
    return MOSS_CUSTOM_KEYS if preset_name in ENGINE_4BIT_ONLY else ENGINE_CUSTOM_KEYS


def setting_quant(preset_name, gen_setting):
    """Quantization level a generation setting loads on this engine preset."""
    return QUANT_LEVELS[0] if preset_name in ENGINE_4BIT_ONLY else SETTING_QUANT[gen_setting]


def optimized_engine_pixels(preset_name):
    return ENGINE_OPTIMIZED_PIXELS.get(preset_name, ENGINE_PIXELS[OPTIMIZED])


def step_lora_steps(pixels):
    """Steps the step LoRA needs at this pixel count."""
    return next((steps for limit, steps in STEP_LORA_LADDER if pixels <= limit), STEP_LORA_LADDER[-1][1])


def higher_quant(*levels):
    """The higher quantization level, used where a mixed combination has no measured memory requirement."""
    return max(levels, key=QUANT_LEVELS.index)


def recorded_gen_setting(record):
    """The generation setting the user chose and its custom values, stop when the record has none.

    WHY: steps and weight precision change both the waiting time and the result,
         so a run without the user's answer must not fall back to a setting silently.
    """
    setting = record.get("gen_setting")
    if setting not in GEN_SETTINGS:
        fail(EXIT_QUERY_OR_ARGUMENT, "preflight.json has no generation setting answer, "
             "ask the user and rerun preflight.py with --gen-setting")
    return setting, record.get("gen_custom") or {}


def parse_resolution_custom(text):
    """'768' or '1024x576' -> (width, height). Raises ValueError that names the problem."""
    parts = text.lower().replace(" ", "").split("x")
    try:
        width, height = (int(parts[0]), int(parts[0])) if len(parts) == 1 else (int(parts[0]), int(parts[1]))
    except (ValueError, IndexError):
        raise ValueError("size %r is invalid, use one number such as 768 or WxH such as 1024x576" % text)
    if len(parts) > 2 or width <= 0 or height <= 0:
        raise ValueError("size %r is invalid, use one number such as 768 or WxH such as 1024x576" % text)
    if not CUSTOM_MIN_PIXELS <= width * height <= CUSTOM_MAX_PIXELS:
        raise ValueError("size %dx%d is outside %d-%d pixels in total" % (width, height, CUSTOM_MIN_PIXELS,
                                                                          CUSTOM_MAX_PIXELS))
    return width, height


def recorded_resolution(record):
    """The generation resolution the user chose and its custom size, stop when the record has none.

    WHY: the resolution changes the composition and the waiting time, so a run without the user's answer
         must not fall back to a size silently.
    """
    resolution = record.get("resolution")
    if resolution not in RESOLUTIONS:
        fail(EXIT_QUERY_OR_ARGUMENT, "preflight.json has no generation resolution answer, "
             "ask the user and rerun preflight.py with --resolution")
    custom = record.get("resolution_custom")
    return resolution, (custom["width"], custom["height"]) if custom else None


def diffusers_size(preset_name, resolution, custom_size):
    """Width and height of an SD 1.5 family preset: a square edge, or a custom portrait size of PORTRAIT_PRESETS.

    A custom size of another shape keeps its pixel count in a square.
    Raises ValueError when the custom size falls outside the range of the preset.
    """
    if resolution != CUSTOM:
        edge = DIFFUSERS_EDGES[preset_name][resolution]
        return edge, edge
    width, height = custom_size
    step = DIFFUSERS_EDGE_MULTIPLE
    low, high = DIFFUSERS_EDGE_RANGE
    if preset_name in PORTRAIT_PRESETS and height > width:
        size = (round(width / step) * step, round(height / step) * step)
        if not (low <= size[0] <= high and size[0] <= size[1] <= PORTRAIT_MAX_HEIGHT):
            raise ValueError("%s takes portrait sizes with a width of %d-%d and a height up to %d, %dx%d gives %dx%d"
                             % (preset_name, low, high, PORTRAIT_MAX_HEIGHT, width, height, size[0], size[1]))
        return size
    edge = round((width * height) ** 0.5 / step) * step
    if not low <= edge <= high:
        raise ValueError("%s generates square images with an edge of %d-%d, %dx%d gives an edge of %d"
                         % (preset_name, low, high, width, height, edge))
    return edge, edge


def clamp_ratio(ratio):
    """Ratio as a float within 1:ENGINE_MAX_RATIO and ENGINE_MAX_RATIO:1."""
    value = ratio[0] / ratio[1]
    return min(max(value, 1 / ENGINE_MAX_RATIO), ENGINE_MAX_RATIO)


def engine_size(pixels, ratio, max_pixels):
    """Width and height in multiples of 16 near the pixel count at the ratio, never above max_pixels."""
    value = clamp_ratio(ratio)
    step = ENGINE_SIDE_MULTIPLE
    width = max(ENGINE_MIN_SIDE, round((pixels * value) ** 0.5 / step) * step)
    height = max(ENGINE_MIN_SIDE, round((pixels / value) ** 0.5 / step) * step)
    while width * height > max_pixels:
        if width >= height:
            width -= step
        else:
            height -= step
    return width, height


def engine_pixels(preset_name, resolution, custom_size):
    """Pixel count of an engine preset: the pixel count of the setting, or of the custom size.

    Raises ValueError when a custom size is outside the pixel counts the model document states.
    """
    if resolution != CUSTOM:
        return optimized_engine_pixels(preset_name) if resolution == OPTIMIZED else ENGINE_PIXELS[resolution]
    pixels, limit = custom_size[0] * custom_size[1], ENGINE_MAX_PIXELS[preset_name]
    if pixels > limit:
        raise ValueError("%s takes up to %d pixels in total, %dx%d has %d" % (preset_name, limit, custom_size[0],
                                                                            custom_size[1], pixels))
    if pixels < ENGINE_OPTIMIZED_PIXELS.get(preset_name, 0):
        raise ValueError("%s takes %d pixels in total or more, %dx%d has %d"
                         % (preset_name, ENGINE_OPTIMIZED_PIXELS[preset_name], custom_size[0], custom_size[1], pixels))
    return pixels


def extra_megapixels(pixels, optimized_pixels):
    return max(0, pixels - optimized_pixels) / 1e6


def round_up_memory(gigabytes):
    return math.ceil(round(gigabytes, 3) / MEMORY_STEP_GB) * MEMORY_STEP_GB


def diffusers_memory_gb(preset_name, weights, pixels):
    """Total RAM (GB) an SD 1.5 family preset needs at this pixel count, weights fp32, bf16, or fp16."""
    # WHY: fp16, the GPU precision, passes through RAM at the same size as bf16
    weights = "fp32" if weights == "fp32" else "bf16"
    extra = extra_megapixels(pixels, DIFFUSERS_EDGES[preset_name][OPTIMIZED] ** 2)
    return round_up_memory(MEMORY_REQUIREMENTS_GB[preset_name][weights]
                           + extra * DIFFUSERS_MEMORY_GB_PER_MEGAPIXEL[preset_name][weights])


def engine_memory_gb(preset_name, quant, mmap, text_encoder, pixels):
    """Total RAM (GB) an engine preset needs at this pixel count, 0.0 where no minimum applies.

    WHY: 4-bit files with memory mapping keep running below their peak, more slowly, so only the working
         memory added by a larger size counts for them.
    """
    if mmap == "off":
        base = ENGINE_NO_MMAP_MEMORY_GB[preset_name][higher_quant(quant, text_encoder)]
    elif quant == "q8":
        base = ENGINE_8BIT_MEMORY_GB[preset_name]
    else:
        base = 0.0
    extra = extra_megapixels(pixels, optimized_engine_pixels(preset_name)) * ENGINE_MEMORY_GB_PER_MEGAPIXEL[preset_name]
    return round_up_memory(base + extra) if base + extra else 0.0


def parse_ratio(text):
    """'16:9' -> (16, 9). Raises ValueError that names the problem."""
    try:
        unit_w, unit_h = (int(part) for part in text.split(":"))
    except ValueError:
        raise ValueError("ratio must be W:H with positive whole numbers, for example 16:9")
    if unit_w <= 0 or unit_h <= 0:
        raise ValueError("ratio must be W:H with positive whole numbers, for example 16:9")
    return unit_w, unit_h


def check_custom_keys(custom, allowed, preset_name):
    """WHY: a value the preset cannot use would be ignored silently, so stop and ask again."""
    unused = sorted(set(custom) - set(allowed))
    if unused:
        fail(EXIT_QUERY_OR_ARGUMENT, "%s does not take %s in a custom setting, it takes %s. "
             "Ask again and rerun preflight.py" % (preset_name, ", ".join(unused), ", ".join(allowed)))


def strength_argument(text):
    """'0.55' -> 0.55, above 0 and up to 1, for the --strength option of both generation scripts."""
    try:
        value = float(text)
    except ValueError:
        value = 0.0
    if not 0.0 < value <= 1.0:
        raise argparse.ArgumentTypeError("strength must be a number above 0 and up to 1, for example 0.55")
    return value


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
        fail(EXIT_QUERY_OR_ARGUMENT, "cannot read the input image (%s), give a PNG or JPEG file" % error)


def input_image_size(pixels, source_size, step, max_pixels):
    """Width and height in multiples of step near the pixel count, at the ratio of the input image.

    WHY: the shorter side is tried one step around its exact length and the size closest to the ratio wins,
         so fitting the input cuts only a sliver of it.
    """
    ratio = max(source_size) / min(source_size)
    nearest = max(1, round((pixels / ratio) ** 0.5 / step))
    sizes = [(short * step, round(short * ratio) * step) for short in range(max(1, nearest - 1), nearest + 2)]
    allowed = [size for size in sizes if size[0] * size[1] <= max_pixels] or sizes[:1]
    # WHY: several sizes can match the ratio equally, a square matches at every step, so the pixel count decides next
    short, long = min(allowed, key=lambda size: (round(abs(size[1] / size[0] / ratio - 1), 6),
                                                 abs(size[0] * size[1] - pixels)))
    return (long, short) if source_size[0] >= source_size[1] else (short, long)


def load_image_input(path, strength, record, preset_name):
    """Task, strength, and cleaned copy of the input image, None for a text request.

    WHY: a preset that cannot carry out the task still returns a picture, so the pair is checked before the run.
    """
    if path is None:
        if strength is not None:
            fail(EXIT_QUERY_OR_ARGUMENT, "--strength goes only with --image")
        return None
    task = record.get("task")
    if task not in IMAGE_TASKS:
        fail(EXIT_QUERY_OR_ARGUMENT, "preflight.json has no task for the input image, rerun preflight.py with --task")
    if preset_name not in IMAGE_TASK_PRESETS[task]:
        fail(EXIT_QUERY_OR_ARGUMENT, "%s does not carry out the task %s, it takes %s. Ask again and rerun preflight.py"
             % (preset_name, task, ", ".join(IMAGE_TASK_PRESETS[task])))
    if IMAGE_INPUT_MODES[preset_name] == REFERENCE:
        if strength is not None:
            fail(EXIT_QUERY_OR_ARGUMENT, "%s reads the input image as a reference and takes no --strength" % preset_name)
    elif strength is None:
        if record.get("source_keep") not in SOURCE_KEEPS:
            fail(EXIT_QUERY_OR_ARGUMENT, "preflight.json has no answer on how much of the original to keep, "
                 "ask the user and rerun preflight.py with --source-keep")
        strength = IMAGE_STRENGTHS[preset_name][record["source_keep"]]
    return {"task": task, "path": str(path), "strength": strength, "image": read_input_image(path)}


def fit_input_image(image, size):
    """The input image at the generation size: scaled to cover it, the sliver beyond it cut evenly."""
    from PIL import Image, ImageOps

    return ImageOps.fit(image, size, Image.LANCZOS)


def image_input_report(image_input):
    """Fields an image-input run adds to the result JSON, none for a text request."""
    if image_input is None:
        return {}
    return {"task": image_input["task"], "input_image": image_input["path"], "strength": image_input["strength"]}


def verify_image(path, image_format, expected_size):
    """Check file size, magic bytes, and pixel size right after saving."""
    from PIL import Image

    path = Path(path)
    size_bytes = path.stat().st_size
    if size_bytes < MIN_OUTPUT_BYTES:
        fail(EXIT_INVALID_OUTPUT, "%s is %d bytes, below %d" % (path, size_bytes, MIN_OUTPUT_BYTES))
    with open(path, "rb") as handle:
        head = handle.read(8)
    if not head.startswith(MAGIC_BYTES[image_format]):
        fail(EXIT_INVALID_OUTPUT, "%s has magic bytes %s, expected %s"
             % (path, head[:4].hex(), MAGIC_BYTES[image_format].hex()))
    with Image.open(path) as saved:
        actual = saved.size
    if expected_size and max(abs(actual[0] - expected_size[0]), abs(actual[1] - expected_size[1])) > SIZE_TOLERANCE_PIXELS:
        fail(EXIT_INVALID_OUTPUT, "%s is %dx%d, expected %dx%d" % (path, actual[0], actual[1], *expected_size))
    return actual


def parse_size(text):
    """'1024x576' -> (1024, 576)"""
    try:
        width, height = (int(part) for part in text.lower().split("x"))
    except ValueError:
        raise ValueError("size must look like 1024x576")
    if width <= 0 or height <= 0:
        raise ValueError("size must be positive")
    return width, height
