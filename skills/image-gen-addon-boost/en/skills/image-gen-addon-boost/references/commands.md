# Using the Rust commands

For options that are not in the tables, check `RS {command} --help`.

## Image generation

```
RS gen --prompt "a brass compass on a desk, watercolor illustration, plain background" --out ./outputs --name compass
RS gen --prompt "a lighthouse on a rocky coast at sunrise, watercolor illustration" --out ./outputs --name banner --width 1024 --height 576 --anchor-y 0.4 --gen-setting default --working-size
RS gen "an adult woman in a black coat standing on a city street at night, photorealistic" --out ./outputs/street.png --preset flux2-klein-4b --ratio 3:4 --seed 42 > ./outputs/street.log 2>&1

# Layout draft. The original script converts the draft and the Rust command generates, both with the same size
PY scripts/layout_prompt.py ./outputs/stages_layout.json ./outputs/stages_prompt.txt --size 688x384
RS gen --prompt-file ./outputs/stages_prompt.txt --out ./outputs/stages.png --preset moss-image --resolution-custom 688x384 --seed 42
```

| Argument of the original script or answer record | Option of the Rust command |
|---|---|
| The prompt in `--prompt` or the first positional argument | `--prompt` or the first positional argument |
| `--out`, `--name`, `--format`, `--overwrite`, `--preset`, `--seed`, `--count`, `--width` with `--height`, `--anchor-x`, `--anchor-y`, `--image`, `--strength`, `--threads` | The option of the same name |
| The output file path of generate_sdcpp.py (second positional argument) | `--out {file path}` |
| `--ratio` of generate_sdcpp.py | `--ratio` |
| Generation setting (`gen_setting` in the answer record for image-gen, `--gen-setting` for image-gen-lite) | `--gen-setting` with `optimized`, `default`, or `custom` |
| `steps`, `guidance`, `quant`, and `text_encoder` of custom input | `--steps`, `--guidance`, `--quant`, and `--text-encoder` |
| `dtype=fp32` of custom input | `--precision f32` |
| Generation resolution (`resolution` in the answer record, `--resolution` for image-gen-lite) | `--resolution` with `optimized`, `default`, or `custom` |
| `--layout` | The prompt file layout_prompt.py writes in `--prompt-file`, and the size used for the conversion in `--resolution-custom` |
| `step_lora=on` of custom input | `--gen-setting optimized` with the matching `--steps` |
| A custom generation size (`resolution_custom` in the answer record, `--resolution-size` for image-gen-lite) | `--resolution-custom 768` or `--resolution-custom 1024x576` |
| Final upscaling chosen (`enhance` in the image-gen answer record is a value other than `none`) | Add `--working-size` |
| How much of the original to keep (`source_keep` in the answer record, `--source-keep` for image-gen-lite) | `--source-keep` |
| `--task`, `--device cpu`, `--dtype auto`, `--dtype bf16` | Not given |

- Without a generation setting and a generation resolution, the Rust command generates in the optimized setting at the optimized resolution. With image-gen, add the generation setting and the generation resolution of the answer record on every run, to the example commands above as well.
- `--working-size` saves the result at a working size with only the target ratio, without enlargement. generate.py of image-gen also saves the results of a request with final upscaling at that size.
- File names follow the same rule as in the original scripts. One image takes the name in `--name`, and several images get numbers from `-01` at the end. Without `--name`, the name is `image`. When `--out` is an image file path, its folder and name are used.
- The task of an input image is decided by the procedure of the original skill. With `--image`, the Rust command needs no task option and handles the input image in the way of the preset. Use `--image` with the standard, precise, high-quality, and graphic presets.
- The generation size of a layout draft is the size of the chosen generation resolution in the environment check of the original skill, run with the ratio of the draft. Name the ratio in the check, as in `probe.py --estimate --ratio 16:9` for image-gen and `generate.py --check --width 1600 --height 900` for image-gen-lite.
- Both tools read parentheses and square brackets of a graphic preset prompt as they are written.
- bfloat16 computation applies automatically on Linux with a CPU that supports Intel AMX instructions. Other runtime environments, such as Apple Silicon, compute in 32 bits.
- With the standard, light, and flat presets, the Rust command splits a prompt longer than 77 tokens and reads it to the end. Write prompts within the length the original skill states, so that both runners reflect the same range of the prompt.

## Face restoration

```
RS face in.png out_face.png
RS face in.png out_face.png --keep 212,40,286,130
```

- The arguments are the same as in face_fix.py. `faces` and `detections` in the result record have the same form as in the output JSON of face_fix.py.
- For 4x result restoration, run the same command with the 4x result as the input.

## Region redrawing

```
RS inpaint in.png out_region.png "thin gold metal sunglasses frame, photorealistic" --box 387,173,460,267 --seed 42
RS inpaint in.png out_region.png "white cotton t-shirt sleeve fabric covering the upper arm, photorealistic" --box 313,260,377,347 --seed 42 --strength 1.0
RS inpaint in.png out_region.png "Repair the raised hand. Draw one natural human hand with five digits." --box 450,150,503,243 --seed 42 --method precise
```

| Argument of region_fix.py or answer record | Option of the Rust command |
|---|---|
| Input path, output path | First and second positional arguments |
| Box (third positional argument) | `--box X0,Y0,X1,Y1` |
| Prompt (fourth positional argument) | Third positional argument |
| Seed (fifth positional argument) | `--seed` |
| Strength (sixth positional argument) | `--strength` |
| `--count`, `--sharpen` | The option of the same name |
| `--preset flux2-klein-4b` | `--method precise` |
| `--preset moss-image` | `--method graphic` |
| Resolution of Precise and Graphic (`region_resolution` in the answer record, `face_resolution` for a face box) | `--resolution` with `optimized` or `default`, or `--gen-size 768` for a custom size |
| Generation setting of Precise (answer record of a request that also generated with Precise) | Not given for the optimized setting, `--quant q8` for the default setting, the matching `--quant` and `--steps` for custom input |
| Generation setting of Graphic (answer record of a request that also generated with Graphic) | Not given for the optimized setting, the matching `--steps` for custom input with `step_lora=on` |

- `--face` of region_fix.py selects the resolution for a face box, so with the Rust command give that resolution with the resolution options in the table above.
- `--face gfpgan` of the Rust command applies GFPGAN to the faces inside the redrawn area right after the redraw. Use it to run both steps at once in a combination that applies GFPGAN to the result of SD 1.5 inpainting.
- If the box is longer than the short side of the image, the Rust command stops with exit code 1 and a message that tells you to split the area. Split the box as in the original skill.

## Final upscaling

```
RS upscale adopted.png final.png --mode general --size 1024x576 --x4-out adopted_x4.png
```

| Argument of finalize.py or answer record | Option of the Rust command |
|---|---|
| Input path, output path, `--size`, `--anchor-x`, `--anchor-y`, `--x4-out`, `--threads` | The option of the same name |
| Mode (`enhance` in the answer record) | `--mode general` or `--mode flat` |

- Give `--size` and `--mode` on every run. Without `--size`, the Rust command saves at 4 times the size of the input, and without `--mode` it applies general.

## When to run the original script

| Condition | Reason |
|---|---|
| A feature for which the user requires a GPU run | The Rust executable computes on the CPU only |
| `mmap=off` of custom input | The Rust executable has no matching option |
| The default setting of Graphic, and custom input of Graphic with `step_lora=off`, a `guidance` other than 1, or `steps` above 8 | The Rust executable supports only generation with the step LoRA in 1 to 8 steps at guidance 1 |
| `--x4-in` of finalize.py (downscaling a 4x result to the target size) | The step takes little computing time, and the Rust command has no matching option |
| A setting whose `fits_memory` in `RS probe` is false | The Rust executable only warns about low memory and still runs, so it can slow down a lot |

## Result record

A Rust command writes one JSON line to standard output for each result file. Progress and warnings go to standard error.

| Command | Fields |
|---|---|
| `gen` | `path`, `prompt`, `seed`, `preset`, `gen_setting`, `steps`, `guidance`, `resolution`, `generation_size`, `size`, `working_size`, `seconds`, `load_seconds` (first image), `dtype` for Standard, Light, and Flat, `quant` and `text_encoder` for Precise, High quality, and Graphic, `input_image` and `strength` with an input image |
| `face` | `path`, `faces`, `detections`, `seconds` |
| `inpaint` | `path`, `box`, `method`, `seed`, `size`, `seconds` |
| `upscale` | `path`, `mode`, `size`, `x4_path`, `seconds` |

- Every record also holds `runtime` (`rust`) and `device` (`cpu`).
- `seconds` of `gen` is the time taken to generate and save that image. `load_seconds` is the model loading time, and for Precise, High quality, and Graphic it includes the time to read the prompt. To compare the actual time of these presets with `seconds` of the original script, add `seconds` and `load_seconds` of the result record in code.
- The standard, light, and flat presets read the model files from the disk while the first image is generated, so `seconds` of the first image is longer than that of the second. When you compare actual times, prefer the values from the second image on.
- On the first run, which downloads the model, `load_seconds` of `gen` and `seconds` of `inpaint`, `face`, and `upscale` include the download time. Compare actual times with values from runs without a download.
- `gen_setting` and `resolution` are recorded as `custom` when a step count or a generation size is given directly.

## Model files

The Rust executable uses the same model files as the original skill and saves them at the same place in the cache folder of the original skill. A file that an original script or the Rust executable has already downloaded is not downloaded again. The publishers and licenses of the model files are in the documents of the original skill (references/components.md for image-gen, NOTICE.md for image-gen-lite).

| Preset or feature | Download size |
|---|---|
| Standard (`dreamshaper-8-lcm`) | about 4.3GB |
| Light (`sdxs`) | about 1.8GB |
| Flat (`tiny-sd`) | about 1.1GB |
| Precise (`flux2-klein-4b`) | about 5.1GB in the optimized setting, about 8.8GB in the default setting |
| High quality (`z-image-turbo`) | about 6.4GB in the optimized setting, about 11.0GB in the default setting |
| Graphic (`moss-image`) | about 10.4GB, and about 1.4GB more with an input image or for region redrawing |
| Region redrawing, basic method | about 2.3GB |
| Face restoration | about 0.5GB |
| Final upscaling | under 0.1GB |

- Precise and High quality share the text encoder (about 2.5GB in 4 bits, about 4.3GB in 8 bits) when their quantization level is the same. Precise and Graphic share the VAE file (about 0.2GB). Region redrawing with Precise or Graphic uses the files of the preset of the same name.
- The storage location follows the same rules as in the original skill (`IMAGE_GEN_HOME`, `IMAGE_GEN_LITE_HOME`, `HF_HUB_CACHE`, `HF_HOME`). When the cache folders of both image-gen and image-gen-lite exist, the Rust executable downloads into the cache folder of image-gen and places hard links in the model folder of image-gen-lite. It skips the links when the two folders are on different disks.
- Hugging Face files are stored in the model folder at the place where huggingface_hub looks for a file of the pinned revision (`snapshots/{revision}/{path}`). A downloaded file is checked against its SHA-256 before use.
- The original scripts request the latest revision of the repository for the models of Standard, Light, Flat, and the basic method of region redrawing. If a repository is updated and its latest revision differs from the one pinned in the Rust executable, the original scripts download the files of the latest revision.
- The flat preset converts its PyTorch files once, on the first run. The converted files (about 1.1GB) are stored in the `converted` folder of the add-on cache folder. If the environment variable `IMAGE_GEN_BOOST_HOME` is set, the converted files are stored in the `converted` folder of the folder it names, and the Rust executable and the intermediate build files stay where they are.
