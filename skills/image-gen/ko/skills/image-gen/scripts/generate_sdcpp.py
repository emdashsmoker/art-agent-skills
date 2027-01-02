"""Engine presets: quantized models through the stable-diffusion.cpp prebuilt CLI, on the CPU, faster with a GPU.

WHY: models with billions of parameters follow instructions and render detail better than the
     SD 1.5 family, but they do not fit small memory through PyTorch. Quantized GGUF files with
     memory mapping keep the weights on disk pages instead of RAM.
HOW: downloads a pinned release binary (SHA-256 checked) and the model files from their official
     repositories at pinned revisions, then runs the CLI with fixed arguments. The engine, the
     text encoder and the run code are shared, a preset holds only the values that differ.
     The generation setting recorded in preflight.json picks 4-bit files (optimized) or 8-bit files
     (default); a custom setting may change the step count or the quantization level.
     The recorded generation resolution sets the pixel count, --ratio sets the shape: both models were
     trained on several aspect ratios, so the image is generated at the ratio of its target.
     --image gives an input image. Precise reads it as a reference, High quality starts from it at a strength,
     and the result keeps the ratio of the input.
     One image per run. common.ENGINE_ASSETS pins one binary each for Linux, macOS, and Windows. All run on the
     CPU, and a supported GPU speeds them up. --device cpu keeps the run on the CPU.
"""
import common  # noqa: F401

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

from common import (AUTO, CACHE_ROOT, CPU, CUSTOM, DEVICE_CHOICES, ENGINE_ASSETS, ENGINE_DEFAULT_RATIO,
                    ENGINE_MAX_PIXELS, ENGINE_MAX_RATIO, ENGINE_RELEASE_URL, ENGINE_SETTING_VALUES,
                    ENGINE_SIDE_MULTIPLE, EXIT_INTEGRITY_FAILURE, EXIT_INVALID_OUTPUT, EXIT_MISSING_DEPENDENCY,
                    EXIT_NETWORK_FAILURE, EXIT_QUERY_OR_ARGUMENT, EXIT_RESOURCE_SHORTAGE, EXIT_UNSUPPORTED_PLATFORM,
                    GPU, IMAGE_INPUT_MODES, MODEL_CACHE, MODEL_DEFAULT, OPTIMIZED, REFERENCE, check_custom_keys,
                    clamp_ratio, engine_custom_keys, engine_directory, engine_environment, engine_gpus,
                    engine_memory_gb, engine_path, engine_pixels, engine_size, fail, fit_input_image, free_disk_gb,
                    image_input_report, input_image_size, load_image_input, load_preflight, log, parse_ratio,
                    platform_engine, recorded_gen_setting, recorded_resolution, setting_quant, step_lora_steps,
                    strength_argument)
from layout_prompt import prompt_at, read_draft
from probe import total_ram_gb


def model_file(repository, name, revision, size_gb):
    """One file from its official publisher at a pinned revision, with its download size."""
    return {"repository": repository, "name": name, "revision": revision, "size_gb": size_gb}


# WHY: Precise and High quality were trained on the text features of Qwen3-4B, so one file per quantization level
#      serves both. 4-bit files fit small memory, 8-bit files stay closer to the published weights.
TEXT_ENCODER_REVISION = "22c9fc8a8c7700b76a1789366280a6a5a1ad1120"
TEXT_ENCODERS = {
    "q4": model_file("unsloth/Qwen3-4B-GGUF", "Qwen3-4B-Q4_K_M.gguf", TEXT_ENCODER_REVISION, 2.5),
    "q8": model_file("unsloth/Qwen3-4B-GGUF", "Qwen3-4B-Q8_0.gguf", TEXT_ENCODER_REVISION, 4.3),
}
QWEN35_REVISION = "3885219b6810b007914f3a7950a8d1b469d598a5"
FLUX2_REVISION = "0084d1df98e2e2137fe776d55170bc4792ec1d66"
Z_IMAGE_REVISION = "c61c0e422dc8b541b7548cf33a4ef8302b0f8085"
MOSS_REVISION = "2df0cb525ccf55467c6f8a9ee52fa8310db23b34"
# WHY: FLUX.2 klein and MOSS-Image decode with the same autoencoder, so one file serves both
FLUX2_VAE = model_file("black-forest-labs/FLUX.2-klein-4B", "vae/diffusion_pytorch_model.safetensors",
                       "e7b7dc27f91deacad38e78976d1f2b499d76a294", 0.2)
PRESETS = {
    "flux2-klein-4b": {
        "llm": TEXT_ENCODERS,
        "diffusion": {
            "q4": model_file("unsloth/FLUX.2-klein-4B-GGUF", "flux-2-klein-4b-Q4_0.gguf", FLUX2_REVISION, 2.5),
            "q8": model_file("unsloth/FLUX.2-klein-4B-GGUF", "flux-2-klein-4b-Q8_0.gguf", FLUX2_REVISION, 4.3),
        },
        "vae": FLUX2_VAE,
    },
    "z-image-turbo": {
        "llm": TEXT_ENCODERS,
        "diffusion": {
            "q4": model_file("leejet/Z-Image-Turbo-GGUF", "z_image_turbo-Q4_0.gguf", Z_IMAGE_REVISION, 3.7),
            "q8": model_file("leejet/Z-Image-Turbo-GGUF", "z_image_turbo-Q8_0.gguf", Z_IMAGE_REVISION, 6.6),
        },
        "vae": model_file("Tongyi-MAI/Z-Image-Turbo", "vae/diffusion_pytorch_model.safetensors",
                          "f332072aa78be7aecdf3ee76d5c247082da564a6", 0.2),
    },
    "moss-image": {
        "llm": {
            "q4": model_file("unsloth/Qwen3.5-9B-GGUF", "Qwen3.5-9B-Q4_K_M.gguf", QWEN35_REVISION, 5.7),
        },
        "diffusion": {
            "q4": model_file("leejet/MOSS-Image-SFT-GGUF", "MOSS-Image-SFT-Q4_0.gguf", MOSS_REVISION, 3.4),
        },
        "vae": FLUX2_VAE,
        # WHY: the engine has the vocabulary of Qwen3 built in, Qwen3.5 uses another one
        "tokenizer": model_file("OpenMOSS-Team/MOSS-Image-SFT", "tokenizer/tokenizer.json",
                                "f972bd4b4b9e3852133cc5da954d87bc32cd8fb9", 0.1),
        "step_lora": model_file("akhaliq/MOSS-Image-SFT-4-steps", "lora.safetensors",
                                "2ded95c37a029360245926fe72e475e30039bbfb", 1.2),
        # Files of an input image only: the vision part of the text encoder and the LoRA that teaches editing
        "vision": model_file("unsloth/Qwen3.5-9B-GGUF", "mmproj-BF16.gguf", QWEN35_REVISION, 1.0),
        "edit_lora": model_file("akhaliq/MOSS-Image-Edit-HQ", "armV5-moss-edit-lora.safetensors",
                                "ee1493ba577437e70b88bc4499b85cc7aa4594ca", 0.5),
    },
}
# WHY: only MOSS-Image was trained on prompts that place each text and object in a box
LAYOUT_PRESETS = ("moss-image",)
IMAGE_INPUT_ROLES = ("vision", "edit_lora")
# The noise schedule of the published MOSS-Image pipeline: evenly spaced times, shifted, and snapped to its 1000 levels
MOSS_SHIFT, MOSS_LEVELS = 5.0, 1000
# WHY: the card of the edit LoRA trains on references up to this edge, larger ones only add time
REFERENCE_MAX_EDGE = {"moss-image": 384}
# WHY: the engine reads these as prompt weights and drops them, a layout written as JSON needs them as they are
PROMPT_WEIGHT_MARKS = re.compile(r"([\\()\[\]])")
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


def image_generation_size(preset_name, record, source_size):
    """Width and height from the recorded resolution and the ratio of the input image."""
    resolution, custom_size = recorded_resolution(record)
    try:
        pixels = engine_pixels(preset_name, resolution, custom_size)
    except ValueError as error:
        fail(EXIT_QUERY_OR_ARGUMENT, "%s. Ask again and rerun preflight.py" % error)
    return resolution, input_image_size(pixels, source_size, ENGINE_SIDE_MULTIPLE, ENGINE_MAX_PIXELS[preset_name])


def image_input_arguments(preset_name, image_input, copy_name):
    """Engine arguments that hand over the input image, none for a text request."""
    if image_input is None:
        return []
    if IMAGE_INPUT_MODES[preset_name] == REFERENCE:
        return ["-r", copy_name]
    return ["-i", copy_name, "--strength", str(image_input["strength"])]


def reference_size(preset_name, size):
    """The size the input image is read at: the generation size, or the limit of the preset at the same ratio."""
    edge = REFERENCE_MAX_EDGE.get(preset_name)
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


def lora_tag(path):
    """A LoRA at full strength. The engine reads LoRA files from tags inside the prompt, as paths below MODEL_CACHE."""
    return "<lora:%s:1.0>" % Path(path).relative_to(MODEL_CACHE).as_posix()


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


def engine_prompt(preset_name, prompt, models):
    """The prompt as the engine reads it: literal brackets for MOSS-Image, then the tags of its LoRA files."""
    if preset_name != "moss-image":
        return prompt
    tags = "".join(lora_tag(models[role]) for role in ("edit_lora", "step_lora") if role in models)
    return PROMPT_WEIGHT_MARKS.sub(r"\\\1", prompt) + tags


def sha256_of(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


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
        fail(EXIT_NETWORK_FAILURE, "engine download failed (%s)" % error)
    if sha256_of(archive) != engine["sha256"]:
        archive.unlink()
        fail(EXIT_INTEGRITY_FAILURE, "engine archive SHA-256 mismatch, file removed")
    with zipfile.ZipFile(archive) as bundle:
        bundle.extractall(directory)
    archive.unlink()
    binary.chmod(0o755)
    return binary


def choose_device(engine, requested):
    """'gpu' or 'cpu' for this run, stop when the engine cannot start on this system.

    WHY: a system older than the one the engine was built on fails at the first start, so the check runs before
         gigabytes of model files are downloaded.
    """
    try:
        gpus = engine_gpus(engine)
    except (OSError, subprocess.CalledProcessError) as error:
        detail = (getattr(error, "stderr", None) or b"").decode("utf-8", "replace").strip()
        fail(EXIT_UNSUPPORTED_PLATFORM, "the engine cannot start on this system (%s) %s" % (error, detail))
    device = GPU if gpus and requested == AUTO else CPU
    log("engine device: %s" % (", ".join(gpus) if device == GPU else CPU))
    return device


def resolve_values(preset_name, gen_setting, custom):
    """Step count and quantization level of the chosen generation setting."""
    if gen_setting != CUSTOM:
        quant = setting_quant(preset_name, gen_setting)
        return {**ENGINE_SETTING_VALUES[preset_name][gen_setting], "quant": quant, "mmap": "on", "text_encoder": quant}
    check_custom_keys(custom, engine_custom_keys(preset_name), preset_name)
    # WHY: a custom setting changes only the values the user named, the rest follow the default setting,
    #      and the text encoder follows quant unless the user names it
    base = OPTIMIZED if custom.get("step_lora") == "on" else MODEL_DEFAULT
    values = {**ENGINE_SETTING_VALUES[preset_name][base], "quant": setting_quant(preset_name, base), "mmap": "on"}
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


def ensure_models(preset_name, values, with_image):
    """Paths of the model files by engine role, downloaded when missing."""
    try:
        from huggingface_hub import hf_hub_download, try_to_load_from_cache
    except ImportError:
        fail(EXIT_MISSING_DEPENDENCY, "huggingface_hub missing in the skill environment")
    preset = PRESETS[preset_name]
    files = {"diffusion": preset["diffusion"][values["quant"]], "llm": preset["llm"][values["text_encoder"]],
             "vae": preset["vae"]}
    roles = ["tokenizer"] + ["step_lora"] * (values.get("step_lora") == "on") + list(IMAGE_INPUT_ROLES) * with_image
    files.update({role: preset[role] for role in roles if role in preset})
    # WHY: a file shared with another preset may be cached already, only missing files need disk space
    missing_gb = sum(item["size_gb"] for item in files.values()
                     if not isinstance(try_to_load_from_cache(item["repository"], item["name"],
                                                              revision=item["revision"]), str))
    free_gb = free_disk_gb(MODEL_CACHE)
    if missing_gb and free_gb < missing_gb + DISK_MARGIN_GB:
        fail(EXIT_RESOURCE_SHORTAGE, "free disk %.1fGB, %s still needs about %.1fGB" % (free_gb, preset_name, missing_gb))
    return {role: hf_hub_download(item["repository"], item["name"], revision=item["revision"])
            for role, item in files.items()}


def check_not_blank(path, advice):
    from PIL import Image, ImageStat

    spread = max(ImageStat.Stat(Image.open(path).convert("RGB")).stddev)
    if spread < MIN_PIXEL_STDDEV:
        fail(EXIT_INVALID_OUTPUT, "output is a flat colour (pixel stddev %.1f), model files may not match%s"
             % (spread, advice))


def main(argv=None, record=None):
    """One image. record holds the answers to run with, default: the preflight.json next to the output."""
    parser = argparse.ArgumentParser(description="engine preset generation, one image per run")
    parser.add_argument("prompt", nargs="?", help="natural-language English prompt, left out with --layout")
    parser.add_argument("out_path", help="PNG file path")
    parser.add_argument("--preset", required=True, choices=sorted(PRESETS))
    parser.add_argument("--seed", type=int, default=DEFAULT_SEED)
    parser.add_argument("--ratio", type=ratio_argument,
                        help="W:H of the target, default: the custom size the user named, then 3:4")
    parser.add_argument("--layout", help="layout draft JSON of moss-image, takes the place of the prompt and --ratio")
    parser.add_argument("--image", help="input image, needs the task recorded with preflight.py --task")
    parser.add_argument("--strength", type=strength_argument,
                        help="with --image on High quality: 0-1, default: the recorded --source-keep answer")
    parser.add_argument("--threads", type=int, default=0)
    parser.add_argument("--device", default=AUTO, choices=DEVICE_CHOICES,
                        help="auto runs on the CPU and speeds up with a supported GPU, cpu always runs on the CPU")
    # WHY: the prompt is optional, so the two paths are matched after all options wherever the options stand
    args = parser.parse_intermixed_args(argv)
    if not args.out_path.lower().endswith(".png"):
        fail(EXIT_QUERY_OR_ARGUMENT, "out_path must end with .png")
    draft = None
    if args.layout:
        if args.preset not in LAYOUT_PRESETS or args.prompt or args.ratio or args.image:
            fail(EXIT_QUERY_OR_ARGUMENT, "--layout goes only with %s and without a prompt, --ratio, or --image"
                 % ", ".join(LAYOUT_PRESETS))
        draft = read_draft(args.layout)
        args.ratio = (draft["width"], draft["height"])
    elif not args.prompt:
        fail(EXIT_QUERY_OR_ARGUMENT, "give a prompt, or a layout draft with --layout")
    record = record or load_preflight(args.out_path)
    gen_setting, custom = recorded_gen_setting(record)
    values = resolve_values(args.preset, gen_setting, custom)
    image_input = load_image_input(args.image, args.strength, record, args.preset)
    if image_input is None:
        resolution, size = generation_size(args.preset, record, args.ratio)
    elif args.ratio:
        fail(EXIT_QUERY_OR_ARGUMENT, "--ratio goes only without --image, the result keeps the ratio of the input image")
    else:
        resolution, size = image_generation_size(args.preset, record, image_input["image"].size)
    if draft:
        args.prompt = prompt_at(draft, size)
    if values.get("step_lora") == "on" and "steps" not in custom:
        values["steps"] = step_lora_steps(size[0] * size[1])
    check_memory(args.preset, values, size)
    engine = platform_engine()
    if engine is None:
        fail(EXIT_UNSUPPORTED_PLATFORM, "no pinned engine for %s %s (supported: %s), offer another preset"
             % (platform.system(), platform.machine(), ", ".join("%s %s" % key for key in ENGINE_ASSETS)))
    binary = ensure_engine(engine)
    device = choose_device(engine, args.device)
    models = ensure_models(args.preset, values, image_input is not None)
    # WHY: the engine writes into its working folder, a full path may hold a folder name it cannot read
    rendered = CACHE_ROOT / ("engine-%d.png" % os.getpid())
    command = [str(binary), "--diffusion-model", engine_path(models["diffusion"]), "--llm", engine_path(models["llm"]),
               "--vae", engine_path(models["vae"]),
               "-p", engine_prompt(args.preset, args.prompt, models), "--cfg-scale", str(values["guidance"]),
               "--steps", str(values["steps"]),
               "-W", str(size[0]), "-H", str(size[1]), "--seed", str(args.seed),
               "--diffusion-fa", "--vae-tiling",
               "-t", str(args.threads or os.cpu_count() or 1), "-o", rendered.name]
    command += model_arguments(models, values["steps"])
    if values["mmap"] == "on":
        # WHY: without --mmap the weights are copied into RAM and small machines run out of memory
        command.append("--mmap")
    if device == CPU:
        command += ["--backend", CPU]
    # WHY: same reason as the output, the copy sits in the working folder under an English name
    input_copy = CACHE_ROOT / ("engine-input-%d.png" % os.getpid())
    command += image_input_arguments(args.preset, image_input, input_copy.name)
    # WHY: a size larger than the GPU memory holds ends without an image there, the CPU completes the same request
    advice = ", rerun with --device cpu" if device == GPU else ""
    started = time.time()
    try:
        if image_input:
            fit_input_image(image_input["image"], reference_size(args.preset, size)).save(input_copy)
        finished = subprocess.call(command, env=engine_environment(engine), cwd=CACHE_ROOT) == 0
    finally:
        input_copy.unlink(missing_ok=True)
    if not finished or not rendered.is_file():
        fail(EXIT_INVALID_OUTPUT, "engine run failed on the %s%s" % (device, advice))
    shutil.move(rendered, args.out_path)
    check_not_blank(args.out_path, advice)
    print(json.dumps({"path": args.out_path, "prompt": args.prompt, "seed": args.seed, "preset": args.preset,
                      "gen_setting": gen_setting, "steps": values["steps"], "guidance": values["guidance"],
                      "step_lora": values.get("step_lora"), "quant": values["quant"], "mmap": values["mmap"],
                      "text_encoder": values["text_encoder"], "device": device, "resolution": resolution,
                      "size": "%dx%d" % size,
                      "seconds": round(time.time() - started, 1), **image_input_report(image_input)}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
