"""Engine presets: quantized models through the stable-diffusion.cpp prebuilt CLI, CPU only.

WHY: models with billions of parameters follow instructions and render detail better than the
     SD 1.5 family, but they do not fit small memory through PyTorch. Quantized GGUF files with
     memory mapping keep the weights on disk pages instead of RAM.
HOW: downloads the pinned release binary for this operating system (SHA-256 checked) and the model
     files from their official repositories at pinned revisions, then runs the CLI with fixed arguments.
     The engine, the text encoder and the run code are shared, a preset holds only the values that differ.
     The generation setting recorded in preflight.json picks 4-bit files (optimized) or 8-bit files
     (default); a custom setting may change the step count or the quantization level.
     The recorded generation resolution sets the pixel count, --ratio sets the shape: both models were
     trained on several aspect ratios, so the image is generated at the ratio of its target.
     One image per run. common.ENGINE_ASSETS lists the operating systems with a pinned binary.
"""
import common  # noqa: F401

import argparse
import hashlib
import json
import os
import platform
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request
import zipfile
from pathlib import Path

from common import (CACHE_ROOT, CUSTOM, ENGINE_CUSTOM_KEYS, ENGINE_DEFAULT_RATIO, ENGINE_DIR, ENGINE_MAX_PIXELS,
                    ENGINE_MAX_RATIO, ENGINE_RELEASE_URL, ENGINE_STEPS,
                    EXIT_INTEGRITY_FAILURE, EXIT_INVALID_OUTPUT, EXIT_MISSING_DEPENDENCY, EXIT_QUERY_OR_ARGUMENT,
                    EXIT_RESOURCE_SHORTAGE, EXIT_UNSUPPORTED_PLATFORM, MODEL_DEFAULT, SETTING_QUANT,
                    check_custom_keys, clamp_ratio, engine_memory_gb, engine_pixels, engine_size, fail,
                    load_preflight, log, parse_ratio, pinned_engine, recorded_gen_setting, recorded_resolution)
from probe import total_ram_gb

# WHY: a first start can wait for the malware scan of the operating system, a start that hangs must end
ENGINE_START_TIMEOUT_SECONDS = 120


def model_file(repository, name, revision, size_gb):
    """One file from its official publisher at a pinned revision, with its download size."""
    return {"repository": repository, "name": name, "revision": revision, "size_gb": size_gb}


# WHY: both presets were trained on the text features of Qwen3-4B, so one file per quantization level serves
#      both. 4-bit files fit small memory, 8-bit files stay closer to the published weights.
TEXT_ENCODER_REVISION = "22c9fc8a8c7700b76a1789366280a6a5a1ad1120"
TEXT_ENCODERS = {
    "q4": model_file("unsloth/Qwen3-4B-GGUF", "Qwen3-4B-Q4_K_M.gguf", TEXT_ENCODER_REVISION, 2.5),
    "q8": model_file("unsloth/Qwen3-4B-GGUF", "Qwen3-4B-Q8_0.gguf", TEXT_ENCODER_REVISION, 4.3),
}
FLUX2_REVISION = "0084d1df98e2e2137fe776d55170bc4792ec1d66"
Z_IMAGE_REVISION = "c61c0e422dc8b541b7548cf33a4ef8302b0f8085"
PRESETS = {
    "flux2-klein-4b": {
        "diffusion": {
            "q4": model_file("unsloth/FLUX.2-klein-4B-GGUF", "flux-2-klein-4b-Q4_0.gguf", FLUX2_REVISION, 2.5),
            "q8": model_file("unsloth/FLUX.2-klein-4B-GGUF", "flux-2-klein-4b-Q8_0.gguf", FLUX2_REVISION, 4.3),
        },
        "vae": model_file("black-forest-labs/FLUX.2-klein-4B", "vae/diffusion_pytorch_model.safetensors",
                          "e7b7dc27f91deacad38e78976d1f2b499d76a294", 0.2),
    },
    "z-image-turbo": {
        "diffusion": {
            "q4": model_file("leejet/Z-Image-Turbo-GGUF", "z_image_turbo-Q4_0.gguf", Z_IMAGE_REVISION, 3.7),
            "q8": model_file("leejet/Z-Image-Turbo-GGUF", "z_image_turbo-Q8_0.gguf", Z_IMAGE_REVISION, 6.6),
        },
        "vae": model_file("Tongyi-MAI/Z-Image-Turbo", "vae/diffusion_pytorch_model.safetensors",
                          "f332072aa78be7aecdf3ee76d5c247082da564a6", 0.2),
    },
}
# WHY: both presets are distilled to run without guidance, their upstream examples use cfg 1.0
CFG_SCALE = 1.0
DISK_MARGIN_GB = 0.3
DEFAULT_SEED = 42
# WHY: mismatched quantized files can silently return a flat single-colour image
MIN_PIXEL_STDDEV = 5.0


def ratio_argument(text):
    try:
        return parse_ratio(text)
    except ValueError as error:
        raise argparse.ArgumentTypeError(str(error))


def generation_size(preset_name, record, ratio_given):
    """Width and height from the recorded resolution and the ratio of the target.

    WHY: the resolution answer fixes the pixel count. The ratio comes from the target, or from the custom size
         the user named when no target ratio is given, so the frame matches the use without cutting pixels.
    """
    resolution, custom_size = recorded_resolution(record)
    ratio = ratio_given or (custom_size if custom_size else ENGINE_DEFAULT_RATIO)
    value = ratio[0] / ratio[1]
    if clamp_ratio(ratio) != value:
        log("ratio %d:%d is beyond %g:1, generating at the nearest ratio within it, cut the rest to the target"
            % (ratio[0], ratio[1], ENGINE_MAX_RATIO))
    try:
        pixels = engine_pixels(preset_name, resolution, custom_size)
    except ValueError as error:
        fail(EXIT_QUERY_OR_ARGUMENT, "%s. Ask again and rerun preflight.py" % error)
    return resolution, engine_size(pixels, ratio, ENGINE_MAX_PIXELS[preset_name])


def sha256_of(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def ensure_engine(engine):
    binary = ENGINE_DIR / engine["binary"]
    if binary.is_file():
        return binary
    ENGINE_DIR.mkdir(parents=True, exist_ok=True)
    archive = ENGINE_DIR / engine["asset"]
    log("downloading engine %s" % engine["asset"])
    urllib.request.urlretrieve(ENGINE_RELEASE_URL + engine["asset"], archive)
    if sha256_of(archive) != engine["sha256"]:
        archive.unlink()
        fail(EXIT_INTEGRITY_FAILURE, "engine archive SHA-256 mismatch, file removed")
    with zipfile.ZipFile(archive) as bundle:
        bundle.extractall(ENGINE_DIR)
    archive.unlink()
    binary.chmod(0o755)
    return binary


def engine_environment(engine):
    variable = engine["library_path_variable"]
    return dict(os.environ, **{variable: os.path.abspath(ENGINE_DIR) + os.pathsep + os.environ.get(variable, "")})


def check_engine_starts(binary, environment):
    """Stop when the engine cannot start on this system.

    WHY: the prebuilt engine needs a recent system release or runtime library and reports a missing one only when
         it starts. Starting it before the model download saves gigabytes on a system that cannot run it.
    """
    try:
        result = subprocess.run([os.path.abspath(binary), "--version"], env=environment, stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT, timeout=ENGINE_START_TIMEOUT_SECONDS)
    except (OSError, subprocess.TimeoutExpired) as error:
        fail(EXIT_UNSUPPORTED_PLATFORM, "the engine cannot start on this system (%s), offer another preset" % error)
    if result.returncode != 0:
        output = result.stdout.decode("utf-8", "replace").strip() or "no message"
        fail(EXIT_UNSUPPORTED_PLATFORM, "the engine cannot start on this system (exit code %d: %s), offer another preset"
             % (result.returncode, output))


def engine_path(path):
    """A path as the engine receives it, relative to CACHE_ROOT, the folder it runs in.

    WHY: the Windows engine cannot open a path with characters outside ASCII, such as a user name in Korean.
         Every name below CACHE_ROOT is ASCII, so the part that may hold such characters is left out.
    """
    absolute = Path(os.path.abspath(path))
    try:
        return str(absolute.relative_to(os.path.abspath(CACHE_ROOT)))
    except ValueError:  # WHY: HF_HOME set by the user may place the models outside CACHE_ROOT
        return str(absolute)


def run_engine(binary, environment, arguments, out_path):
    """Run the engine in CACHE_ROOT and move the finished image to out_path."""
    with tempfile.TemporaryDirectory(dir=CACHE_ROOT) as scratch_directory:
        scratch = Path(scratch_directory) / "engine.png"
        command = [os.path.abspath(binary)] + arguments + ["-o", engine_path(scratch)]
        if subprocess.call(command, env=environment, cwd=CACHE_ROOT) != 0 or not scratch.is_file():
            fail(EXIT_INVALID_OUTPUT, "engine run failed")
        shutil.move(str(scratch), out_path)


def resolve_values(preset_name, gen_setting, custom):
    """Step count and quantization level of the chosen generation setting."""
    if gen_setting != CUSTOM:
        quant = SETTING_QUANT[gen_setting]
        return {"steps": ENGINE_STEPS[preset_name], "quant": quant, "mmap": "on", "text_encoder": quant}
    check_custom_keys(custom, ENGINE_CUSTOM_KEYS, preset_name)
    # WHY: a custom setting changes only the values the user named, the rest follow the default setting,
    #      and the text encoder follows quant unless the user names it
    values = {"steps": ENGINE_STEPS[preset_name], "quant": SETTING_QUANT[MODEL_DEFAULT], "mmap": "on"}
    values.update(custom)
    values.setdefault("text_encoder", values["quant"])
    return values


def check_memory(preset_name, values, size):
    """Stop before a run that does not fit memory.

    WHY: without memory mapping the weights are copied into RAM and the run is ended when they do not fit.
         With memory mapping, 8-bit files that cannot stay in memory are read from disk again at every step,
         which slows generation sharply. 4-bit files with memory mapping run in less memory, more slowly.
         Larger sizes add working memory to every combination.
    """
    ram = total_ram_gb()
    need = engine_memory_gb(preset_name, values["quant"], values["mmap"], values["text_encoder"], size[0] * size[1])
    if values["mmap"] == "off":
        advice = "keep memory mapping on or offer a smaller resolution"
    elif values["quant"] == "q8":
        advice = "offer the optimized setting or a smaller resolution"
    else:
        advice = "offer a smaller resolution"
    if ram is not None and ram < need:
        fail(EXIT_RESOURCE_SHORTAGE, "total RAM %.1fGB is below %.1fGB for %s at %dx%d with quant=%s and mmap=%s, %s"
             % (ram, need, preset_name, size[0], size[1], values["quant"], values["mmap"], advice))


def ensure_models(preset_name, quant, text_encoder):
    """Paths of the three model files by engine role, downloaded when missing."""
    try:
        from huggingface_hub import hf_hub_download, try_to_load_from_cache
    except ImportError:
        fail(EXIT_MISSING_DEPENDENCY, "huggingface_hub missing in the skill environment")
    preset = PRESETS[preset_name]
    files = {"diffusion": preset["diffusion"][quant], "llm": TEXT_ENCODERS[text_encoder], "vae": preset["vae"]}
    # WHY: a file shared with another preset may be cached already, only missing files need disk space
    missing_gb = sum(item["size_gb"] for item in files.values()
                     if not isinstance(try_to_load_from_cache(item["repository"], item["name"],
                                                              revision=item["revision"]), str))
    free_gb = shutil.disk_usage(CACHE_ROOT if CACHE_ROOT.exists() else CACHE_ROOT.parent).free / 1024 ** 3
    if missing_gb and free_gb < missing_gb + DISK_MARGIN_GB:
        fail(EXIT_RESOURCE_SHORTAGE, "free disk %.1fGB, %s still needs about %.1fGB" % (free_gb, preset_name, missing_gb))
    return {role: hf_hub_download(item["repository"], item["name"], revision=item["revision"])
            for role, item in files.items()}


def check_not_blank(path):
    from PIL import Image, ImageStat

    spread = max(ImageStat.Stat(Image.open(path).convert("RGB")).stddev)
    if spread < MIN_PIXEL_STDDEV:
        fail(EXIT_INVALID_OUTPUT, "output is a flat colour (pixel stddev %.1f), model files may not match" % spread)


def main(argv=None):
    parser = argparse.ArgumentParser(description="engine preset generation, one image per run")
    parser.add_argument("prompt", help="natural-language English prompt")
    parser.add_argument("out_path", help="PNG file path")
    parser.add_argument("--preset", required=True, choices=sorted(PRESETS))
    parser.add_argument("--seed", type=int, default=DEFAULT_SEED)
    parser.add_argument("--ratio", type=ratio_argument,
                        help="W:H of the target, default: the custom size the user named, then 3:4")
    parser.add_argument("--threads", type=int, default=0)
    args = parser.parse_args(argv)
    if not args.out_path.lower().endswith(".png"):
        fail(EXIT_QUERY_OR_ARGUMENT, "out_path must end with .png")
    record = load_preflight(args.out_path)
    gen_setting, custom = recorded_gen_setting(record)
    values = resolve_values(args.preset, gen_setting, custom)
    resolution, size = generation_size(args.preset, record, args.ratio)
    check_memory(args.preset, values, size)
    engine = pinned_engine()
    if engine is None:
        fail(EXIT_UNSUPPORTED_PLATFORM, "the pinned engine release has no build for %s %s, offer another preset"
             % (platform.system(), platform.machine()))
    binary, environment = ensure_engine(engine), engine_environment(engine)
    check_engine_starts(binary, environment)
    models = {role: engine_path(path)
              for role, path in ensure_models(args.preset, values["quant"], values["text_encoder"]).items()}
    arguments = ["--diffusion-model", models["diffusion"], "--llm", models["llm"], "--vae", models["vae"],
                 "-p", args.prompt, "--cfg-scale", str(CFG_SCALE), "--steps", str(values["steps"]),
                 "-W", str(size[0]), "-H", str(size[1]), "--seed", str(args.seed),
                 "--diffusion-fa", "--vae-tiling",
                 # WHY: the macOS build picks the GPU by itself, time and memory figures hold for the CPU
                 "--backend", "cpu",
                 "-t", str(args.threads or os.cpu_count() or 1)]
    if values["mmap"] == "on":
        # WHY: without --mmap the weights are copied into RAM and small machines run out of memory
        arguments.append("--mmap")
    started = time.time()
    run_engine(binary, environment, arguments, args.out_path)
    check_not_blank(args.out_path)
    print(json.dumps({"path": args.out_path, "prompt": args.prompt, "seed": args.seed, "preset": args.preset,
                      "gen_setting": gen_setting, "steps": values["steps"], "quant": values["quant"], "mmap": values["mmap"],
                      "text_encoder": values["text_encoder"], "resolution": resolution,
                      "size": "%dx%d" % size,
                      "seconds": round(time.time() - started, 1)}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
