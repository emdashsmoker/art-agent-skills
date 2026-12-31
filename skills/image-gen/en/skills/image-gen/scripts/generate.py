"""Generate images with a local Stable Diffusion 1.5 family preset on the CPU, faster with a GPU.

WHY: one command must cover model loading, square generation, cropping to the target
     ratio, and output checks, so every session produces the same result from the same inputs.
HOW: generation is square, these presets were trained on square crops and repeat or stretch
     subjects in other shapes. The recorded generation resolution sets the edge, and Standard
     also takes a custom portrait size up to the height its model card states. When
     final upscaling is chosen, the output keeps the working size and only the target ratio,
     finalize.py later upscales once. When it is not chosen, the output is resized here.
     --image gives an input image: Standard starts from it at a strength and keeps its ratio, not a square.
     A GPU that torch supports speeds up the run, --device cpu keeps it on the CPU. The noise always comes
     from the CPU, so one seed starts from the same noise on both.
"""
import common  # noqa: F401  (sets the skill-owned cache before any Hugging Face import)

import argparse
import json
import os
import re
import sys
import time
from pathlib import Path

from common import (AUTO, CUSTOM, DEVICE_CHOICES, DIFFUSERS_CUSTOM_KEYS, DIFFUSERS_INPUT_MULTIPLE,
                    DIFFUSERS_SETTING_VALUES, EXIT_MISSING_DEPENDENCY, EXIT_QUERY_OR_ARGUMENT, EXIT_RESOURCE_SHORTAGE,
                    EXIT_WRITE_FAILURE, MODEL_DEFAULT, check_custom_keys, diffusers_memory_gb, diffusers_size, fail,
                    fit_input_image, gpu_memory_guard, image_input_report, input_image_size, load_image_input,
                    load_preflight, log, recorded_gen_setting, recorded_resolution, strength_argument, verify_image)
from probe import pick_device, pick_dtype, torch_dtype, total_ram_gb

DEFAULT_PRESET = "dreamshaper-8-lcm"
DEFAULT_SEED = 42
JPEG_QUALITY = 92
SAFE_NAME_PATTERN = re.compile(r"[^\w.-]+")
# WHY: output below 512px is too small for most uses when no final upscaling follows
MIN_EDGE_WITHOUT_UPSCALING = 512

# Values come from each model card or from the author's tuning, see references/models.md.
# Steps and guidance of each generation setting are in common.DIFFUSERS_SETTING_VALUES,
# the square edge of each generation resolution in common.DIFFUSERS_EDGES.
PRESETS = {
    "dreamshaper-8-lcm": {"model_id": "Lykon/dreamshaper-8-lcm", "scheduler": "lcm"},
    "sdxs": {"model_id": "IDKiro/sdxs-512-dreamshaper", "scheduler": None},
    # WHY: the LCM scheduler collapses shapes on this model, DPM-Solver keeps them stable
    "tiny-sd": {"model_id": "segmind/tiny-sd", "scheduler": "dpm"},
}


def resolve_values(preset_name, gen_setting, custom):
    """Steps, guidance, and requested dtype of the chosen generation setting."""
    if gen_setting != CUSTOM:
        return dict(DIFFUSERS_SETTING_VALUES[preset_name][gen_setting], dtype="auto")
    check_custom_keys(custom, DIFFUSERS_CUSTOM_KEYS, preset_name)
    # WHY: a custom setting changes only the values the user named, the rest follow the default setting
    values = dict(DIFFUSERS_SETTING_VALUES[preset_name][MODEL_DEFAULT], dtype="auto")
    values.update(custom)
    return values


def choose_dtype(preset_name, requested, size, device):
    # WHY: a larger size needs more memory, float32 is picked only when it fits at this size
    fp32_need = diffusers_memory_gb(preset_name, "fp32", size[0] * size[1])
    return torch_dtype(pick_dtype(fp32_need, requested, device))


def generation_size(preset_name, record):
    """Width and height of the recorded generation resolution, stop when a custom size does not fit the preset."""
    resolution, custom_size = recorded_resolution(record)
    try:
        return resolution, diffusers_size(preset_name, resolution, custom_size)
    except ValueError as error:
        fail(EXIT_QUERY_OR_ARGUMENT, "%s. Ask again and rerun preflight.py" % error)


def image_generation_size(size, source_size):
    """The pixel count of the generation resolution at the ratio of the input image."""
    pixels = size[0] * size[1]
    return input_image_size(pixels, source_size, DIFFUSERS_INPUT_MULTIPLE, pixels)


def check_steps(steps, strength):
    """WHY: an initial image runs only the share of the steps its strength names, rounded down, and none for a low one."""
    if int(steps * strength) < 1:
        fail(EXIT_QUERY_OR_ARGUMENT, "%d steps at strength %g run no step, use the default setting or a higher strength"
             % (steps, strength))


def check_memory(preset_name, dtype, size):
    import torch

    ram = total_ram_gb()
    need = diffusers_memory_gb(preset_name, "fp32" if dtype == torch.float32 else "bf16", size[0] * size[1])
    if ram is not None and ram < need:
        fail(EXIT_RESOURCE_SHORTAGE, "total RAM %.1fGB is below %.1fGB for this preset at %dx%d"
             % (ram, need, size[0], size[1]))


def load_pipeline(preset, dtype, threads, device, from_image=False):
    try:
        import torch
        from diffusers import (DPMSolverMultistepScheduler, LCMScheduler, StableDiffusionImg2ImgPipeline,
                               StableDiffusionPipeline)
    except ImportError:
        fail(EXIT_MISSING_DEPENDENCY, "torch or diffusers missing, install the dependencies in the skill environment")
    torch.set_num_threads(threads or os.cpu_count() or 1)
    # NOTE: newer diffusers also accepts dtype=, torch_dtype is kept for older releases
    pipeline = StableDiffusionImg2ImgPipeline if from_image else StableDiffusionPipeline
    pipe = pipeline.from_pretrained(preset["model_id"], torch_dtype=dtype, safety_checker=None)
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


def crop_to_ratio(image, width, height, anchor_x, anchor_y, allow_upscale):
    """Cover the target box, then cut at the anchor (0.0 left or top, 1.0 right or bottom).

    With allow_upscale False the result keeps the target ratio at working scale,
    for example 1024x576 from a 512px square becomes 512x288.
    """
    from PIL import Image

    if not allow_upscale:
        shrink = min(1.0, image.width / width, image.height / height)
        width, height = round(width * shrink), round(height * shrink)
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
    suffix = "" if count == 1 else "-%02d" % (index + 1)
    candidate = directory / ("%s%s.%s" % (stem, suffix, image_format))
    serial = 2
    # WHY: never overwrite an earlier result unless asked
    while candidate.exists() and not overwrite:
        candidate = directory / ("%s%s-%d.%s" % (stem, suffix, serial, image_format))
        serial += 1
    return candidate


def save(image, destination, image_format):
    try:
        if image_format == "jpg":
            image.convert("RGB").save(destination, "JPEG", quality=JPEG_QUALITY)
        else:
            image.convert("RGB").save(destination, "PNG")
    except OSError as error:
        fail(EXIT_WRITE_FAILURE, "could not save %s (%s)" % (destination, error))


def shape_output(image, args, size, defer_upscaling):
    """Apply the target size rule and return the image with its expected size."""
    from PIL import Image

    if args.width:
        shaped = crop_to_ratio(image, args.width, args.height, args.anchor_x, args.anchor_y,
                               allow_upscale=not defer_upscaling)
        return shaped, shaped.size
    if not defer_upscaling and min(size) < MIN_EDGE_WITHOUT_UPSCALING:
        scale = MIN_EDGE_WITHOUT_UPSCALING / min(size)
        enlarged = (round(size[0] * scale), round(size[1] * scale))
        return image.resize(enlarged, Image.LANCZOS), enlarged
    return image, image.size


def parse_arguments(argv):
    parser = argparse.ArgumentParser(description="local text-to-image")
    parser.add_argument("--prompt", required=True, help="English prompt")
    parser.add_argument("--out", required=True, help="output directory or file path")
    parser.add_argument("--name", help="base file name")
    parser.add_argument("--format", default="png", choices=["png", "jpg"])
    parser.add_argument("--width", type=int)
    parser.add_argument("--height", type=int)
    parser.add_argument("--anchor-x", dest="anchor_x", type=float, default=0.5)
    parser.add_argument("--anchor-y", dest="anchor_y", type=float, default=0.5)
    parser.add_argument("--seed", type=int, default=DEFAULT_SEED)
    parser.add_argument("--count", type=int, default=1, help="images from one model load, seed +1 each")
    parser.add_argument("--preset", choices=sorted(PRESETS), help="default: preflight record, then %s" % DEFAULT_PRESET)
    parser.add_argument("--image", help="input image, needs the task recorded with preflight.py --task")
    parser.add_argument("--strength", type=strength_argument,
                        help="with --image: 0-1, default: the recorded --source-keep answer")
    parser.add_argument("--dtype", default="auto", choices=["auto", "fp32", "bf16"])
    parser.add_argument("--threads", type=int, default=0, help="0 uses all logical cores")
    parser.add_argument("--device", default=AUTO, choices=DEVICE_CHOICES,
                        help="auto runs on the CPU and speeds up with a supported GPU, cpu always runs on the CPU")
    parser.add_argument("--overwrite", action="store_true")
    return parser.parse_args(argv)


def validate(args):
    if bool(args.width) != bool(args.height):
        fail(EXIT_QUERY_OR_ARGUMENT, "--width and --height go together")
    if args.count < 1:
        fail(EXIT_QUERY_OR_ARGUMENT, "--count must be 1 or more")
    if not (0.0 <= args.anchor_x <= 1.0 and 0.0 <= args.anchor_y <= 1.0):
        fail(EXIT_QUERY_OR_ARGUMENT, "--anchor-x and --anchor-y must be within 0.0-1.0")


def main(argv=None):
    args = parse_arguments(argv)
    validate(args)
    record = load_preflight(args.out)
    if record.get("enhance") is None:
        fail(EXIT_QUERY_OR_ARGUMENT, "preflight.json has no upscaling answer, ask the user and rerun preflight.py")
    recorded = record.get("preset")
    preset_name = args.preset or (recorded if recorded in PRESETS else DEFAULT_PRESET)
    preset = PRESETS[preset_name]
    gen_setting, custom = recorded_gen_setting(record)
    values = resolve_values(preset_name, gen_setting, custom)
    resolution, size = generation_size(preset_name, record)
    image_input = load_image_input(args.image, args.strength, record, preset_name)
    if image_input:
        check_steps(values["steps"], image_input["strength"])
        size = image_generation_size(size, image_input["image"].size)
    device = pick_device(args.device)
    # WHY: an explicit --dtype on the command line overrides the recorded custom value
    dtype = choose_dtype(preset_name, args.dtype if args.dtype != "auto" else values["dtype"], size, device)
    check_memory(preset_name, dtype, size)
    defer_upscaling = record["enhance"] != "none"
    started = time.time()
    with gpu_memory_guard(device):
        pipe = load_pipeline(preset, dtype, args.threads, device, from_image=image_input is not None)
    log("preset=%s setting=%s steps=%d guidance=%g device=%s dtype=%s resolution=%s %dx%d loaded in %.1fs, "
        "prompts stay on this machine" % (preset_name, gen_setting, values["steps"], values["guidance"], device,
                                          str(dtype).replace("torch.", ""), resolution, size[0], size[1],
                                          time.time() - started))
    warn_if_truncated(pipe, args.prompt)
    import torch

    # WHY: the text pipeline takes the size, the image pipeline takes it from the fitted input image
    canvas = ({"image": fit_input_image(image_input["image"], size), "strength": image_input["strength"]}
              if image_input else {"height": size[1], "width": size[0]})
    basename = args.name or SAFE_NAME_PATTERN.sub("-", "-".join(args.prompt.split()[:6]).lower()).strip("-.")[:60] or "image"
    for index in range(args.count):
        seed = args.seed + index
        started = time.time()
        with gpu_memory_guard(device):
            image = pipe(args.prompt, num_inference_steps=values["steps"], guidance_scale=values["guidance"],
                         generator=torch.Generator().manual_seed(seed), **canvas).images[0]
        seconds = time.time() - started
        image, expected = shape_output(image, args, size, defer_upscaling)
        destination = output_path(args.out, basename, args.format, index, args.count, args.overwrite)
        save(image, destination, args.format)
        verify_image(destination, args.format, expected)
        print(json.dumps({"path": str(destination), "prompt": args.prompt, "seed": seed, "preset": preset_name,
                          "gen_setting": gen_setting, "steps": values["steps"], "guidance": values["guidance"],
                          "device": device, "dtype": str(dtype).replace("torch.", ""), "resolution": resolution,
                          "generation_size": "%dx%d" % size, "size": "%dx%d" % expected,
                          "seconds": round(seconds, 1), "final_upscaling": record["enhance"],
                          **image_input_report(image_input)}, ensure_ascii=False))
    if defer_upscaling:
        log("Outputs are working size. After defect handling and trimming, run finalize.py once on the adopted image.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
