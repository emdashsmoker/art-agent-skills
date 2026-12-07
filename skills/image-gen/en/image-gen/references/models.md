# Presets, generation settings, precision, time estimates, the engine presets, and the cache

Details for the preset, generation setting, and environment check sections of SKILL.md. Read this when choosing a preset or a generation setting, asking the generation setting item, working out time estimates, running the precise or high-quality preset, or cleaning up the cache.

## Preset settings

Steps, guidance, and scheduler are fixed in the scripts for each generation setting. Many other combinations produce smeared shapes, so keep the fixed values.

| Preset | Model repository | Scheduler | Lean steps, guidance | Reference steps, guidance | Generation size | Basis |
|---|---|---|---|---|---|---|
| `dreamshaper-8-lcm` | Lykon/dreamshaper-8-lcm | LCM | 3, 1.5 | 15, 2 | 512x512 | Lean is tuned to cut CPU time, reference is the model card example |
| `sdxs` | IDKiro/sdxs-512-dreamshaper | Model default | 1, 0 | 1, 0 | 512x512 | Set by the model card |
| `tiny-sd` | segmind/tiny-sd | DPM-Solver | 16, 7.5 | 16, 7.5 | 384x384 | Tuned for stable shapes |

- The model card example for `dreamshaper-8-lcm` uses 15 steps and guidance 2. LCM models are distilled to converge in few steps, so 3 steps still form shapes. The lean setting uses 3 steps to save CPU time, and the reference setting uses the model card example.
- In a test of both settings with the same full-body portrait prompt and seed, the reference setting rendered skin, fabric, and background sharply. The lean setting was soft across the frame, and fingers and clothing edges smeared.
- The model card of `tiny-sd` gives no inference step example, so both settings use the tuned values.
- `sdxs` is a one-step model distilled with `dreamshaper-8-lcm` as its teacher. Its model card requires 1 step and guidance 0.
- `tiny-sd` produces smeared shapes with the LCM scheduler and remains stable with DPM-Solver.
- Guidance above 1 runs the model twice per step, which adds time.

### How each preset behaves

- Standard (`dreamshaper-8-lcm`): dense detail in photographic texture, shallow depth of field, and watercolor bleed. It covers photographic, illustration, and watercolor styles depending on the style keywords. Abstract style phrases such as `minimal editorial style` can shift toward portrait photos, and a technique name such as `watercolor illustration` restores the scene. Flat vector keywords smear the shapes and then break the subject apart. Cel shading instructions tend to produce a semi-realistic digital painting in place of line art and flat cel colors. Full-body people often show mismatched clothing on the left and right or smeared hands, and square full-body frames often cut off the feet.
- Light (`sdxs`): the fastest, and it tends to place scene elements as instructed. Detail is simpler than Standard. Its output tends to resemble a digital painting even when a photographic style is requested. Flat requests are rendered semi-flat with residual shading. The same person can appear twice, and unrequested props can appear.
- Flat (`tiny-sd`): better than the other presets at flat vector with solid fills and crisp edges, and at paint bleed with paper margins. Its shapes are less stable than Light's, and the subject can look detached from the background. It sometimes adds a cropped picture frame, and with people it often cuts the head off at the top. For watercolor that needs stable shapes, use Standard with `watercolor illustration`.
- If Flat omits the subject, try one more seed. If it is still missing, propose an alternative to the user: Light with `flat vector art, solid flat colors, no shading`. Change the preset only with permission.
- Flat's weights are distributed as PyTorch pickle files (.bin). diffusers and transformers load them in weights-only mode.

## Precision

Generation and region redrawing load the model in float32 or bfloat16. The scripts choose in this order, whatever the generation setting.

1. If the CPU has native bfloat16 instructions (AVX512_BF16 or AMX on x86), use bfloat16. It is faster and uses less memory.
2. Otherwise, if total memory meets the preset's float32 threshold, use float32.
3. Otherwise use bfloat16. It fits in memory, but the CPU emulates the instructions, so it runs several times slower. Inform the user of the slowdown.

The instructions that process bfloat16 in hardware are part of AVX512_BF16 and AMX. On CPUs without them, bfloat16 matrix multiplication is broken down into other instructions and runs slower than float32. `cpu.native_bf16` in probe.py reports this check. You can also force a choice with `--dtype fp32` or `--dtype bf16`.

Precision is not part of the generation setting. In a test with the same prompt and seed in both precisions, composition and rendering showed no visible difference. On a CPU with AMX, the float32 time per image of Standard and Flat was about 2-3 times the bfloat16 time.

| Target | float32 threshold (total memory) | bfloat16 threshold (total memory) |
|---|---|---|
| `dreamshaper-8-lcm` | 6.0GB | 3.5GB |
| `sdxs` | 3.5GB | 2.5GB |
| `tiny-sd` | 4.0GB | 3.0GB |
| Region redrawing | 6.0GB | 3.5GB |

Each threshold is the float32 weight file size plus working memory during generation. If total memory is below the bfloat16 threshold, generate.py stops with exit code 6.

## Time estimates

`probe.py --estimate` computes seconds per image from two values.

- Benchmark: it repeats a 1024x1024 matrix multiply for about 1.5 seconds and measures throughput (GFLOPS) in float32 and bfloat16, using all logical cores.
- Workload: the effective computation (GFLOP) one image needs, per preset and generation setting. It was measured on a calibration CPU without bfloat16 instructions as "real seconds per image x that CPU's benchmark GFLOPS" and stored in `WORK_GFLOP_PER_IMAGE` in probe.py. The values for CPUs with native bfloat16 instructions (`bf16_native`) were measured against the bfloat16 benchmark on a CPU with AMX. The reference values multiply the lean values by the time ratio of the two settings measured on the same CPU.
- Estimated seconds = workload / the runtime environment's benchmark GFLOPS, using the same precision generate.py will select, and the bfloat16 benchmark when generating in bfloat16.

Most of the work is matrix multiplication, so the proportion roughly holds, but memory speed, cache size, load from other programs, and heat cause deviations. Always state that it is an estimate, and report the actual time after the first image.

- The first run includes model loading and download time. Loading takes from a few seconds to tens of seconds.
- To recalibrate a workload, multiply the GFLOPS from `probe.py --estimate` by the real `seconds` of one image in the same runtime environment and update that entry.
- The benchmark varies between measurements even on the same CPU. In a 4-core virtual runtime environment with AMX, the standard deviation of the bfloat16 benchmark was about 15% of the mean.

### Recommended generation setting

probe.py decides the recommended generation setting (`recommended`) of each preset in this order.

1. If the reference setting does not fit memory, recommend lean. The memory requirement is the bfloat16 memory threshold of the precision section for the SD 1.5 family, and the reference-setting memory requirement of the engine preset section for Precise and High quality. Lean is also recommended in runtime environments whose total memory cannot be read.
2. If both settings have the same estimates (Light, Flat), recommend lean.
3. Recommend reference when its estimated time per image is either 60 seconds or less or at most 1.5 times the lean estimate. Otherwise recommend lean.

- 60 seconds is the time per image at which one request still ends within minutes, candidates and regenerations included.
- 1.5 times keeps the added wait within half the lean time for Precise and High quality, which take minutes per image in both settings.
- The recommended setting only marks the choice in the question. The actual generation setting follows the user's answer.

## Generation setting question

Follow this when writing the generation setting item of the pre-generation questions in SKILL.md.

- In the choices, state for each setting the step count or quantization level, the estimated time per image from probe.py (marked as an estimate), and the first download size, and mark the setting probe.py recommends with "(recommended)".
- If the model choice item is in the same question, state the times of every offered model whose two settings differ. If the recommended setting differs by model, state which setting each model recommends in the choice descriptions.
- In the model choices, state each model's time per image and first download size in the generation setting probe.py recommends for that model.
- When the generation setting is not asked (only Light or Flat will be used, or the reference setting lacks memory), record `lean`. If it was not asked for lack of memory, give the reason in one line after the first line of the question.

Example for a request without a model choice condition (continues after item 10 of the question example in SKILL.md):

> 11. [Generation setting] Sets the step count and the way weights are loaded for the same model. Times are estimates for this runtime environment.
>    a) Lean: generates in 3 steps. About 10 seconds per image, the whole frame is soft and fingers and clothing edges tend to smear
>    b) Reference (recommended): generates in 15 steps, the value the model publisher gives. About 35 seconds per image, skin, fabric, and background are sharp

If a model choice condition applies, put model choice at the number before the generation setting and move the generation setting to the next number. Example:

> 11. [Model choice] A person is the main subject, so the rate of shape defects depends on the model. Times follow the generation setting recommended in item 12 and are estimates for this runtime environment.
>    a) Standard (DreamShaper 8 LCM): about 35 seconds per image, 512px, frequent hand and clothing defects
>    b) Precise (FLUX.2 klein 4B): about 5 minutes 30 seconds per image, 384x512, the most accurate instruction following and shapes. Downloads about 8.8GB on the first run
>    c) High quality (Z-Image Turbo): about 11 minutes 30 seconds per image, 384x512, the most realistic texture and fine detail. In full-body framing, face, hand, and foot defects are more frequent than with Precise. Downloads about 11.1GB on the first run
> 12. [Generation setting] Sets the step count and the way weights are loaded for the same model. Times are estimates for this runtime environment.
>    a) Lean: Standard in 3 steps, Precise and High quality with 4-bit quantized files. Per image, Standard about 10 seconds, Precise about 5 minutes 40 seconds, High quality about 12 minutes 30 seconds
>    b) Reference (recommended): Standard in 15 steps, the value the model publisher gives, Precise and High quality with 8-bit quantized files. Per image, Standard about 35 seconds, Precise about 5 minutes 30 seconds, High quality about 11 minutes 30 seconds. On the first run Precise downloads about 8.8GB and High quality about 11.1GB

The times in the examples illustrate the format only. Use probe.py's estimates in actual questions.

## Engine presets (Precise, High quality)

The precise and high-quality presets run models with billions of parameters with a prebuilt stable-diffusion.cpp executable and quantized files, with no compilation required. The lean setting uses 4-bit files and the reference setting 8-bit files. The two presets share the executable, the text encoder, and the run settings. The diffusion model, the VAE, and the step count differ by preset.

| Preset | Diffusion model | VAE | Steps | cfg | Basis | First download |
|---|---|---|---|---|---|---|
| `flux2-klein-4b` Precise | FLUX.2 klein 4B as GGUF Q4_0 (lean), Q8_0 (reference) | From the official FLUX.2 klein 4B repository | 4 | 1.0 | The model card and upstream example values | lean about 5.2GB, reference about 8.8GB |
| `z-image-turbo` High quality | Z-Image Turbo as GGUF Q4_0 (lean), Q8_0 (reference) | From the official Z-Image Turbo repository | 8 | 1.0 | The evaluation count in the model card, the upstream example values | lean about 6.4GB, reference about 11.1GB |

- Precise traits: it follows instructions and renders shapes more accurately than High quality. It renders anatomy, objects recognized by how their parts connect, and props with complex, precise shapes more reliably than High quality. Its texture is less realistic than that of High quality but more realistic than that of Standard.
- High quality traits: it renders the skin and hair of people and the materials and surfaces of objects more realistically than the other presets. Its shape accuracy is lower than that of Precise. Shape defects of the faces, hands, and feet of people are more frequent than with Precise. They are more frequent still in full-body framing, where the person appears small. For objects and props with complex, precise shapes, wrong connections or a viewpoint other than the requested one occur more often than with Precise.
- Shared traits: head-to-thigh framing of a person shows little difference between the two presets. Both presets render flat vector and cel shading instructions with solid fills and crisp edges.
- Executable: one pinned stable-diffusion.cpp release, checked by SHA-256. Only the Linux x86_64 build is pinned, so remove both presets from the choices on other operating systems.
- Model files: the diffusion model, the text encoder (Qwen3 4B as GGUF, Q4_K_M for lean, Q8_0 for reference), and the VAE, each downloaded from its official publisher at a pinned revision. Both presets of the same generation setting use the same text encoder file (about 2.5GB for lean, about 4.3GB for reference). After one preset is downloaded, the first download of the other is smaller by that amount.
- Generation setting: the step count and cfg are the same in both settings, and only the quantization level differs. 8-bit files have smaller quantization error against the original weights than 4-bit files. The table below shows a test with the same prompt and seed in a runtime environment with AMX, 4 cores, and 15.7GB of memory. The composition and shapes were the same in both settings, and only details such as fabric patterns, faces, and fingers changed.

| Preset | Lean time per image | Reference time per image | Lean peak memory | Reference peak memory |
|---|---|---|---|---|
| Precise | 340 seconds | 325 seconds | 5.4GB | 6.0GB |
| High quality | 745 seconds | 694 seconds | 4.2GB | 6.9GB |

- Memory requirement of the reference setting: 7.0GB for Precise and 8.0GB for High quality (total memory). Each is the peak memory of the test plus 0.5GB, rounded up. If total memory is below the requirement, generate_sdcpp.py stops with exit code 6. When the 8-bit files cannot stay in memory, they are read from disk again at every step and generation slows down sharply. The lean setting keeps running below its peak memory through memory mapping, more slowly, so it has no requirement.
- Settings: the step count and cfg are fixed at the values in the table. Both models are distilled to generate in few steps without guidance. Memory mapping (`--mmap`) and tiled VAE decoding are fixed as well, in both generation settings. Without memory mapping the weights are copied into RAM and machines with little memory run out of it.
- Size: 384x512 by default, 512x704 pixels at most. Step time grows with pixel count, so produce larger sizes with final upscaling.
- Prompt: accepts natural sentences as they are. No 77-token limit, no negative prompt.
- If the result is filled with a single color, it stops with exit code 7. Files quantized in other layouts can produce white images without any error, so use only the pinned files.
- Generate one image per run. Report the estimate from `probe.py --estimate` before starting.

A run takes a long time, so start it in the background and monitor the log. If the agent environment can be reset between conversation turns, finish the run and the wait within the same turn.

```
setsid nohup PY scripts/generate_sdcpp.py "an adult woman in a black coat standing on a city street at night, photorealistic, framed from head to thighs" ./outputs/street.png --preset flux2-klein-4b --seed 42 > ./outputs/street.log 2>&1 < /dev/null &
```

- Set `--preset` to `flux2-klein-4b` or `z-image-turbo`.
- Check the step progress marks in the log (`1/4` through `4/4` for Precise, `1/8` through `8/8` for High quality), the output file, and the JSON on the last line.
- Do not run it alongside another generation process. Running both exhausts memory and causes termination.

## Cache

Everything the skill downloads is stored under the cache folder (`~/.cache/image-gen`, movable with `IMAGE_GEN_HOME`). Models are downloaded into the skill's own Hugging Face cache (`hf`) inside that folder. It is separate from the Hugging Face cache other tools use, so deleting it affects no other tool. A model that exists elsewhere is downloaded once more.

| cache.py target | Deleted |
|---|---|
| `dreamshaper-8-lcm`, `sdxs`, `tiny-sd` | That model repository |
| `flux2-klein-4b` | The diffusion model repository and the VAE repository of the precise preset |
| `z-image-turbo` | The diffusion model repository and the VAE repository of the high-quality preset |
| `inpaint` | The region redrawing model and LCM-LoRA |
| `face` | The face restoration weight folder (`face`) |
| `sr` | The final upscaling weight folder (`sr`) |
| `all` | The whole cache folder except the virtual environment (`venv`) |

- Deletion works by model repository, so the precise and high-quality targets delete the files of both generation settings.
- The precise and high-quality presets share the text encoder repository and the executable folder (`sdcpp`). Deleting one of the two targets keeps the shared files while the other preset still has its model files, and deletes them too when it does not.
- The Hugging Face cache keeps real files in a shared store and only links in the model folders. Deleting a model folder does not free disk space, so delete through cache.py.
- Keep the default preset's cache while the conversation continues. If disk space is insufficient for the next download, delete caches of the other presets first.
- A deleted model is downloaded again when used. Delete after a series of images is finished.
- To remove everything the skill installed, run `cache.py delete all` and then delete the virtual environment folder (`venv`). Delete the virtual environment only after the user confirms.
