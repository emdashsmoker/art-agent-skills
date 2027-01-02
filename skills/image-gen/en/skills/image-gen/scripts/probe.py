"""Report what this machine can run, and optionally estimate seconds per image.

WHY: disk, memory, CPU features, and network decide which presets can run and how long
     they take, and these differ on every machine. Measure them here instead of assuming.
HOW: prints one JSON object. --estimate adds a short matrix-multiply benchmark (a few
     seconds) and converts it into per-preset estimates for each generation setting and
     each generation resolution. A GPU that speeds up torch is measured as well. Estimates are
     rough, the first real image gives the reliable number. --task estimates a request with an input image.
"""
import common  # noqa: F401

import argparse
import importlib.util
import json
import os
import platform
import subprocess
import sys
import time
import urllib.request

from common import (AUTO, CACHE_ROOT, CPU, CUSTOM, DIFFUSERS_CUSTOM_KEYS, DIFFUSERS_EDGES, DIFFUSERS_EDGE_MULTIPLE,
                    DIFFUSERS_INPUT_MULTIPLE, DIFFUSERS_SETTING_VALUES, ENGINE_4BIT_ONLY, ENGINE_DEFAULT_RATIO,
                    ENGINE_MAX_PIXELS, ENGINE_SETTING_VALUES, ENGINE_SIDE_MULTIPLE, EXIT_MISSING_DEPENDENCY,
                    IMAGE_INPUT_MODES, IMAGE_STRENGTHS, IMAGE_TASKS, IMAGE_TASK_PRESETS, MEMORY_REQUIREMENTS_GB,
                    MODEL_CACHE, MODEL_DEFAULT, OPTIMIZED, REFERENCE, SETTING_QUANT, diffusers_memory_gb,
                    diffusers_size, engine_custom_keys, engine_directory, engine_gpus, engine_memory_gb, engine_pixels,
                    engine_size, fail, free_disk_gb, input_image_size, log, optimized_engine_pixels, parse_gen_custom,
                    parse_ratio, parse_resolution_custom, platform_engine, setting_quant)

HUB_URL = "https://huggingface.co"
HUB_TIMEOUT_SECONDS = 10
BENCH_MATRIX = 1024
# WHY: a small matrix leaves a GPU waiting between operations and understates its speed
GPU_BENCH_MATRIX = 4096
BENCH_SECONDS = 1.5
# WHY: effective work per image in GFLOP = (seconds per image) x (benchmark GFLOPS), per generation setting.
#      "fp32" and "bf16" come from one calibration CPU without native bfloat16 instructions ("bf16" is the
#      emulated case, used only when bfloat16 is picked for lack of memory). "bf16_native" comes from one
#      calibration CPU with native bfloat16 instructions, against the bfloat16 benchmark. Default values scale the optimized values by the measured
#      ratio of the two settings. To recalibrate, run one image and this benchmark on the same machine and
#      multiply the seconds by the matching benchmark. A run with GPU acceleration is approximated by the
#      "fp32" values against the float16 benchmark of the GPU.
WORK_GFLOP_PER_IMAGE = {
    "dreamshaper-8-lcm": {OPTIMIZED: {"fp32": 10600, "bf16": 6400, "bf16_native": 22600},
                          MODEL_DEFAULT: {"fp32": 39800, "bf16": 24100, "bf16_native": 65700}},
    "sdxs": {OPTIMIZED: {"fp32": 850, "bf16": 510, "bf16_native": 2690},
             MODEL_DEFAULT: {"fp32": 850, "bf16": 510, "bf16_native": 2690}},
    "tiny-sd": {OPTIMIZED: {"fp32": 14500, "bf16": 8760, "bf16_native": 21400},
                MODEL_DEFAULT: {"fp32": 14500, "bf16": 8760, "bf16_native": 21400}},
    # WHY: the engine presets run quantized in their own engine, the float32 benchmark is the closest proxy
    "flux2-klein-4b": {OPTIMIZED: {"fp32": 152500}, MODEL_DEFAULT: {"fp32": 145600}},
    "z-image-turbo": {OPTIMIZED: {"fp32": 340000}, MODEL_DEFAULT: {"fp32": 316600}},
    # WHY: the default setting of MOSS-Image was not timed, its value counts 50 steps run twice each from the step time
    #      of the optimized setting
    "moss-image": {OPTIMIZED: {"fp32": 205400}, MODEL_DEFAULT: {"fp32": 4600000}},
}
QUANT_SETTING = {quant: setting for setting, quant in SETTING_QUANT.items()}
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
# WHY: the answer on how much of the original to keep comes after the estimate, the middle answer stands for it
ESTIMATE_SOURCE_KEEP = "balanced"
# WHY: the default setting is recommended when it fits memory and keeps the wait short: at most this many
#      seconds per image, so a request with extra candidates and regenerations still ends within minutes,
#      or at most this many times the optimized estimate, so a preset that is slow in both settings is not held back
RECOMMEND_MAX_SECONDS = 60
RECOMMEND_MAX_TIME_RATIO = 1.5
DEFAULT_CUSTOM_PRESET = "dreamshaper-8-lcm"
# WHY: seconds per image do not follow the pixel count alone, attention and tiled decoding grow differently by
#      model, so each preset keeps its measured curve: (pixel count, seconds relative to the optimized resolution)
#      from one calibration CPU, applied to every weight column and generation setting. The engine presets were
#      timed with 4-bit files, a stage at a time from the engine log, and evaluated at their step count. Points
#      timed in separate runs are scaled to meet at a size both runs timed, because the speed of one machine
#      drifts between runs. Linear between the points and along the nearest segment beyond them. To recalibrate,
#      time one image at each size on one machine and divide by the time at the optimized resolution.
RESOLUTION_TIME_SCALE = {
    "dreamshaper-8-lcm": ((384 * 384, 0.55), (512 * 512, 1.0), (640 * 640, 1.64), (768 * 768, 2.53),
                          (768 * 1024, 3.92)),
    "sdxs": ((384 * 384, 0.61), (512 * 512, 1.0), (640 * 640, 1.6), (768 * 768, 2.25)),
    "tiny-sd": ((384 * 384, 1.0), (512 * 512, 1.74), (640 * 640, 2.81), (768 * 768, 4.59)),
    "flux2-klein-4b": ((384 * 512, 1.0), (720 * 720, 2.37), (1024 * 1024, 4.65), (1440 * 1440, 10.22),
                       (2048 * 2048, 25.5)),
    "z-image-turbo": ((384 * 512, 1.0), (720 * 720, 2.67), (1024 * 1024, 6.65), (1280 * 1280, 11.01),
                      (1536 * 1536, 19.75)),
    # WHY: timed up to 1024x1024. The larger sizes follow the curve of Precise and the steps the step LoRA needs there.
    "moss-image": ((512 * 512, 1.0), (1024 * 1024, 4.55), (1536 * 1024, 11.0), (2048 * 2048, 49.9)),
}
# WHY: a custom suggestion walks from the default size toward the optimized size in these steps of edge length
SUGGESTION_EDGE_STEP = 64
DEPENDENCIES = ["torch", "diffusers", "transformers", "accelerate", "safetensors", "peft",
                "huggingface_hub", "PIL", "numpy", "gfpgan", "facexlib", "basicsr", "cv2"]


def cpu_features():
    """CPU name, core counts, and vector features. Uses torch when available (works on every OS)."""
    info = {"name": platform.processor() or platform.machine(), "logical_cores": os.cpu_count(),
            "physical_cores": None, "features": {}}
    try:
        import torch

        caps = torch.cpu.get_capabilities()
        info["name"] = caps.get("cpu_name") or info["name"]
        info["physical_cores"] = caps.get("num_physical_cores")
        for key in ("avx2", "avx512_f", "avx512_bf16", "amx_bf16"):
            if key in caps:
                info["features"][key] = bool(caps[key])
    except Exception:  # WHY: torch missing or too old, fall back to the Linux flag list
        try:
            with open("/proc/cpuinfo", encoding="utf-8") as handle:
                flags = next((line.split(":", 1)[1].split() for line in handle if line.startswith("flags")), [])
            info["features"] = {"avx2": "avx2" in flags, "avx512_f": "avx512f" in flags,
                                "avx512_bf16": "avx512_bf16" in flags, "amx_bf16": "amx_bf16" in flags}
        except OSError:
            pass
    return info


def pick_device(requested=AUTO):
    """Device type torch runs on: 'cpu', or the type of a supported GPU ('cuda', 'mps', 'xpu') that speeds it up.

    WHY: torch reports every supported GPU maker through one interface, so no maker is named here. A torch build
         may list a GPU it no longer has code for, so one small calculation confirms the speed-up.
    """
    try:
        import torch
    except ImportError:
        fail(EXIT_MISSING_DEPENDENCY, "torch missing, install the dependencies in the skill environment")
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


def native_bf16_supported():
    features = cpu_features()["features"]
    return bool(features.get("avx512_bf16") or features.get("amx_bf16"))


def pick_dtype(fp32_min_ram_gb, requested="auto", device=CPU):
    """'fp32' or 'bf16' for this CPU and memory, 'fp16' with a GPU, the same in both generation settings.

    WHY: float16 halves the GPU memory of the weights and every supported GPU type calculates it in hardware.
    WHY: bfloat16 halves weight memory but is emulated, and several times slower, on CPUs
         without native bfloat16 instructions. Use it when the CPU has them, or when float32 does not fit.
         bfloat16 keeps the exponent range of float32 and lowers only the mantissa precision, so images differ
         little and precision follows the machine.
    """
    if requested in ("fp32", "bf16"):
        return requested
    if device != CPU:
        return "fp16"
    if native_bf16_supported():
        return "bf16"
    ram = total_ram_gb()
    return "fp32" if ram is None or ram >= fp32_min_ram_gb else "bf16"


def total_ram_gb():
    try:
        if hasattr(os, "sysconf") and "SC_PHYS_PAGES" in os.sysconf_names:
            return os.sysconf("SC_PHYS_PAGES") * os.sysconf("SC_PAGE_SIZE") / 1024 ** 3
        if sys.platform == "darwin":
            return int(subprocess.check_output(["sysctl", "-n", "hw.memsize"])) / 1024 ** 3
        if sys.platform == "win32":
            import ctypes

            class MemoryStatus(ctypes.Structure):
                _fields_ = [("length", ctypes.c_ulong), ("load", ctypes.c_ulong),
                            ("total_phys", ctypes.c_ulonglong), ("avail_phys", ctypes.c_ulonglong),
                            ("total_page", ctypes.c_ulonglong), ("avail_page", ctypes.c_ulonglong),
                            ("total_virtual", ctypes.c_ulonglong), ("avail_virtual", ctypes.c_ulonglong),
                            ("avail_ext", ctypes.c_ulonglong)]
            status = MemoryStatus()
            status.length = ctypes.sizeof(MemoryStatus)
            ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status))
            return status.total_phys / 1024 ** 3
    except Exception:
        return None
    return None


def available_ram_gb():
    """Linux only, None elsewhere."""
    try:
        with open("/proc/meminfo", encoding="utf-8") as handle:
            for line in handle:
                if line.startswith("MemAvailable:"):
                    return int(line.split()[1]) / 1024 ** 2
    except OSError:
        return None
    return None


def hub_reachable():
    try:
        request = urllib.request.Request(HUB_URL, method="HEAD")
        with urllib.request.urlopen(request, timeout=HUB_TIMEOUT_SECONDS) as response:
            return response.status == 200
    except Exception:  # WHY: only reachability matters here
        return False


def installed(module):
    return importlib.util.find_spec(module) is not None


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
        return {preset: cpu for preset in WORK_GFLOP_PER_IMAGE}
    gpu = {"device": device, "native_bf16": False, "gflops": {"fp16": matmul_gflops("fp16", device)}}
    engine = cpu if engine_gpu_names == [] else gpu
    return {preset: gpu if preset in DIFFUSERS_SETTING_VALUES else engine for preset in WORK_GFLOP_PER_IMAGE}


def rounded_seconds(seconds):
    """WHY: a GPU finishes both settings within a second, whole seconds would make them look equal."""
    return round(seconds, 1) if seconds < 10 else round(seconds)


def setting_steps(preset, gen_setting):
    if preset in DIFFUSERS_SETTING_VALUES:
        return DIFFUSERS_SETTING_VALUES[preset][gen_setting]["steps"]
    return ENGINE_SETTING_VALUES[preset][gen_setting]["steps"]


def work_basis(weights, machine):
    """The work column and the benchmark that match the device and the weights being loaded."""
    if machine["device"] != CPU:
        return "fp32", "fp16"
    if weights != "bf16":
        return "fp32", "fp32"
    return ("bf16_native" if machine["native_bf16"] else "bf16"), "bf16"


def optimized_pixels(preset):
    if preset in DIFFUSERS_EDGES:
        return DIFFUSERS_EDGES[preset][OPTIMIZED] ** 2
    return optimized_engine_pixels(preset)


def memory_need_gb(preset, weights, mmap="on", text_encoder=None, pixels=None):
    pixels = pixels or optimized_pixels(preset)
    if preset in MEMORY_REQUIREMENTS_GB:
        return diffusers_memory_gb(preset, weights, pixels)
    return engine_memory_gb(preset, weights, mmap, text_encoder or weights, pixels)


def fits_memory(preset, weights, mmap="on", text_encoder=None, pixels=None):
    """WHY: unknown memory counts as too small, so a heavier setting is never recommended blindly."""
    ram = total_ram_gb()
    return ram is not None and ram >= memory_need_gb(preset, weights, mmap, text_encoder, pixels)


def timed_steps(preset, steps, task):
    """The step count one image takes as long as, with an input image counted in when a task is given.

    WHY: a reference image makes each step longer. An initial image skips the steps its strength leaves out,
         diffusers rounds the rest down and the engine runs one step more.
    """
    if task is None:
        return steps
    if IMAGE_INPUT_MODES[preset] == REFERENCE:
        return steps * REFERENCE_STEP_RATIO[preset]
    share = int(steps * IMAGE_STRENGTHS[preset][ESTIMATE_SOURCE_KEEP])
    return max(1, share if preset in DIFFUSERS_SETTING_VALUES else min(share + 1, steps))


def setting_estimate(preset, gen_setting, machine, task=None):
    """Seconds per image and the weights that generate.py or generate_sdcpp.py would load."""
    if preset in MEMORY_REQUIREMENTS_GB:
        weights = pick_dtype(MEMORY_REQUIREMENTS_GB[preset]["fp32"], device=machine["device"])
    else:
        weights = setting_quant(preset, gen_setting)
    basis, speed = work_basis(weights, machine)
    seconds = WORK_GFLOP_PER_IMAGE[preset][gen_setting][basis] / machine["gflops"][speed]
    if task:
        # WHY: the setting values tell the estimate whether the step LoRA is on
        named = ({"dtype": weights, "steps": setting_steps(preset, gen_setting)} if preset in DIFFUSERS_SETTING_VALUES
                 else dict(ENGINE_SETTING_VALUES[preset][gen_setting], quant=weights))
        seconds = custom_estimate(preset, named, machine, task)["seconds"]
    result = {"seconds": rounded_seconds(seconds), "weights": weights,
              "fits_memory": fits_memory(preset, weights)}
    if preset not in MEMORY_REQUIREMENTS_GB:
        # WHY: tells whether a custom input with mmap=off is reasonable on this machine
        result["mmap_off_fits_memory"] = fits_memory(preset, weights, "off")
    return result


def guidance_passes(guidance):
    """WHY: guidance above 1 runs the model twice per step"""
    return 2 if guidance > 1 else 1


def custom_estimate(preset, custom, machine, task=None):
    """Seconds per image of a custom setting: the default setting changed by the named values.

    WHY: one image takes a fixed part plus a part per step. Presets whose two settings differ in steps
         give both parts, the engine presets use ENGINE_FIXED_GFLOP, and the rest scale with the step count.
    """
    if preset in DIFFUSERS_SETTING_VALUES:
        weights = custom.get("dtype") or pick_dtype(MEMORY_REQUIREMENTS_GB[preset]["fp32"],
                                                        device=machine["device"])
        settings = (OPTIMIZED, MODEL_DEFAULT)
        default_guidance = DIFFUSERS_SETTING_VALUES[preset][MODEL_DEFAULT]["guidance"]
        pass_ratio = guidance_passes(custom.get("guidance", default_guidance)) / guidance_passes(default_guidance)
    else:
        # WHY: the step LoRA changes the base of a custom setting, the quantization level changes the timed column
        base = OPTIMIZED if custom.get("step_lora") == "on" else MODEL_DEFAULT
        weights = custom.get("quant", setting_quant(preset, base))
        settings = (base if preset in ENGINE_4BIT_ONLY else QUANT_SETTING[weights],)
        # WHY: the work of a setting was timed with its own guidance, the named values count from there
        guidance = custom.get("guidance", ENGINE_SETTING_VALUES[preset][base]["guidance"])
        pass_ratio = guidance_passes(guidance) / guidance_passes(ENGINE_SETTING_VALUES[preset][settings[0]]["guidance"])
    basis, speed = work_basis(weights, machine)
    (low_steps, low_work), (high_steps, high_work) = [
        (setting_steps(preset, name), WORK_GFLOP_PER_IMAGE[preset][name][basis]) for name in (settings[0], settings[-1])]
    if high_steps != low_steps:
        per_step = (high_work - low_work) / (high_steps - low_steps)
        fixed = max(0.0, high_work - per_step * high_steps)
    else:
        fixed = 0.0 if preset in DIFFUSERS_SETTING_VALUES else min(ENGINE_FIXED_GFLOP, high_work)
        per_step = (high_work - fixed) / high_steps
    work = fixed + per_step * timed_steps(preset, custom.get("steps", high_steps), task) * pass_ratio
    return {"seconds": rounded_seconds(work / machine["gflops"][speed]), "weights": weights,
            "fits_memory": fits_memory(preset, weights, custom.get("mmap", "on"), custom.get("text_encoder"))}


def recommended_setting(optimized, default):
    # WHY: Light and Flat run the same values in both settings, optimized is recorded for them without a question
    if not default["fits_memory"] or optimized == default:
        return OPTIMIZED
    affordable = (default["seconds"] <= optimized["seconds"] * RECOMMEND_MAX_TIME_RATIO
                  or default["seconds"] <= RECOMMEND_MAX_SECONDS)
    return MODEL_DEFAULT if affordable else OPTIMIZED


def custom_suggestion(preset, settings, machine, task=None):
    """The most steps between the two settings that keep the time limit, when only the optimized setting keeps it.

    WHY: a machine too slow for the default steps may still afford more steps than the optimized setting
    """
    # WHY: the two settings of MOSS-Image differ by the step LoRA. Steps between them run without it and stay below the 50
    #      its user guide asks for, so they take longer than the optimized setting without a better picture.
    if "step_lora" in ENGINE_SETTING_VALUES.get(preset, {}).get(OPTIMIZED, {}):
        return None
    low, high = setting_steps(preset, OPTIMIZED), setting_steps(preset, MODEL_DEFAULT)
    if (settings["recommended"] != OPTIMIZED or high - low < 2 or not settings[MODEL_DEFAULT]["fits_memory"]
            or settings[OPTIMIZED]["seconds"] > RECOMMEND_MAX_SECONDS):
        return None
    for steps in range(high - 1, low, -1):
        estimate_for_steps = custom_estimate(preset, {"steps": steps}, machine, task)
        if estimate_for_steps["seconds"] <= RECOMMEND_MAX_SECONDS:
            return {"custom": {"steps": steps}, "seconds": estimate_for_steps["seconds"]}
    return None


def time_scale(preset, pixels, task=None):
    """Seconds per image at this pixel count relative to the optimized resolution, for a task of an input image or text."""
    points = RESOLUTION_TIME_SCALE[preset]
    index = 1
    while index < len(points) - 1 and pixels > points[index][0]:
        index += 1
    (low_pixels, low_scale), (high_pixels, high_scale) = points[index - 1], points[index]
    scale = low_scale + (high_scale - low_scale) * (pixels - low_pixels) / (high_pixels - low_pixels)
    if task and IMAGE_INPUT_MODES[preset] == REFERENCE:
        scale *= 1 + REFERENCE_GROWTH_PER_MEGAPIXEL[preset] * max(pixels - points[0][0], 0) / 1e6
    return max(scale, 0.0)


def generation_dims(preset, resolution, custom_size, ratio, task=None):
    """Width and height a resolution answer generates. Raises ValueError for a custom size out of range.

    With a task, ratio is the ratio of the input image and every preset keeps it.
    """
    if preset in DIFFUSERS_EDGES:
        width, height = diffusers_size(preset, resolution, custom_size)
        if task is None:
            return width, height
        return input_image_size(width * height, ratio, DIFFUSERS_INPUT_MULTIPLE, width * height)
    if task:
        return input_image_size(engine_pixels(preset, resolution, custom_size), ratio, ENGINE_SIDE_MULTIPLE,
                                ENGINE_MAX_PIXELS[preset])
    return engine_size(engine_pixels(preset, resolution, custom_size), ratio, ENGINE_MAX_PIXELS[preset])


def resolution_estimate(preset, base, dims, task=None):
    """Seconds per image and memory at this size, for the generation setting values in base."""
    pixels = dims[0] * dims[1]
    scale = time_scale(preset, pixels, task)
    return {"size": "%dx%d" % dims, "pixels": pixels,
            "time_scale": round(scale, 2), "seconds": rounded_seconds(base["seconds"] * scale),
            "fits_memory": fits_memory(preset, base["weights"], base.get("mmap", "on"), base.get("text_encoder"),
                                       pixels)}


def recommended_base(settings):
    """Estimate of the recommended generation setting, which the resolution estimates assume."""
    choice = settings["recommended"]
    if choice == CUSTOM:
        return dict(settings[MODEL_DEFAULT], seconds=settings["custom_suggestion"]["seconds"])
    return settings[choice]


def resolution_suggestion(preset, block, base, ratio, task=None):
    """The largest size between the two resolutions that keeps the time limit, when only the optimized one keeps it.

    WHY: a machine too slow for the training resolution may still afford more pixels than the optimized size.
         Sizes are given as squares because the ratio of each image comes from its target.
    """
    low, high = block[OPTIMIZED]["pixels"], block[MODEL_DEFAULT]["pixels"]
    if (block["recommended"] != OPTIMIZED or high <= low or not block[MODEL_DEFAULT]["fits_memory"]
            or block[OPTIMIZED]["seconds"] > RECOMMEND_MAX_SECONDS):
        return None
    step = DIFFUSERS_EDGE_MULTIPLE if preset in DIFFUSERS_EDGES else SUGGESTION_EDGE_STEP
    edge = round(high ** 0.5) - step
    while edge * edge > low:
        estimate_for_edge = resolution_estimate(preset, base, generation_dims(preset, CUSTOM, (edge, edge), ratio, task),
                                                task)
        if estimate_for_edge["seconds"] <= RECOMMEND_MAX_SECONDS and estimate_for_edge["fits_memory"]:
            return {"custom": {"width": edge, "height": edge}, "size": estimate_for_edge["size"],
                    "seconds": estimate_for_edge["seconds"]}
        edge -= step
    return None


def resolution_block(preset, settings, ratio, task=None):
    """Both resolutions with the recommended generation setting, the recommended resolution, a custom suggestion."""
    base = recommended_base(settings)
    block = {name: resolution_estimate(preset, base, generation_dims(preset, name, None, ratio, task), task)
             for name in (OPTIMIZED, MODEL_DEFAULT)}
    block["recommended"] = recommended_setting(block[OPTIMIZED], block[MODEL_DEFAULT])
    block["custom_suggestion"] = resolution_suggestion(preset, block, base, ratio, task)
    if block["custom_suggestion"]:
        block["recommended"] = CUSTOM
    return block


def check_custom_request(preset, custom):
    allowed = DIFFUSERS_CUSTOM_KEYS if preset in DIFFUSERS_SETTING_VALUES else engine_custom_keys(preset)
    unused = sorted(set(custom) - set(allowed))
    if unused:
        sys.stderr.write("%s does not take %s in a custom setting, it takes %s\n" % (preset, ", ".join(unused), ", ".join(allowed)))
        sys.exit(2)


def estimate(machines, custom_request=None, resolution_request=None, ratio=ENGINE_DEFAULT_RATIO, task=None):
    """Seconds per image per preset and generation setting at the optimized resolution, the recommended setting
    for this machine, a custom suggestion where only the optimized setting keeps the time limit, the same for
    the generation resolution with the recommended setting, and optional custom estimates. A task of an input image
    leaves the presets that carry it out."""
    if task:
        machines = {preset: machines[preset] for preset in IMAGE_TASK_PRESETS[task]}
    result = {"benchmark_gflops": {machine["device"]: {name: round(speed, 1) for name, speed in machine["gflops"].items()}
                                   for machine in machines.values()},
              "seconds_per_image": {}}
    for preset, machine in machines.items():
        settings = {name: setting_estimate(preset, name, machine, task) for name in (OPTIMIZED, MODEL_DEFAULT)}
        settings["device"] = machine["device"]
        settings["recommended"] = recommended_setting(settings[OPTIMIZED], settings[MODEL_DEFAULT])
        settings["custom_suggestion"] = custom_suggestion(preset, settings, machine, task)
        if settings["custom_suggestion"]:
            settings["recommended"] = CUSTOM
        settings["resolution"] = resolution_block(preset, settings, ratio, task)
        result["seconds_per_image"][preset] = settings
    preset = custom_request[0] if custom_request else (resolution_request[0] if resolution_request else None)
    if custom_request:
        result["custom_estimate"] = dict(custom_estimate(preset, custom_request[1], machines[preset], task),
                                         preset=preset, values=custom_request[1])
    if resolution_request:
        # WHY: the custom size is estimated with the custom setting values when both are given
        base = recommended_base(result["seconds_per_image"][preset])
        if custom_request:
            base = dict(result["custom_estimate"], mmap=custom_request[1].get("mmap", "on"),
                        text_encoder=custom_request[1].get("text_encoder"))
        dims = generation_dims(preset, CUSTOM, resolution_request[1], ratio, task)
        result["custom_resolution_estimate"] = dict(resolution_estimate(preset, base, dims, task), preset=preset)
    result["note"] = "estimate only, report it as an estimate and replace it with the measured time of the first image"
    return result


def main(argv=None):
    parser = argparse.ArgumentParser(description="environment check for image-gen")
    parser.add_argument("--estimate", action="store_true", help="add a few-second benchmark and time estimates")
    parser.add_argument("--custom", help="with --estimate: custom values to estimate, for example steps=6")
    parser.add_argument("--custom-preset", dest="custom_preset", default=DEFAULT_CUSTOM_PRESET,
                        choices=sorted(WORK_GFLOP_PER_IMAGE), help="preset for --custom and --custom-resolution")
    parser.add_argument("--custom-resolution", dest="custom_resolution",
                        help="with --estimate: custom generation resolution to estimate, one number or WxH")
    parser.add_argument("--ratio", default="%d:%d" % ENGINE_DEFAULT_RATIO,
                        help="target ratio W:H for the engine preset sizes, default 3:4")
    parser.add_argument("--task", choices=IMAGE_TASKS,
                        help="with --estimate: count in an input image for this task, --ratio takes the ratio of the image")
    args = parser.parse_args(argv)
    custom_request = resolution_request = None
    try:
        ratio = parse_ratio(args.ratio)
        if args.custom:
            custom_request = (args.custom_preset, parse_gen_custom(args.custom))
        if args.custom_resolution:
            resolution_request = (args.custom_preset, parse_resolution_custom(args.custom_resolution))
            # WHY: an SD 1.5 family edge out of range is reported here, before a long run
            generation_dims(args.custom_preset, CUSTOM, resolution_request[1], ratio)
    except ValueError as error:
        parser.error(str(error))
    if custom_request:
        check_custom_request(*custom_request)
    if args.task and (custom_request or resolution_request) and args.custom_preset not in IMAGE_TASK_PRESETS[args.task]:
        parser.error("--task %s takes --custom-preset %s" % (args.task, ", ".join(IMAGE_TASK_PRESETS[args.task])))
    cpu = cpu_features()
    cpu["native_bf16"] = bool(cpu["features"].get("avx512_bf16") or cpu["features"].get("amx_bf16"))
    dependencies = {name: installed(name) for name in DEPENDENCIES}
    device = pick_device() if dependencies["torch"] else CPU
    engine_supported, engine_gpu_names = engine_state()
    report = {
        "os": platform.system(), "arch": platform.machine(), "python": platform.python_version(),
        "in_virtualenv": sys.prefix != getattr(sys, "base_prefix", sys.prefix),
        "cpu": cpu,
        "torch_device": CPU if device == CPU else torch_device_label(device),
        "engine_device": engine_device_label(engine_supported, engine_gpu_names),
        "memory": {"total_gb": round(total_ram_gb() or 0, 1) or None,
                   "available_gb": round(available_ram_gb(), 1) if available_ram_gb() else None},
        "cache_root": str(CACHE_ROOT), "model_cache": str(MODEL_CACHE), "free_disk_gb": round(free_disk_gb(MODEL_CACHE), 1),
        "hub_reachable": hub_reachable(),
        "dependencies": dependencies,
        # WHY: the engine presets use a prebuilt engine that is pinned for some platforms only
        "engine_presets_supported": engine_supported,
    }
    if args.estimate:
        if not report["dependencies"]["torch"]:
            report["estimate"] = "torch not installed, install dependencies first"
        else:
            machines = preset_machines(cpu["native_bf16"], device, engine_gpu_names)
            report["estimate"] = estimate(machines, custom_request, resolution_request, ratio, args.task)
    print(json.dumps(report, ensure_ascii=False, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
