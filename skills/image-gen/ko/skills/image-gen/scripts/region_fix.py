"""Redraw one measured rectangle with SD 1.5 inpainting, everything outside stays as it was.

WHY: one small flaw (a broken glasses rim, a missing strap, a gap in clothing that should be
     covered) should not force the user to throw away an image they otherwise like.
HOW: a square area around the box goes through inpainting with LCM-LoRA (6 steps), the
     result is pasted back through a feathered mask. Box coordinates come from grid_measure.py.
     --count redraws the same box with several seeds from one model load.
     Two options change the redraw, both are off unless given. --preset hands the square area to Precise
     (flux2-klein-4b) or Graphic (moss-image), which follow an instruction and take minutes. --sharpen enlarges the redrawn area with
     super-resolution when the area is larger than the redrawn image.
     Runs on the CPU, faster with a GPU that torch supports. --device cpu keeps it on the CPU.
"""
import common  # noqa: F401

import argparse
import contextlib
import os
import sys
import tempfile
import time
from pathlib import Path

from common import (AUTO, DEVICE_CHOICES, EXIT_MISSING_DEPENDENCY, EXIT_QUERY_OR_ARGUMENT, IMAGE_TASK_PRESETS,
                    OPTIMIZED, REGION, fail, gpu_memory_guard, load_preflight, log, read_input_image)
from probe import pick_device, pick_dtype, torch_dtype

INPAINT_MODEL = "stable-diffusion-v1-5/stable-diffusion-inpainting"
LCM_LORA = "latent-consistency/lcm-lora-sdv1-5"
LCM_LORA_FILE = "pytorch_lora_weights.safetensors"
STEPS, GUIDANCE = 6, 1.5
# WHY: 0.65 extends existing shapes without redrawing them over each other,
#      adding fabric over a bare area, such as lengthening a short sleeve, needs 1.0 because lower
#      strength keeps the original colours
DEFAULT_STRENGTH = 0.65
CROP_SIZE = 512
# WHY: a wider square lets the model see surrounding colours and folds
BOX_PAD_RATIO = 0.6
MASK_PAD_RATIO = 0.15
MASK_BLUR = 8
NEGATIVE = "deformed, tangled, broken, blurry"
DEFAULT_SEED = 42
# Colour matching of an area redrawn by a preset: grids from coarse to fine, and the difference (0-255) above which a pixel
# counts as changed on purpose.
SHIFT_GRIDS = (2, 4, 8, 16, 32)
SHIFT_LIMIT = 40
SHIFT_BLUR = 2
SHIFT_CONFIDENCE = 8
MIN_SHARE = 1e-3
# WHY: fp16 weight files are expanded in RAM when run in float32
FP32_MIN_RAM_GB = 6.0


def parse_box(text):
    try:
        box = [int(v) for v in text.split(",")]
    except ValueError:
        box = []
    if len(box) != 4 or box[0] >= box[2] or box[1] >= box[3]:
        fail(EXIT_QUERY_OR_ARGUMENT, "box must be x0,y0,x1,y1 with x0<x1 and y0<y1")
    return box


def square_crop_box(box, width, height):
    x0, y0, x1, y1 = box
    side = min(int(max(x1 - x0, y1 - y0) * (1 + BOX_PAD_RATIO)), width, height)
    cx, cy = (x0 + x1) // 2, (y0 + y1) // 2
    left = min(max(cx - side // 2, 0), width - side)
    top = min(max(cy - side // 2, 0), height - side)
    return left, top, left + side, top + side


def ensure_box_fits(box, crop):
    """WHY: the square input cannot exceed the short side of the image. On a wide trimmed image a
    longer box would be redrawn only in part while the run still succeeds, so stop before loading."""
    if box[0] < crop[0] or box[1] < crop[1] or box[2] > crop[2] or box[3] > crop[3]:
        fail(EXIT_QUERY_OR_ARGUMENT, "BOX_TOO_LARGE: box %s does not fit the square input %s, split it into parts "
             "shorter than the image short side" % (box, list(crop)))


def build_mask(box, crop):
    from PIL import Image, ImageDraw, ImageFilter

    left, top, right, _ = crop
    scale = CROP_SIZE / (right - left)
    # WHY: each direction takes its own margin, one margin for both spreads a wide flat box over the intact area above
    #      and below it
    pad_x, pad_y = int((box[2] - box[0]) * MASK_PAD_RATIO), int((box[3] - box[1]) * MASK_PAD_RATIO)
    mask = Image.new("L", (CROP_SIZE, CROP_SIZE), 0)
    ImageDraw.Draw(mask).rectangle([(box[0] - pad_x - left) * scale, (box[1] - pad_y - top) * scale,
                                    (box[2] + pad_x - left) * scale, (box[3] + pad_y - top) * scale], fill=255)
    return mask.filter(ImageFilter.GaussianBlur(MASK_BLUR))


def build_fade(box, crop):
    """The paste mask for a preset: opaque in the box, fading out over the margin that the long side of the box has.

    WHY: a preset draws an arm or a strand of hair a few pixels beside the original, so a narrow feather cuts it off at
         the box. Over a wide margin the two run into each other, and a slight colour difference fades as well.
         Beside the short side of the box the area reaches further. The preset may finish a hand there that the edge of
         the area cuts off, so the fade keeps the same width on every side.
    """
    import numpy
    from PIL import Image

    side = crop[2] - crop[0]
    width = max(box[2] - box[0], box[3] - box[1]) * BOX_PAD_RATIO / 2
    from_start = numpy.arange(1, side + 1)
    from_end = from_start[::-1]

    def fade(start, end):
        """1 between start and end, falling to 0 within the width or at the edge of the area. A box at the edge stays opaque."""
        before, after = max(min(width, start), 1), max(min(width, side - end), 1)
        rising, falling = (from_start - max(start - before, 0)) / before, (from_end - max(side - end - after, 0)) / after
        return numpy.minimum(rising, falling).clip(0, 1)

    level = numpy.minimum(fade(box[0] - crop[0], box[2] - crop[0]),
                          fade(box[1] - crop[1], box[3] - crop[1])[:, None])
    smooth = level * level * (3 - 2 * level)
    return Image.fromarray((smooth * 255).round().astype(numpy.uint8))


def load_pipeline(device):
    try:
        import torch
        from diffusers import AutoPipelineForInpainting, LCMScheduler
    except ImportError:
        fail(EXIT_MISSING_DEPENDENCY, "torch, diffusers, or peft missing in the skill environment")
    torch.set_num_threads(os.cpu_count() or 1)
    dtype = torch_dtype(pick_dtype(FP32_MIN_RAM_GB, device=device))
    pipe = AutoPipelineForInpainting.from_pretrained(INPAINT_MODEL, torch_dtype=dtype, variant="fp16",
                                                     safety_checker=None)
    pipe.scheduler = LCMScheduler.from_config(pipe.scheduler.config)
    # Without the file name, diffusers asks Hugging Face for it on every run and stops when that request is refused.
    pipe.load_lora_weights(LCM_LORA, weight_name=LCM_LORA_FILE)
    pipe.fuse_lora()
    pipe.set_progress_bar_config(disable=True)
    log("inpainting device=%s dtype=%s" % (device, str(dtype).replace("torch.", "")))
    return pipe.to(device), torch


def inpaint(pipe, torch, area, mask, prompt, seed, strength):
    """The square area redrawn inside the mask by the inpainting model."""
    from PIL import Image

    return pipe(prompt=prompt, negative_prompt=NEGATIVE, image=area.resize((CROP_SIZE, CROP_SIZE), Image.LANCZOS),
                mask_image=mask, num_inference_steps=STEPS, guidance_scale=GUIDANCE, strength=strength,
                generator=torch.Generator().manual_seed(seed)).images[0]


def redraw_record(preset, out_path, face):
    """The recorded answers as the redraw uses them.

    WHY: the generation setting and resolution were answered for the preset that draws the picture. When another preset
         repairs a part of it, they name steps, files, and sizes of a different model, so the tuned values apply.
         The resolution of a repair is an answer of its own, one for a face restored with Precise and one for the other
         repairs. A partial change has none and keeps the generation answer.
    """
    record = {**load_preflight(out_path), "task": REGION}
    if record.get("preset") != preset:
        record.update({"gen_setting": OPTIMIZED, "gen_custom": None, "resolution": OPTIMIZED, "resolution_custom": None})
    # A face redrawn with Precise although the record names another tool has no resolution of its own. It takes the one
    # for the other repairs.
    item = "face_resolution" if face and record.get("face_resolution") else "region_resolution"
    if record.get(item):
        record.update({"resolution": record[item], "resolution_custom": record.get(item + "_custom")})
    return record


def redraw_with_preset(preset, area, prompt, seed, device, out_path, face):
    """The square area redrawn as a whole by an engine preset, the box and a fading margin are pasted back.

    WHY: the preset sees the area alone, so the box gets every pixel of the generation size even in a large photo.
    """
    from PIL import Image

    import generate_sdcpp

    drawn = Path(out_path).with_name("region-%d-%d.png" % (os.getpid(), seed))
    with tempfile.TemporaryDirectory() as folder:
        source = Path(folder) / "area.png"
        area.save(source)
        try:
            # WHY: stdout belongs to the report of this script
            with contextlib.redirect_stdout(sys.stderr):
                generate_sdcpp.main([prompt, str(drawn), "--preset", preset, "--image", str(source),
                                     "--seed", str(seed), "--device", device],
                                    redraw_record(preset, out_path, face))
            with Image.open(drawn) as image:
                return image.convert("RGB")
        finally:
            drawn.unlink(missing_ok=True)


def enlarge(redrawn, side, sharpen, device):
    """The redrawn area at the size of the original area.

    WHY: plain enlargement leaves the area softer than a clean photo around it. Super-resolution also removes grain,
         so in a grainy photo the area looks smoother than its surroundings, and the user decides.
    """
    from PIL import Image

    if sharpen and side > redrawn.width:
        import torch

        from finalize import build_network, super_resolve

        with gpu_memory_guard(device):
            redrawn = super_resolve(redrawn, build_network("general", torch), torch, device)
    return redrawn.resize((side, side), Image.LANCZOS)


def local_shift(difference, known):
    """The colour difference at every pixel, carried smoothly from the known pixels into the unknown ones.

    HOW: averages the known pixels on a coarse grid and refines it on finer grids where known pixels are near.
    """
    import numpy
    from PIL import Image

    def resized(values, size, method):
        return numpy.asarray(Image.fromarray(values.astype(numpy.float32)).resize(size, method))

    full = known.shape[::-1]
    shift = numpy.zeros_like(difference) + numpy.median(difference[known], axis=0)
    for cells in SHIFT_GRIDS:
        grid = (cells, cells)
        share = resized(known, grid, Image.BOX)
        near = resized(numpy.clip(share * SHIFT_CONFIDENCE, 0, 1), full, Image.BILINEAR)
        for channel in range(3):
            total = resized(difference[..., channel] * known, grid, Image.BOX)
            coarse = resized(shift[..., channel], grid, Image.BOX)
            average = numpy.where(share > MIN_SHARE, total / numpy.maximum(share, MIN_SHARE), coarse)
            shift[..., channel] += (resized(average, full, Image.BILINEAR) - shift[..., channel]) * near
    return shift


def match_colors(redrawn, area, mask):
    """The redrawn area without the colour shift the preset adds.

    WHY: a preset redraws the whole area and shifts its colours, a blue sky more than skin or hair, so one value for the
         whole area leaves a rectangle in a smooth background. The pixels outside the mask should have stayed, so the
         shift is read next to the box and carried into it. Pixels that changed on purpose, such as an object that
         reaches over the box, are left out.
    """
    import numpy
    from PIL import Image, ImageFilter

    outside = numpy.asarray(mask.resize(redrawn.size)) == 0
    if not outside.any():
        return redrawn
    soft = ImageFilter.GaussianBlur(SHIFT_BLUR)
    difference = numpy.asarray(redrawn.filter(soft), dtype=float) - numpy.asarray(area.filter(soft), dtype=float)
    distance = numpy.abs(difference - numpy.median(difference[outside], axis=0)).max(axis=2)
    shift = local_shift(difference, outside & (distance < SHIFT_LIMIT))
    return Image.fromarray(numpy.clip(numpy.asarray(redrawn, dtype=float) - shift, 0, 255).round().astype(numpy.uint8))


def paste_back(image, redrawn, crop, mask):
    """The image with the redrawn area pasted through the feathered mask, the rest stays pixel for pixel."""
    patched = image.copy()
    patched.paste(redrawn, crop[:2], mask.resize(redrawn.size))
    return patched


def output_path(out_path, index, count):
    """The given path for one image, numbered paths such as name-01.png for several."""
    path = Path(out_path)
    return out_path if count == 1 else str(path.with_name("%s-%02d%s" % (path.stem, index + 1, path.suffix)))


def main():
    parser = argparse.ArgumentParser(description="redraw one rectangle with SD 1.5 inpainting")
    parser.add_argument("in_path")
    parser.add_argument("out_path")
    parser.add_argument("box", help="x0,y0,x1,y1 in pixels")
    parser.add_argument("prompt", help="English prompt that describes the result")
    parser.add_argument("seed", nargs="?", type=int, default=DEFAULT_SEED)
    parser.add_argument("strength", nargs="?", type=float, help="default: %g" % DEFAULT_STRENGTH)
    parser.add_argument("--count", type=int, default=1, help="images from one model load, seed +1 each")
    parser.add_argument("--preset", choices=IMAGE_TASK_PRESETS[REGION],
                        help="redraw with this preset, write the prompt as an instruction, takes no strength")
    parser.add_argument("--face", action="store_true",
                        help="with --preset: the box holds a face, redraw it at the resolution of the face restoration answer")
    parser.add_argument("--sharpen", action="store_true", help="enlarge the redrawn area with super-resolution")
    parser.add_argument("--device", default=AUTO, choices=DEVICE_CHOICES,
                        help="auto runs on the CPU and speeds up with a supported GPU, cpu always runs on the CPU")
    args = parser.parse_args()
    if args.count < 1:
        fail(EXIT_QUERY_OR_ARGUMENT, "--count must be 1 or more")
    if args.preset and args.strength is not None:
        fail(EXIT_QUERY_OR_ARGUMENT, "%s reads the area as a reference and takes no strength" % args.preset)
    strength = DEFAULT_STRENGTH if args.strength is None else args.strength
    box = parse_box(args.box)
    started = time.time()
    image = read_input_image(args.in_path)
    crop = square_crop_box(box, image.width, image.height)
    ensure_box_fits(box, crop)
    area, mask, side = image.crop(crop), build_mask(box, crop), crop[2] - crop[0]
    device = pick_device(args.device)
    if not args.preset:
        with gpu_memory_guard(device):
            pipe, torch = load_pipeline(device)
    for index in range(args.count):
        seed = args.seed + index
        if args.preset:
            redrawn = redraw_with_preset(args.preset, area, args.prompt, seed, args.device, args.out_path,
                                         args.face)
        else:
            with gpu_memory_guard(device):
                redrawn = inpaint(pipe, torch, area, mask, args.prompt, seed, strength)
        redrawn = enlarge(redrawn, side, args.sharpen, device)
        if args.preset:
            redrawn = match_colors(redrawn, area, mask)
        path = output_path(args.out_path, index, args.count)
        paste_back(image, redrawn, crop, build_fade(box, crop) if args.preset else mask).save(path)
        print("%s %s %.1f sec" % (path, args.preset or "strength=%.2f" % strength, time.time() - started), flush=True)
        started = time.time()


if __name__ == "__main__":
    main()
