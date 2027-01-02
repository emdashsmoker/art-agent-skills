# Presets, generation settings, generation resolution, precision, time estimates, the engine presets, and the cache

Details for the preset, generation setting, generation resolution, and environment check sections of SKILL.md. Read this when choosing a preset, a generation setting, or a generation resolution, asking either item, working out time estimates, running the precise, high-quality, or graphic preset, or cleaning up the cache.

## Preset settings

Steps, guidance, and scheduler are fixed in the scripts for each generation setting. Many other combinations produce smeared shapes, so keep the fixed values.

| Preset | Model repository | Scheduler | Optimized setting steps, guidance | Default setting steps, guidance | Optimized resolution | Basis |
|---|---|---|---|---|---|---|
| `dreamshaper-8-lcm` | Lykon/dreamshaper-8-lcm | LCM | 3, 1.5 | 15, 2 | 512x512 | The optimized setting is tuned to cut CPU time, the default setting is the model card example |
| `sdxs` | IDKiro/sdxs-512-dreamshaper | Model default | 1, 0 | 1, 0 | 512x512 | Set by the model card |
| `tiny-sd` | segmind/tiny-sd | DPM-Solver | 16, 7.5 | 16, 7.5 | 384x384 | Tuned for stable shapes |

- The model card example for `dreamshaper-8-lcm` uses 15 steps and guidance 2. LCM models are distilled to converge in few steps, so 3 steps still form shapes. The optimized setting uses 3 steps to save CPU time, and the default setting uses the model card example.
- The optimized setting tends to be soft across the frame, with smeared fingers and clothing edges. The default setting renders skin, fabric, and background sharply.
- The model card of `tiny-sd` gives no inference step example, so both settings use the tuned values.
- `sdxs` is a one-step model distilled with `dreamshaper-8-lcm` as its teacher. Its model card requires 1 step and guidance 0.
- `tiny-sd` produces smeared shapes with the LCM scheduler and remains stable with DPM-Solver.
- Guidance above 1 runs the model twice per step, which adds time.

### How each preset behaves

- Standard (`dreamshaper-8-lcm`): dense detail in photographic texture, shallow depth of field, and watercolor bleed. It covers photographic, illustration, and watercolor styles depending on the style keywords. Abstract style phrases such as `minimal editorial style` can shift toward portrait photos, and a technique name such as `watercolor illustration` restores the scene. Flat vector instructions smear the edges and break the shapes in the optimized setting, and keep the shapes and crisp edges in the default setting. Cel shading instructions tend to produce a semi-realistic digital painting in place of line art and flat cel colors. Full-body people often show mismatched clothing on the left and right or smeared hands, and square full-body frames often cut off the feet.
- Light (`sdxs`): the fastest, and it tends to place scene elements as instructed. Detail is simpler than Standard. Its output tends to resemble a digital painting even when a photographic style is requested. The same person can appear twice, and unrequested props can appear.
- Flat (`tiny-sd`): better than the other presets at flat vector with solid fills and crisp edges, and at paint bleed with paper margins. Its shapes are less stable than those of Standard and Light, and the subject can look detached from the background. It sometimes adds a cropped picture frame, and with people it often cuts the head off at the top. For watercolor that needs stable shapes, use Standard with `watercolor illustration`.
- If Flat omits the subject, try a seed change first. If it is still missing at the limits of the general defects section of defects.md, where you ask how to proceed, offer a change to another preset that suits the requested style as a choice, following the model lock section of SKILL.md: Standard, Precise, High quality, or Graphic for flat vector, and Standard or Light for paint bleed. Change the preset only with permission.
- Flat's weights are distributed as PyTorch pickle files (.bin). diffusers and transformers load them in weights-only mode.

## Precision

Generation and region redrawing load the model in float32 or bfloat16. The scripts choose in this order, whatever the generation setting. With GPU acceleration they load float16 to save GPU memory.

1. If the CPU has native bfloat16 instructions (AVX512_BF16 or AMX on x86), use bfloat16. It is faster and uses less memory.
2. Otherwise, if total memory meets the preset's float32 threshold, use float32.
3. Otherwise use bfloat16. It fits in memory, but the CPU emulates the instructions, so it runs several times slower. Inform the user of the slowdown.

The instructions that process bfloat16 in hardware are part of AVX512_BF16 and AMX. On CPUs without them, bfloat16 matrix multiplication is broken down into other instructions and runs slower than float32. `cpu.native_bf16` in probe.py reports this check. You can also force a choice with `--dtype fp32` or `--dtype bf16`.

The optimized and default settings follow the same precision rule. bfloat16 keeps the exponent range of float32 and lowers only the mantissa precision, so the generated images differ little. On CPUs with native bfloat16 instructions, float32 takes longer per image than bfloat16. Custom input can set the precision with `dtype`.

| Target | float32 threshold (total memory) | bfloat16 threshold (total memory) |
|---|---|---|
| `dreamshaper-8-lcm` | 6.0GB | 3.5GB |
| `sdxs` | 3.5GB | 2.5GB |
| `tiny-sd` | 4.0GB | 3.0GB |
| SD 1.5 inpainting (face restoration, region redrawing) | 6.0GB | 3.5GB |

Each threshold is the float32 weight file size plus working memory during generation. GPU acceleration takes the bfloat16 threshold. If total memory is below the bfloat16 threshold, generate.py stops with exit code 6.

## Time estimates

`probe.py --estimate` computes seconds per image from two values.

- Benchmark: it repeats a 1024x1024 matrix multiply for about 1.5 seconds and measures throughput (GFLOPS) in float32 and bfloat16, using all logical cores. With GPU acceleration it also measures a 4096x4096 float16 matrix multiply on the GPU.
- Workload: the effective computation (GFLOP) one image needs, per preset and generation setting. It was measured on a calibration CPU without bfloat16 instructions as "real seconds per image x that CPU's benchmark GFLOPS" and stored in `WORK_GFLOP_PER_IMAGE` in probe.py. The values for CPUs with native bfloat16 instructions (`bf16_native`) were measured against the bfloat16 benchmark on a calibration CPU with those instructions. The default values multiply the optimized values by the time ratio of the two settings measured on the same CPU.
- Custom input estimate: for Standard, whose two settings differ in steps, a straight line through the workloads of both settings gives a fixed workload and a workload per step. Precise, High quality, and Graphic treat text encoding and VAE decoding as a fixed workload and scale the rest with the step count. The workload of the default setting of Graphic is computed from the step time of its optimized setting. Light and Flat scale with the step count. The workload per step is doubled or halved depending on whether guidance is above 1.
- Estimated seconds = workload / the runtime environment's benchmark GFLOPS, using the same precision generate.py will select, and the bfloat16 benchmark when generating in bfloat16.

Most of the work is matrix multiplication, so the proportion roughly holds, but memory speed, cache size, load from other programs, and heat cause deviations. Always state that it is an estimate, and report the actual time after the first image.

- The estimate of a preset with GPU acceleration is an approximation: the float32 workload calibrated on a CPU divided by the GPU benchmark. Replace it with the actual time right after the first image.
- `device` of each preset gives the device the estimate assumes. Where only Precise, High quality, and Graphic are accelerated by the GPU, their estimates are also based on the CPU, so they can finish sooner than estimated.
- The first run includes model loading and download time. Loading takes from a few seconds to tens of seconds.
- To recalibrate a workload, multiply the GFLOPS from `probe.py --estimate` by the real `seconds` of one image in the same runtime environment and update that entry.
- The benchmark varies between measurements even on the same CPU.

### Recommended generation setting

probe.py decides the recommended generation setting (`recommended`) of each preset in this order.

1. If the default setting does not fit memory, recommend the optimized setting. The memory requirement is the bfloat16 memory threshold of the precision section for the SD 1.5 family, and the 8-bit memory requirement of the engine preset section for Precise and High quality. Graphic uses the same 4-bit files in both settings, so its memory requirement does not differ by setting. The optimized setting is also recommended in runtime environments whose total memory cannot be read.
2. If both settings have the same estimates (Light, Flat), recommend the optimized setting.
3. Recommend the default setting when its estimated time per image is either 60 seconds or less or at most 1.5 times the optimized estimate.
4. If step 3 does not apply, the two settings differ in steps, and the optimized setting takes 60 seconds or less per image, print the most steps between the two settings that fit within 60 seconds as a custom suggestion (`custom_suggestion`) and recommend custom input.
5. Otherwise recommend the optimized setting.

- 60 seconds is the time per image at which one request still ends within minutes, candidates and regenerations included.
- 1.5 times keeps the added wait within half the optimized time for Precise and High quality, which take minutes per image in both settings.
- The default setting of Graphic runs 50 steps and computes each step twice. Its time per image is many times that of the optimized setting, so the optimized setting is recommended in a runtime environment that generates on the CPU. probe.py prints no custom suggestion for Graphic, because its two settings differ by whether the step LoRA is applied.
- The custom suggestion offers the most steps within the time limit on runtime environments that struggle with the default steps but have time to spare with the optimized setting.
- The recommended setting only marks the choice in the question. The actual generation setting follows the user's answer.

## Generation setting question

Write the generation setting item of the pre-generation questions in SKILL.md by this section. Order the choices as a) the optimized setting, b) the default setting, c) custom input.

- In the choices, state for each setting the step count or quantization level, the estimated time per image from probe.py (marked as an estimate), and the first download size, and mark the setting probe.py recommends with "(recommended)".
- In the choices of Graphic, state the step LoRA and the step count for the optimized setting, and the step count and guidance of the model publisher for the default setting. State with the default setting of Graphic that this skill has not tested it.
- In the custom input choice, state the values that can be set and an example answer. If probe.py prints a custom suggestion (`custom_suggestion`), state the suggested combination with its estimated time and mark it with "(recommended)".
- If the model choice item is in the same question, state the times of every offered model whose two settings differ. If the recommended setting differs by model, replace the single "(recommended)" with the models that get each setting, as in "(recommended for Standard)" or "(recommended for Precise and High quality)". Time per image and memory requirements differ by preset, so the recommendation is decided per preset.
- In the model choices, state each model's time per image and first download size in the generation setting and the generation resolution probe.py recommends for that model.
- When Standard is a choice for a flat vector request, recommend the default setting for Standard regardless of what probe.py recommends, because the optimized setting smears the edges and breaks the shapes, and the default setting keeps them. If probe.py suggests a custom input, state only the suggested combination with its estimated time and keep the recommendation mark on the default setting. State the time of Standard in the model choices in this recommended setting as well.
- When the generation setting is not asked (only Light or Flat will be used, or the default setting lacks memory), record `optimized`. If it was not asked for lack of memory, give the reason in one line after the first line of the question.
- If the request already names a step count or quantization level, do not ask the item and record it as custom input.

### Custom input

Custom input changes only the values the user names and takes the rest from the default setting. The values that can be set are listed below.

| Value | `--gen-custom` key | Presets | Range |
|---|---|---|---|
| Step count | `steps` | All | 1-50 |
| Guidance | `guidance` | Standard, Light, Flat, Graphic | 0-20 |
| Loading precision | `dtype` | Standard, Light, Flat | `fp32`, `bf16` |
| Quantization level | `quant` | Precise, High quality | `q4`, `q8` |
| Memory mapping | `mmap` | Precise, High quality, Graphic | `on`, `off` |
| Text encoder quantization | `text_encoder` | Precise, High quality | `q4`, `q8` |
| Step LoRA | `step_lora` | Graphic | `on`, `off` |

- After the answer arrives, map the values to keys and record them, as in `--gen-custom "steps=8,guidance=2"`. If the record holds a key that does not apply to the preset, the generation script stops with exit code 2.
- Before generating, compute the estimated time per image and whether memory suffices with `PY scripts/probe.py --estimate --custom "steps=8" --custom-preset dreamshaper-8-lcm`, and report it in one line.
- Values the model card does not give are not guaranteed to work, so mention it in one line when the chosen values include one. Light requires 1 step and guidance 0 by its model card, and Precise and High quality are distilled for their fixed step counts. The step LoRA of Graphic is published for 4 to 8 steps, depending on the generation size.
- Custom input for Graphic changes only the values the user names, starting from the values of the optimized setting with `step_lora=on` and from the values of the default setting without it or with `step_lora=off`. With an answer that lowers the step count below 50, mention the step LoRA as well, because the model publisher gives 50 steps for generation without it. Example: "step LoRA on, 8 steps" is `--gen-custom "step_lora=on,steps=8"`
- Memory mapping stays on unless named. Turning it off loads all weights into memory, so the run can end when memory runs short, and every run adds the time to read the weights. Offer off only when `mmap_off_fits_memory` from probe.py is true. If memory is below the requirement in the engine preset section, the generation script stops with exit code 6.
- The text encoder quantization (`text_encoder`) follows `quant` unless named, and that default should be kept. Changing it can alter how details of the prompt are read, so consider `text_encoder=q4` conservatively, only when memory or disk is very short and no other adjustment works. For a combination whose level differs from the diffusion model, the memory requirement follows the level of the diffusion model (`quant`) with memory mapping on, and the higher of the two levels with it off.
- A custom suggestion changes only the step count and takes the other values from the default setting.

### Question examples

Example for a request without a model choice condition (continues after item 11 of the question example in SKILL.md):

> 12. [Generation setting] Sets the step count and the way weights are loaded for the same model. Times are estimates for this runtime environment.
>    a) Optimized setting: generates in 3 steps. About 10 seconds per image, the whole frame is soft and fingers and clothing edges tend to smear
>    b) Default setting (recommended): generates in 15 steps, the model publisher's default. About 35 seconds per image, skin, fabric, and background are sharp
>    c) Custom input: set the step count, guidance, or loading precision. Values you leave out follow the default setting (example: 12-c 8 steps)

Example when probe.py prints a custom suggestion:

> 12. [Generation setting] Sets the step count and the way weights are loaded for the same model. Times are estimates for this runtime environment.
>    a) Optimized setting: generates in 3 steps. About 20 seconds per image, the whole frame is soft and fingers and clothing edges tend to smear
>    b) Default setting: generates in 15 steps, the model publisher's default. About 1 minute 25 seconds per image, skin, fabric, and background are sharp
>    c) Custom input (recommended): I suggest 10 steps, which fit within 1 minute per image in this runtime environment. About 55 seconds per image, and you can set other values too (example: 12-c 12 steps)

If a model choice condition applies, put model choice at the number before the generation setting and move the generation setting to the next number. Example:

> 12. [Model choice] A person is the main subject, so the rate of shape defects depends on the model. Times follow the generation setting and the generation resolution recommended in items 13 and 14 and are estimates for this runtime environment.
>    a) Standard (DreamShaper 8 LCM): about 35 seconds per image, 512px, frequent hand and clothing defects
>    b) Precise (FLUX.2 klein 4B): about 5 minutes 30 seconds per image, 384x512, the most accurate instruction following and shapes. Downloads about 8.8GB on the first run
>    c) High quality (Z-Image Turbo): about 11 minutes 30 seconds per image, 384x512, the most realistic texture and fine detail. In full-body framing, face, hand, and foot defects are more frequent than with Precise. Downloads about 11.1GB on the first run
>    d) Graphic (MOSS-Image): about 8 minutes per image, 448x592, generates photographic people and cel-style art, and can set text in the image and its layout. Downloads about 10.6GB on the first run
> 13. [Generation setting] Sets the step count and the way weights are loaded for the same model. Times are estimates for this runtime environment, and the recommended setting differs by model.
>    a) Optimized setting (recommended for Graphic): Standard in 3 steps, Precise and High quality with 4-bit quantized files, Graphic in 4 steps with the step LoRA. Per image, Standard about 10 seconds, Precise about 5 minutes 40 seconds, High quality about 12 minutes 30 seconds, Graphic about 8 minutes
>    b) Default setting (recommended for Standard, Precise, and High quality): Standard in 15 steps, the model publisher's default, Precise and High quality with 8-bit quantized files, Graphic in 50 steps with guidance 3, the model publisher's default. Per image, Standard about 35 seconds, Precise about 5 minutes 30 seconds, High quality about 11 minutes 30 seconds, Graphic about 3 hours. This skill has not tested the default setting of Graphic. On the first run Precise downloads about 8.8GB and High quality about 11.1GB
>    c) Custom input: set the step count, guidance, or loading precision for Standard, the step count, quantization level, or memory mapping for Precise and High quality, and the step count, guidance, use of the step LoRA, or memory mapping for Graphic. Values you leave out follow the default setting (example: 13-c 8-bit, 6 steps)

Example of the generation setting item when the recommendation differs by model (a CPU without native bfloat16 instructions where only Standard misses the time condition):

> 13. [Generation setting] Sets the step count and the way weights are loaded for the same model. Times are estimates for this runtime environment, and the recommended setting differs by model.
>    a) Optimized setting (recommended for Graphic): Standard in 3 steps, Precise and High quality with 4-bit quantized files, Graphic in 4 steps with the step LoRA. Per image, Standard about 20 seconds, Precise about 5 minutes 20 seconds, High quality about 12 minutes, Graphic about 8 minutes
>    b) Default setting (recommended for Precise and High quality): Standard in 15 steps, Precise and High quality with 8-bit quantized files, Graphic in 50 steps with guidance 3. Per image, Standard about 1 minute 25 seconds, Precise about 5 minutes, High quality about 11 minutes, Graphic about 3 hours. This skill has not tested the default setting of Graphic. On the first run Precise downloads about 8.8GB and High quality about 11.1GB
>    c) Custom input (recommended for Standard): for Standard I suggest 10 steps, which fit within 1 minute per image (about 55 seconds). You can set other values too (example: 13-c 12 steps)

The times in the examples illustrate the format only. Use probe.py's estimates in actual questions.

## Generation resolution

The generation resolution is the pixel size the model draws. It is the size before cropping, trimming, and final upscaling, so it is kept apart from the target size of the delivery. The same seed and prompt give a different composition at another generation size.

| Preset | Optimized resolution (`optimized`) | Default resolution (`default`) | Basis |
|---|---|---|---|
| `dreamshaper-8-lcm` Standard | 512x512 | 512x512 | The training resolution of SD 1.5, 512x512 |
| `sdxs` Light | 512x512 | 512x512 | A model distilled for the 512 resolution |
| `tiny-sd` Flat | 384x384 | 512x512 | The training resolution 512 of the model card, the optimized resolution is a value tuned to cut CPU time |
| `flux2-klein-4b` Precise | about 0.2MP (384x512 at 3:4) | about 1MP (1024x1024 at 1:1) | The model card example 1024x1024, the optimized resolution is a value tuned to cut CPU time |
| `z-image-turbo` High quality | about 0.2MP (384x512 at 3:4) | about 1MP (1024x1024 at 1:1) | The model card example 1024x1024, within the 1k-1.5k generation range the technical report states |
| `moss-image` Graphic | about 0.26MP (512x512 at 1:1) | about 1MP (1024x1024 at 1:1) | The recommended output of 1MP in the model guide, the optimized resolution is the smallest size the guide supports |

- Diffusion models compose shapes for the amount of spatial information they learned at the training resolution. Below it, parts of the subject tend to be left out, and above it, the subject or body parts tend to repeat. The default resolution is the training resolution, so its shapes are the most stable.
- In the same composition, more pixels go to parts drawn small, such as the face, hands, and feet, as the pixel count grows. The default resolution of Precise, High quality, and Graphic can draw these parts in finer detail than the optimized resolution, at a longer time per image and a larger memory use.
- Standard and Light have one resolution. A request that uses only these models records `optimized` without asking about the generation resolution.

### Ratio

- The training images of Standard, Light, and Flat (the SD 1.5 family) are 512x512 images cropped to a square. This family generates square images, and other ratios are cropped after generation. Rectangular generation repeats the subject or stretches the body along the long side. The exception is the portrait size of Standard in the custom input section.
- Precise, High quality, and Graphic were trained on several aspect ratios. generate_sdcpp.py keeps the pixel count of the generation resolution, sets width and height at the ratio of `--ratio`, and rounds them to multiples of 16. Graphic with a layout draft uses the ratio of the draft.
- Set `--ratio` to the ratio of the target format. Without a target format, the ratio of the custom size is used, and without a custom size, 3:4.
- The model documents give no ratio range, so the generation ratio stays within 1:2 to 2:1. Longer target formats are generated at the nearest ratio within it and then cropped.

### Custom input

- The pixel count of the size the user names becomes the generation resolution. A single side such as `768` means a square of that side.
- Standard, Light, and Flat generate a square of the same pixel count with a side rounded to a multiple of 64. When the side falls outside 256-768, generate.py stops with exit code 2.
- Standard (DreamShaper 8) generates a custom size taller than it is wide at that size. Its model card states that versions from 6 on generate directly at a height of 1024, so width 256-768 and height up to 1024 are rounded to multiples of 64. Landscape and square custom sizes follow the square rule above.
- Precise, High quality, and Graphic apply the pixel count of the named size to the target ratio. For Precise and High quality, pixel counts from 256x256 up to the limit the model document states can be named: 4MP (2048x2048) for Precise, the largest output in the FLUX.2 documents, and 1.5k (1536x1536) for High quality, the generation range in its technical report. For Graphic, sizes from 512x512 to 4MP (2048x2048) can be named, the range its model guide supports.
- The step count of the step LoRA of Graphic follows the generation size: 4 steps up to 1024x1024, 6 steps up to 1536x1024, and 8 steps above that. A step count the user names is used as named.
- These limits are the range the models support and do not depend on the runtime environment. Judge and report the sizes a runtime environment can afford by the estimated time per image, whether memory suffices, and the recommended resolution from probe.py.
- Omissions and repetitions grow more frequent the farther the size is from the training resolution, so mention this in one line when a value other than the training resolution is chosen.
- Record the answer as in `--resolution custom --resolution-custom 768`.
- Before generating, compute the estimated time per image and whether memory suffices with `PY scripts/probe.py --estimate --custom-resolution 640 --custom-preset tiny-sd`, and report them in one line. When the generation setting is also custom input, add `--custom` as well. For Precise, High quality, and Graphic, add `--ratio` too.

### Memory requirements

A generation resolution above the optimized resolution adds working memory during generation. The memory requirement is the requirement at the optimized resolution (the precision section and the engine preset section) plus the increase per megapixel times the megapixels added above the optimized resolution, rounded up to 0.5GB. Sizes below the optimized resolution keep the requirement of the optimized resolution.

- The increase per megapixel of each preset and loading precision is recorded in `DIFFUSERS_MEMORY_GB_PER_MEGAPIXEL` and `ENGINE_MEMORY_GB_PER_MEGAPIXEL` of common.py. Whether a runtime environment meets the requirement is judged by `fits_memory` in the probe.py output.
- The increase is the difference in peak memory during generation between sizes, measured with one image per size on one runtime environment, divided by the difference in pixel count. The growth is uneven between sizes, so the largest value measured up to the document limit of each model is used.
- Precise, High quality, and Graphic with 4-bit files and memory mapping have no requirement at the optimized resolution, and the increase alone applies at larger resolutions.
- When total memory is below the requirement, the generation scripts stop with exit code 6.

### Time estimates

- The estimated time per image at a resolution is the estimate at the optimized resolution multiplied by the time scale (`time_scale`).
- The time scale is the measured time per image at each size divided by the time at the optimized resolution, recorded per preset in `RESOLUTION_TIME_SCALE` of probe.py. Sizes between the measured ones are interpolated linearly.
- The time scale is larger or smaller than the pixel count ratio depending on the model architecture, so the measured value is used.
- The time scale of Precise and High quality was measured with 4-bit files, and the same scale applies to the other quantization level and to the step counts of custom input.
- The time scale of Graphic was measured up to 1024x1024. Above that it is computed from the growth of Precise and the step counts of the step LoRA.
- For Precise with an input image as its reference, the time grows faster with the resolution than for a text request, so probe.py adjusts the time scale when it receives `--task`. Graphic reads its reference image with a long side of 384 pixels at every generation size, so it takes no such adjustment.
- The estimated time per image of a chosen combination of generation setting and generation resolution is the estimate of that generation setting in the probe.py output multiplied by the `time_scale` of that resolution.

### Recommended generation resolution

probe.py decides the recommended generation resolution (`resolution.recommended`) for each preset in the order below, based on the estimate of the recommended generation setting. The time criteria are the same as in the recommended generation setting section.

1. When the default resolution does not fit memory or the two resolutions are the same, recommend the optimized resolution.
2. When the estimated time per image at the default resolution is 60 seconds or less, or at most 1.5 times the estimate at the optimized resolution, recommend the default resolution.
3. When step 2 does not apply and the optimized resolution takes 60 seconds or less per image, print the largest square size between the two resolutions that fits within 60 seconds as a custom suggestion (`custom_suggestion`) and recommend custom input.
4. Otherwise, recommend the optimized resolution.

- The recommended resolution only marks the choices in the question. The actual generation resolution follows the user's answer.

### Generation resolution question

Write the generation resolution item of the pre-generation questions in SKILL.md following this section. Order the choices as a) optimized resolution, b) default resolution, c) custom input.

- In the item description, add one line saying that the composition changes with the size even with the same seed.
- For each resolution, state the size, the estimated time per image from probe.py (based on the recommended generation setting, marked as an estimate), and the difference in staging, and mark the resolution probe.py recommends with "(recommended)". For Precise, High quality, and Graphic, state the size computed at the target ratio.
- In the custom input choice, state how to name a size and an example answer. If probe.py prints a custom suggestion, add the suggested size with its estimated time and mark it "(recommended)".
- If the model choice item is in the same question, state the sizes and times of every offered model whose two resolutions differ. If the recommended resolution differs by model, mark each choice with the models it is recommended for, in the same way as the generation setting question.
- When the generation resolution is not asked (only Standard or Light will be used, or the default resolution lacks memory), record `optimized`. If it was not asked for lack of memory, give the reason in one line after the first line of the question.
- If the request already names a generation size, record it as custom input without asking. For a request that names only the target size of the delivery, such as a banner or cover format, ask the generation resolution item.

### Generation resolution question examples

Example for a request where the user said quality comes first, so the High quality model is set (continues after item 12, the generation setting, of the question example in SKILL.md):

> 13. [Generation resolution] This sets the pixel size the model draws. The composition changes with the size even with the same seed. Times are based on the generation setting recommended in item 12 and are estimates for this runtime environment.
>    a) Optimized resolution (recommended): generates at about 0.2MP (384x512 at 3:4). About 11 minutes 30 seconds per image, and the face and hands are drawn small, so details can be blurry
>    b) Default resolution: generates at about 1MP (880x1184 at 3:4), the training resolution of the model. About 1 hour 16 minutes per image, with sharp eyes, fingers, and skin texture
>    c) Custom: name one side or width x height. Only the pixel count is used, and the ratio follows the target format (example: 13-c 768x768)

Example for a flat vector request with objects only, where model choice (Flat, Standard, Precise, High quality, Graphic) is asked as item 8 after the first seven items and the generation setting as item 9. The generation resolution takes the next number:

> 10. [Generation resolution] This sets the pixel size the model draws. The composition changes with the size even with the same seed. Standard has one resolution, 512x512. Times are based on the generation setting recommended in item 9 and are estimates for this runtime environment.
>    a) Optimized resolution (recommended for Precise, High quality, and Graphic): Flat generates at 384x384, Precise and High quality at about 0.2MP (384x512 at 3:4), Graphic at about 0.26MP (448x592 at 3:4). Per image, Flat about 10 seconds, Precise about 5 minutes 30 seconds, High quality about 11 minutes 30 seconds, Graphic about 8 minutes, and parts of the subject can be left out
>    b) Default resolution (recommended for Flat): generates at the training resolution of the model. Flat at 512x512, Precise, High quality, and Graphic at about 1MP (880x1184 at 3:4). Per image, Flat about 17 seconds, Precise about 25 minutes, High quality about 1 hour 16 minutes, Graphic about 36 minutes, with the most stable shapes
>    c) Custom: name one side or width x height. Only the pixel count is used, and the ratio follows the rules of the preset (example: 10-c 640)

A request with a person that meets a model choice condition puts the generation resolution after model choice and the generation setting. Example continuing items 12 and 13 of the generation setting question section:

> 14. [Generation resolution] This sets the pixel size the model draws. The composition changes with the size even with the same seed. Standard has one resolution, 512x512. Times are based on the generation setting recommended in item 13 and are estimates for this runtime environment.
>    a) Optimized resolution (recommended): Precise and High quality generate at about 0.2MP (384x512 at 3:4), Graphic at about 0.26MP (448x592 at 3:4). Per image, Precise about 5 minutes 30 seconds, High quality about 11 minutes 30 seconds, Graphic about 8 minutes
>    b) Default resolution: Precise, High quality, and Graphic generate at about 1MP (880x1184 at 3:4). Per image, Precise about 25 minutes, High quality about 1 hour 16 minutes, Graphic about 36 minutes, with sharp eyes, fingers, and skin texture
>    c) Custom: name one side or width x height. For Precise, High quality, and Graphic, only the pixel count is used, and the ratio follows the target format (example: 14-c 768x768)

The times in the examples illustrate the format only. Use probe.py's estimates in actual questions.

## Engine presets (Precise, High quality, Graphic)

The precise, high-quality, and graphic presets run models with billions of parameters with a prebuilt stable-diffusion.cpp executable and quantized files, with no compilation required. Precise and High quality use 4-bit files in the optimized setting and 8-bit files in the default setting. Graphic uses 4-bit files in both settings, and its settings differ in the step LoRA, the step count, and cfg. The three presets share the executable. Precise and High quality share the text encoder, and Precise and Graphic share the VAE.

| Preset | Diffusion model | VAE | Steps | cfg | Basis | First download |
|---|---|---|---|---|---|---|
| `flux2-klein-4b` Precise | FLUX.2 klein 4B as GGUF Q4_0 (optimized setting), Q8_0 (default setting) | From the official FLUX.2 klein 4B repository | 4 | 1.0 | The model card and upstream example values | optimized setting about 5.2GB, default setting about 8.8GB |
| `z-image-turbo` High quality | Z-Image Turbo as GGUF Q4_0 (optimized setting), Q8_0 (default setting) | From the official Z-Image Turbo repository | 8 | 1.0 | The evaluation count in the model card, the upstream example values | optimized setting about 6.4GB, default setting about 11.1GB |
| `moss-image` Graphic | MOSS-Image SFT as GGUF Q4_0 (both settings) | From the official FLUX.2 klein 4B repository (the same file as Precise) | optimized setting 4 (step LoRA), default setting 50 | optimized setting 1.0, default setting 3.0 | The values in the model card of the step LoRA, the defaults in the model guide | optimized setting about 10.6GB, default setting about 9.4GB, about 1.5GB more with an input image |

- Precise traits: it follows instructions and renders shapes more accurately than High quality. It renders anatomy, objects recognized by how their parts connect, and props with complex, precise shapes more reliably than High quality. Its texture is less realistic than that of High quality but more realistic than that of Standard.
- High quality traits: it renders the skin and hair of people and the materials and surfaces of objects more realistically than the other presets. Its shape accuracy is lower than that of Precise. Shape defects of the faces, hands, and feet of people are more frequent than with Precise. They are more frequent still in full-body framing, where the person appears small. For objects and props with complex, precise shapes, wrong connections or a viewpoint other than the requested one occur more often than with Precise.
- Shared traits of Precise and High quality: head-to-thigh framing of a person shows little difference between the two presets. Both presets render flat vector and cel shading instructions with solid fills and crisp edges.
- Traits of Graphic: renders text in the image and the box positions of a layout draft more accurately than the other presets. English text has fewer misspellings than Korean text. It also generates photographic people and objects, cel-style art, and illustration. In a sketch to picture task it finishes the picture and keeps the layout of the sketch. It sometimes draws text on signs or screens in a request without text, so check the text in the visual inspection (the text check section of references/text.md).
- Executable: one pinned stable-diffusion.cpp release, checked by SHA-256. Builds for Linux x86_64, Apple Silicon macOS, and Windows x64 are pinned. Remove the three presets from the choices in other runtime environments. A new release of the executable changes fine detail even with the same prompt and seed, so an image made with an earlier release is not reproduced exactly when it is generated again with the same seed.
- Device: every build runs on the CPU, and the same file speeds up automatically when it recognizes a supported GPU. The Linux and Windows builds use NVIDIA, AMD, and Intel GPUs through Vulkan, the macOS build uses Apple GPUs through Metal, and the graphics driver is all they use. With acceleration, the engine spreads the weights over GPU memory, memory, and disk as they fit.
- Start check: generate_sdcpp.py runs the engine once to find the device to use before it downloads the model files. On an operating system older than the one the engine was built on, or on Windows without the Visual C++ Redistributable, the engine may not start. The script then stops with exit code 9.
- Model files of Precise and High quality: the diffusion model, the text encoder (Qwen3 4B as GGUF, Q4_K_M for 4-bit, Q8_0 for 8-bit), and the VAE, each downloaded from its official publisher at a pinned revision. Both presets at the same quantization level use the same text encoder file (about 2.5GB for 4-bit, about 4.3GB for 8-bit). After one preset is downloaded, the first download of the other is smaller by that amount.
- Model files of Graphic: the diffusion model, the text encoder (Qwen3.5 9B as GGUF Q4_K_M), the tokenizer, and the step LoRA, each downloaded from its publisher at a pinned revision, and the same VAE file as Precise. The step LoRA is used only in the optimized setting and in custom input with `step_lora=on`. A run with an input image also downloads the image encoder and the edit LoRA (about 1.5GB in total).
- Generation setting: for Precise and High quality, the step count and cfg are the same in the optimized and default settings, and only the quantization level differs. 8-bit files have smaller quantization error against the original weights than 4-bit files. The difference in time per image depends on the device, so compare the estimates from probe.py.
- Memory requirement of the 8-bit files: 7.0GB for Precise and 8.0GB for High quality (total memory). Each is the peak memory of one image plus 0.5GB, rounded up. The requirement applies to the default setting and to custom input with `quant=q8`. If total memory is below the requirement, generate_sdcpp.py stops with exit code 6. When the 8-bit files cannot stay in memory, they are read from disk again at every step and generation slows down sharply. 4-bit files keep running below their peak memory through memory mapping, more slowly, so they have no requirement at the optimized resolution. Larger generation resolutions take the memory requirement of the generation resolution section.
- Memory requirement with memory mapping off: total memory of 7.0GB (4-bit) and 10.0GB (8-bit) for Precise, 7.0GB (4-bit) and 12.0GB (8-bit) for High quality, and 11.0GB (4-bit) for Graphic. Each is the peak memory of one image with the weights loaded into memory plus 0.5GB, rounded up. The value of Graphic is set from the sum of the file sizes it generates with. If total memory is below the requirement, generate_sdcpp.py stops with exit code 6.
- Settings: the step count and cfg are fixed at the values in the table. Precise and High quality are distilled to generate in few steps without guidance. Custom input can change the step count, but a count other than the distilled one is not guaranteed to work. Graphic uses the noise schedule formula of the model publisher at every step count, and generate_sdcpp.py hands the computed noise levels to the engine. Memory mapping (`--mmap`) is on by default and can be turned off with `mmap=off` in custom input. Tiled VAE decoding is fixed in every generation setting.
- Size: following the generation resolution section, the recorded generation resolution sets the pixel count and `--ratio` sets the ratio. The optimized resolution is 384x512 at 3:4 for Precise and High quality and 512x512 at 1:1 for Graphic, and the default resolution is 1024x1024 at 1:1 for the three presets.
- Prompt: accepts natural sentences as they are. No 77-token limit, no negative prompt. The engine reads parentheses and square brackets in a prompt as weighting syntax and drops them. For Graphic, generate_sdcpp.py puts a backslash before these marks so that they pass as written.
- Input image: Precise and Graphic read the input image as a reference. Graphic reads it reduced to a long side of 384 pixels, the condition its edit LoRA was trained on.
- If the result is filled with a single color, it stops with exit code 7. Files quantized in other layouts can produce white images without any error, so use only the pinned files.
- Generate one image per run. Report the estimate from `probe.py --estimate` before starting.

When the estimated time is long, start the command below with the background execution the runtime environment provides and monitor the log. If the agent environment can be reset between conversation turns, finish the run and the wait within the same turn.

```
PY scripts/generate_sdcpp.py "an adult woman in a black coat standing on a city street at night, photorealistic, framed from head to thighs" ./outputs/street.png --preset flux2-klein-4b --ratio 3:4 --seed 42 > ./outputs/street.log 2>&1
```

- Set `--preset` to `flux2-klein-4b`, `z-image-turbo`, or `moss-image`.
- Set `--ratio` to the ratio of the target format. Check the generated size in `size` of the output JSON.
- Check the step progress marks in the log (`1/4` through `4/4` for Precise, `1/8` through `8/8` for High quality, up to `steps` of the output JSON for Graphic), the output file, and the JSON on the last line.
- Do not run it alongside another generation process. Running both exhausts memory and causes termination.

## Cache

The files the skill downloads are stored under the cache folder (`~/.cache/image-gen`, movable with `IMAGE_GEN_HOME`). By default, models are downloaded into the skill's own Hugging Face cache (`hf`) inside that folder. This cache is separate from the caches of other tools, so deleting it affects no other tool, and a model that exists elsewhere is downloaded once more. When `HF_HOME` or `HF_HUB_CACHE` is set without `IMAGE_GEN_HOME`, models are downloaded into the shared model folder the user named, and models already there are used as they are. Delete models in the shared model folder only after the user permits it, following the resources and cache section of SKILL.md.

| cache.py target | Deleted |
|---|---|
| `dreamshaper-8-lcm`, `sdxs`, `tiny-sd` | That model repository |
| `flux2-klein-4b` | The diffusion model repository of the precise preset |
| `z-image-turbo` | The diffusion model repository and the VAE repository of the high-quality preset |
| `moss-image` | The diffusion model, text encoder, tokenizer, step LoRA, and edit LoRA repositories of the graphic preset |
| `inpaint` | The SD 1.5 inpainting model and LCM-LoRA (used for face restoration and region redrawing) |
| `face` | The GFPGAN weight folder (`face`) |
| `sr` | The final upscaling weight folder (`sr`) |
| `fonts` | The folder of the default font of the text overlay (`fonts`) |
| `all` | The whole cache folder except the virtual environment (`venv`). Models in the shared model folder stay |

- Deletion works by model repository, so the precise and high-quality targets delete the files of both generation settings. The graphic target deletes its generation files and its editing files together.
- Precise and High quality share the text encoder repository, Precise and Graphic share the VAE repository, and the three presets share the executable folder (`sdcpp`). Deleting one target keeps a shared file while another preset that uses it still has its model files, and deletes it too when none does.
- The Hugging Face cache keeps real files in a `blobs` folder common to the whole cache and only links in the model folders. Deleting a model folder does not free disk space, so delete through cache.py.
- Keep the caches of the presets this task uses while the conversation continues. If disk space is insufficient for the next download, delete in the order given in the resources and cache section of SKILL.md.
- A deleted model is downloaded again when used. If the user asks for deletion, delete after a series of images is finished.
- To remove everything the skill installed in the cache folder, run `cache.py delete all` and then delete the virtual environment folder (`venv`). Delete the virtual environment only after the user confirms. In the shared model folder, delete only the targets the user permits, one at a time.
