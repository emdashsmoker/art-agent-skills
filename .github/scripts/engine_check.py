"""Check that a newer stable-diffusion.cpp release runs the engine presets on this runner.

WHY: the release that supports MOSS-Image was run on Linux only. This check starts the prebuilt
     executable of that release on the runner, generates one small image with FLUX.2 klein 4B and
     with MOSS-Image, and keeps the logs and images as artifacts.
HOW: every file comes from its publisher at a pinned revision and is compared with a SHA-256 where
     one is pinned. Each engine run has a time limit, and a failed run is recorded instead of
     stopping the check, so one report covers every run.
"""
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

ENGINE_TAG = "master-1352-400a530"
ENGINE_URL = "https://github.com/leejet/stable-diffusion.cpp/releases/download/" + ENGINE_TAG + "/"
ENGINE_ASSETS = {
    ("Linux", "x86_64"): ("sd-master-400a530-bin-Linux-Ubuntu-24.04-x86_64-vulkan.zip",
                          "62a5d3f3913ec80cda499c2d2bd52e6d2e49eff6aa021dfbb2a5aa2bb8193d61", "sd-cli", "LD_LIBRARY_PATH"),
    ("Darwin", "arm64"): ("sd-master-400a530-bin-Darwin-macOS-26.7.3-arm64.zip",
                          "102e391f5a3cebfba1c31aa78d00bf3f26a6f5fcb013e5100797234af396a904", "sd-cli", "DYLD_LIBRARY_PATH"),
    ("Windows", "AMD64"): ("sd-master-400a530-bin-win-vulkan-x64.zip",
                           "8deed846e8ca3d3aff009f64bbde37b23719b9484e8fd091382640bfecce694a", "sd-cli.exe", "PATH"),
}
# Options the skill scripts pass or will pass, each must appear in the help text of the release
REQUIRED_OPTIONS = ("--diffusion-model", "--llm", "--llm_vision", "--vae", "--tokenizer", "--lora-model-dir", "--cfg-scale",
                    "--steps", "--sigmas", "--sampling-method", "--seed", "--attn-type", "--vae-tiling", "--mmap", "--backend")
GPU_PREFIXES = ("Vulkan", "MTL")

KLEIN_FILES = {
    "diffusion": ("unsloth/FLUX.2-klein-4B-GGUF", "flux-2-klein-4b-Q4_0.gguf", "0084d1df98e2e2137fe776d55170bc4792ec1d66"),
    "llm": ("unsloth/Qwen3-4B-GGUF", "Qwen3-4B-Q4_K_M.gguf", "22c9fc8a8c7700b76a1789366280a6a5a1ad1120"),
    "vae": ("black-forest-labs/FLUX.2-klein-4B", "vae/diffusion_pytorch_model.safetensors", "e7b7dc27f91deacad38e78976d1f2b499d76a294"),
}
MOSS_FILES = {
    "diffusion": ("leejet/MOSS-Image-SFT-GGUF", "MOSS-Image-SFT-Q4_0.gguf", "2df0cb525ccf55467c6f8a9ee52fa8310db23b34"),
    "llm": ("unsloth/Qwen3.5-9B-GGUF", "Qwen3.5-9B-Q4_K_M.gguf", "3885219b6810b007914f3a7950a8d1b469d598a5"),
    "tokenizer": ("OpenMOSS-Team/MOSS-Image-SFT", "tokenizer/tokenizer.json", "f972bd4b4b9e3852133cc5da954d87bc32cd8fb9"),
    "step_lora": ("akhaliq/MOSS-Image-SFT-4-steps", "lora.safetensors", "2ded95c37a029360245926fe72e475e30039bbfb"),
}
MOSS_EDIT_FILES = {
    "vision": ("unsloth/Qwen3.5-9B-GGUF", "mmproj-BF16.gguf", "3885219b6810b007914f3a7950a8d1b469d598a5"),
    "edit_lora": ("akhaliq/MOSS-Image-Edit-HQ", "armV5-moss-edit-lora.safetensors", "ee1493ba577437e70b88bc4499b85cc7aa4594ca"),
}
MOSS_SIGMAS = "1.0,0.910,0.717,0.024,0.0"
KLEIN_PROMPT = "an adult woman in a black coat standing on a city street at night, photorealistic, framed from head to thighs"
# WHY: the engine reads unescaped brackets as prompt weights, the backslashes keep them as letters
POSTER_PROMPT = ('A clean minimalist poster on a plain white background. In the center, a large bold navy sans-serif title '
                 'reads "SALES \\(2027\\)". Below it, medium gray text reads "Unit \\[USD\\]". No other text.')
EDIT_PROMPT = ("Turn this line drawing into a detailed digital painting of a cottage with a red roof, a round leafy tree, "
               "a bright sun and white clouds in a blue sky. Keep the layout of the drawing.")
RUN_LIMIT_SECONDS = 50 * 60
MIN_PIXEL_STDDEV = 5.0

OUT = Path("engine_check_out").resolve()
REPORT = {"platform": [platform.system(), platform.machine(), platform.platform()], "cpu_count": os.cpu_count(), "runs": []}


def sha256_of(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def widest_folder():
    """The candidate folder with the most free disk, for gigabytes of model files."""
    candidates = [Path.cwd(), Path(os.environ.get("RUNNER_TEMP", Path.cwd()))]
    free = {str(path): shutil.disk_usage(path).free / 1e9 for path in candidates}
    REPORT["free_disk_gb"] = {key: round(value, 1) for key, value in free.items()}
    return Path(max(free, key=free.get))


def prepare_engine(root):
    asset, expected, binary, variable = ENGINE_ASSETS[(platform.system(), platform.machine())]
    folder = root / "sdcpp"
    folder.mkdir(parents=True, exist_ok=True)
    archive = folder / asset
    urllib.request.urlretrieve(ENGINE_URL + asset, archive)
    actual = sha256_of(archive)
    REPORT["engine"] = {"asset": asset, "sha256": actual, "sha256_matches": actual == expected}
    with zipfile.ZipFile(archive) as bundle:
        bundle.extractall(folder)
    path = next(folder.rglob(binary))
    path.chmod(0o755)
    environment = dict(os.environ)
    environment[variable] = str(path.parent) + os.pathsep + environment.get(variable, "")
    return path, environment


def engine_text(binary, environment, argument):
    done = subprocess.run([str(binary), argument], env=environment, capture_output=True, text=True, timeout=120)
    return done.returncode, done.stdout + done.stderr


def fetch(files, hub):
    from huggingface_hub import hf_hub_download

    return {role: hf_hub_download(repository, name, revision=revision, cache_dir=hub)
            for role, (repository, name, revision) in files.items()}


def lora_tag(path, hub, backslash=False):
    """The tag of a LoRA file as a path below the hub folder, without the extension."""
    relative = Path(path).relative_to(hub).with_suffix("")
    text = str(relative) if backslash else relative.as_posix()
    return "<lora:%s:1.0>" % text


def picture_state(path):
    from PIL import Image, ImageStat

    if not path.is_file():
        return {"saved": False}
    image = Image.open(path).convert("RGB")
    return {"saved": True, "size": list(image.size), "pixel_stddev": round(max(ImageStat.Stat(image).stddev), 1)}


def run(binary, environment, label, arguments):
    """One engine run with its log, stage timings and the state of the picture."""
    picture, log = OUT / (label + ".png"), OUT / (label + ".log")
    command = [str(binary), *arguments, "--seed", "42", "--vae-tiling", "--mmap", "-v", "-o", str(picture)]
    started = time.time()
    with open(log, "w", encoding="utf-8", errors="replace") as handle:
        try:
            code = subprocess.run(command, env=environment, stdout=handle, stderr=subprocess.STDOUT,
                                  timeout=RUN_LIMIT_SECONDS).returncode
        except subprocess.TimeoutExpired:
            code = "timeout"
    text = log.read_text(encoding="utf-8", errors="replace")
    entry = {"label": label, "exit": code, "seconds": round(time.time() - started, 1),
             "stages": re.findall(r"(\w+) completed in ([0-9.]+ m?s)", text),
             "lora_applied": re.findall(r"\((\d+ / \d+)\) LoRA tensors have been applied", text),
             "lora_missing": "can not found lora" in text,
             "picture": picture_state(picture)}
    entry["ok"] = code == 0 and entry["picture"].get("pixel_stddev", 0) >= MIN_PIXEL_STDDEV
    REPORT["runs"].append(entry)
    print(json.dumps(entry), flush=True)
    return entry


def draw_sketch(path):
    """A line drawing of a cottage, a tree and a sun, the input of the edit run."""
    from PIL import Image, ImageDraw

    image = Image.new("RGB", (384, 304), "white")
    pen = ImageDraw.Draw(image)
    pen.rectangle((110, 160, 230, 260), outline="black", width=3)
    pen.polygon(((95, 160), (170, 95), (245, 160)), outline="black")
    pen.rectangle((155, 205, 185, 260), outline="black", width=3)
    pen.line((300, 260, 300, 190), fill="black", width=4)
    pen.ellipse((262, 120, 338, 196), outline="black", width=3)
    pen.ellipse((30, 25, 80, 75), outline="black", width=3)
    pen.line((0, 262, 384, 262), fill="black", width=3)
    image.save(path)


def klein_arguments(models, backend):
    arguments = ["--diffusion-model", models["diffusion"], "--llm", models["llm"], "--vae", models["vae"], "-p", KLEIN_PROMPT,
                 "--cfg-scale", "1.0", "--steps", "4", "-W", "384", "-H", "512", "--attn-type", "off,diffusion=flash",
                 "-t", str(os.cpu_count() or 1)]
    return arguments + (["--backend", "cpu"] if backend == "cpu" else [])


def moss_arguments(models, hub, prompt, size, backend, backslash=False, edit=None):
    tags = lora_tag(models["step_lora"], hub, backslash)
    arguments = ["--diffusion-model", models["diffusion"], "--llm", models["llm"], "--vae", models["vae"],
                 "--tokenizer", models["tokenizer"], "--lora-model-dir", str(hub), "--cfg-scale", "1.0", "--steps", "4",
                 "--sigmas", MOSS_SIGMAS, "--sampling-method", "euler", "-W", str(size[0]), "-H", str(size[1]),
                 "--attn-type", "off,diffusion=flash", "-t", str(os.cpu_count() or 1)]
    if edit:
        tags = lora_tag(models["edit_lora"], hub, backslash) + tags
        arguments += ["--llm_vision", models["vision"], "-r", str(edit)]
    arguments += ["-p", prompt + tags]
    return arguments + (["--backend", "cpu"] if backend == "cpu" else [])


def with_fallback(binary, environment, label, build, gpu_present):
    """Run on the device the engine picks, then on the CPU when a GPU run fails."""
    entry = run(binary, environment, label + "_auto", build("auto"))
    if not entry["ok"] and gpu_present:
        entry = run(binary, environment, label + "_cpu", build("cpu"))
    return entry


def main():
    OUT.mkdir(exist_ok=True)
    root = widest_folder()
    hub = (root / "hf" / "hub").resolve()
    try:
        binary, environment = prepare_engine(root)
        code, devices = engine_text(binary, environment, "--list-devices")
        gpu_present = any(line.startswith(GPU_PREFIXES) for line in devices.splitlines())
        REPORT["list_devices"] = {"exit": code, "text": devices.strip(), "gpu_present": gpu_present}
        _, help_text = engine_text(binary, environment, "--help")
        REPORT["missing_options"] = [option for option in REQUIRED_OPTIONS if option not in help_text]

        moss = fetch(MOSS_FILES, hub)
        moss["vae"] = fetch({"vae": KLEIN_FILES["vae"]}, hub)["vae"]
        REPORT["link_files"] = Path(moss["step_lora"]).is_symlink()
        poster = with_fallback(binary, environment, "moss_poster",
                               lambda backend: moss_arguments(moss, hub, POSTER_PROMPT, (512, 512), backend), gpu_present)
        if poster["lora_missing"] and platform.system() == "Windows":
            run(binary, environment, "moss_poster_backslash_tag",
                moss_arguments(moss, hub, POSTER_PROMPT, (512, 512), "auto", backslash=True))

        moss.update(fetch(MOSS_EDIT_FILES, hub))
        sketch = OUT / "sketch_input.png"
        draw_sketch(sketch)
        with_fallback(binary, environment, "moss_edit",
                      lambda backend: moss_arguments(moss, hub, EDIT_PROMPT, (512, 400), backend, edit=sketch), gpu_present)

        # WHY: the runner disk is small, the files of the first model make room for the second one
        for repository in ("models--leejet--MOSS-Image-SFT-GGUF", "models--unsloth--Qwen3.5-9B-GGUF"):
            shutil.rmtree(hub / repository, ignore_errors=True)
        klein = fetch(KLEIN_FILES, hub)
        with_fallback(binary, environment, "klein", lambda backend: klein_arguments(klein, backend), gpu_present)
        if gpu_present:
            run(binary, environment, "klein_cpu_reference", klein_arguments(klein, "cpu"))
    except Exception as error:  # the report must be written for every outcome
        REPORT["error"] = "%s: %s" % (type(error).__name__, error)
    (OUT / "report.json").write_text(json.dumps(REPORT, indent=1), encoding="utf-8")
    print(json.dumps(REPORT, indent=1))
    return 1 if "error" in REPORT else 0


if __name__ == "__main__":
    sys.exit(main())
