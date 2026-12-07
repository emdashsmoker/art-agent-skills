"""Shared paths, exit codes, and checks for the image-gen scripts.

WHY: every script must use the same cache root, the same preflight rule, and the same
     output checks, otherwise one script could write where another one deletes.
HOW: import this module first. It points the Hugging Face cache at a folder owned by
     this skill, so deleting skill caches never touches models used by other tools.
"""
import json
import os
import sys
from pathlib import Path

# WHY: one root for everything this skill downloads, overridable for shared machines
CACHE_ROOT = Path(os.environ.get("IMAGE_GEN_HOME", str(Path.home() / ".cache" / "image-gen"))).expanduser()
HF_HOME = CACHE_ROOT / "hf"
# WHY: must be set before huggingface_hub or diffusers is imported, they read it once at import
os.environ.setdefault("HF_HOME", str(HF_HOME))
os.environ.setdefault("HF_HUB_DISABLE_TELEMETRY", "1")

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
# WHY: both engine models are distilled for these step counts (FLUX.2 klein: upstream example,
#      Z-Image Turbo: the evaluation count in the model card), so both settings keep them
ENGINE_STEPS = {"flux2-klein-4b": 4, "z-image-turbo": 8}
# WHY: the engine presets pin 4-bit and 8-bit files, the optimized setting loads 4-bit and the default setting 8-bit
QUANT_LEVELS = ("q4", "q8")
SETTING_QUANT = {OPTIMIZED: "q4", MODEL_DEFAULT: "q8"}
# Total RAM (GB) the engine presets need with the 8-bit files: the peak memory of one image plus 0.5GB, rounded up.
# 4-bit files are read through memory mapping and keep running below their peak, more slowly, so they have no minimum.
ENGINE_8BIT_MEMORY_GB = {
    "flux2-klein-4b": 7.0,
    "z-image-turbo": 8.0,
}

# Values the custom setting may change. Memory mapping (engine presets) stays on unless the user turns it off.
DIFFUSERS_CUSTOM_KEYS = ("steps", "guidance", "dtype")
ENGINE_CUSTOM_KEYS = ("steps", "quant", "mmap", "text_encoder")
DTYPES = ("fp32", "bf16")
MMAP_CHOICES = ("on", "off")
# Total RAM (GB) the engine presets need with memory mapping turned off, by quantization level: the peak memory
# of one image with the weights copied into RAM plus 0.5GB, rounded up.
# WHY: a text encoder level different from quant was not measured, so the higher of the two levels applies
ENGINE_NO_MMAP_MEMORY_GB = {
    "flux2-klein-4b": {"q4": 7.0, "q8": 10.0},
    "z-image-turbo": {"q4": 7.0, "q8": 12.0},
}
# WHY: bounds that stop a typo such as an extra zero from starting a run of hours
MAX_CUSTOM_STEPS = 50
MAX_CUSTOM_GUIDANCE = 20.0


def log(message):
    """Progress goes to stderr so stdout stays machine readable."""
    print(message, file=sys.stderr, flush=True)


def fail(exit_code, message):
    log("ERROR: " + message)
    sys.exit(exit_code)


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
        if not separator or key not in DIFFUSERS_CUSTOM_KEYS + ENGINE_CUSTOM_KEYS:
            raise ValueError("unknown item %r, use key=value with steps, guidance, dtype, quant, mmap, or text_encoder"
                             % item)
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
        elif raw in {"dtype": DTYPES, "quant": QUANT_LEVELS, "mmap": MMAP_CHOICES, "text_encoder": QUANT_LEVELS}[key]:
            return raw
    except ValueError:
        pass
    limits = {"steps": "a whole number within 1-%d" % MAX_CUSTOM_STEPS,
              "guidance": "a number within 0-%g" % MAX_CUSTOM_GUIDANCE,
              "dtype": " or ".join(DTYPES), "quant": " or ".join(QUANT_LEVELS), "mmap": " or ".join(MMAP_CHOICES),
              "text_encoder": " or ".join(QUANT_LEVELS)}
    raise ValueError("%s=%s is invalid, use %s" % (key, raw, limits[key]))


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


def check_custom_keys(custom, allowed, preset_name):
    """WHY: a value the preset cannot use would be ignored silently, so stop and ask again."""
    unused = sorted(set(custom) - set(allowed))
    if unused:
        fail(EXIT_QUERY_OR_ARGUMENT, "%s does not take %s in a custom setting, it takes %s. "
             "Ask again and rerun preflight.py" % (preset_name, ", ".join(unused), ", ".join(allowed)))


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
