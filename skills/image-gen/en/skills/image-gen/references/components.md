# External components and sources

The skill package contains no model weights, executables, fonts, or external packages. The only bundled third-party code is the file in the bundled third-party code section below. Everything else is downloaded from their publishers to the runtime environment at run time. Each downloaded file follows its publisher's license. The licenses below are the ones the publishers state. Check the original text before use.

## Models

| Use | Component | Publisher | License |
|---|---|---|---|
| Standard preset | DreamShaper 8 LCM | https://huggingface.co/Lykon/dreamshaper-8-lcm | CreativeML OpenRAIL-M |
| Light preset | SDXS-512-DreamShaper | https://huggingface.co/IDKiro/sdxs-512-dreamshaper | OpenRAIL++-M |
| Flat preset | tiny-sd | https://huggingface.co/segmind/tiny-sd | CreativeML OpenRAIL-M |
| Precise preset diffusion model | FLUX.2 [klein] 4B, GGUF Q4_0 and Q8_0 conversions | https://huggingface.co/unsloth/FLUX.2-klein-4B-GGUF | Apache-2.0 |
| Precise and high-quality preset text encoder | Qwen3-4B, GGUF Q4_K_M and Q8_0 conversions | https://huggingface.co/unsloth/Qwen3-4B-GGUF | Apache-2.0 |
| Precise and graphic preset VAE | FLUX.2 [klein] 4B VAE | https://huggingface.co/black-forest-labs/FLUX.2-klein-4B | Apache-2.0 |
| High-quality preset diffusion model | Z-Image Turbo, GGUF Q4_0 and Q8_0 conversions | https://huggingface.co/leejet/Z-Image-Turbo-GGUF | Apache-2.0 |
| High-quality preset VAE | Z-Image Turbo VAE | https://huggingface.co/Tongyi-MAI/Z-Image-Turbo | Apache-2.0 |
| Graphic preset diffusion model | MOSS-Image SFT 5B, GGUF Q4_0 conversion | https://huggingface.co/leejet/MOSS-Image-SFT-GGUF | Apache-2.0 |
| Graphic preset text encoder and image encoder | Qwen3.5-9B, GGUF Q4_K_M conversion and image encoder (mmproj) | https://huggingface.co/unsloth/Qwen3.5-9B-GGUF | Apache-2.0 |
| Graphic preset tokenizer | tokenizer.json of MOSS-Image SFT | https://huggingface.co/OpenMOSS-Team/MOSS-Image-SFT | Apache-2.0 |
| Graphic preset 4-step LoRA | MOSS-Image-SFT-4-steps | https://huggingface.co/akhaliq/MOSS-Image-SFT-4-steps | Apache-2.0 |
| Graphic preset editing LoRA | MOSS-Image-Edit-HQ | https://huggingface.co/akhaliq/MOSS-Image-Edit-HQ | Apache-2.0 |
| SD 1.5 face restoration and region redrawing | Stable Diffusion 1.5 Inpainting | https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-inpainting | CreativeML OpenRAIL-M |
| SD 1.5 face restoration and region redrawing speed-up | LCM-LoRA SD 1.5 | https://huggingface.co/latent-consistency/lcm-lora-sdv1-5 | OpenRAIL++-M |
| Final upscaling | Real-ESRGAN realesr-general-x4v3, realesr-animevideov3 | https://github.com/xinntao/Real-ESRGAN/releases/tag/v0.2.5.0 | BSD-3-Clause |
| Face restoration | GFPGAN v1.3 | https://github.com/TencentARC/GFPGAN/releases/tag/v1.3.0 | Apache-2.0 |
| Face detection and parsing | facexlib helper weights | https://github.com/xinntao/facexlib/releases | MIT |

- OpenRAIL licenses restrict how the model and its outputs may be used (the list of use restrictions in their attachment). Users of the skill must comply with those terms.
- The GFPGAN repository is licensed under Apache-2.0 and states that some third-party components inside it carry other licenses. This skill runs inference only with the clean architecture (`arch="clean"`), which needs no custom CUDA operations.
- tiny-sd distributes its weights as PyTorch pickle files. diffusers and transformers load them in weights-only mode.
- Final upscaling weights, GFPGAN weights, the executable of the precise, high-quality, and graphic presets, and the default font are checked against the SHA-256 values in the scripts before use. The precise, high-quality, and graphic presets download their Hugging Face models at pinned revisions.

## Executable

| Use | Component | Publisher | License |
|---|---|---|---|
| Running the precise, high-quality, and graphic presets | stable-diffusion.cpp prebuilt CLI (release master-1352-400a530; builds for Linux x86_64, Windows x64, and macOS that run on the CPU and support GPU acceleration) | https://github.com/leejet/stable-diffusion.cpp/releases/tag/master-1352-400a530 | MIT |

## Font

| Use | Component | Publisher | License |
|---|---|---|---|
| Default font of the text overlay | Pretendard Bold 1.3.9 | https://github.com/orioncactus/pretendard | SIL Open Font License 1.1 |

## Bundled third-party code

| File | Use | Source | License |
|---|---|---|---|
| `scripts/compile_prompt.py` | Converts a layout draft into the prompt of the model | skills/moss-image-prompt-enhancer/scripts/compile_prompt.py in the MOSS-Image repository of OpenMOSS, commit a8b4ca1e2b4b6e863fb9ba054addf084fa5a4484 (https://github.com/OpenMOSS/MOSS-Image) | Apache-2.0 |

The file is used without changes. Its license text is in `scripts/LICENSE-compile_prompt-Apache-2.0.txt`.

## Python packages

| Package | Installed from | License |
|---|---|---|
| torch, torchvision | PyTorch CPU index (for GPU acceleration, the index in the GPU acceleration section of SKILL.md) | BSD-3-Clause family (torch combines several open source licenses) |
| diffusers, transformers, accelerate, safetensors, peft, huggingface_hub | PyPI | Apache-2.0 |
| Pillow | PyPI | MIT-CMU |
| numpy | PyPI | BSD-3-Clause family |
| gfpgan, basicsr | PyPI | Apache-2.0 |
| facexlib | PyPI | MIT (PyPI metadata says Apache-2.0) |
| opencv-python | PyPI | Apache-2.0 |

## Safety checker

The generation pipeline runs with the diffusers safety checker disabled. The checker needs a separate model (about 1.2GB) and replaces any flagged result with a black image. Content rules follow the protection of minors section of SKILL.md.

The precise, high-quality, and graphic presets run with the stable-diffusion.cpp CLI and weight files only. This path contains no safety checker, prompt filter or output classifier, and the scripts add none. Content rules follow the protection of minors section of SKILL.md, as for the other presets.
