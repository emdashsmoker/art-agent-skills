"""List or delete what this skill downloaded. Nothing else is touched.

WHY: models and post-processing weights take gigabytes. Deleting by hand risks removing
     files that belong to other tools, so deletion goes through this script only.
HOW: model repositories live in a Hugging Face cache, below the cache root or in the folder the user
     named for all Hugging Face tools, and are removed with the library's cache API, which also frees
     the shared blob store. Folders for weights and the engine binary are removed directly.
     Other tools may use the models in a folder of the user, so "all" leaves them there.
"""
import common  # noqa: F401

import argparse
import json
import shutil
import sys

from common import CACHE_ROOT, EXIT_QUERY_OR_ARGUMENT, MODEL_CACHE, SHARED_MODEL_CACHE, fail, free_disk_gb, log

TARGETS = {
    "dreamshaper-8-lcm": {"repos": ["Lykon/dreamshaper-8-lcm"], "folders": []},
    "sdxs": {"repos": ["IDKiro/sdxs-512-dreamshaper"], "folders": []},
    "tiny-sd": {"repos": ["segmind/tiny-sd"], "folders": []},
    "flux2-klein-4b": {"repos": ["unsloth/FLUX.2-klein-4B-GGUF"], "folders": []},
    "z-image-turbo": {"repos": ["leejet/Z-Image-Turbo-GGUF", "Tongyi-MAI/Z-Image-Turbo"], "folders": []},
    "moss-image": {"repos": ["leejet/MOSS-Image-SFT-GGUF", "unsloth/Qwen3.5-9B-GGUF", "OpenMOSS-Team/MOSS-Image-SFT",
                             "akhaliq/MOSS-Image-SFT-4-steps", "akhaliq/MOSS-Image-Edit-HQ"], "folders": []},
    "inpaint": {"repos": ["stable-diffusion-v1-5/stable-diffusion-inpainting",
                          "latent-consistency/lcm-lora-sdv1-5"], "folders": []},
    "face": {"repos": [], "folders": ["face"]},
    "sr": {"repos": [], "folders": ["sr"]},
    "fonts": {"repos": [], "folders": ["fonts"]},
}
# Files several engine presets use, with the presets that use them.
# WHY: deleting one preset keeps a shared file while another of its presets still has its model files, so that preset
#      never downloads it again.
ENGINE_SHARED = (
    {"repos": ["unsloth/Qwen3-4B-GGUF"], "folders": [], "presets": ("flux2-klein-4b", "z-image-turbo")},
    {"repos": ["black-forest-labs/FLUX.2-klein-4B"], "folders": [], "presets": ("flux2-klein-4b", "moss-image")},
    {"repos": [], "folders": ["sdcpp"], "presets": ("flux2-klein-4b", "z-image-turbo", "moss-image")},
)
# WHY: the virtual environment is the skill's installation, not a cache, so "all" keeps it
KEPT_FOLDERS = {"venv"}
SKILL_REPOS = {repo for spec in [*TARGETS.values(), *ENGINE_SHARED] for repo in spec["repos"]}


def folder_size_gb(path):
    if not path.exists():
        return 0.0
    return sum(item.stat().st_size for item in path.rglob("*") if item.is_file() and not item.is_symlink()) / 1024 ** 3


def scan():
    try:
        from huggingface_hub import scan_cache_dir
    except ImportError:
        return None
    return scan_cache_dir(MODEL_CACHE) if MODEL_CACHE.exists() else None


def list_caches():
    report = {"cache_root": str(CACHE_ROOT), "model_cache": str(MODEL_CACHE), "shared_model_cache": SHARED_MODEL_CACHE,
              "repos": {}, "folders": {}}
    info = scan()
    if info:
        for repo in info.repos:
            if repo.repo_id in SKILL_REPOS:
                report["repos"][repo.repo_id] = round(repo.size_on_disk / 1024 ** 3, 2)
    if CACHE_ROOT.exists():
        for child in CACHE_ROOT.iterdir():
            if child.is_dir() and child.name not in KEPT_FOLDERS | {"hf"}:
                report["folders"][child.name] = round(folder_size_gb(child), 2)
    report["free_disk_gb"] = round(free_disk_gb(MODEL_CACHE), 1)
    print(json.dumps(report, ensure_ascii=False, indent=1))


def delete_repos(repo_ids):
    info = scan()
    if not info:
        return []
    revisions = [rev.commit_hash for repo in info.repos if repo.repo_id in repo_ids for rev in repo.revisions]
    if revisions:
        info.delete_revisions(*revisions).execute()
    return sorted(repo.repo_id for repo in info.repos if repo.repo_id in repo_ids)


def delete_spec(spec):
    removed = delete_repos(set(spec["repos"]))
    for name in spec["folders"]:
        path = CACHE_ROOT / name
        if path.exists():
            shutil.rmtree(path, ignore_errors=True)
            removed.append(str(path))
    return removed


def unused_shared(target):
    """The shared parts of this preset that no other cached preset uses."""
    info = scan()
    cached = {repo.repo_id for repo in info.repos} if info else set()
    return [part for part in ENGINE_SHARED if target in part["presets"]
            and not any(cached & set(TARGETS[name]["repos"]) for name in part["presets"] if name != target)]


def delete(target):
    if target == "all":
        removed = []
        if CACHE_ROOT.exists():
            for child in CACHE_ROOT.iterdir():
                if child.name not in KEPT_FOLDERS:
                    shutil.rmtree(child, ignore_errors=True) if child.is_dir() else child.unlink()
                    removed.append(child.name)
        if SHARED_MODEL_CACHE:
            log("models in %s stay, other tools may use them, delete them by target when the user agrees" % MODEL_CACHE)
        return removed
    removed = delete_spec(TARGETS[target])
    for part in unused_shared(target):
        removed += delete_spec(part)
    return removed


def main(argv=None):
    parser = argparse.ArgumentParser(description="skill-owned cache management")
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("list")
    remove = sub.add_parser("delete")
    remove.add_argument("target", choices=sorted(TARGETS) + ["all"])
    args = parser.parse_args(argv)
    if args.command == "list":
        list_caches()
        return 0
    if not CACHE_ROOT.exists() and not MODEL_CACHE.exists():
        fail(EXIT_QUERY_OR_ARGUMENT, "no cache at %s" % CACHE_ROOT)
    removed = delete(args.target)
    print(json.dumps({"removed": removed, "free_disk_gb": round(free_disk_gb(MODEL_CACHE), 1)}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
