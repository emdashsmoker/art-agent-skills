"""image-gen-lite: local CPU text-to-image in one script, raw model output.

WHY: the skill promises the model's own result with no repair pass, so the script does
     exactly one job per image: load the preset, render, fit the requested size, save, check.
HOW: SD 1.5 family presets run through diffusers. The engine presets (FLUX.2 [klein] 4B and
     Z-Image Turbo) run quantized files through a pinned stable-diffusion.cpp binary (one
     prebuilt archive per supported platform) and share the engine, the text encoder and the run code.
     Both backends yield plain PIL images, so size fitting, saving and checks are shared.
     --gen-setting picks the tuned values that shorten CPU time (optimized), the model publisher's
     default steps with 8-bit files (default), or custom values given with --steps, --guidance,
     --dtype, --quant, --mmap, and --text-encoder on top of the default setting (custom). --check measures this machine and
     prints the setting recommended for each preset without generating.
     Generation uses the preset's native size; a different --width/--height is met by cropping
     to that ratio and resizing, which adds no detail.
"""
import argparse
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import time
import urllib.request
import zipfile
from pathlib import Path

# WHY: one root for every download, overridable for shared machines
CACHE_ROOT = Path(os.environ.get("IMAGE_GEN_LITE_HOME", str(Path.home() / ".cache" / "image-gen-lite"))).expanduser()
# WHY: must be set before huggingface_hub or diffusers is imported, they read it once at import
os.environ.setdefault("HF_HOME", str(CACHE_ROOT / "hf"))
os.environ.setdefault("HF_HUB_DISABLE_TELEMETRY", "1")

EXIT_ARGUMENT = 2
EXIT_DOWNLOAD = 3
EXIT_DEPENDENCY = 4
EXIT_WRITE = 5
EXIT_RESOURCE = 6
EXIT_INVALID_OUTPUT = 7
EXIT_INTEGRITY = 8
EXIT_PLATFORM = 9

DEFAULT_PRESET = "dreamshaper-8-lcm"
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
DEFAULT_SEED = 42
JPEG_QUALITY = 92
SAFE_NAME_PATTERN = re.compile(r"[^a-z0-9]+")



def model_file(repository, name, revision, size_gb):
    """One file from its official publisher at a pinned revision, with its download size."""
    return {"repository": repository, "name": name, "revision": revision, "size_gb": size_gb}


# WHY: both engine presets were trained on the text features of Qwen3-4B, so one file per setting serves both.
#      Lean uses 4-bit files to fit small memory, reference uses 8-bit files that stay closer to the
#      published weights.
TEXT_ENCODER_REVISION = "22c9fc8a8c7700b76a1789366280a6a5a1ad1120"
TEXT_ENCODERS = {
    "q4": model_file("unsloth/Qwen3-4B-GGUF", "Qwen3-4B-Q4_K_M.gguf", TEXT_ENCODER_REVISION, 2.5),
    "q8": model_file("unsloth/Qwen3-4B-GGUF", "Qwen3-4B-Q8_0.gguf", TEXT_ENCODER_REVISION, 4.3),
}
FLUX2_REVISION = "0084d1df98e2e2137fe776d55170bc4792ec1d66"
Z_IMAGE_REVISION = "c61c0e422dc8b541b7548cf33a4ef8302b0f8085"
# WHY: both engine presets are distilled to run without guidance, their upstream examples use cfg 1.0
ENGINE_CFG_SCALE = 1.0

# Values come from each model card or from tuning on the CPU, see the preset section of SKILL.md.
# "settings" holds the steps and guidance of the optimized and default settings. "ram_gb" is the total RAM
# needed in float32 and in bfloat16 (diffusers), or with the 8-bit files of an engine preset: the peak memory
# of one image plus 0.5GB, rounded up. 4-bit files are read through memory mapping and keep running below
# their peak, more slowly, so they have no minimum. "ram_gb_no_mmap" is the total RAM an engine preset needs
# with memory mapping turned off, by quantization level, measured the same way.
PRESETS = {
    "dreamshaper-8-lcm": {
        "backend": "diffusers", "model_id": "Lykon/dreamshaper-8-lcm",
        "width": 512, "height": 512, "scheduler": "lcm",
        # WHY: optimized uses 3 steps to shorten CPU time, LCM still converges there because it is distilled
        #      for few steps; default is the model card example
        "settings": {OPTIMIZED: {"steps": 3, "guidance": 1.5}, MODEL_DEFAULT: {"steps": 15, "guidance": 2.0}},
        "ram_gb": {"fp32": 6.0, "bf16": 3.5},
    },
    "sdxs": {
        # WHY: one-step distilled model, the model card requires 1 step and guidance 0 in both settings
        "backend": "diffusers", "model_id": "IDKiro/sdxs-512-dreamshaper",
        "width": 512, "height": 512, "scheduler": None,
        "settings": {OPTIMIZED: {"steps": 1, "guidance": 0.0}, MODEL_DEFAULT: {"steps": 1, "guidance": 0.0}},
        "ram_gb": {"fp32": 3.5, "bf16": 2.5},
    },
    "tiny-sd": {
        # WHY: the LCM scheduler collapses shapes on this model, DPM-Solver keeps them stable.
        #      The model card gives no inference values, so both settings keep the tuned values.
        "backend": "diffusers", "model_id": "segmind/tiny-sd",
        "width": 384, "height": 384, "scheduler": "dpm",
        "settings": {OPTIMIZED: {"steps": 16, "guidance": 7.5}, MODEL_DEFAULT: {"steps": 16, "guidance": 7.5}},
        "ram_gb": {"fp32": 4.0, "bf16": 3.0},
    },
    # WHY: step time grows with pixel count, so the engine presets default to a size that keeps
    #      one image within a practical wait
    "flux2-klein-4b": {
        # WHY: distilled model, the upstream example uses 4 steps in both settings
        "backend": "sdcpp", "width": 384, "height": 512, "steps": 4,
        "diffusion": {
            "q4": model_file("unsloth/FLUX.2-klein-4B-GGUF", "flux-2-klein-4b-Q4_0.gguf", FLUX2_REVISION, 2.5),
            "q8": model_file("unsloth/FLUX.2-klein-4B-GGUF", "flux-2-klein-4b-Q8_0.gguf", FLUX2_REVISION, 4.3),
        },
        "ram_gb": {"q8": 7.0},
        "ram_gb_no_mmap": {"q4": 7.0, "q8": 10.0},
        "vae": model_file("black-forest-labs/FLUX.2-klein-4B", "vae/diffusion_pytorch_model.safetensors",
                          "e7b7dc27f91deacad38e78976d1f2b499d76a294", 0.2),
    },
    "z-image-turbo": {
        # WHY: distilled model, the model card asks for 8 evaluations and the upstream example uses 8 steps
        #      in both settings
        "backend": "sdcpp", "width": 384, "height": 512, "steps": 8,
        "diffusion": {
            "q4": model_file("leejet/Z-Image-Turbo-GGUF", "z_image_turbo-Q4_0.gguf", Z_IMAGE_REVISION, 3.7),
            "q8": model_file("leejet/Z-Image-Turbo-GGUF", "z_image_turbo-Q8_0.gguf", Z_IMAGE_REVISION, 6.6),
        },
        "ram_gb": {"q8": 8.0},
        "ram_gb_no_mmap": {"q4": 7.0, "q8": 12.0},
        "vae": model_file("Tongyi-MAI/Z-Image-Turbo", "vae/diffusion_pytorch_model.safetensors",
                          "f332072aa78be7aecdf3ee76d5c247082da564a6", 0.2),
    },
}

# Pinned stable-diffusion.cpp release for the engine presets, one prebuilt CPU archive per
# platform, each checked by SHA-256 before use. Keys are (platform.system(), platform.machine()).
ENGINE_TAG = "master-881-17860c0"
ENGINE_RELEASE_URL = "https://github.com/leejet/stable-diffusion.cpp/releases/download/" + ENGINE_TAG + "/"
ENGINE_DIR = CACHE_ROOT / "sdcpp" / ENGINE_TAG
ENGINE_ASSETS = {
    ("Linux", "x86_64"): {
        "asset": "sd-master-17860c0-bin-Linux-Ubuntu-24.04-x86_64.zip",
        "sha256": "f57262d5104aa64465b4f1c0b2cc3b2c939b8c9b28db04931821c086eb04d1ef",
        "binary": "sd-cli", "library_path_variable": "LD_LIBRARY_PATH",
    },
    ("Darwin", "arm64"): {
        "asset": "sd-master-17860c0-bin-Darwin-macOS-26.6.2-arm64.zip",
        "sha256": "90472eb78c553974d568c0e9a2aa33566e6e0eb0fc495a963e9838afc6a07aae",
        "binary": "sd-cli", "library_path_variable": "DYLD_LIBRARY_PATH",
    },
    ("Windows", "AMD64"): {
        "asset": "sd-master-17860c0-bin-win-cpu-x64.zip",
        "sha256": "29a946446361f697ab29d2d9183e78ed726785cf2511034a7dd1da0b090e65c8",
        # WHY: Windows resolves the DLLs next to the executable through PATH
        "binary": "sd-cli.exe", "library_path_variable": "PATH",
    },
}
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
    return None


def native_bf16_supported():
    """True when the CPU executes bfloat16 matrix multiplies in hardware (AVX512_BF16 or AMX)."""
    cpuinfo = Path("/proc/cpuinfo")
    if not cpuinfo.is_file():
        return False
    flags = cpuinfo.read_text(errors="ignore")
    return "avx512_bf16" in flags or "amx_bf16" in flags


def pick_dtype(preset, requested):
    """bfloat16 halves weight memory but is emulated, and several times slower, on CPUs without
    native bfloat16 instructions. Use it when the CPU has them, or when float32 does not fit.
    Images in bfloat16 and float32 looked alike in a side-by-side test, so both generation settings
    follow the machine."""
    if requested in ("fp32", "bf16"):
        return requested
    if native_bf16_supported():
        return "bf16"
    ram = total_ram_gb()
    return "fp32" if ram is None or ram >= preset["ram_gb"]["fp32"] else "bf16"


def check_memory(preset, requirement):
    """requirement is a key of preset["ram_gb"]: a dtype, or the 8-bit files of an engine preset."""
    ram = total_ram_gb()
    need = preset["ram_gb"][requirement]
    if ram is not None and ram < need:
        fail(EXIT_RESOURCE, "total RAM %.1fGB is below %.1fGB for this preset and setting" % (ram, need))


def check_memory_no_mmap(preset, quant):
    ram, need = total_ram_gb(), preset["ram_gb_no_mmap"][quant]
    if ram is not None and ram < need:
        fail(EXIT_RESOURCE, "total RAM %.1fGB is below %.1fGB with memory mapping off, keep --mmap on" % (ram, need))


def free_disk_gb():
    root = CACHE_ROOT if CACHE_ROOT.exists() else CACHE_ROOT.parent
    root.mkdir(parents=True, exist_ok=True)
    return shutil.disk_usage(root).free / 1024 ** 3


# ---- machine check ---------------------------------------------------------------------------

BENCH_MATRIX = 1024
BENCH_SECONDS = 1.5
# WHY: effective work per image in GFLOP = (seconds per image) x (benchmark GFLOPS), per generation setting.
#      "fp32" and "bf16" come from one calibration CPU without native bfloat16 instructions ("bf16" is the
#      emulated case, used only when bfloat16 is picked for lack of memory). "bf16_native" comes from one
#      calibration CPU with native bfloat16 instructions, against the bfloat16 benchmark. Default values scale the optimized values by the measured
#      ratio of the two settings. The engine presets run quantized in their own engine, the float32
#      benchmark is the closest proxy. To recalibrate, multiply one image's seconds by the matching benchmark.
WORK_GFLOP_PER_IMAGE = {
    "dreamshaper-8-lcm": {OPTIMIZED: {"fp32": 10600, "bf16": 6400, "bf16_native": 22600},
                          MODEL_DEFAULT: {"fp32": 39800, "bf16": 24100, "bf16_native": 65700}},
    "sdxs": {OPTIMIZED: {"fp32": 850, "bf16": 510, "bf16_native": 2690},
             MODEL_DEFAULT: {"fp32": 850, "bf16": 510, "bf16_native": 2690}},
    "tiny-sd": {OPTIMIZED: {"fp32": 14500, "bf16": 8760, "bf16_native": 21400},
                MODEL_DEFAULT: {"fp32": 14500, "bf16": 8760, "bf16_native": 21400}},
    "flux2-klein-4b": {OPTIMIZED: {"fp32": 152500}, MODEL_DEFAULT: {"fp32": 145600}},
    "z-image-turbo": {OPTIMIZED: {"fp32": 340000}, MODEL_DEFAULT: {"fp32": 316600}},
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


def matmul_gflops(dtype_name):
    """Sustained matrix-multiply throughput for one dtype on all logical cores."""
    import torch

    torch.set_num_threads(os.cpu_count() or 1)
    dtype = {"fp32": torch.float32, "bf16": torch.bfloat16}[dtype_name]
    a = torch.randn(BENCH_MATRIX, BENCH_MATRIX).to(dtype)
    b = torch.randn(BENCH_MATRIX, BENCH_MATRIX).to(dtype)
    torch.matmul(a, b)  # warm-up
    runs, started = 0, time.time()
    while time.time() - started < BENCH_SECONDS:
        torch.matmul(a, b)
        runs += 1
    return 2 * BENCH_MATRIX ** 3 * runs / (time.time() - started) / 1e9


def setting_steps(name, gen_setting):
    preset = PRESETS[name]
    return preset["settings"][gen_setting]["steps"] if preset["backend"] == "diffusers" else preset["steps"]


def work_basis(weights, native):
    """The work column and the benchmark that match the weights being loaded."""
    if weights != "bf16":
        return "fp32", "fp32"
    return ("bf16_native" if native else "bf16"), "bf16"


def higher_quant(*levels):
    """The higher quantization level, used where a mixed combination has no measured memory requirement."""
    return max(levels, key=QUANT_LEVELS.index)


def fits_memory(name, weights, mmap="on", text_encoder=None):
    """WHY: unknown memory counts as too small, so a heavier setting is never recommended blindly."""
    preset, ram = PRESETS[name], total_ram_gb()
    if mmap == "off":
        need = preset["ram_gb_no_mmap"][higher_quant(weights, text_encoder or weights)]
    else:
        # WHY: 4-bit files run through memory mapping below their peak memory, so they have no minimum
        need = preset["ram_gb"].get(weights, 0.0)
    return ram is not None and ram >= need


def setting_estimate(name, gen_setting, gflops, native):
    """Seconds per image and the weights this script would load for one preset and setting."""
    preset = PRESETS[name]
    weights = pick_dtype(preset, "auto") if preset["backend"] == "diffusers" else SETTING_QUANT[gen_setting]
    basis, speed = work_basis(weights, native)
    result = {"seconds": round(WORK_GFLOP_PER_IMAGE[name][gen_setting][basis] / gflops[speed]), "weights": weights,
              "fits_memory": fits_memory(name, weights)}
    if preset["backend"] == "sdcpp":
        # WHY: tells whether a custom input with --mmap off is reasonable on this machine
        result["mmap_off_fits_memory"] = fits_memory(name, weights, "off")
    return result


def guidance_passes(guidance):
    """WHY: guidance above 1 runs the model twice per step"""
    return 2 if guidance > 1 else 1


def custom_estimate(name, custom, gflops, native):
    """Seconds per image of a custom setting: the default setting changed by the named values.

    WHY: one image takes a fixed part plus a part per step. Presets whose two settings differ in steps
         give both parts, the engine presets use ENGINE_FIXED_GFLOP, and the rest scale with the step count.
    """
    preset = PRESETS[name]
    if preset["backend"] == "diffusers":
        weights = custom.get("dtype") or pick_dtype(preset, "auto")
        settings = (OPTIMIZED, MODEL_DEFAULT)
        default_guidance = preset["settings"][MODEL_DEFAULT]["guidance"]
        pass_ratio = guidance_passes(custom.get("guidance", default_guidance)) / guidance_passes(default_guidance)
    else:
        weights = custom.get("quant", SETTING_QUANT[MODEL_DEFAULT])
        settings = (QUANT_SETTING[weights],)
        pass_ratio = 1
    basis, speed = work_basis(weights, native)
    (low_steps, low_work), (high_steps, high_work) = [
        (setting_steps(name, setting), WORK_GFLOP_PER_IMAGE[name][setting][basis]) for setting in (settings[0], settings[-1])]
    if high_steps != low_steps:
        per_step = (high_work - low_work) / (high_steps - low_steps)
        fixed = max(0.0, high_work - per_step * high_steps)
    else:
        fixed = 0.0 if preset["backend"] == "diffusers" else min(ENGINE_FIXED_GFLOP, high_work)
        per_step = (high_work - fixed) / high_steps
    work = fixed + per_step * custom.get("steps", high_steps) * pass_ratio
    return {"seconds": round(work / gflops[speed]), "weights": weights,
            "fits_memory": fits_memory(name, weights, custom.get("mmap", "on"), custom.get("text_encoder"))}


def recommended_setting(optimized, default):
    # WHY: Light and Flat run the same values in both settings, optimized is used for them without a question
    if not default["fits_memory"] or optimized == default:
        return OPTIMIZED
    affordable = (default["seconds"] <= RECOMMEND_MAX_SECONDS
                  or default["seconds"] <= optimized["seconds"] * RECOMMEND_MAX_TIME_RATIO)
    return MODEL_DEFAULT if affordable else OPTIMIZED


def custom_suggestion(name, settings, gflops, native):
    """The most steps between the two settings that keep the time limit, when only the optimized setting keeps it.

    WHY: a machine too slow for the default steps may still afford more steps than the optimized setting
    """
    low, high = setting_steps(name, OPTIMIZED), setting_steps(name, MODEL_DEFAULT)
    if (settings["recommended"] != OPTIMIZED or high - low < 2 or not settings[MODEL_DEFAULT]["fits_memory"]
            or settings[OPTIMIZED]["seconds"] > RECOMMEND_MAX_SECONDS):
        return None
    for steps in range(high - 1, low, -1):
        estimate = custom_estimate(name, {"steps": steps}, gflops, native)
        if estimate["seconds"] <= RECOMMEND_MAX_SECONDS:
            return {"custom": {"steps": steps}, "seconds": estimate["seconds"]}
    return None


def check_machine(custom_request=None):
    """Print memory, CPU speed, per-preset estimates with the recommended generation setting, and the estimate
    of the custom values given on the command line."""
    try:
        import torch  # noqa: F401
    except ImportError:
        fail(EXIT_DEPENDENCY, "torch missing, install the dependencies in the skill environment")
    native = native_bf16_supported()
    gflops = {name: matmul_gflops(name) for name in ("fp32", "bf16")}
    presets = {}
    for name in PRESETS:
        settings = {setting: setting_estimate(name, setting, gflops, native) for setting in (OPTIMIZED, MODEL_DEFAULT)}
        settings["recommended"] = recommended_setting(settings[OPTIMIZED], settings[MODEL_DEFAULT])
        settings["custom_suggestion"] = custom_suggestion(name, settings, gflops, native)
        if settings["custom_suggestion"]:
            settings["recommended"] = CUSTOM
        presets[name] = settings
    ram = total_ram_gb()
    report = {"memory_total_gb": round(ram, 1) if ram else None, "native_bf16": native,
              "engine_supported": (platform.system(), platform.machine()) in ENGINE_ASSETS,
              "benchmark_gflops": {k: round(v, 1) for k, v in gflops.items()},
              "seconds_per_image": presets}
    if custom_request:
        name, custom = custom_request
        report["custom_estimate"] = dict(custom_estimate(name, custom, gflops, native), preset=name, values=custom)
    report["note"] = "estimate only, report it as an estimate and replace it with the measured time of the first image"
    print(json.dumps(report, ensure_ascii=False, indent=1))


def custom_values(preset, args):
    """Values named on the command line for --gen-setting custom; stops when a value does not fit the preset."""
    named = {"steps": args.steps, "guidance": args.guidance, "quant": args.quant, "mmap": args.mmap,
             "text_encoder": args.text_encoder, "dtype": None if args.dtype == "auto" else args.dtype}
    named = {key: value for key, value in named.items() if value is not None}
    allowed = (("steps", "guidance", "dtype") if preset["backend"] == "diffusers"
               else ("steps", "quant", "mmap", "text_encoder"))
    unused = sorted(key for key in named if key not in allowed)
    if unused:
        fail(EXIT_ARGUMENT, "%s does not take %s in a custom setting, it takes %s"
             % (args.preset, ", ".join(unused), ", ".join(allowed)))
    if args.gen_setting == CUSTOM and not named:
        fail(EXIT_ARGUMENT, "--gen-setting custom needs at least one of --steps, --guidance, --dtype, --quant, "
             "--mmap, --text-encoder")
    return named


def resolve_values(preset, args):
    """Steps, guidance or quantization, and requested dtype of the chosen generation setting."""
    custom = custom_values(preset, args) if args.gen_setting == CUSTOM else {}
    # WHY: a custom setting changes only the values the user named, the rest follow the default setting
    base = MODEL_DEFAULT if args.gen_setting == CUSTOM else args.gen_setting
    if preset["backend"] == "diffusers":
        values = dict(preset["settings"][base], dtype=args.dtype)
    else:
        values = {"steps": preset["steps"], "quant": SETTING_QUANT[base], "mmap": "on"}
    values.update(custom)
    if preset["backend"] == "sdcpp":
        # WHY: the text encoder follows the quantization level unless the user names it
        values.setdefault("text_encoder", values["quant"])
    return values


# ---- diffusers backend -----------------------------------------------------------------------

def load_pipeline(preset, dtype, threads):
    try:
        import torch
        from diffusers import DPMSolverMultistepScheduler, LCMScheduler, StableDiffusionPipeline
    except ImportError:
        fail(EXIT_DEPENDENCY, "torch or diffusers missing, install the dependencies in the skill environment")
    torch.set_num_threads(threads or os.cpu_count() or 1)
    torch_dtype = {"fp32": torch.float32, "bf16": torch.bfloat16}[dtype]
    try:
        pipe = StableDiffusionPipeline.from_pretrained(preset["model_id"], torch_dtype=torch_dtype, safety_checker=None)
    except OSError as error:
        fail(EXIT_DOWNLOAD, "could not load %s (%s)" % (preset["model_id"], error))
    if preset["scheduler"] == "lcm":
        pipe.scheduler = LCMScheduler.from_config(pipe.scheduler.config)
    elif preset["scheduler"] == "dpm":
        pipe.scheduler = DPMSolverMultistepScheduler.from_config(pipe.scheduler.config)
    pipe.set_progress_bar_config(disable=True)
    return pipe


def warn_if_truncated(pipe, prompt):
    """The CLIP text encoder reads 77 tokens, later text is ignored without an error."""
    token_ids = pipe.tokenizer(prompt).input_ids
    limit = pipe.tokenizer.model_max_length
    if len(token_ids) > limit:
        dropped = pipe.tokenizer.decode(token_ids[limit - 1:-1])
        log("WARNING: prompt has %d tokens, limit %d, ignored text: %s" % (len(token_ids), limit, dropped))


def render_with_diffusers(preset, args, values):
    """Yield (seed, image, seconds) for each requested image from one model load."""
    dtype = pick_dtype(preset, values["dtype"])
    check_memory(preset, dtype)
    started = time.time()
    pipe = load_pipeline(preset, dtype, args.threads)
    log("preset=%s setting=%s steps=%d guidance=%g dtype=%s loaded in %.1fs, prompts stay on this machine"
        % (args.preset, args.gen_setting, values["steps"], values["guidance"], dtype, time.time() - started))
    warn_if_truncated(pipe, args.prompt)
    import torch

    for index in range(args.count):
        seed = args.seed + index
        started = time.time()
        image = pipe(args.prompt, num_inference_steps=values["steps"], guidance_scale=values["guidance"],
                     width=preset["width"], height=preset["height"],
                     generator=torch.Generator().manual_seed(seed)).images[0]
        yield seed, image, time.time() - started


# ---- stable-diffusion.cpp backend ------------------------------------------------------------

def sha256_of(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def engine_for_this_platform():
    engine = ENGINE_ASSETS.get((platform.system(), platform.machine()))
    if engine is None:
        supported = ", ".join("%s %s" % key for key in ENGINE_ASSETS)
        fail(EXIT_PLATFORM, "no pinned engine for %s %s (supported: %s), choose another preset"
             % (platform.system(), platform.machine(), supported))
    return engine


def ensure_engine(engine):
    binary = ENGINE_DIR / engine["binary"]
    if binary.is_file():
        return binary
    ENGINE_DIR.mkdir(parents=True, exist_ok=True)
    archive = ENGINE_DIR / engine["asset"]
    log("downloading engine %s" % engine["asset"])
    try:
        urllib.request.urlretrieve(ENGINE_RELEASE_URL + engine["asset"], archive)
    except OSError as error:
        fail(EXIT_DOWNLOAD, "engine download failed (%s)" % error)
    if sha256_of(archive) != engine["sha256"]:
        archive.unlink()
        fail(EXIT_INTEGRITY, "engine archive SHA-256 mismatch, file removed")
    with zipfile.ZipFile(archive) as bundle:
        bundle.extractall(ENGINE_DIR)
    archive.unlink()
    binary.chmod(0o755)
    return binary


def ensure_engine_models(preset, quant, text_encoder):
    """Paths of the three model files by engine role, downloaded when missing."""
    try:
        from huggingface_hub import hf_hub_download, try_to_load_from_cache
    except ImportError:
        fail(EXIT_DEPENDENCY, "huggingface_hub missing in the skill environment")
    files = {"diffusion": preset["diffusion"][quant], "llm": TEXT_ENCODERS[text_encoder], "vae": preset["vae"]}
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


def check_not_blank(image):
    from PIL import ImageStat

    spread = max(ImageStat.Stat(image.convert("RGB")).stddev)
    if spread < MIN_PIXEL_STDDEV:
        fail(EXIT_INVALID_OUTPUT, "output is a flat colour (pixel stddev %.1f), model files may not match" % spread)


def render_with_sdcpp(preset, args, values):
    """Yield (seed, image, seconds); the engine renders one image per process."""
    from PIL import Image

    if values["mmap"] == "off":
        # WHY: without memory mapping the weights are copied into RAM and the run is ended when they do not fit
        check_memory_no_mmap(preset, higher_quant(values["quant"], values["text_encoder"]))
    elif values["quant"] == "q8":
        # WHY: 8-bit files that cannot stay in memory are read from disk again at every step, which slows generation sharply
        check_memory(preset, "q8")
    engine = engine_for_this_platform()
    binary = ensure_engine(engine)
    models = ensure_engine_models(preset, values["quant"], values["text_encoder"])
    variable = engine["library_path_variable"]
    environment = dict(os.environ)
    environment[variable] = str(ENGINE_DIR) + os.pathsep + os.environ.get(variable, "")
    scratch = output_directory(args.out) / (".sdcpp-%d.png" % os.getpid())
    for index in range(args.count):
        seed = args.seed + index
        command = [str(binary), "--diffusion-model", models["diffusion"], "--llm", models["llm"], "--vae", models["vae"],
                   "-p", args.prompt, "--cfg-scale", str(ENGINE_CFG_SCALE), "--steps", str(values["steps"]),
                   "-W", str(preset["width"]), "-H", str(preset["height"]), "--seed", str(seed),
                   "--diffusion-fa", "--vae-tiling",
                   "-t", str(args.threads or os.cpu_count() or 1), "-o", str(scratch)]
        if values["mmap"] == "on":
            # WHY: without --mmap the weights are copied into RAM and small machines run out of memory
            command.append("--mmap")
        started = time.time()
        if subprocess.call(command, env=environment) != 0 or not scratch.is_file():
            fail(EXIT_INVALID_OUTPUT, "engine run failed")
        with Image.open(scratch) as rendered:
            image = rendered.convert("RGB")
        scratch.unlink()
        check_not_blank(image)
        yield seed, image, time.time() - started


# ---- output ----------------------------------------------------------------------------------

def fit_to_size(image, width, height, anchor_x, anchor_y):
    """Cover the target box, cut at the anchor (0.0 left or top, 1.0 right or bottom), resize to the exact size."""
    from PIL import Image

    scale = max(width / image.width, height / image.height)
    resized = image.resize((round(image.width * scale), round(image.height * scale)), Image.LANCZOS)
    left = round((resized.width - width) * anchor_x)
    top = round((resized.height - height) * anchor_y)
    return resized.crop((left, top, left + width, top + height))


def output_directory(out_argument):
    target = Path(out_argument).expanduser()
    return target.parent if target.suffix.lower() in (".png", ".jpg", ".jpeg") else target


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


def parse_arguments(argv):
    parser = argparse.ArgumentParser(description="local CPU text-to-image, raw model output")
    parser.add_argument("--check", action="store_true",
                        help="measure this machine and print the recommended generation setting, no image")
    parser.add_argument("--prompt", help="English prompt, required unless --check")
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
                             "--steps, --guidance, --dtype, --quant, --mmap, --text-encoder")
    parser.add_argument("--steps", type=custom_steps, help="custom setting: step count")
    parser.add_argument("--guidance", type=custom_guidance, help="custom setting: guidance, SD 1.5 family presets")
    parser.add_argument("--quant", choices=QUANT_LEVELS, help="custom setting: quantization level, engine presets")
    parser.add_argument("--mmap", choices=("on", "off"), help="custom setting: memory mapping, engine presets (on when omitted)")
    parser.add_argument("--text-encoder", dest="text_encoder", choices=QUANT_LEVELS,
                        help="custom setting: text encoder quantization, engine presets (follows --quant when omitted)")
    parser.add_argument("--dtype", default="auto", choices=["auto", "fp32", "bf16"],
                        help="SD 1.5 family presets, a custom value in the custom setting")
    parser.add_argument("--threads", type=int, default=0, help="0 uses all logical cores")
    parser.add_argument("--overwrite", action="store_true")
    return parser.parse_args(argv)


def validate(args):
    if not (args.prompt and args.out):
        fail(EXIT_ARGUMENT, "--prompt and --out are required unless --check")
    if bool(args.width) != bool(args.height):
        fail(EXIT_ARGUMENT, "--width and --height go together")
    if args.width and (args.width <= 0 or args.height <= 0):
        fail(EXIT_ARGUMENT, "--width and --height must be positive")
    if args.count < 1:
        fail(EXIT_ARGUMENT, "--count must be 1 or more")
    if args.gen_setting != CUSTOM and (args.steps or args.guidance is not None or args.quant or args.mmap
                                       or args.text_encoder):
        fail(EXIT_ARGUMENT, "--steps, --guidance, --quant, --mmap, and --text-encoder go with --gen-setting custom")
    if not (0.0 <= args.anchor_x <= 1.0 and 0.0 <= args.anchor_y <= 1.0):
        fail(EXIT_ARGUMENT, "--anchor-x and --anchor-y must be within 0.0-1.0")


def main(argv=None):
    args = parse_arguments(argv)
    preset = PRESETS[args.preset]
    if args.check:
        custom = custom_values(preset, args) if args.gen_setting == CUSTOM else None
        check_machine((args.preset, custom) if custom else None)
        return 0
    validate(args)
    values = resolve_values(preset, args)
    render = render_with_sdcpp if preset["backend"] == "sdcpp" else render_with_diffusers
    basename = args.name or SAFE_NAME_PATTERN.sub("_", " ".join(args.prompt.split()[:6]).lower()).strip("_")[:60] or "image"
    for index, (seed, image, seconds) in enumerate(render(preset, args, values)):
        if args.width:
            image = fit_to_size(image, args.width, args.height, args.anchor_x, args.anchor_y)
        destination = output_path(args.out, basename, args.format, index, args.count, args.overwrite)
        save(image, destination, args.format)
        verify_image(destination, args.format, image.size)
        print(json.dumps({"path": str(destination), "prompt": args.prompt, "seed": seed, "preset": args.preset,
                          "gen_setting": args.gen_setting, "steps": values["steps"],
                          "size": "%dx%d" % image.size,
                          "seconds": round(seconds, 1)}, ensure_ascii=False), flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
