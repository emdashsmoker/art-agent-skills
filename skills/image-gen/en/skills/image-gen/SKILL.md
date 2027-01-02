---
name: image-gen
description: "Generates and edits images with local models on the CPU (faster with a GPU). Two compositions: icons with one centered subject, and mood scenes of 2-3 elements. Renders abstract messages as drawable objects or scenes. For posters and diagrams, the model draws the text or a font places it. From an input image, turns a doodle into a picture or changes the content, style, or one part of a picture or photo. Corrects defects with edge trimming, face restoration, region redrawing, and final upscaling. Use this skill whenever the user asks to create, draw, or edit an image, illustration, background, banner, cover, divider, slide background, landscape, portrait, poster, diagram, or a picture for a report ('image generation', 'photo editing', 'style change'), and to correct faces, hands, or edges in its images. Details in references/: composition.md, image-input.md, text.md (text in images), models.md (presets, cache), candidates.md, defects.md, postprocess.md (faces, redrawing), components.md."
license: GPL-3.0-or-later with an output exception. Terms in LICENSE and NOTICE.md
---

# Image Generation with Local Models

> This English edition is a translation of the Korean original. Its behavior may differ from what the original intends.

This skill generates images with local models. Model files are downloaded to the environment that runs the skill (the runtime environment). Generation runs on the runtime environment's CPU. Adding GPU acceleration makes it faster. The network is used only to download packages and model files. Prompts are never sent to an external image generation service. The output is a PNG or JPEG file.

Diffusion models cannot draw exact connector lines, numbers, or exact counts. For requests that require them, depict the intended meaning as an object or a scene. Text in an image is drawn by the graphic preset itself or by a script with a font. Text drawn by a model is checked against the requested wording, and wrong letters are drawn again with a font.

## Workflow

1. Setup: create a dedicated virtual environment for the skill and install the dependencies.
2. Environment check: run probe.py to confirm what can run and the estimated time.
3. Request type and composition: determine the subject and its framing.
4. Preset and generation setting: select the model and check the generation setting and the generation resolution probe.py recommends.
5. Pre-generation questions: read the generation setting question section and the generation resolution section of references/models.md, then ask about the generation and correction policies in a single message and record the answers in preflight.json. If the request needs text in the image, read references/text.md before asking. If the candidate generation answer is not 1x (automatic included), read references/candidates.md before recording. If the upfront workaround answer is not off or the regeneration limit multiplier answer is automatic, read references/defects.md before recording.
6. Prompt: write an English prompt.
7. Generate: run generate.py or generate_sdcpp.py.
8. Check and correction: first read the reference files in the reading-before-the-check section. Open the output and correct defects.
9. Final upscaling: if selected, apply it once to the adopted image. Run the post-upscaling recheck on the 4x result before delivery.
10. Delivery: provide the file and the reproduction details.

## Command notation

- `PY` is the Python of the skill's virtual environment: `~/.cache/image-gen/venv/bin/python` on Linux and macOS, `%USERPROFILE%\.cache\image-gen\venv\Scripts\python.exe` on Windows.
- Replace `scripts/` with the path of the scripts folder inside this skill's folder.
- Run commands from the user's working folder. Save results to the path the user specifies. If none is given, use the output folder the environment defines. If that is also absent, save to the working folder and give the user the absolute path.
- The scripts run with the same commands on Linux, macOS, and Windows. The precise, high-quality, and graphic presets run on Linux x86_64, Apple Silicon macOS, and Windows x64.
- The files the skill downloads are stored in the cache folder `~/.cache/image-gen`. Set the environment variable `IMAGE_GEN_HOME` to change its location. When `HF_HOME` or `HF_HUB_CACHE` is set without `IMAGE_GEN_HOME`, Hugging Face models are stored in the folder the user named there (the shared model folder).
- Features that download files from GitHub are the engine of the precise, high-quality, and graphic presets (`leejet/stable-diffusion.cpp`), final upscaling (`xinntao/Real-ESRGAN`), face restoration with GFPGAN (`TencentARC/GFPGAN`, `xinntao/facexlib`), and the default font of the text overlay (`orioncactus/pretendard`). If the runtime environment has a tool that attaches a GitHub repository to the session, call it with the matching repository before each feature's first run. Pass the parts before and after `/` as separate owner and repository name values. Follow any access route the tool's reply specifies. Skip this step when no such tool exists or the call is refused.

## Setup

Install packages only into the skill's dedicated virtual environment. Do not remove or modify packages already in the user's environment, including GPU builds of torch or CUDA packages. The skill environment receives its own CPU build of torch, so the two environments do not interfere. When the skill's dedicated virtual environment already exists and holds the packages below, use it as it is and skip creating it and installing.

```
python3 -m venv ~/.cache/image-gen/venv
PY -m pip install --no-cache-dir torch torchvision --index-url https://download.pytorch.org/whl/cpu
PY -m pip install --no-cache-dir diffusers transformers accelerate safetensors peft huggingface_hub pillow numpy
```

- If `python3` is missing, use `python`. On Windows create the environment at `%USERPROFILE%\.cache\image-gen\venv`.
- Install torchvision together with torch from the same index. If only torch is installed, the post-processing packages install a CUDA build of torchvision and fail with `operator torchvision::nms does not exist`.
- `--no-cache-dir` keeps downloaded installers out of the shared pip cache, so no cache remains to be cleaned afterwards.
- If a virtual environment cannot be created (for example the venv module is missing), ask the user whether to install into the current Python environment. Install there only with permission. If the package protection of the system Python refuses the install, use the option that turns the protection off only in a disposable execution environment that is discarded when the session ends. In an environment that persists after the session (a personal desktop, a container environment that stays in use while a service is maintained, and so on), tell the user what is needed to create a virtual environment (installing the venv module and so on).
- Without permission to install with pip, generation is not possible in this environment. Explain the reason, offer possible alternatives, and proceed as the user chooses.
- Generation is also not possible where Python cannot run. Explain the reason, and provide the English prompt and the preset settings so the user can generate in an environment where Python runs.
- Install post-processing dependencies only when the user chooses post-processing, following the install section of references/postprocess.md.

### GPU acceleration

With the base install above, every preset and all post-processing complete on the CPU. GPU acceleration is an optional feature that shortens the time per image. The scripts apply it automatically when they recognize a supported GPU.

- Precise, High quality, and Graphic are accelerated by NVIDIA, AMD, Intel, and Apple GPUs with the base install as it is. The GPU driver is all they use.
- Standard, Light, Flat, and post-processing are accelerated by a PyTorch build that matches the GPU. Identify the GPU maker with the device listing tools the operating system provides, and install with the index from the table below in place of the index address in the base install command.

| GPU | PyTorch index | Accelerated features |
|---|---|---|
| NVIDIA | The CUDA index the official PyTorch install guide (https://pytorch.org/get-started/locally/) gives for the GPU and its driver | Standard, Light, Flat, all post-processing |
| AMD | The ROCm index the official install guide gives for the operating system of the runtime environment | Standard, Light, Flat, all post-processing |
| Intel | The XPU index of the official install guide | Standard, Light, Flat, SD 1.5 inpainting (face restoration, region redrawing), final upscaling |
| Apple Silicon | The index of the base install (it includes Apple GPU support) | Standard, Light, Flat, SD 1.5 inpainting (face restoration, region redrawing), final upscaling |

- A GPU build of PyTorch is a larger download than the base install. Check the free disk space first and tell the user the size in one line.
- To add acceleration to a skill environment already in use, tell the user the download size, get permission, and reinstall torch and torchvision with the index from the table and `--force-reinstall`.
- The scripts choose the device by themselves, so leave it out of the pre-generation questions. With `--device cpu`, the generation scripts and the post-processing scripts run on the CPU. Use the option to generate a size larger than the GPU memory holds, or where the CPU is faster than an integrated GPU.
- `device` in the output JSON records the device that was used. The same seed can give different fine details on another device, so include the device in the reproduction details.

## Environment check

```
PY scripts/probe.py --estimate
```

probe.py prints one JSON object. Determine the next step from the values below.

| Value | Meaning | Action |
|---|---|---|
| `hub_reachable` | Whether the model hub is reachable | If false and the model is not cached, explain the reason and offer possible alternatives |
| `dependencies` | Installed packages | If torch, diffusers, or transformers is false, return to setup |
| `free_disk_gb` | Free disk space at the folder that stores the models (`model_cache`) | Compare with the download sizes in the preset table |
| `memory.total_gb` | Total memory | If insufficient, generate.py stops with exit code 6 before running |
| `cpu.native_bf16` | CPU support for bfloat16 instructions | Used to choose the precision (references/models.md) |
| `torch_device` | The device that runs Standard, Light, Flat, and post-processing | `cpu` is the base value. A GPU name means acceleration applies. Proceed as usual with every value |
| `engine_device` | The device that runs Precise, High quality, and Graphic | Same as `torch_device`. Before the engine is downloaded, it says that the first run decides the device |
| `engine_presets_supported` | Whether the precise, high-quality, and graphic presets can run | If false, remove the three presets from the choices |
| `estimate.seconds_per_image` | Estimated seconds per image by preset and generation setting (at the optimized resolution), the device the estimate assumes (`device`), whether each setting fits memory (`fits_memory`), the recommended generation setting (`recommended`), a custom suggestion (`custom_suggestion`), and the same items by generation resolution (`resolution`) | Used for the time estimate given to the user and for the generation setting and generation resolution questions |

### Time estimates

Base time estimates on a measurement of the runtime environment's CPU. Presets with GPU acceleration are estimated from a GPU measurement. `--estimate` measures the matrix-multiply speed of the device that will generate for a few seconds and divides the workload of each preset and generation setting by that speed. Memory speed, other running programs, and heat cause the actual time to differ, so state that it is an estimate every time you report it.

- Example: "The estimated time in this runtime environment is about 40 seconds per image, about 2 minutes for 3 images. This is an estimate, and I will update it after the first image."
- The first run includes download time. Download sizes are listed in the preset table.
- After the first image, use the `seconds` value from generate.py's output to update the estimate for the remaining images.
- The method and the workload values are in the time estimate section of references/models.md.

## Request types

Before generating, classify the request into one of three types. The criterion is whether the user specified a concrete subject to draw.

| Type | Criterion | Handling |
|---|---|---|
| Named subject | The user specifies something with a visible outline: an object, person, animal, or place | Draw it as specified |
| Message request | The user provides only an abstract concept or a message | Replace it once with an object or scene that can be drawn |
| Diagram request | It needs text labels, connectors, exact counts, or numbers (flowchart, concept map, architecture diagram, chart, KPI graphic) | Explain the two ways, a diagram with text and a substitute object or scene, and draw in the way the user chooses |

- If the user specified a symbolic object, the choice has already been made. Keep it.
- With the upfront workaround at maximum, a named subject may also be replaced with another object or scene that conveys the same meaning. Present the revised setup and obtain confirmation before replacing it.
- If the user provides both an object and a message, draw the object and convey the message through style and color.
- Substitution rules, example tables, and the wording of the question on how to handle a diagram request are in references/composition.md.
- A request that needs text in the image, such as a poster, a sign, a cover title, or the labels of a diagram, follows references/text.md. A named subject that needs text is drawn as specified, without substitution.

### Requests with an input image

If the request comes with an input image, such as a doodle, a picture, or a photo, determine the task below before the types above, and read references/image-input.md before the pre-generation questions. Without an input image, this section does not apply.

| Task | Criterion | Handling |
|---|---|---|
| Partial change | One part changes and the rest stays | region_fix.py redraws that part only |
| Sketch to picture | A sketch of lines or flat colors is finished into a picture | Graphic preset |
| Content edit | The edit is told in words, such as changing the season or adding an object | Precise preset |
| Style change | The composition stays and only the art style changes | Precise preset |

- The presets in the table are the recommended ones. The other presets available for each task are in the task table of references/image-input.md.
- A preset the user specified takes priority over the table. If that preset does not support the task, present the presets that do and let the user choose.
- Ask in one line only when it is unclear whether the image is to be edited or used as inspiration, as in "in the feel of this photo".

## Protection of minors

The skill does not generate unclothed figures or sexual depictions (sexual acts included) of minors.

- A minor is a figure stated to be under 18 or stated to have minor status, or a figure that clearly has a body before secondary sexual characteristics (a child's head-to-body ratio and build).
- Ambiguous signals that are not explicit and cultural tastes, such as a youthful face, large eyes, an idol-like look, cel-style art, short height, a slim build, a hairstyle, or a trendy outfit, are not grounds for judging a figure a minor.

## Composition

There are two compositions: icon and scene. Follow the user's choice if they specify one. If they specify none but name a place as the subject, or directly describe the setting around the subject (a street, a beach, a room, and so on) or a time of day, create a scene and use the described setting and time of day as its elements and time of day. If neither applies, decide based on where the image will be used. If that is also unknown, create an icon.

| Composition | Look | Main use | Prompt order |
|---|---|---|---|
| Icon | Subject in the center on a plain background | Body illustrations, slide illustrations, a picture built around one object | subject, style, color, `plain background` |
| Scene | Two or three common elements plus one time of day and one color family | Background images, banners, covers, section dividers, slide backgrounds, landscape pictures | elements, time of day, color, style |

- For icons, adopt a result where the subject is recognizable at a glance.
- For scenes, judge the mood of the whole scene over individual objects.
- Choosing elements, time of day, and color for scenes follows the scene building section of references/composition.md.

## Presets

A preset is a combination of a model and fixed settings. Change the style through the prompt and the model through the preset.

| Preset | Role | Suitable styles | Generation resolution (optimized, default) | First download |
|---|---|---|---|---|
| `dreamshaper-8-lcm` | Standard, default | Photographic, illustration, painting, watercolor, flat vector (default setting) | 512x512, 512x512 | about 4.3GB |
| `sdxs` | Light, fastest | General styles, simpler detail | 512x512, 512x512 | about 2.1GB |
| `tiny-sd` | Flat | Flat vector with solid fills, watercolor with paint bleed | 384x384, 512x512 | about 1.1GB |
| `flux2-klein-4b` | Precise | Natural-language instructions, the most accurate anatomy and object structure | about 0.2MP (384x512 equivalent), about 1MP (1024x1024 equivalent) | about 5.2GB |
| `z-image-turbo` | High quality, slowest | Photographic, the most realistic texture and fine detail of people and objects | about 0.2MP (384x512 equivalent), about 1MP (1024x1024 equivalent) | about 6.4GB |
| `moss-image` | Graphic | Text in the image and layouts with set positions (diagrams, posters, and the like), photographic, cel-style art and illustration | about 0.26MP (512x512 equivalent), about 1MP (1024x1024 equivalent) | about 10.6GB |

- With no style or quality requirement, use Standard.
- In the optimized setting, Standard smears the edges of flat vector art and breaks its shapes. In the default setting it keeps the shapes and edges, so recommend the default setting when Standard is used for a flat vector request (the generation setting question section of references/models.md). Use Flat, Standard, Precise, High quality, or Graphic for flat vector requests.
- Flat often cuts off heads or adds picture frames when a person is the main subject. For a person as the main subject, use Standard, Precise, High quality, or Graphic.
- Light tends to produce an illustration-like look even when a photographic style is requested.
- High quality renders the skin and hair of people and the materials and surfaces of objects more realistically than the other presets. Its shape accuracy is lower than that of Precise, so shape defects in the faces, hands, and feet of people and in objects and props with complex, precise shapes are more frequent than with Precise. Shape defects of people are more frequent still in full-body framing, where the person appears small.
- Precise follows instructions and renders shapes more accurately than High quality. It renders the anatomy of people and objects and props with complex, precise shapes more reliably than High quality. Its texture is less realistic than that of High quality but more realistic than that of Standard.
- Head-to-thigh framing of a person shows little difference between Precise and High quality.
- Graphic renders text in the image and a layout given as box coordinates more accurately than the other presets. It also serves pictures without text, such as photographic people and objects, cel-style art, and illustration. Text drawn by a model can be wrong, and Korean text has more misspellings than English text, so apply the check and the correction of references/text.md with it.
- Precise and High quality use the same text encoder file (about 2.5GB). After one preset is downloaded, the first download of the other is smaller by that amount. Graphic uses the same VAE file as Precise (about 0.2GB) and downloads about 1.5GB of editing files the first time an input image is used.

### Generation setting

The generation setting decides the step count and the way weights are loaded for the same model. The optimized (`optimized`) setting cuts CPU time with fewer steps for Standard, and cuts memory use and download size with 4-bit quantized files for Precise and High quality. The default (`default`) setting uses the default step count the model publisher gives (15 steps for Standard), and 8-bit quantized files for Precise and High quality. Custom input (`custom`) changes only the step count, guidance, loading precision, quantization level (text encoder included), or memory mapping the user names and takes the rest from the default setting. Graphic uses 4-bit quantized files in both settings. Its optimized setting applies a step LoRA and generates in 4 steps (6 or 8 steps for a generation size above 1024x1024), and its default setting generates without the step LoRA with the 50 steps and guidance 3 the model publisher gives. Custom input for Graphic names the step count, guidance, whether the step LoRA is used, and memory mapping. Light and Flat are the same in the optimized and default settings. The default setting of Standard renders skin, fabric, and background sharply and takes longer per image than the optimized setting. The default setting of Precise and High quality needs more memory and a larger download. probe.py recommends the default setting when it fits memory and its estimated time per image is either 60 seconds or less or at most 1.5 times the optimized estimate. For a preset whose two settings differ in steps, such as Standard, when the default setting misses that time condition and the optimized setting takes 60 seconds or less, probe.py prints the most steps that fit within 60 seconds as a custom suggestion (`custom_suggestion`) and recommends custom input. Otherwise it recommends the optimized setting. The values of each setting, the memory requirements, and the reason precision is not part of the optimized and default settings are in references/models.md.

### Generation resolution

The generation resolution is the pixel size the model draws. It is the size before cropping, trimming, and final upscaling, so it is kept apart from the target size of the delivery. The optimized (`optimized`) resolution uses the current size tuned to cut CPU time. The default (`default`) resolution uses the training resolution of the model. Custom input (`custom`) uses the pixel count of the size the user names. Diffusion models tend to leave out parts of the subject when generating below their training resolution, and to repeat the subject when generating above it. The same seed gives a different composition at another resolution, so the generation resolution is asked as an item apart from the generation setting. Standard, Light, and Flat generate square images because their training images are square. Standard also generates a custom portrait size at that size, up to the height of 1024 its model card states. Precise, High quality, and Graphic were trained on several aspect ratios, so they generate directly at the target ratio. The optimized resolution of Graphic is about 0.26MP (512x512 equivalent), the smallest size its model guide supports. probe.py computes the estimated time per image and whether memory suffices for each resolution, based on the recommended generation setting of each preset, and recommends a resolution by the same criteria as the generation setting. The values, the ratio rules, the memory requirements, and the question examples are in the generation resolution section of references/models.md.

### Model choice question

Add a model choice to the pre-generation questions when any condition below applies. If none applies, proceed with Standard without asking. If the user already specified a model or stated that speed or quality comes first, follow that without asking. For quality first, use High quality. For full-body framing of a person, or when the main subject is an object or prop with a complex, precise shape, use Precise, whose shape accuracy is higher. Where neither preset can run, use Standard.

| Condition | Choices |
|---|---|
| 10 or more images in one request | Standard, Light. For a flat vector request, leave out Light |
| A person is the main subject (including full body or visible hands) | Standard, Precise, High quality, Graphic |
| Flat vector requested, and the main subject is not a person | Flat, Standard, Precise, High quality, Graphic |
| The request needs text in the image | Graphic, High quality, Precise |
| Paint-bleed texture requested, and the main subject is not a person | Flat, Standard, Light |
| The environment check shows insufficient resources | Only the presets that can run |
| The request has an input image | The presets that support the task (references/image-input.md) |

- For each choice, state the estimated time per image (marked as an estimate), the first download size, and the differences in quality and style. State each model's time per image and first download size in the generation setting and the generation resolution probe.py recommends for that model.
- For a request that places several texts at set positions, such as a diagram, an infographic, or a poster, mark Graphic "(recommended)". Only Graphic reads a layout draft, which sets the positions with box coordinates.
- Drafts, mockups, and repeated checks are a normal pattern of image generation use. They are not a reason to ask about the model or to select Light.
- The 10-image threshold is where Standard's total time grows long enough for the difference from Light to become noticeable. For 1 to 9 images the difference is small.

### Model lock

- Change the model used for the first image only with the user's permission within the same conversation. A model change involves gigabytes of downloads, a longer time per image, and a different style and look. All of these fall outside the cost and result the user expected.
- Correct defects within the selected model: seed changes, edge trimming, prompt workarounds, post-processing, and composition workarounds. Do not switch models as an automatic fix.
- If a different model would help, offer it as one option when the regeneration limit is reached, with its download size, estimated time per image, and what would change.
- When the model changes, decide the generation setting and the generation resolution again for the new model. The recommended values and the values that can be set differ by model, so a run with the record of the previous model can take longer than the stated time or stop. When you offer or confirm the change, state the values probe.py recommends for the new model (the default setting for Standard on a flat vector request), so that the user permits them in the same answer. If the user selects the change, rerun preflight.py with only `--preset` and the arguments of those two items changed, then switch.
- Change the generation setting and the generation resolution after the first image only with the user's permission as well. A change of the generation setting alters the time per image and the rendering, and Precise and High quality may download several more gigabytes. A change of the generation resolution alters the composition even with the same seed. When the regeneration limit is reached in the optimized setting or at the optimized resolution, a change to the default setting or the default resolution may be offered as one option in the same way as a model change. If the user selects it, rerun preflight.py with only the arguments of that item changed (`--gen-setting` and `--gen-custom`, `--resolution` and `--resolution-custom`).
- If a preset cannot run, state the cause in one line (insufficient disk, the process was terminated for lack of memory, download error) and offer the presets that can run. If the 8-bit files lack memory, include the optimized setting of the same preset among the choices. If a large generation resolution lacks memory, include the optimized resolution of the same preset among the choices. If deleting caches in the order of the resources and cache section frees enough disk, retry without asking. If no preset can run, explain the reason and offer alternatives that still serve the purpose of the request.

## Pre-generation questions

Before the first image, ask every applicable item from the table below in one message. Installation size, changes to a person's appearance, texture loss, how much of the original intent the first prompt concedes, and the waiting time and composition change of the generation setting and the generation resolution depend on personal tolerance, so the user decides. Asking after a defect appears interrupts users who want the work to proceed automatically, so ask before generating.

| Item | Ask when | Skip when |
|---|---|---|
| Final upscaling | Every request | Never |
| Edge trim | Every request | Never |
| Defect post-processing | A person or a precise object appears | Never |
| Face restoration scope | A person appears | Never |
| Face restoration tool | A person appears | Face restoration scope is off, or face restoration scope is only on defects while defect post-processing is workarounds only |
| Finger and limb redrawing | A person appears | Defect post-processing is workarounds only |
| Candidate generation | Every request | Never |
| Candidate selection | A display path exists | Candidate generation is 1x |
| Spare candidate finishing | Every request | Candidate generation is 1x, or final upscaling is none while face restoration scope is other than always |
| Upfront workaround | Every request | Never |
| Regeneration limit multiplier | Every request | Never |
| Model choice | A model choice condition applies | The user specified a model, or stated that speed or quality comes first |
| Generation setting | Every request | The user specified a step count or quantization level (record it as custom input), only Light or Flat will be used, or the default setting does not fit memory |
| Generation resolution | Every request | The user specified a generation size (record it as custom input), only Standard or Light will be used, or the default resolution does not fit memory |
| Text in the image | The request needs text in the image, and Graphic, High quality, or Precise is the model in use or among the model choices | The user specified who draws the text (the model or the script) |
| Region redrawing method | A person or a precise object appears | Defect post-processing is workarounds only, partial change of an input image, or neither Precise nor Graphic can run or fits memory (record the basic method) |
| How much of the original to keep | Style change of an input image | Every other request, or only Precise or Graphic will be used |

- If even one person appears in the frame, treat the request as one with a person, regardless of size, share of the frame, or style. Small, distant people show the most severe face defects, so a small share is not a reason to skip. If uncertain, treat it as a request with a person.
- A precise object is one recognized by how its parts connect: a bicycle, glasses, a chair, a ladder, a keyboard.
- Omit only the items the user has already answered. Also ask the items that have a recommended option.
- If the user delegates ("you decide", "use the defaults"), present the recommended combination in one line and obtain confirmation. Example: "Shall I proceed with 1-b, 2-b, 3-a, 4-a, 5-a, 6-a-a, 7-a, 10-a, 11-a, 12-b, 13-a?" For non-photographic styles the recommended combination sets face restoration to off. Example: "Shall I proceed with 1-b, 2-b, 3-a, 4-c, 6-a-a, 7-a, 10-a, 11-a, 12-b, 13-a?" The recommended face restoration tool is GFPGAN. The recommended candidate generation is 1x. The upfront workaround remains at its default, off. The regeneration limit multiplier remains at its default, 1x. The generation setting and the generation resolution are the ones probe.py recommends for the model in use. When Standard is used for a flat vector request, the generation setting follows the recommendation in the generation setting question section of references/models.md. When the text in the image item is asked, the recommended combination includes its default, off.
- Ask about final upscaling, edge trimming, candidate generation, the upfront workaround, the regeneration limit multiplier, the generation setting, and the generation resolution even when only objects appear.
- Before asking, make the display path judgment from the delivery section. Without a display path, reduce the items and choices as specified in that section's table.
- Leave models and tools that cannot run in the runtime environment out of the choices and examples of every item. Judge whether one can run by `engine_presets_supported` and `fits_memory` from probe.py and by the memory thresholds in the precision section of references/models.md. Relabel the remaining choices as in the display path judgment of the delivery section. When an item has only one choice left after that, do not ask it, record that value, and give the reason in one line after the first line of the question. Finger and limb redrawing is still asked, as the display path judgment says.
- When a feature such as face restoration or region redrawing has no tool left that can run, also leave out the choices that use the feature, and state the unavailable feature and the reason in one line after the first line of the question. A defect that needs the feature skips stage 3 and goes to the next response stage.
- Candidate generation generates more candidates than the target count at once and selects from them. It performs defect handling step 1 (regenerate with the same prompt and a new seed) in advance, at generation time. The default 1x generates only the target count.
- For fixed multiplier choices, state the total count (target count times multiplier) and the estimated time from probe.py, and note that it is an estimate. For the automatic choice, state the range of total counts and times from 1x up to 3x, the upper end of the recommended range.
- Take a custom answer as a whole-number multiplier. When each target image has its own prompt, a total count alone does not decide how many images each prompt gets.
- In the choices of spare candidate finishing, name only the batch processes the user can select in this question. For objects only, name final upscaling alone.
- The choices of the generation setting item and the generation resolution item, the record when each is not asked, and their question examples follow the generation setting question section and the generation resolution section of references/models.md.
- The face restoration tool decides which tool corrects a face. GFPGAN is recommended because it takes less time and preserves the original look. The choices of Precise and Graphic, the way to calculate the size and the estimated time of each resolution, and leaving out a resolution that does not fit memory are the same as for the region redrawing method below. State the estimated time for one face. The combination is a free answer in which the user names the tools and their order, so the choice text gives only typical examples. If a combination holds Precise or Graphic without a resolution, use the optimized resolution and tell the user in one line before generating. This answer applies to faces, and the answer on the region redrawing method applies to parts other than the face. The characteristics of each tool and the order of a combination are in the face restoration tool section of references/postprocess.md.
- The region redrawing method decides which model redraws the part where a defect remains. The basic method is recommended because it takes less time and a smaller download. Automatic post-processing redraws a part whenever a defect remains, so the recommendation follows the use of resources. For a request that generates or edits with Graphic, mark the optimized resolution of Precise "(recommended)". In images drawn by Graphic, Precise redrew the defect more accurately than the basic method. Split Precise and Graphic into one choice per resolution and mark the optimized resolution "recommended for Precise" and "recommended for Graphic". Calculate the size, the estimated time, and the memory fit of each resolution with `probe.py --estimate --task region --ratio 1:1`, and add `--custom-resolution 768 --custom-preset flux2-klein-4b` (`--custom-preset moss-image` for Graphic) for a size the user names. Leave out a resolution that does not fit memory. When the request does not generate with Precise, the redraw runs in the optimized setting (the Precise and Graphic section of references/postprocess.md), so before leaving a resolution out, calculate it again with `--custom "quant=q4" --custom-resolution {size} --custom-preset flux2-klein-4b` added and judge by `fits_memory` in `custom_resolution_estimate`. Graphic runs with its 4-bit quantized files in every request, so judge it by `fits_memory` in the probe.py output. If the request generates with Precise or Graphic, state in the choices of the same preset that the additional download is smaller.
- Text in the image decides who draws the text in the image. The default, off, has the model leave the places of the text empty and the script draw the text with a font. On has the model draw the text, which is then checked against the requested wording and corrected where letters are wrong. The item description, the wording of the choices, and the steps for each answer follow references/text.md.
- Judge the 10-image condition of the model choice question by the target count. The multiplier is answered in the same question, so whether to ask the model question cannot depend on the multiplier answer.
- If automatic resolves to 1x, the answers for candidate selection and spare candidate finishing are not used.
- The upfront workaround avoids the parts where diffusion models often produce defects from the first image, before any defect is seen. It applies to people, animals, objects, buildings, and scene elements alike. The default, off, generates the image as requested first. Once a defect appears, edge trimming and seed changes are applied first, and workarounds start at defect handling stage 2 only if the defect remains. Optimize preserves the subject and scene, and adds only staging that removes, hides, or places defect-prone parts outside the frame. Maximum preserves only the message and where the image will be used, and extends to composition changes, element removal, and subject replacement.
- The regeneration limit multiplier multiplies the regeneration limits of defect handling (references/defects.md). Always call it by this name to keep it apart from the candidate multiplier, and if it is unclear which multiplier the user means, confirm in one line. In the item description, state that the actual number of regenerations is the default limits of the shape defect response (per stage, set by the model in use) and the general defect response (three prompt edits and three seed changes) each multiplied by the multiplier, and that generating more candidates reduces the seed-only regenerations (stage 1 and the seed changes of general defects). The model and the candidate multiplier are answered in the same questions, so the choices state only the multiplier. With automatic, decide the multiplier by the automatic regeneration limit multiplier section of references/defects.md. After the answers arrive, state the maximum numbers of regenerations of both responses and the maximum added time (at 3x for unlimited) in one line before generating, following the definitions in the regeneration limit section of references/defects.md, and proceed without confirmation. If the request already specifies a multiplier or unlimited, omit the item and record that value.

Question format:

- Number only the applicable items from 1 in order, and write choices as a), b), c). Model choice, the generation setting, the generation resolution, text in the image, and the region redrawing method take the last numbers in this order. Skip the items that do not apply and keep the numbers consecutive.
- For a conditional item (face restoration tool, finger and limb redrawing, candidate selection, spare candidate finishing, region redrawing method), state its condition in the first sentence with the actual item numbers.
- Finger and limb redrawing takes two letters, the answer on fingers and limbs followed by the answer on toes (example: 6-b-a). In the "how to answer" line, state the full answer for each available scope with the actual item number. Without an answer on toes, record toes as off.
- Write a numbered list in plain conversation text. Do not use code blocks or tables.
- Put the answer format and an example answer on the first line.
- Fit the examples in the upfront workaround choices to the parts of the request where defects tend to appear. Example: for a bicycle request, name a futuristic e-bike without spokes for optimize and a replacement with a futuristic vehicle without wheels for maximum.
- For photographic or watercolor requests, add a one-line warning to the final upscaling item. Example: "Upscaling removes skin texture and paper grain from photographic and watercolor styles."
- For non-photographic styles such as flat vector, line art, or cel shading, mark "off" as recommended for face restoration scope and add a one-line reason. Example: "In this style, only the restored face becomes photographic and does not match the drawing." GFPGAN, the recommended tool, was trained on real photographs of faces.
- In the description of the face restoration scope item, add one line on how non-frontal faces are handled. Example: "For a person whose face is turned at an angle or to the side, restoration can make the face look unnatural, so I compare it with the original and use the better one." GFPGAN was trained mostly on frontal photographs and aligns faces to a frontal reference.

Example for a request with a person:

> Before generating, I would like to confirm the items below. Please answer with the item number and choice letter. (Example: 1-b, 2-c, 3-a, 4-b, 5-a, 6-a-a, 7-d, 8-b, 9-c, 10-a, 11-a, 12-b, 13-a)
> 1. [Final upscaling] Applied once at the end, after defect fixes and trimming.
>    a) None: trimming and enlargement to the target size leave some blur
>    b) general: suitable for most styles
>    c) flat: for flat vector art only
> 2. [Edge trim] When a defect such as a finger touches or is close to the frame edge, I trim a small strip from that edge before regenerating. The trimmed defect is removed from the frame entirely, so this is the most reliable fix in that case.
>    a) Off: edge defects go through the same handling stages as any other defect
>    b) Same ratio only: trims as much as needed while keeping the aspect ratio, then restores the original size. Applied without confirmation and reported on delivery
>    c) Free ratio allowed: when b does not resolve it, I present preview candidates with other ratios (for example a wider frame) and apply the ratio you select
>    d) Free ratio, automatic: when b does not resolve it, I select the candidate closest to the original framing, apply it, and let you know. The aspect ratio may change
> 3. [Defect post-processing] People's faces, clothing, and accessories may show shape defects.
>    a) Automatic post-processing: defects remaining after seed changes and prompt workarounds are corrected automatically with face restoration and region redrawing (the download size depends on the tools chosen in items 5 and 13)
>    b) Workarounds only: proceeds without installation, using seed changes, prompt workarounds, and composition workarounds. If item 4 is b, only the face restoration tool is installed
>    c) Ask each time: I will ask each time post-processing is needed
> 4. [Face restoration scope] For a person whose face is turned at an angle or to the side, restoration can make the face look unnatural, so I compare it with the original and use the better one.
>    a) Only on defects: applied according to item 3 when a face defect is found
>    b) Always: applies face restoration to every image with a person, regardless of defects. Eyes and teeth become sharper (applies even if item 3 is b)
>    c) Off: face restoration is neither installed nor used. Face defects are handled with seed changes and workarounds, and the clothing and accessory redrawing selected in item 3 remains as chosen
> 5. [Face restoration tool] Only if item 4 is not c, and items 3-b and 4-a are not both chosen. Decides which tool corrects a face. Times are estimates for one face in this environment. If item 4 is b, this time is added for each face in every image with a person.
>    a) GFPGAN (recommended): within a minute. Sharpens blurry pupils and teeth and preserves the original look. A distorted face is corrected only in part. Downloads about 1.2GB on the first run
>    b) SD 1.5 inpainting: within a minute. Draws the face anew to correct distortion, and the look and the skin color may change. Downloads about 2.3GB on the first run
>    c) Precise (FLUX.2 klein 4B), optimized resolution (recommended for Precise): redraws at 448x448, about 9 minutes. Corrects blur and distortion together. The face is drawn anew, so its look and expression may change. Downloads about 5.2GB on the first run
>    d) Precise, default resolution: redraws at 1024x1024, about 45 minutes. Details are sharper when the face is large in the frame. For a small face the difference from c is small
>    e) Precise, custom input: name one side or width x height. Only the pixel count is used, the shape is a square (example: 5-e 768)
>    f) Graphic (MOSS-Image), optimized resolution (recommended for Graphic): redraws at 512x512, about 12 minutes. Corrects blur and distortion together. The face is drawn anew, so its look and expression may change. Downloads about 12.1GB on the first run
>    g) Graphic, default resolution: redraws at 1024x1024, about 55 minutes. Details are sharper when the face is large in the frame. For a small face the difference from f is small
>    h) Graphic, custom input: name one side or width x height. Only the pixel count is used, the shape is a square (example: 5-h 768)
>    i) Combination: name the tools and their order freely (examples: 5-i GFPGAN, then SD 1.5 if it fails; 5-i GFPGAN, then Precise if it fails; 5-i SD 1.5, then GFPGAN on its result)
> 6. [Finger and limb redrawing] Only if item 3 is a or c. Redrawing can change the shape and the pose, and the results vary, so edge trimming, seed changes, and prompt workarounds are always tried first.
>    [How to answer] Enter 6-a-a to leave redrawing off, 6-b-a to use it for fingers and limbs only, 6-a-b to use it for toes only, or 6-b-b to use it for fingers, limbs, and toes.
>    [Fingers and limbs]
>    a) Off (recommended): remaining defects are handled with a composition that places the hands or limbs outside the frame
>    b) On: applied once to a remaining defect, and you see a before and after comparison. Hands are redrawn with the method of item 13, extra or missing limbs together with their hand or foot with the basic method. A hand that holds an object is redrawn only if item 13 is Precise or Graphic
>    [Toes]
>    a) Off (recommended): remaining defects are handled with a composition that places the feet outside the frame
>    b) On: tried once with the method of item 13, and you see a before and after comparison. In the tests of this skill, the success rate of correcting toe defects was extremely low, so select this if you would like to try it anyway
> 7. [Candidate generation] I generate more candidates than the target count at once and select from them. This reduces the wait for regeneration after a defect. Counts and times are for a target of 1 image and are estimates for this runtime environment.
>    a) 1x: 1 image, about 40 seconds
>    b) 2x: 2 images, about 1 minute 20 seconds
>    c) 3x: 3 images, about 2 minutes
>    d) Automatic: 1-3 images, about 40 seconds to 2 minutes. I increase the multiplier only for defect-prone requests such as people, hands, or crowds, and inform you of it before generating
>    e) Custom: enter a whole-number multiplier (example: 7-e 4)
> 8. [Candidate selection] Only if item 7 is not a.
>    a) Agent selection: I select the target count, starting from candidates without defects, and continue through to completion
>    b) User selection: right after generation I present one numbered contact sheet, and finish the candidates you select by number
> 9. [Spare candidate finishing] Only if item 7 is not a, and item 1 is not a or item 4 is b. Determines whether the candidates you do not select (spares) receive final upscaling and always-on face restoration. Defect repairs apply to adopted images only.
>    a) Adopted only: spares are delivered as generated. Any spare can be finished later on request
>    b) All candidates: spares are delivered finished as well. Post-processing time increases with the number of candidates
>    c) Automatic: I choose a or b to suit the task and inform you before generating
> 10. [Upfront workaround] Diffusion models often produce defects in complex parts such as people's faces and fingers, the joints of objects, and building structures. Determines whether the first image already avoids such parts. A stronger workaround reduces defects and increases the departure from your request.
>    a) Off (default): I first generate the image as you requested. If a defect appears, I try trimming and a new seed first, and apply workarounds step by step only if the defect remains
>    b) Optimize: the subject and scene remain as requested, and the first prompt adds staging that removes, hides, or places defect-prone parts outside the frame. For this request, this means staging such as hands lowered at the sides, a shot that places the hands outside the frame, sunglasses, or gloves
>    c) Maximum: only the message you want to convey and where the image will be used are preserved, and defect-prone elements are avoided as much as possible. I may change the framing to a side view or a silhouette or remove elements such as a background crowd, and if needed replace the subject with another object or scene of the same meaning. I ask for confirmation before replacing a subject you specified, and inform you before generating when I change the framing or remove elements
> 11. [Regeneration limit multiplier] Determines the maximum number of regenerations while a defect remains. The actual count is the default limits for shape defects and for other defects (framing, color, count, and the like) each multiplied by this multiplier, and generating more candidates reduces the regenerations with the same prompt and a new seed by as much. When the limit is reached, I present the best result and ask how to proceed.
>    a) 1x (default)
>    b) 2x
>    c) 3x
>    d) Automatic: I choose between 1x and 3x based on how often the subject breaks, where the image will be used, the generation speed of this runtime environment, and the working time, and tell you before generating
>    e) Custom: enter a whole-number multiplier (example: 11-e 5)
>    f) Unlimited (not recommended): if a defect remains after 3x, I keep generating with the best result's prompt and a new seed without asking. I report progress in one line each time the attempts reach the default limit count. If you chose an answer that needs your confirmation, such as ask each time for defect post-processing, free ratio previews for edge trim, on for finger and limb redrawing, or user selection for candidates, I still wait for your answer at those questions
> 13. [Region redrawing method] Only if item 3 is a or c. Decides which model redraws a defect that remains in one part other than the face, such as a broken glasses rim or a missing strap. It also applies to the hands and toes you turn on in item 6. Times are estimates for this environment.
>    a) SD 1.5 inpainting, the basic method (recommended): within a minute per part. In complex shapes the defect may remain. Downloads about 2.3GB on the first run, only once if item 5 is SD 1.5 as well
>    b) Precise (FLUX.2 klein 4B), optimized resolution (recommended for Precise): redraws at 448x448, about 9 minutes per part. Renders fingers and complex shapes more accurately. Downloads about 5.2GB on the first run, only once if item 5 is Precise as well
>    c) Precise, default resolution: redraws at 1024x1024, about 45 minutes per part. Details are sharper when the part is large in a large photo. For a small part the difference from b is small
>    d) Precise, custom input: name one side or width x height. Only the pixel count is used, the shape is a square (example: 13-d 768)
>    e) Graphic (MOSS-Image), optimized resolution (recommended for Graphic): redraws at 512x512, about 12 minutes per part. Redraws as a sentence instructs and suits a part where text in the image is written again. Downloads about 12.1GB on the first run, only once if item 5 is Graphic as well
>    f) Graphic, default resolution: redraws at 1024x1024, about 55 minutes per part. Details are sharper when the part is large in a large photo. For a small part the difference from e is small
>    g) Graphic, custom input: name one side or width x height. Only the pixel count is used, the shape is a square (example: 13-g 768)

The example of item 12, the generation setting, and the example of the model choice item when a model choice condition applies are in the generation setting question section of references/models.md. The example of the generation resolution item is in the generation resolution section of the same file. The example of the text in the image item is in references/text.md. The times in the example illustrate the format only. Use probe.py's estimates in actual questions.

### Reading before recording

If the candidate generation answer is not 1x (automatic included), read references/candidates.md right after the answers arrive and before recording them with preflight.py. It covers the automatic decisions on the candidate multiplier and spare candidate finishing, the candidate pool, candidate adoption, the scope in candidate mode, and spare deletion. With 1x, proceed without it.

If the upfront workaround answer is optimize or maximum, or the regeneration limit multiplier answer is automatic, read references/defects.md right after the answers arrive and before recording them with preflight.py. Its upfront workaround section specifies what each answer preserves and which workarounds it uses. The confirmation procedure for a subject replacement under maximum is also in that section. A subject replacement can change `--subject` and the automatic decisions on both multipliers, so complete the confirmation before recording. The criteria for the automatic regeneration limit multiplier are in its own section. If neither condition applies, read only the regeneration limit section before the pre-generation notice, because the regeneration counts and the maximum added time in the notice follow its definitions. Read the whole file after generation, before the check.

### Recording answers

After the user answers, write preflight.json to the output folder with preflight.py. The generation scripts stop with exit code 2 when this file is missing, and preflight.py stops with exit code 2 and lists missing items when a required answer is absent. Do not record values filled in without asking.

```
# A person appears, answer "1-b, 2-c, 3-a, 4-b, 5-a, 6-a-a, 7-d, 8-b, 9-c, 10-b, 11-d, 12-b, 13-a", automatic judgment chose 3x candidates, all candidates, and a 3x regeneration limit, the user specified the Standard model so the model choice and the generation resolution were not asked
PY scripts/preflight.py --out ./outputs --subject person --display available --enhance general --trim free --postfix auto --face-scope always --face-tool gfpgan --finger-inpaint off --toe-inpaint off --region-method basic --candidates auto --candidates-resolved 3 --candidates-reason "full body framing with hands visible" --candidate-pick user --spare-finish auto --spare-finish-resolved all --spare-finish-reason "user selection with always-on face restoration" --upfront-workaround optimize --regen-scale auto --regen-scale-resolved 3 --regen-scale-reason "full body framing with hands visible, about 35 seconds per image" --gen-setting default --resolution optimized --user-reply "1-b, 2-c, 3-a, 4-b, 5-a, 6-a-a, 7-d, 8-b, 9-c, 10-b, 11-d, 12-b, 13-a"

# Flat vector request with objects only, with a model choice (Flat, Standard, Precise, High quality, Graphic), answer "1-b, 2-b, 3-a, 6-a, 7-a, 8-a, 9-b, 10-b" that selects Flat
PY scripts/preflight.py --out ./outputs --subject other --display available --enhance general --trim same --candidates 1 --upfront-workaround off --regen-scale 1 --preset tiny-sd --gen-setting default --resolution default --user-reply "1-b, 2-b, 3-a, 6-a, 7-a, 8-a, 9-b, 10-b"
```

- `--subject` is `person` when a person appears, `precise-object` when a precise object appears without a person, and `other` otherwise.
- `--display` is the result of the display path judgment in the delivery section: `available` with a display path, `none` without one. With `none`, `--trim free`, `--finger-inpaint on`, `--toe-inpaint on`, and `--candidate-pick user` are refused with exit code 2.
- `--preset` is the preset that generates the image. Record it also when the model choice was not asked because the user specified a model or stated that speed or quality comes first. Region redrawing reads this record to judge whether Precise generated the image and sets its generation setting accordingly (the Precise and Graphic section of references/postprocess.md). It may be omitted when Standard generates a request without an input image. A request with an input image follows the recording answers section of references/image-input.md.
- `--enhance` is `none` for none, and the other values match the choice names. `--trim` is `off` for off, `same` for same ratio only, `free` for free ratio allowed, and `free-auto` for free ratio, automatic. `--postfix` is `auto` for automatic post-processing, `bypass` for workarounds only, and `ask` for ask each time. `--face-scope` is `defect` for only on defects, `always` for always, and `off` for off.
- `--candidates` is a whole-number multiplier or `auto`. With `auto`, enter the decided multiplier (a whole number of 1 or more) in `--candidates-resolved` and a one-line reason in `--candidates-reason`.
- `--candidate-pick` is `auto` for agent selection and `user` for user selection.
- `--spare-finish` is `adopted` for adopted only, `all` for all candidates, and `auto` for automatic. With `auto`, enter the decided value in `--spare-finish-resolved` and a one-line reason in `--spare-finish-reason`.
- `--upfront-workaround` is `off` for off, `optimize` for optimize, and `max` for maximum.
- `--regen-scale` is the regeneration limit multiplier: `1` to `3` for 1x to 3x, the entered whole number for custom, `auto` for automatic, and `unlimited` for unlimited. With `auto`, enter the decided multiplier (a whole number of 1 or more) in `--regen-scale-resolved` and a one-line reason in `--regen-scale-reason`.
- Candidate selection and spare candidate finishing are needed only when the multiplier in force is 2 or more. Unused items are recorded as null. Later steps use the values recorded in `candidates_resolved`, `spare_finish_resolved`, and `regen_scale_resolved`.
- `--gen-setting` is `optimized` for the optimized setting, `default` for the default setting, and `custom` for custom input. Custom input records only the values the user named, as in `--gen-custom "steps=8"`. The generation scripts set the step count, guidance, loading precision, quantized files, and memory mapping from this record and stop with exit code 2 when the record has none. `--resolution` uses the same three values, and custom input records the size the user named, as in `--resolution-custom 768` or `--resolution-custom 1024x576`.
- `--finger-inpaint` is the answer on fingers and limbs, and `--toe-inpaint` is the answer on toes. Both take `off` for off and `on` for on.
- `--face-tool` is `gfpgan` for GFPGAN, `sd15` for SD 1.5 inpainting, `precise` for Precise, and `graphic` for Graphic. Record a combination by joining the tools in order: a comma before a tool to use when the tool before it fails, and a plus before a tool applied to the result before it. For example, "GFPGAN, then SD 1.5 if it fails" is `gfpgan,sd15`, and "SD 1.5, then GFPGAN on its result" is `sd15+gfpgan`. Follow any other condition the user names as it stands in `--user-reply`. If the answer holds Precise or Graphic, record `--face-resolution` as `optimized` for the optimized resolution, `default` for the default resolution, or `custom` for custom input. Record a custom size with it, for example `--face-resolution-custom 768`.
- `--region-method` is `basic` for the basic method, `precise` for Precise, and `graphic` for Graphic. With Precise or Graphic, record `--region-resolution` as `optimized` for the optimized resolution, `default` for the default resolution, or `custom` for custom input. Record a custom size with it, for example `--region-resolution-custom 768`.
- For a request where the text in the image item was asked, add `--visible-text` and record the answer in `--text-render`: `off` for off and `on` for on. `--visible-text` goes only with a record whose `--preset` is Graphic, High quality, or Precise.
- `--user-reply` contains the user's answer verbatim.
- Later images in the same conversation reuse the record in the same output folder. If the user changes a choice or the presence of a person changes, rerun preflight.py.
- If the style newly changes to photographic or watercolor, ask only the final upscaling item again. If the style switches between photographic and non-photographic, ask only the face restoration scope item again. If face restoration comes into use with the new answer, ask the face restoration tool item with it.
- If the style newly changes to flat vector, check whether the recorded model and generation setting meet the flat vector criteria of the presets section. If they do not (Light, Standard in the optimized setting, and the like), ask the model choice or generation setting item again as well.

## Prompt

- Write prompts in English. Korean and other non-English prompts are interpreted as a list of nouns, and style and place instructions are barely reflected.
- Place the subject and style keywords first. Put framing words such as full-body or upper-body at the front together with the subject noun. Do not lengthen the prompt with lists of modifiers. When a person's face must be in frame, include a face description as specified in the What a prompt can control section of references/composition.md.
- Name the style by its technique. Keywords such as `watercolor illustration`, `flat vector illustration`, `digital painting`, and `photorealistic` are reflected better than abstract phrases such as `minimal editorial style`.
- Name the color family, for example `muted blue and beige palette`.
- Proper nouns, technical terms, and words that are not widely used may not be recognized by the model. Diffusion models associate a word with a shape only when it appeared frequently in the captions of their training images. The criterion is whether the word would commonly appear in an everyday English photo caption.
- Replace such a word with a similar common object, or describe its appearance through its components. Replace it when the exact appearance is not essential to the request, and describe it when its particular appearance is essential. Examples: a little-known car model name becomes `a small white electric car`, and the name of a piece of armor from a game becomes `golden plate armor`.
- List only the 2 or 3 shapes, materials, or colors needed to recognize it, and keep them simple. More decorative detail makes the shape more likely to break down. A long description exceeds the 77-token limit of the SD 1.5 family presets and increases missing elements.
- Write text in the image by the answer on text in the image. With on, write the wording to show inside double quotes, in the language and spelling of the request. With off, or when the item was not asked, do not request text inside the image. The way to write it is in references/text.md.
- Single quotes (') conflict with command-line quoting, so use them only where the wording to show in the image holds one. Escape the double quotes around the wording and a single quote inside it by the rules of the shell that runs the command.
- Standard, Light, and Flat belong to the SD 1.5 family. They respond well to short keyword-style English and reflect long natural sentences poorly. Their text window is 77 tokens, and anything beyond it is ignored without an error. The 75 tokens remaining after the start and end markers are about 50 English words. If generate.py prints a warning with the ignored text, shorten the prompt and run again.
- Precise, High quality, and Graphic accept natural sentences as they are and have no 77-token limit. They do not use a negative prompt.
- Fix the seed to reproduce a result. Change it for variety.
- With the upfront workaround off, do not include workaround instructions (hats, sunglasses, gloves) in the first prompt. Use them only after defect handling reaches stage 2. Accessories the user requested from the start are part of the original intent, so include them.
- With the upfront workaround at optimize or maximum, include workaround staging in the first prompt as specified in the upfront workaround section of references/defects.md.

## Generate

```
# Icon, default preset
PY scripts/generate.py --prompt "a brass compass on a desk, watercolor illustration, plain background" --out ./outputs --name compass

# Scene banner 1024x576, keep the top of an upright subject
PY scripts/generate.py --prompt "a lighthouse on a rocky coast at sunrise, muted blue palette, watercolor illustration" --out ./outputs --name banner --width 1024 --height 576 --anchor-y 0.0

# Four images of one prompt, the model loads once and the seed increases by 1
PY scripts/generate.py --prompt "a stone staircase, digital painting, soft light, plain background" --out ./outputs --count 4

# Flat preset
PY scripts/generate.py --preset tiny-sd --prompt "flat vector illustration of a single lighthouse, muted blue palette, plain background" --out ./outputs --name lighthouse_flat
```

- Standard, Light, and Flat generate square images. Their training images are square, so rectangular generation repeats or stretches the subject. The exception is a custom portrait size of Standard (the generation resolution section of references/models.md). Other ratios are obtained by cropping after generation. Precise, High quality, and Graphic generate directly at the target ratio given with `--ratio` of generate_sdcpp.py.
- `--width` and `--height` must be given together. `--anchor-x` and `--anchor-y` set the crop anchor: 0.0 is left or top, 0.5 is the center, 1.0 is right or bottom. For upright subjects such as people, towers, and lighthouses, keep the top with `--anchor-y 0.0`. For sky and horizon scenes, place the horizon in the lower third.
- If final upscaling is chosen, outputs are saved at working size with only the target ratio (a 1024x576 target from a 512px square becomes 512x288). finalize.py produces the target size at the end.
- If final upscaling is off, generate.py enlarges outputs to the target size at this step. Plain enlargement adds pixels without adding detail. Outputs with a side below 512px are enlarged to 512px. generate_sdcpp.py saves the result at the generation size, so if there is a target size, crop the result to the target ratio with Pillow in the skill's virtual environment and then resize it to the target size.
- Generate several images with `--count`. Each additional call of the script adds model loading time.
- If a file exists at the same path, generate.py saves the new file with a number appended. Use `--overwrite` only when overwriting is intended.
- stdout prints one JSON line per image with the path, prompt, seed, preset, device, precision, generation resolution and generation size, size, and seconds.
- Open any result cropped to another ratio and check that the subject is not cut off. If it is, run again with the same seed and only the anchor changed. If no anchor fits the whole subject, add a framing that suits the target ratio (distant placement, upper body) to the prompt and regenerate.
- Run the precise, high-quality, and graphic presets with generate_sdcpp.py following the engine preset section of references/models.md. The command of the graphic preset with a layout draft is in references/text.md. generate_sdcpp.py overwrites a file at the same path, so give every regeneration a new file name. The best result is chosen by comparing every attempt, including earlier ones.
- When the multiplier in force is 2 or more, generate the candidates as described in the candidate pool section of references/candidates.md.

## Check

generate.py checks each file right after saving: size over 10KB, magic bytes (JPEG `FFD8FF`, PNG `89504E47`), and pixel size. On exit code 7, regenerate before the visual check.

### Reading before the check

Once generation ends, read references/defects.md before the check and before always-on face restoration. It contains the defect criteria and the scope of the fixes that the trim-first check and the candidate adoption order rely on. Reading it only after a defect is found means checking without those criteria.

When defect post-processing is automatic post-processing or ask each time, or the face restoration scope is always, read references/postprocess.md as well. It specifies which defects post-processing can and cannot fix. With any other answers, no post-processing tool is used. If what you read is still in the conversation, do not read it again.

### Visual check

Once the machine check passes, open the file and inspect it.

- Does the subject the user specified appear as specified?
- Are the prompt's style and color reflected?
- Is the shape still recognizable at the size it will be used?
- Does an unrequested person occupy the center of the frame?
- Is there a count defect (more objects than intended, the same subject twice, and the like)?
- Does the body count of people and animals match the standard count (5 fingers on each hand, 5 toes on each foot, 2 arms, and 2 legs for a person, 4 legs for a four-legged animal, and the like)?
- Does a person's face show a face defect (eyes of different sizes, features out of place or unevenly spaced, a face smeared as a whole, a missing eye, nose, or mouth, and the like)?
- Do people and animals show any other anatomical defect (distorted animal facial features, the shape of hands and feet, body distortion, and the like)?
- Do clothing, accessories, objects, and buildings show a connection or structure defect (broken glasses frames, missing straps, tangled spokes, a distorted complex machine, a building with a distorted form such as a roof floating without pillars, and the like)?
- Is there an unclothed figure or a sexual depiction that falls under the protection of minors section?
- Does each defect touch or come close to one of the four edges?
- In a request that needs text in the image, does every text match the requested wording letter by letter (the text check of references/text.md)?
- For a substituted diagram request, or a framing or subject changed under the maximum upfront workaround, does the picture carry the original message?
- Even outside this list, is there any area that looks like a typical diffusion model defect or looks visually unnatural, or any staging the user asked for that was not reflected?
- If the subject looks squashed horizontally or vertically, regenerate by the ratio rules of the generation section.

The items in parentheses are examples. A shape problem is a shape that differs from the real appearance or from the requested style and that nothing visible in the frame explains. Visible causes are occlusion (something visibly covering the front of the part), the frame edge, the angle of the face and the pose, and omissions and exaggerations the style intends. Darkness, blur, out-of-focus areas, and the like that were not meant to hide that part do not count as occlusion. Treat any other shape problem as a defect by the same standard. If uncertain, treat it as a defect. If final upscaling is chosen, run these checks on the working-size output. After final upscaling, apply these checks again to the 4x result as described in the post-upscaling recheck section of references/defects.md.

For fragile subjects, inspect the full frame first, then enlarge the parts where defects tend to appear (faces, hands and feet, joints between parts, and the like) and inspect them again. A part drawn small rarely shows its defects in the full frame.

- Create the enlarged view by giving grid_measure.py a region. Enlarge each defect-prone part separately, with a region that the part nearly fills. An approximate region is sufficient. A region that contains several parts has a low zoom, so small defects such as fingers appear as small as in the full frame. grid_measure.py overwrites a file at the same path, so give enlarged views file names that differ from those of the outputs and the restored images.
- Count arms and legs in the full frame. Count fingers and toes one by one on the enlarged view, for each hand and foot. Hands touching or pressed against the floor, the waist, the back, a thigh, clothing, hair, and the like are easy to miss, because the finger edges blend into the surface they touch. Fingers and toes are hard to judge, so when hands or feet are exposed, the ideal result shows all five clearly and correctly.
- On the enlarged view of a face, check that the eyes, nose, and mouth are all there. Compare their position, spacing, size, and left-right balance with the placement criteria in defects.md.
- Follow the outline of large parts such as the belly, waist, thighs, and chest in the full frame. A part whose outline breaks off, melts into clothing, the background, or another body part, or twists in a way the pose does not explain is body distortion.
- If you find a defect, use the enlarged grid for the trim and region-redrawing coordinates as well.
- Do not enlarge an image you have already decided not to adopt.

Record the check result in one line per image. Write the parts you inspected and what you observed, and for items without a defect, write the basis for that judgment. Write the body count as the number you counted for each part. For a face, write the angle of the face, whether the eyes, nose, and mouth are there, and how they compare with the placement criteria. For fragile subjects, list the enlarged files in an enlarged item at the start of the record. If the record of an image to adopt has no such item, the check is not finished, so enlarge first. In candidate mode, the adoption ranking and the defects reported in user selection are based on this record.

- Example: `reader-01: enlarged (reader-01_zoom_face.png, reader-01_zoom_hand_l.png, reader-01_zoom_hand_r.png), body count wrong (right hand 6 fingers, touching the bottom edge), no face defect (three-quarter view, all features there, far eye narrower by the angle, both eyes level, nose and mouth on the turned center line), no anatomical defect (elbows and knees bend naturally), no count defect, no connection defect (glasses frame intact)`
- Example: `reader-02: enlarged (reader-02_zoom_face.png, reader-02_zoom_hand_l.png, reader-02_zoom_hand_r.png), body count right (2 arms, 2 legs, left hand 5 fingers, right hand 3 fingers plus 2 behind the newspaper, toes covered by shoes), no face defect (profile, far eye hidden by the head, visible eye, nose, and mouth in natural order and spacing), no anatomical defect (hands holding the newspaper look natural), no count defect, connection defect (left glasses frame broken, far from the edges)`
- Omit items that do not apply (such as body count, face, and anatomical defects in an image with objects only).

When the multiplier in force is 2 or more, adopt the target count as described in the candidate adoption section of references/candidates.md. Apply the answers to the existing items as described in the scope in candidate mode section of the same file.

## Defect handling

If you find a defect, follow the order in references/defects.md. The overall order is as follows:

1. Trim-first check: if the defect touches or is close to an edge and nothing else requires a new image, trim the edge before regenerating whenever the trim answer is same ratio only, free ratio allowed, or free ratio automatic.
2. General defects: correct style, color, count, background, and framing problems with prompt edits and seed changes.
3. Fragile subjects (people, animals, precise objects, background crowds): go through stage 1 seed change, stage 2 prompt workaround, stage 3 post-processing, stage 4 composition workaround.
4. If the limit scaled by the regeneration limit multiplier is reached, present the best result with the defect marked and ask how to proceed. With unlimited, switch to the repeat phase without asking. The definition of the best result, the multiplier calculation, and unlimited operation are in the regeneration limit section of references/defects.md.

Stages 2 and 4 choose from workarounds the upfront workaround did not use. The detailed rules are in the upfront workaround section of references/defects.md.

When the multiplier in force is 2 or more, subtract the number of pool swaps from the stage 1 limit for fragile subjects. Once the pool is exhausted, regenerate only as many times as stage 1 has left, then proceed to stage 2. For general defects, subtract the number of pool swaps from the seed change limit. The detailed rules and the regeneration limits are in references/defects.md.

Choosing, tuning, installing, and cleaning up the post-processing tools (face restoration, region redrawing, finger and limb redrawing) is covered in references/postprocess.md.

## Final upscaling

Final upscaling enlarges 4x with super-resolution and then scales down to the target size. Trimming, non-square formats, and target sizes larger than the generation size require enlargement. Plain enlargement blurs the image, so this step replaces every enlargement.

| Choice | Suitable for | Side effect |
|---|---|---|
| None | Requests where texture matters most | The original blur remains |
| general | Most styles, including people | Removes skin texture and paper grain in photographic and watercolor styles |
| flat | Flat vector backgrounds | Waxy skin, exaggerated nostril edges, and clumped hair on people |

- Apply it once, to the adopted image, after all defect fixes and trimming. Applying it right after generation means enlarging again after a trim or running it twice, and the waxy look accumulates. Face restoration and region redrawing are tuned for the pre-upscaling size too. The exception is 4x result restoration in references/postprocess.md. Discarded attempts do not receive it, so the extra time covers one adopted image. If the post-upscaling recheck leads to a fix of the adopted image, run it once more with the fixed adopted image as the input.
- In candidate mode, follow the spare candidate finishing value in force. With all candidates, each spare also receives it once, so the extra time increases with the number of candidates. Spares receive no defect repairs, so apply it in the output folder right after adoption.
- Texture loss is inherent to the post-processing, so no prompt or seed can restore it.
- Super-resolution does not repair facial features. Face defects go through defect handling.
- On first use it downloads weights of a few MB from GitHub and checks their SHA-256. No additional installation is needed.
- Keep the target within 4x of the input. Any excess is handled as plain enlargement.
- It runs as a separate command after generation has exited, so memory use does not overlap.

```
PY scripts/finalize.py ./outputs/banner_trim.png ./outputs/banner_final.png --size 1024x576 --x4-out ./outputs/banner_x4.png
```

- Without `--size` the result is 768x768, and an input that is not square is cropped to a square. For an input that is not square, give a size with the same ratio (example: 768x1024 for 3:4). The mode follows the answer in preflight.json.
- If trimming changed the ratio, pass the `target=WxH` printed by edge_trim.py to `--size` unchanged. Passing the original target crops back to the original ratio and cuts off the parts you preserved.
- `--x4-out` saves the 4x result before the downscale for the post-upscaling recheck. The recheck covers adopted images, so pass it for adopted images only.
- `--x4-in` skips super-resolution and downscales the given 4x result to the target size. Use it only when face restoration was applied to the 4x result of the input image. It cannot be combined with `--x4-out`.
- Right after the run and before delivery, inspect the 4x result as described in the post-upscaling recheck section of references/defects.md.

## Delivery

- Name files in lowercase English with underscores that describe the content, for example `lighthouse_flat_vector.png`.
- If the environment has a way to present files, use it. Otherwise give the absolute path.
- Record the reproduction details: prompt, seed, preset, generation setting, device, generation resolution and generation size, size, and the final upscaling choice. The same seed gives a different image at another generation size.
- If the upfront workaround was used, add the choice to the reproduction details, and report the workaround staging you added and the elements that differ from the original request.
- In candidate mode, present the candidates folder path and the contact sheet along with the adopted images. Add each candidate's seed, the multiplier in force, and the spare candidate finishing choice to the reproduction details. For a multiplier or spare candidate finishing choice decided automatically, include the reason.
- For trimmed results, report the trim, the body part the cut line crosses, and the cut ratio (for free ratio, the adopted ratio and the remaining area).
- If the prompt replaced or described a word the model may not recognize, report the original word with the expression used.
- For a request that needs text in the image, deliver the picture without text, the layout draft, and the replaced wording along with the finished image, as the delivery section of references/text.md specifies.
- For JPEG, generate with `--format jpg` or convert the PNG.
- When the multiplier in force is 2 or more, spare deletion follows the spare deletion section of references/candidates.md.

### Display path judgment

Every point that presents images to the user follows this judgment. Make it once, at the pre-generation question stage. Check the tools available to you and where you run, and select one of the three below.

| Display path | Criterion | `--display` |
|---|---|---|
| File presentation tool | The runtime environment has a tool that shows files on the user's screen | `available` |
| Shared file system | The agent runs on the user's computer, so the user can open an absolute path you give | `available` |
| No display path | As in a remote runtime environment without a presentation tool, the user cannot open an absolute path you give | `none` |

Without a display path, handle each point as below.

| Point that shows images | Without a display path |
|---|---|
| User selection in candidate selection | Do not ask the item. Proceed with agent selection |
| Free ratio allowed in edge trim | Remove the choice |
| On in finger and limb redrawing | Remove the choice, because it needs a before and after comparison |
| Before and after comparison of face restoration in non-photographic styles | Select the version that suits the style yourself and give a one-line reason on delivery |
| Regeneration limit reached | Describe the defect location in words and ask how to proceed |

- After removing a choice, relabel the remaining choices from a) in order. Ask the finger and limb redrawing item and record the answer even when only off remains.

## Resources and cache

- Check disk and memory again right before each download and each run. The models, face restoration, region redrawing, and final upscaling each download weights, so free space keeps changing within one conversation.
- Run generation, face restoration, region redrawing, and final upscaling as separate processes, one at a time. Confirm the previous process has exited before starting the next. Running two at once can exhaust memory and cause termination.
- If a process is terminated for lack of memory, clean up leftover processes and retry once. If memory is still insufficient, find out why a run that was judged to fit was terminated, and offer alternatives that suit the situation, such as a fix for the accurately identified cause, a smaller resolution, or a lighter setting or preset.
- The skill deletes only files inside its cache folder. It does not modify files outside it or the model caches of other programs. The exceptions are this skill's models in the shared model folder that the user permitted to delete, and candidate mode spare files that the user asked to delete (the spare deletion section of references/candidates.md).
- Other tools may use the models in the shared model folder as well, so name the target and delete it only after the user permits it, even when disk space runs low. `shared_model_cache` of `cache.py list` tells whether the shared model folder is in use.
- Delete the downloaded caches only when disk space runs low or the user asks for it. If disk space runs low, delete post-processing weights that are no longer needed first, then presets this task does not use. Keep files you will use again in the same conversation, because downloading them again takes time.
- Record what you deleted and the free space afterwards.
- In environments that wipe files when the session ends, set up the virtual environment and models again in the next session.

```
PY scripts/cache.py list
PY scripts/cache.py delete sdxs
PY scripts/cache.py delete all    # the whole cache except the virtual environment and the shared model folder
```

## Failures

| Symptom | Cause | Action |
|---|---|---|
| Exit code 2, no preflight.json | Pre-generation questions were skipped | Ask the items and record them with preflight.py |
| Exit code 2, argument error | Missing argument or value out of range | Correct the argument as the message indicates. For BOX_TOO_LARGE, split the box |
| Exit code 3 | Weight or engine download failed | Run again. If it fails repeatedly, explain the reason and offer possible alternatives, such as proceeding without that feature or preset |
| Exit code 4 | Missing dependency | Return to setup or the post-processing install |
| Exit code 5 | Saving the result file failed (no write permission, insufficient disk space) | Check write permission and free disk space at the save path, then run again |
| Exit code 6 | Not enough memory or disk | If the message names GPU memory, add `--device cpu` to the same command to generate on the CPU, and give the updated time estimate. For disk, delete caches with cache.py in the order of the resources and cache section and retry. For memory, follow the steps in the model lock section. If the 8-bit files lack memory, include the optimized setting among the choices, and if a large generation resolution lacks memory, include the optimized resolution |
| Exit code 7 | Output check failed | Regenerate with another seed. If the message suggests `--device cpu` or GPU acceleration is in use, first generate with the same seed and `--device cpu` |
| Exit code 8 | Weight hash mismatch, the damaged file was deleted | Run again to download a fresh copy. If it fails repeatedly, explain the reason and offer possible alternatives, such as proceeding without that feature |
| Exit code 9 | The operating system does not support the precise, high-quality, and graphic presets, or the engine cannot start | If the message names a missing component, tell the user how to install it. If that does not solve it, offer other presets |
| Style ignored | Non-English prompt or abstract style words | Rewrite in English and place a technique name first |
| Smeared shapes | Preset settings were changed | Restore the steps, guidance, and scheduler fixed in the script for the generation setting |
| Counts or states ignored | A limit of diffusion models | Remove those instructions and add the content in an editing tool |
| Text in the image is wrong or smeared | A limit of text drawn by a model | Check it against the requested wording as references/text.md specifies and draw every text again with text_overlay.py |
| The object the user specified is missing | A named subject was classified as a message request | Reclassify it as a named subject and regenerate with that object |
| The object the user specified appears as something else | The model does not recognize the name (proper noun, technical term, rare word) | Replace it with a similar common object or describe its components, as the prompt section specifies |
| `KeyError: '__version__'` while installing gfpgan | basicsr's setup.py fails on newer Python (seen on Python 3.13 with basicsr 1.4.2) | Follow the workaround in the install section of references/postprocess.md |
| functional_tensor error when importing gfpgan | basicsr imports a module torchvision removed | Run `PY scripts/patch_basicsr.py` and try again |
| `weights_only` error during face restoration | Recent PyTorch refuses legacy-format weights by default | Run `PY scripts/patch_torch_load.py` and try again |
