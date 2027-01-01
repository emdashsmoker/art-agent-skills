"""Run FLUX.2 klein 4B with the currently pinned stable-diffusion.cpp release on the GPU of this runner.

WHY: the newer release stops on the virtual Metal device of the macOS runner. The same run with the pinned
     release tells whether that stop comes with the newer release or with the device.
"""
import json
import sys

import engine_check as check

check.ENGINE_TAG = "master-881-17860c0"
check.ENGINE_URL = "https://github.com/leejet/stable-diffusion.cpp/releases/download/" + check.ENGINE_TAG + "/"
check.ENGINE_ASSETS = {
    ("Darwin", "arm64"): ("sd-master-17860c0-bin-Darwin-macOS-26.6.2-arm64.zip",
                          "90472eb78c553974d568c0e9a2aa33566e6e0eb0fc495a963e9838afc6a07aae", "sd-cli", "DYLD_LIBRARY_PATH"),
}


def klein_arguments(models):
    """The arguments the skill passes to the pinned release."""
    return ["--diffusion-model", models["diffusion"], "--llm", models["llm"], "--vae", models["vae"], "-p", check.KLEIN_PROMPT,
            "--cfg-scale", "1.0", "--steps", "4", "-W", "384", "-H", "512", "--diffusion-fa", "-t", "3"]


def main():
    check.OUT.mkdir(exist_ok=True)
    root = check.widest_folder()
    hub = (root / "hf" / "hub").resolve()
    binary, environment = check.prepare_engine(root)
    code, devices = check.engine_text(binary, environment, "--list-devices")
    check.REPORT["list_devices"] = {"exit": code, "text": devices.strip()[:400]}
    klein = check.fetch(check.KLEIN_FILES, hub)
    check.run(binary, environment, "previous_klein_auto", klein_arguments(klein))
    (check.OUT / "report.json").write_text(json.dumps(check.REPORT, indent=1), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
