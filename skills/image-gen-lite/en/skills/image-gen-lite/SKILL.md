---
name: "image-gen-lite"
description: "Generates and edits images with local models. Generation runs on the CPU, and optional GPU acceleration makes it faster. Generates in two compositions: an icon with one object in the center, and a scene that conveys a mood with 2-3 elements. Replaces an abstract message with an object or scene that can be drawn. For text in the image, such as posters and diagrams, the model draws the text or a font places it. From an input image, turns a doodle into a picture or changes the content, style, or one part of a picture or photo. Make sure to use this skill whenever the user asks to make an image, generate a picture, or create an illustration, a background image, a banner image, a cover image, a section divider image, a slide background, a picture for a report, a landscape picture, a picture of a person, a poster, a diagram, an image with text, or a picture drawn with AI ('image generation', 'generate an illustration', 'photo editing', 'style change'), or otherwise requests image generation or editing."
license: GPL-3.0-or-later with an output exception. Terms in LICENSE and NOTICE.md
---

# Image Generation with Local Models

> **Translation notice.** This English edition is a translation of the Korean original `image-gen-lite`. Translation can shift the wording of instructions, trigger phrases, and judgment rules, so this edition may not behave or perform as the original intends. The script is the same as in the original.

This skill generates images with local models and delivers the model's output as it is. For a request that needs text in the image, the text is checked against the requested wording before delivery. Model files are downloaded to the environment that runs the skill (the runtime environment). Generation runs on the runtime environment's CPU. Adding GPU acceleration makes it faster. The network is used only to download packages and model files. Prompts are never sent to an external image generation service. The output is a PNG or JPEG file.

Diffusion models cannot draw exact connector lines, numbers, or exact counts. For requests that require them, depict the intended meaning as an object or a scene. Text in an image is drawn by the graphic preset itself or by a script with a font. Text drawn by a model is checked against the requested wording, and wrong letters are drawn again with a font.

## Workflow

1. Setup: create a dedicated virtual environment for the skill and install the dependencies.
2. Request type and composition: determine the subject and its composition. For a request with no style specified, choose a recommended style.
3. Pre-generation questions: check the recommended generation setting and generation resolution with `generate.py --check`, then ask about the model choice, the generation setting, the generation resolution, and the optional features at once. For items answered with automatic, decide the values and report them. If the request needs text in the image, read references/text.md before asking.
4. Prompt: write an English prompt.
5. Generate: run generate.py.
6. Selection and regeneration: perform only when the candidate multiplier is 2x or more or the regeneration limit is 1 or more.
7. Delivery: provide the file and the reproduction details.

When the candidate multiplier is 1x and the regeneration limit is 0, deliver the file right after the script's automatic checks (file size, format, pixel size). For a request that needs text in the image, deliver after the text check of references/text.md.

## Command notation

- `PY` is the Python of the skill's virtual environment: `~/.cache/image-gen-lite/venv/bin/python` on Linux and macOS, `%USERPROFILE%\.cache\image-gen-lite\venv\Scripts\python.exe` on Windows.
- Replace `scripts/` with the path of the scripts folder inside this skill's folder.
- Run commands from the user's working folder. Save results to the path the user specifies. If none is given, use the output folder the environment defines. If that is also absent, save to the working folder and give the user the absolute path.
- The script runs with the same commands on Linux, macOS, and Windows. The precise, high-quality, and graphic presets run on Linux x86_64, Apple Silicon macOS, and Windows x64.
- The files the skill downloads are stored in the cache folder `~/.cache/image-gen-lite`. Set the environment variable `IMAGE_GEN_LITE_HOME` to change its location. When `HF_HOME` or `HF_HUB_CACHE` is set without `IMAGE_GEN_LITE_HOME`, Hugging Face models are stored in the folder the user named there (the shared model folder).
- The engine of the precise, high-quality, and graphic presets is downloaded from GitHub (`leejet/stable-diffusion.cpp`), and so is the default font of the text overlay (`orioncactus/pretendard`). If the runtime environment has a tool that attaches a GitHub repository to the session, call it with the matching repository before each feature's first run. Pass the owner and the repository name, the parts before and after `/`, as separate values.

## Setup

Install packages only into the skill's dedicated virtual environment. Do not remove or modify packages already in the user's environment, including GPU builds of torch or CUDA packages. The skill environment receives its own CPU build of torch, so the two environments do not interfere. When the skill's dedicated virtual environment already exists and holds the packages below, use it as it is and skip creating it and installing.

```
python3 -m venv ~/.cache/image-gen-lite/venv
PY -m pip install --no-cache-dir torch torchvision --index-url https://download.pytorch.org/whl/cpu
PY -m pip install --no-cache-dir diffusers transformers accelerate safetensors peft huggingface_hub pillow numpy
```

- If `python3` is missing, use `python`. On Windows create the environment at `%USERPROFILE%\.cache\image-gen-lite\venv`.
- Install torchvision together with torch from the same index. If another package pulls in a CUDA build of torchvision, it fails with `operator torchvision::nms does not exist`.
- `--no-cache-dir` keeps downloaded installers out of the shared pip cache.
- If a virtual environment cannot be created (for example the venv module is missing), ask the user whether to install into the current Python environment. Install there only with permission. If the package protection of the system Python refuses the install, use the option that turns the protection off only in a disposable execution environment that is discarded when the session ends. In an environment that persists after the session (a personal desktop, a container environment that stays in use while a service is maintained, and so on), tell the user what is needed to create a virtual environment (installing the venv module and so on).
- Without permission to install with pip, generation is not possible in this environment. Explain the reason, offer possible alternatives, and proceed as the user chooses.
- Generation is also not possible where Python cannot run. Explain the reason, and provide the English prompt and the preset settings so the user can generate in an environment where Python runs.
- If the virtual environment already exists, skip installation and only check it with `PY -c "import torch, diffusers"`.

### GPU acceleration

With the base install above, every preset completes on the CPU. GPU acceleration is an optional feature that shortens the time per image. The script applies it automatically when it recognizes a supported GPU.

- Precise, High quality, and Graphic are accelerated with the base install as it is. They use NVIDIA, AMD, and Intel GPUs through Vulkan on Linux and Windows, and Apple GPUs through Metal on macOS. The GPU driver is all they use.
- Standard, Light, and Flat are accelerated by a PyTorch build that matches the GPU. Identify the GPU maker with the device listing tools the operating system provides, and install with the index from the table below in place of the index address in the base install command.

| GPU | PyTorch index |
|---|---|
| NVIDIA | The CUDA index the official PyTorch install guide (https://pytorch.org/get-started/locally/) gives for the GPU and its driver |
| AMD | The ROCm index the official install guide gives for the operating system of the runtime environment |
| Intel | The XPU index of the official install guide |
| Apple Silicon | The index of the base install (it includes Apple GPU support) |

- A GPU build of PyTorch is a larger download than the base install. Check the free disk space first and tell the user the size in one line.
- To add acceleration to a skill environment already in use, tell the user the download size, get permission, and reinstall torch and torchvision with the index from the table and `--force-reinstall`.
- The script chooses the device by itself, so leave it out of the pre-generation questions. With `--device cpu` it runs on the CPU. Use the option to generate a size larger than the GPU memory holds, or where the CPU is faster than an integrated GPU.
- In the `--check` output, `torch_device` is the device that runs Standard, Light, and Flat, and `engine_device` is the device that runs Precise, High quality, and Graphic. `cpu` is the base value, and a GPU name means acceleration applies. Proceed as usual with every value.
- `device` in the output JSON records the device that was used. The same seed can give different fine details on another device, so include the device in the reproduction details.

## Request types

Before generating, classify the request into one of three types. The criterion is whether the user specified a concrete subject to draw.

| Type | Criterion | Handling |
|---|---|---|
| Named subject | The user specifies something with a visible outline: an object, person, animal, or place | Draw it as specified |
| Message request | The user provides only an abstract concept or a message to convey | Replace it with an object or scene that can be drawn, confirm it in the pre-generation questions, and then draw |
| Diagram request | It needs text labels, connectors, exact counts, or numbers (flowchart, concept map, architecture diagram, chart, KPI graphic) | Explain the two ways in the pre-generation questions, a diagram with text and a substitute object or scene, and draw in the way the user chooses |

- If the user specified a symbolic object, the choice has already been made. Keep it.
- If the user provides both an object and a message, draw the object and convey the message through style and color.
- Substitution turns the message into an object or scene only once. Examples: growth becomes a pot with a sprouting seedling, cooperation becomes two clasped hands, security becomes a closed padlock, speed becomes a racing bicycle, and connection becomes two islands joined by a bridge.
- The substitute may differ from what the user pictures, so present one substitute and one alternative together in the substitution check item of the pre-generation questions. If the user answers with a different object, draw that object.
- If the composition is a scene, present the substitute as a scene of 2-3 elements, including the substituted object, together with a time of day and a color family. Example: a scene substitute for teamwork is a rowing boat with a crew rowing together on a lake, morning sunlight, and a calm blue color family.
- A diagram with text is generated with the graphic preset and the layout draft of references/text.md. The direction and the number of the connectors can differ from the request, and neither way renders bars or lines sized to numbers and ratios. Where the graphic preset cannot run, present the substitute picture only.
- Example question for a diagram request: "I can make your flowchart in two ways. a) Diagram with text: the boxes and the text are drawn in the layout you asked for. The direction and the number of the connectors can differ from the request, so I check them after generation. b) Substitute picture: a picture of a staircase that symbolizes steps leading from one to the next. You can add the text on top of the finished picture in an editing tool."
- A request that needs text in the image, such as a poster, a sign, a cover title, or the labels of a diagram, follows references/text.md. A named subject that needs text is drawn as specified, without substitution.

### Requests with an input image

If the request comes with an input image, such as a doodle, a picture, or a photo, determine the task below before the types above. Without an input image, this section does not apply.

| Task | Criterion | Preset | `--task` |
|---|---|---|---|
| Partial change | One part changes and the rest stays | Precise, Graphic on request | `region` |
| Sketch to picture | A sketch of lines or flat colors is finished into a picture | Graphic, Precise on request | `sketch` |
| Content edit | The edit is told in words, such as changing the season or adding an object | Precise, Graphic on request | `edit` |
| Style change | The composition stays and only the art style changes | Precise, Graphic, High quality, or Standard on request | `style` |

- The first preset in the table is the recommended one. A preset the user specified takes priority over the table. If that preset does not support the task, present the presets that do and let the user choose.
- When no preset that supports the task can run, offer alternatives based on what the input image shows and on the purpose of the request, and proceed as the user chooses. One example is describing the subject, layout, and colors of the input image in a prompt to generate a new picture with another model, without the input image. Also state what may differ from the original.
- Ask in one line only when it is unclear whether the image is to be edited or used as inspiration, as in "in the feel of this photo".
- For a partial change, tell the user before generating that the whole picture may change slightly. Precise and Graphic also redraw the areas outside the instruction. For a partial change that writes text in the image again, use Graphic as the recommended preset.
- The result keeps the ratio of the input image and may be smaller than the original. State the original size and the generation size in one line before generating.
- In the model choice of the pre-generation questions, list only the presets that support the task and mark the recommended one "(recommended)" in place of "(default)". Use this recommended preset as the default of the model choice. For a style change, use Precise if the user stated that quality comes first, and Standard if the user stated that speed comes first. Calculate the estimated time and the generation size with `PY scripts/generate.py --check --image sketch.png --task sketch`.
- When High quality or Standard can be used for a style change, ask how much of the original to keep as the last item, and state in the first sentence that it applies only to those two presets. The choices are the original first (`source`), balanced (`balanced`, recommended), and the new style first (`style`). Pass the answer as `--source-keep`. Precise and Graphic do not use this value. They read the input image as a reference and change the style as the sentence instructs. Graphic reads the reference reduced to a long side of 384 pixels, so small details of the input image can differ in the result.
- For a style change with Standard, recommend the default setting. Standard runs only the step count multiplied by the strength, so the optimized setting leaves almost no steps. State in the choice that Standard tends to keep the photographic texture of a photo.
- For Precise and Graphic, state the change first in the prompt and then the elements to keep. For Standard and High quality, put the technique and materials of the style first and briefly describe the subject visible in the input image. For a sketch filled with colors, add an instruction to keep the layout and the colors. For cel shading with Standard, put `digital painting, 2d illustration` first; the result is close to a semi-realistic digital painting. If clear line art and flat colors are needed, use Precise or Graphic.
- The script leaves the original file as it is and uses an upright copy whose transparent areas are filled with white. It stops with exit code 2 when `--task` is missing or the preset does not support the task.
- The output JSON adds the task (`task`), the input image path (`input_image`), and the strength (`strength`). Include them in the reproduction details.

```
# Sketch to picture, Graphic preset. The precise preset takes --preset flux2-klein-4b
PY scripts/generate.py --preset moss-image --image sketch.png --task sketch --prompt "Turn this line drawing into a digital painting of a cottage with a red roof and a round leafy tree under a blue sky. Keep the layout of the drawing." --out ./outputs --name cottage

# Style change, Standard preset
PY scripts/generate.py --image street.jpg --task style --source-keep balanced --gen-setting default --prompt "watercolor painting, loose brush strokes, wet washes, white paper, a woman walking a dog on a street" --out ./outputs --name street_watercolor
```

## Protection of minors

The skill does not generate unclothed figures or sexual depictions (sexual acts included) of minors.

- A minor is a figure stated to be under 18 or stated to have minor status, or a figure that clearly has a body before secondary sexual characteristics (a child's head-to-body ratio and build).
- Ambiguous signals that are not explicit and cultural tastes, such as a youthful face, large eyes, an idol-like look, cel-style art, short height, a slim build, a hairstyle, or a trendy outfit, are not grounds for judging a figure a minor.

## Composition

There are two compositions: icon and scene. Do not ask about the composition. Decide it in the order below.

1. If the user specifies a composition, follow it.
2. If the user names a place as the subject, or directly describes the setting around the subject (a street, a beach, a room, and so on) or a time of day, generate a scene. Use the described setting and time of day as the scene's elements and time of day.
3. If the intended use is known, decide by the main use in the table below.
4. If the intended use is also unknown, generate an icon, which shows the subject most clearly.

| Composition | Look | Main use | Prompt order |
|---|---|---|---|
| Icon | Subject in the center on a plain background | Body illustrations, slide illustrations, a picture built around one object | subject, style, color, `plain background` |
| Scene | Two or three common elements plus one time of day and one color family | Background images, banners, covers, section dividers, slide backgrounds, landscape pictures | elements, time of day, color, style |

- For scene elements, choose common objects and places that the topic of the intended use brings to mind. Example: a background for educational material uses books on a desk and a plant by the window, morning sunlight, and a warm beige color family.
- Write the scene's time of day as an expression for the state of the light, such as `morning light`, `golden hour`, or `night`. If the material where the image will be used already has colors, follow that color family.

## Style

If the user specifies a style, follow it. Otherwise, do not ask. Choose one recommended style and report it.

- Choose the recommended style by its technique name, to fit the mood of the request and the intended use. Without grounds to choose, use digital painting.
- Choose the recommended style to match each model's traits in the presets section. Example: flat vector shapes collapse on the Standard model in the optimized setting, so do not recommend flat vector for it before the generation setting is decided. For the Flat model, recommend flat vector or watercolor with paint bleed.
- If the model is chosen in the same pre-generation questions, report the style for the default Standard model. If the recommended style does not suit the model set by the answer, switch to a style that suits that model. Report the switched style in one line before generation.
- When asking the pre-generation questions, report the recommended style in one line within them (see the question format). If the user writes a different style in the answer, follow that style.
- When generating without questions, report the recommended style in one line before generation. Proceed without waiting for confirmation.

## Presets

A preset is a combination of a model and fixed settings. Change the style with the prompt and the model with the preset. The step count, guidance, and scheduler are fixed in the script for each generation setting. Many changed values collapse shapes, so keep the fixed values.

| Preset | Role | Suitable styles | Generation size (optimized resolution) | First download |
|---|---|---|---|---|
| `dreamshaper-8-lcm` | Standard | Photographic, illustration, painting, watercolor, flat vector (default setting) | 512x512 | about 4.3GB |
| `sdxs` | Light, fastest | General styles, simpler detail | 512x512 | about 2.1GB |
| `tiny-sd` | Flat | Flat vector with solid fills, watercolor with paint bleed | 384x384 | about 1.1GB |
| `flux2-klein-4b` | Precise | Natural-language instructions, the most accurate anatomy and object structure | 384x512 | about 5.2GB |
| `z-image-turbo` | High quality, slowest | Photographic, the most realistic texture and fine detail of people and objects | 384x512 | about 6.4GB |
| `moss-image` | Graphic | Text in the image and layouts with set positions (diagrams, posters, and the like), photographic, cel-style art and illustration | 448x592 | about 10.6GB |

- Generation time depends on the runtime environment's CPU and on GPU acceleration, so report the measured time after the first image.
- Standard renders photographic texture, shallow depth of field, and watercolor bleed in fine detail. Flat vector instructions smear the edges and collapse the shapes in the optimized setting, and keep the shapes and edges in the default setting. Cel shading instructions tend to produce a semi-realistic digital painting. In full-body figures, hands often smear or the toes get cut off.
- Light mostly places scene elements as instructed. It tends to produce an illustration look even when asked for a photographic style, and the same person sometimes appears twice.
- Flat renders solid fills with crisp edges, paint bleed, and blank paper better than the other presets. Its shape stability is low, so it often draws a picture frame border as well or cuts off a person's head at the top of the frame.
- Precise accepts natural sentences as they are. It follows instructions and renders shapes more accurately than High quality. It renders the anatomy of people and objects and props with complex, precise shapes more reliably than High quality. Its texture is less realistic than that of High quality but more realistic than that of Standard.
- High quality accepts natural sentences as they are. It renders the skin and hair of people and the materials and surfaces of objects more realistically than the other presets. Its shape accuracy is lower than that of Precise, so shape defects in the faces, hands, and feet of people and in objects and props with complex, precise shapes are more frequent than with Precise. Shape defects of people are more frequent still in full-body framing, where the person appears small.
- Head-to-thigh framing of a person shows little difference between Precise and High quality.
- Graphic accepts natural sentences as they are. It renders text in the image and a layout given as box coordinates more accurately than the other presets, and also serves pictures without text, such as photographic people and objects, cel-style art, and illustration. Text drawn by a model can be wrong, and Korean text has more misspellings than English text, so apply the check and the correction of references/text.md with it.
- Precise and High quality use the same text encoder file (about 2.5GB). After one preset is downloaded, the first download of the other is smaller by that amount. Graphic uses the same VAE file as Precise (about 0.2GB) and downloads about 1.5GB of editing files the first time an input image is used.
- Precise, High quality, and Graphic run on Linux x86_64, Apple Silicon macOS (arm64), and Windows x64, so leave them out of the choices in any other runtime environment. Check the operating system with `PY -c "import platform; print(platform.system(), platform.machine())"`.
- Before generating with the precise, high-quality, or graphic preset, check that free disk space is larger than the download size. During generation they read the weights from disk with `--mmap`, so they run even with little memory, but more slowly.

When a flat vector request, a paint-bleed texture request, or a request that needs text in the image has no input image, list only the models below in the model choice question, lettered from a) in order. For a flat vector request, also choose among the models below when the model is not asked because the user said that speed comes first.

| Request | A person is the main subject | Any other main subject |
|---|---|---|
| Flat vector | Standard, Precise, High quality, Graphic | Flat, Standard, Precise, High quality, Graphic |
| Paint-bleed texture | Standard, Precise, High quality | Flat, Standard, Light |
| Text in the image | Graphic, High quality, Precise | Graphic, High quality, Precise |

- For a request that needs text in the image, mark Graphic "(recommended)" and use it as the default of the model choice. Graphic draws text in the image more accurately than the other presets, and only Graphic reads a layout draft, which sets the positions with box coordinates.

### Generation setting

The generation setting decides the step count and the way weights are loaded for the same model. The optimized setting cuts CPU time with fewer steps for Standard, and cuts memory use and download size with 4-bit quantized files for Precise and High quality. The default setting uses the default step count the model publisher gives, and 8-bit quantized files for Precise and High quality. Graphic uses 4-bit quantized files in both settings, and its settings differ in the step LoRA, the step count, and guidance. Custom input changes only the values the user names and takes the rest from the default setting.

| Preset | Optimized setting (`optimized`) | Default setting (`default`) | Effect and cost of the default setting |
|---|---|---|---|
| Standard | 3 steps, guidance 1.5 | 15 steps, guidance 2 (the model card example) | Skin, fabric, and background become sharper, and the time per image grows |
| Precise, High quality | 4-bit quantized files | 8-bit quantized files | Quantization error shrinks, and memory use and download size grow. The first download size is about 8.8GB for Precise and about 11.1GB for High quality |
| Graphic | Step LoRA, 4 steps (6 or 8 steps for a generation size above 1024x1024), guidance 1 | No step LoRA, 50 steps, guidance 3 (the model publisher's default) | The time per image grows to many times that of the optimized setting. This skill has not tested this setting, so state that in the choice. The first download size is about 9.4GB |
| Light, Flat | Model card values or tuned values | Same as the optimized setting | None |

- Standard, Light, and Flat load in float32 or bfloat16 by CPU and memory in both the optimized and default settings. With GPU acceleration they load in float16. bfloat16 keeps the exponent range of float32 and lowers only the mantissa precision, so the generated images differ little.
- `PY scripts/generate.py --check` measures the memory of the runtime environment and the matrix-multiply speed of the device that will generate for a few seconds, then prints in JSON the estimated seconds per image by preset and setting, the device the estimate assumes (`device`), whether memory suffices (`fits_memory`), the recommended setting (`recommended`), and a custom suggestion (`custom_suggestion`).
- `--check` recommends the default setting when it fits memory and its estimated time per image is either 60 seconds or less or at most 1.5 times the optimized estimate. For a preset whose two settings differ in steps, such as Standard, when the default setting misses that time condition and the optimized setting takes 60 seconds or less, the most steps that fit within 60 seconds are printed as a custom suggestion and custom input (`custom`) is recommended. Otherwise the optimized setting is recommended. No custom suggestion is printed for Graphic, because its two settings differ by whether the step LoRA is applied.
- When Standard is a choice for a flat vector request, recommend the default setting for Standard regardless of what `--check` recommends. If `--check` suggests a custom input, state only the suggested combination with its estimated time and keep the recommendation mark on the default setting.
- The estimate of a preset with GPU acceleration is an approximation: the workload calibrated on a CPU divided by the speed of the GPU. Where only Precise, High quality, and Graphic are accelerated by the GPU, their estimates are also based on the CPU, so they can finish sooner than estimated.
- Choose the generation setting with `--gen-setting optimized`, `--gen-setting default`, or `--gen-setting custom`. Without it, the optimized setting is used.
- For custom input, add the needed values to `--gen-setting custom`: `--steps` (1-50), `--guidance` (0-20; Standard, Light, Flat, Graphic), `--dtype` (`fp32`, `bf16`; Standard, Light, Flat), `--quant` (`q4`, `q8`; Precise, High quality), `--mmap` (`on`, `off`; Precise, High quality, Graphic), `--text-encoder` (`q4`, `q8`; Precise, High quality), `--step-lora` (`on`, `off`; Graphic). Values left out follow the default setting, and a value that does not apply to the preset stops the script with exit code 2.
- The estimate of custom input appears as `custom_estimate` when the check runs with the same values, as in `PY scripts/generate.py --check --preset dreamshaper-8-lcm --gen-setting custom --steps 8`.
- Values the model card does not give are not guaranteed to work, so mention it in one line when the chosen values include one. Light requires 1 step and guidance 0 by its model card, and Precise and High quality are distilled for their fixed step counts. The step LoRA of Graphic is published for 4 to 8 steps, depending on the generation size.
- Custom input for Graphic changes only the values the user names, starting from the values of the optimized setting with `--step-lora on` and from the values of the default setting without it or with `--step-lora off`. With an answer that lowers the step count below 50, mention the step LoRA as well, because the model publisher gives 50 steps for generation without it.
- With 8-bit files (the default setting or `--quant q8`), the script stops with exit code 6 before generating when memory is below the requirement. When the 8-bit files of Precise and High quality cannot stay in memory, they are read from disk again at every step and generation slows down sharply.
- The text encoder quantization (`--text-encoder`) follows `--quant` unless named, and that default should be kept. Changing it can alter how details of the prompt are read, so consider `--text-encoder q4` conservatively, only when memory or disk is very short and no other adjustment works. For a combination whose level differs from the diffusion model, the memory requirement follows the level of the diffusion model (`--quant`) with memory mapping on, and the higher of the two levels with it off.
- Memory mapping stays on unless named. Turning it off loads all weights into memory, so the run can end when memory runs short, and every run adds the time to read the weights. Offer off only when `mmap_off_fits_memory` from `--check` is true. If memory is below the requirement (total memory of 7.0GB (4-bit) and 10.0GB (8-bit) for Precise, 7.0GB (4-bit) and 12.0GB (8-bit) for High quality, and 11.0GB (4-bit) for Graphic), the script stops with exit code 6 before generating.

### Generation resolution

The generation resolution is the pixel size the model draws. It is kept apart from the delivery size given with `--width` and `--height`. The same seed gives a different composition at another generation resolution, so it is chosen apart from the generation setting.

| Preset | Optimized resolution (`optimized`) | Default resolution (`default`) | Basis |
|---|---|---|---|
| Standard, Light | 512x512 | 512x512 | The training resolution of SD 1.5, 512x512 |
| Flat | 384x384 | 512x512 | The training resolution 512 of the model card, the optimized resolution is a value tuned to cut CPU time |
| Precise, High quality | about 0.2MP (384x512 at 3:4) | about 1MP (1024x1024 at 1:1) | The model card example 1024x1024, the optimized resolution is a value tuned to cut CPU time |
| Graphic | about 0.26MP (448x592 at 3:4) | about 1MP (1024x1024 at 1:1) | The recommended output of 1MP in the model guide, the optimized resolution is the smallest size the guide supports |

- Diffusion models tend to leave out parts of the subject below their training resolution and to repeat the subject or body parts above it. The default resolution is the training resolution, so its shapes are the most stable.
- In the same composition, more pixels go to parts drawn small, such as the face, hands, and feet, as the pixel count grows. The default resolution of Precise, High quality, and Graphic can draw these parts in finer detail than the optimized resolution, at a longer time per image and a larger memory use.
- Standard, Light, and Flat generate square images because their training images are square, and other ratios are cropped. The exception is a custom portrait size of Standard. Precise, High quality, and Graphic were trained on several aspect ratios, so they keep the pixel count and generate directly at the ratio of `--width` and `--height`. Without a delivery size they use the ratio of the custom size, and without a custom size 3:4. Graphic with a layout draft uses the ratio of the draft.
- The model documents give no ratio range, so the generation ratio of Precise, High quality, and Graphic stays within 1:2 to 2:1. Longer formats are generated at the nearest ratio within it and then cropped. Width and height are rounded to multiples of 16.
- Choose the generation resolution with `--resolution optimized`, `--resolution default`, or `--resolution custom`. Without it, the optimized resolution is used.
- Custom input names one side or width x height, as in `--resolution custom --resolution-size 768`, and uses its pixel count. Standard, Light, and Flat generate a square of the same pixel count with a side rounded to a multiple of 64, and stop with exit code 2 when the side falls outside 256-768. Standard (DreamShaper 8), whose model card states that versions from 6 on generate directly at a height of 1024, generates a custom size taller than it is wide at that size, with width 256-768 and height up to 1024. Precise and High quality take pixel counts from 256x256 up to the limit the model document states: 4MP (2048x2048) for Precise, the largest output in the FLUX.2 documents, and 1.5k (1536x1536) for High quality, the generation range in its technical report. Graphic takes sizes from 512x512 to 4MP (2048x2048), the range its model guide supports, and the step count of its step LoRA is 4 steps up to 1024x1024, 6 steps up to 1536x1024, and 8 steps above that. These limits are the range the models support, and the sizes a runtime environment can afford are judged and reported by the estimated time, whether memory suffices, and the recommended resolution from `--check`. Omissions and repetitions grow more frequent the farther the size is from the training resolution, so mention this in one line when a value other than the training resolution is chosen.
- `--check` prints, for each preset and based on its recommended generation setting, the size, the estimated seconds per image, the time scale (`time_scale`), whether memory suffices for each resolution, the recommended resolution (`resolution.recommended`), and a custom suggestion (`resolution.custom_suggestion`). The recommendation follows the same criteria as the generation setting, and the custom suggestion is the largest square size that fits within 60 seconds. The sizes of Precise, High quality, and Graphic follow the ratio of `--width` and `--height` when they are added.
- The estimated time of a chosen combination of generation setting and generation resolution is the estimated seconds of that generation setting multiplied by the `time_scale` of the resolution. The estimate of custom input is printed as `custom_resolution_estimate` when the same values are added, as in `PY scripts/generate.py --check --preset tiny-sd --resolution custom --resolution-size 640`.
- A larger generation resolution adds working memory during generation. The memory requirement is the requirement of the optimized resolution plus the increase per megapixel (`ram_gb_per_megapixel` in `PRESETS` of generate.py) times the megapixels added above the optimized resolution, rounded up to 0.5GB. When total memory is below the requirement, the script stops with exit code 6 before generating.

### Model lock

- Change the model used for the first image only with the user's permission within the same conversation. A model change involves gigabytes of downloads, a change in time per image, and a different style and look. All of these fall outside the cost and result the user expected.
- Change the generation setting and the generation resolution after the first image only with the user's permission as well. A change of the generation setting alters the time per image and the rendering, and Precise and High quality download several more gigabytes. A change of the generation resolution alters the composition even with the same seed.
- When the model changes, decide the generation setting and the generation resolution again for the new model, because the recommended values and the values that can be set differ by model. When you offer or confirm the change, state the values `--check` recommends for the new model (the default setting for Standard on a flat vector request), so that the user permits them in the same answer.
- Candidate selection and regeneration stay within the chosen model, generation setting, and generation resolution and change only the seed.
- If a preset cannot run, state the cause in one line (insufficient disk, insufficient memory, download error, unsupported operating system) and offer the presets that can run as choices. If the 8-bit files lack memory, include the optimized setting of the same preset among the choices. If a large generation resolution lacks memory, include the optimized resolution of the same preset among the choices. If no preset can run, explain the reason and offer alternatives that still serve the purpose of the request.

## Pre-generation questions

Before the first generation, ask all applicable items in the table below at once. The model, the generation setting, and the generation resolution set the look, the composition, and the time of the result, and the candidate multiplier and regeneration add checking time, so the user chooses them. Do not ask about the composition or the style. Decide them as the composition and style sections describe.

| Item | Ask when | Skip when |
|---|---|---|
| Model choice | Every request | The user named a model, or said that speed or quality comes first |
| Generation setting | Every request | The user specified a step count or quantization level (generate with custom input), only Light or Flat will be used, or the default setting does not fit memory |
| Generation resolution | Every request | The user specified a generation size (generate with custom input), only Standard or Light will be used, or the default resolution does not fit memory |
| Text in the image | The request needs text in the image, and Graphic, High quality, or Precise is the model in use or among the model choices | The user specified who draws the text (the model or the script) |
| Candidate multiplier | Every request | The user stated a multiplier |
| Regeneration limit | Every request | The user stated a count or unlimited |
| Size | The intended use implies a non-square format, such as a banner, cover, or slide background, and no size is given | Never |
| Substitution check | Message request | Never |
| Diagram way | Diagram request | Never |

- Omit only the items the user has already answered. Also ask the items that have a recommended option.
- For a request that puts quality first, use the High quality model. For full-body framing of a person, or when the main subject is an object or prop with a complex, precise shape, use the Precise model, whose shape accuracy is higher. Where neither model can run, use the Standard model.
- When the user delegates with phrases such as "up to you" or "use the defaults", present the default combination in one line and get confirmation. Example: "Shall I proceed with 1-a, 2-b, 3-a, 4-a, 5-a?" The defaults are the Standard model (with an input image, the recommended preset of the task, and Graphic when the request needs text in the image), the generation setting and the generation resolution `--check` recommends for that model, off for text in the image, a 1x candidate multiplier, and a regeneration limit of 0. When Standard is used for a flat vector request, the generation setting follows the recommendation in the generation setting section.
- In the generation setting choices, state for each setting the step count or quantization level, the estimated time per image from `--check` (marked as an estimate), and the first download size, and mark the recommended setting with "(recommended)". In the custom input choice, state the values that can be set and an example answer, and if `--check` prints a custom suggestion, add the suggested combination with its estimated time. If the model choice item is in the same question, state the times of every offered model whose two settings differ. If the recommended setting differs by model, replace the single "(recommended)" with the models that get each setting, as in "(recommended for Standard)" or "(recommended for Precise and High quality)". Time per image and memory requirements differ by preset, so the recommendation is decided per preset.
- When the generation setting is not asked (only Light or Flat will be used, or the default setting lacks memory), generate in the optimized setting. If the request already names a step count or quantization level, do not ask and generate with custom input. If it was not asked for lack of memory, give the reason in one line after the first line of the question.
- In the generation resolution choices, state for each resolution the size, the estimated time per image from `--check` (based on the recommended generation setting, marked as an estimate), and the difference in staging, and mark the recommended resolution with "(recommended)". In the item description, add one line saying that the composition changes with the size even with the same seed. In the custom input choice, state how to name a size and an example answer, and if `--check` prints a custom suggestion, add the suggested size with its estimated time. If the model choice item is in the same question, state the sizes and times of every offered model whose two resolutions differ, and if the recommended resolution differs by model, mark it in the same way as the generation setting.
- When the generation resolution is not asked (only Standard or Light will be used, or the default resolution lacks memory), generate at the optimized resolution. If the request already names a generation size, do not ask and generate with custom input. For a request that names only a delivery size, ask the generation resolution item. If it was not asked for lack of memory, give the reason in one line after the first line of the question.
- Text in the image decides who draws the text in the image. The default, off, has the model leave the places of the text empty and the script draw the text with a font. On has the model draw the text, which is then checked against the requested wording and corrected where letters are wrong. The item description, the wording of the choices, and the steps for each answer follow references/text.md.
- The candidate multiplier is multiplied by the target number of images to set how many images are generated at once. If the multiplier is 2 or more, pick the target number of images after generation as the candidate selection section describes. With automatic, choose from 1x to 3x as the automatic decision section describes. Take custom input as a whole-number multiplier.
- The regeneration limit is the maximum number of regenerations per target image. If it is 1 or more, check after generation as the regeneration section describes and regenerate only when needed. With automatic, choose from 0 to 3 as the automatic decision section describes. Mark unlimited as not recommended, and follow it if the user chooses it.
- Word the model choices by carrying over the role, suitable styles, generation size, and first download from the preset table.
- Later requests in the same conversation reuse the answers to the first questions. If the user changes a choice, or a conditional item (size, substitution check, diagram way) newly applies, ask only that item again. If the style newly changes to flat vector and the model and generation setting in use do not meet the flat vector criteria of the presets section (Light, Standard in the optimized setting, and the like), ask the model choice or generation setting item again as well. For items answered with automatic, decide again for each request and report the values.

Question format:

- Number only the applicable items from 1 in order, and write choices as a), b), c). If model choice is among the questions, make it item 1 and put the generation setting, the generation resolution, and text in the image right after it in this order. Match the item number in each custom-input example answer to the actual item number.
- Confirm the items left out because the user already specified them in one line after the first line. Example: "As you specified, I will use the Light model and a regeneration limit of 2."
- For a request with no style specified, report the recommended style and how to change it in one line before the numbered items.
- Write a numbered list in plain conversation text. Do not use code blocks or tables.
- Put the answer format and an example answer on the first line.
- Mark the default of each item with "(default)". In the generation setting and generation resolution items, mark the recommended choice with "(recommended)" in place of "(default)", to keep it apart from the choices named the default setting and the default resolution.

Example for a named subject request with objects only and no style specified:

> Before generating, I would like to confirm the items below. Please answer with the item number and choice letter. (Example: 1-a, 2-b, 3-a, 4-a, 5-a)
> I will use digital painting, the recommended style. If you want a different style, add it at the end of your answer. (Example: 1-a, 2-b, 3-a, 4-a, 5-a, watercolor)
> 1. [Model choice] The model you will keep using in this conversation. Generation time depends on the runtime environment, and I will report the measured time after the first image.
>    a) Standard (DreamShaper 8 LCM) (default): photographic, illustration, painting, and watercolor in general, and flat vector (default setting). 512x512, first download about 4.3GB
>    b) Light (SDXS): fastest. Detail is simpler, and photographic styles also come out like illustrations. 512x512, about 2.1GB
>    c) Flat (tiny-sd): suits flat vector with solid fills and paint bleed. Shape stability is low. 384x384, about 1.1GB
>    d) Precise (FLUX.2 klein 4B): follows natural-language instructions and renders anatomy and object structure most accurately. Second slowest. 384x512, about 5.2GB
>    e) High quality (Z-Image Turbo): the most realistic texture and fine detail of people and objects. Shape accuracy is lower than that of Precise. Slowest. 384x512, about 6.4GB
>    f) Graphic (MOSS-Image): can set text in the image and its layout, and also generates photographic people and cel-style art. 448x592, about 10.6GB
> 2. [Generation setting] The step count and the way weights are loaded for the model you choose. Times are estimates for this runtime environment, and Light and Flat are the same in the optimized and default settings.
>    a) Optimized setting (recommended for Graphic): Standard in 3 steps, Precise and High quality with 4-bit quantized files, Graphic in 4 steps with the step LoRA. Per image, Standard about 10 seconds, Precise about 5 minutes 40 seconds, High quality about 12 minutes 30 seconds, Graphic about 8 minutes
>    b) Default setting (recommended for Standard, Precise, and High quality): Standard in 15 steps, the model publisher's default, Precise and High quality with 8-bit quantized files, Graphic in 50 steps with guidance 3, the model publisher's default. Per image, Standard about 35 seconds, Precise about 5 minutes 30 seconds, High quality about 11 minutes 30 seconds, Graphic about 3 hours. This skill has not tested the default setting of Graphic. On the first run Precise downloads about 8.8GB and High quality about 11.1GB
>    c) Custom input: set the step count, guidance, or loading precision for Standard, Light, and Flat, the step count, quantization level, or memory mapping for Precise and High quality, and the step count, guidance, use of the step LoRA, or memory mapping for Graphic. Values you leave out follow the default setting (example: 2-c 8 steps)
> 3. [Generation resolution] The pixel size the model draws. The composition changes with the size even with the same seed. Standard and Light have one resolution, 512x512. Times are based on the generation setting recommended in item 2 and are estimates for this runtime environment.
>    a) Optimized resolution (recommended for Precise, High quality, and Graphic): Flat at 384x384, Precise and High quality at 384x512 at 3:4, Graphic at 448x592 at 3:4. Per image, Flat about 10 seconds, Precise about 5 minutes 30 seconds, High quality about 11 minutes 30 seconds, Graphic about 8 minutes
>    b) Default resolution (recommended for Flat): generates at the training resolution of the model. Flat at 512x512, Precise, High quality, and Graphic at 880x1184 at 3:4. Per image, Flat about 17 seconds, Precise about 25 minutes, High quality about 1 hour 16 minutes, Graphic about 36 minutes, with sharper shapes and texture in small parts
>    c) Custom: name one side or width x height. Only the pixel count is used, and the ratio follows the rules of the preset (example: 3-c 768)
> 4. [Candidate multiplier] I generate more candidates than the target number at once, then pick and deliver the images that meet the adoption criteria. With a 1x multiplier and a regeneration limit of 0, the generated results are delivered directly.
>    a) 1x (default): generate only the target number
>    b) 2x
>    c) 3x
>    d) Automatic: raises the multiplier only for defect-prone requests, such as people, animals, visible hands, or crowds. I report the multiplier chosen from 1x to 3x before generation
>    e) Custom: enter a whole-number multiplier (example: 4-e 4)
> 5. [Regeneration limit] If the check before delivery finds a result that differs from the request or shows defects typical of diffusion models, I regenerate with the same prompt and only a new seed. This is the maximum count per image.
>    a) 0 (default): deliver the generated result as it is
>    b) 1
>    c) 3
>    d) Automatic: I choose from 0 to 3 based on how defect-prone the subject is, the intended use, and the model speed. I report the chosen count before generation
>    e) Custom: enter a whole-number count (example: 5-e 5)
>    f) Unlimited (not recommended): keep generating until the adoption criteria are met, with a one-line progress update every 3 rounds

List the conditional items after these. The numbers in the example below continue from the five items above. If earlier items are skipped, start numbering from 1 again. Example:

> 6. [Size] Slide covers usually use a 16:9 ratio. The generation size is 512x512, and a larger size can add blur from enlargement.
>    a) Generation size as is (default): delivered at 512x512
>    b) 1920x1080 (16:9): cropped to the ratio, then enlarged
>    c) Custom: enter width x height (example: 6-c 1600x900)
> 7. [Substitution check] Diffusion models cannot draw "growth" directly, so I will draw it as an object.
>    a) A pot with a sprouting seedling
>    b) A person seen from behind, climbing stairs
>    c) Custom: describe the object or scene to draw

- In a runtime environment where the precise, high-quality, and graphic presets do not run, leave out the three choices and reletter the remaining choices from a) in order. Leave out the three presets from the generation setting and generation resolution choices as well.
- If the three presets were left out, add "The Precise, High quality, and Graphic models cannot run on this operating system, so they are not among the choices" to the first line of the questions.

### Automatic decision

If the answer for the candidate multiplier or the regeneration limit is automatic, decide the value after receiving the answer and before the first generation. In later steps, the candidate multiplier and the regeneration limit refer to the decided values. If both items are automatic, decide the candidate multiplier first, because one regeneration is a new batch the size of the candidate multiplier.

The grounds below are defect likelihood grounds. Both items raise their values on these grounds.

- The main subject is fragile in shape: a person, an animal, or an object whose part connections are decisive for recognition, such as a bicycle or glasses.
- The composition shows a person's hands or full body.
- The scene has several people or a background crowd.

The candidate multiplier starts from a baseline of 1x.

- With one defect likelihood ground, consider 2x. With several, consider 3x.
- With the precise, high-quality, or graphic preset, use 1x, because each image takes long and one more candidate costs much time.

The regeneration limit starts from a baseline of 0.

- With one defect likelihood ground, consider 1. With several grounds, or with a large use such as a cover, banner, or print, or a request that puts quality first, consider up to 3.
- If the candidate multiplier was raised, also weigh how much the maximum number of images per target image (`candidate multiplier * (1 + regeneration limit)`) grows.
- With the precise, high-quality, or graphic preset, use 1 or less. If the user said that speed comes first, use 0.
- Never choose unlimited automatically, because it has no set end point.

Apply the rules below to both items.

- If the user stated a work time limit, choose values that stay within it.
- Report the decided values with a one-line reason before generation starts. Proceed without waiting for confirmation. Example: "I set the candidate multiplier to 2x and the regeneration limit to 1. A full-body figure with visible hands is defect-prone."

## Time estimates

Before generating, report the estimated seconds per image from `--check` and say that they are estimates. After the first image, report the estimated time for the remaining images from the `seconds` value in generate.py's output.

- The first run adds model download and loading time. Download sizes are listed in the preset table.
- Example: "The first image took 38 seconds. The remaining 2 images should take about 1 minute 20 seconds."
- If one call generated all images, state the model loading time (the `loaded in` line in stderr) and the measured time per image (`seconds` in the stdout JSON) at delivery.
- The precise, high-quality, and graphic presets can take from several minutes to tens of minutes per image, and GPU acceleration shortens that. When the estimated time is long, generate with the background execution the runtime environment provides and follow progress in the log. If the agent's runtime environment can be reset between conversation turns, finish running and waiting within the same turn.

## Prompt

- Write prompts in English. Korean and other non-English prompts are interpreted as a list of nouns, and style and place instructions are barely reflected.
- Place the subject and style keywords first. Put framing words such as full-body or upper-body at the front together with the subject noun. Do not lengthen the prompt with lists of modifiers.
- When a person's face must be in frame, include in the prompt one phrase that describes the face, such as the hairstyle or the expression. Diffusion models keep the most described parts in frame. A prompt that describes only clothing or props at length can push the face out of frame.
- Name the style by its technique. Keywords such as `watercolor illustration`, `flat vector illustration`, `digital painting`, and `photorealistic` are reflected better than abstract phrases such as `minimal editorial style`.
- Name the color family, for example `muted blue and beige palette`.
- The model may not recognize proper nouns, technical terms, or uncommon words, because a diffusion model links only the words that appeared often in its training image captions to shapes. If the exact appearance is not essential to the request, replace the word with a similar common object. If its particular appearance is essential, describe it with 2-3 traits of shape, material, and color. Examples: a little-known car model name becomes `a small white electric car`, and the name of a piece of armor from a game becomes `golden plate armor`.
- Write text in the image by the answer on text in the image. With on, write the wording to show inside double quotes, in the language and spelling of the request. With off, or when the item was not asked, do not request text inside the image. The way to write it is in references/text.md.
- Single quotes (') conflict with command-line quoting, so use them only where the wording to show in the image holds one. Escape the double quotes around the wording and a single quote inside it by the rules of the shell that runs the command.
- The Standard, Light, and Flat presets belong to the SD 1.5 family. They respond well to short keyword-style English and reflect long natural sentences poorly. Their text window is 77 tokens, and anything beyond it is ignored without an error. If generate.py prints a warning that starts with `WARNING: prompt has` together with the ignored text, shorten the prompt and run again.
- Precise, High quality, and Graphic accept natural sentences as they are and have no 77-token limit. They do not use a negative prompt.
- Fix the seed to reproduce a result. Change it for variety.

## Generate

```
# Icon, Standard preset
PY scripts/generate.py --prompt "a brass compass on a desk, watercolor illustration, plain background" --out ./outputs --name compass

# Scene banner 1024x576, a wide format, so the subject stays small and anchor 0.4 puts the horizon slightly below the middle
PY scripts/generate.py --prompt "a small lighthouse on a rocky coast at sunrise, wide shot, muted blue palette, watercolor illustration" --out ./outputs --name banner --width 1024 --height 576 --anchor-y 0.4

# Portrait cover 600x800, keeps the top of an upright subject
PY scripts/generate.py --prompt "an adult man in a gray coat standing in a snowy street, digital painting" --out ./outputs --name cover --width 600 --height 800 --anchor-y 0.0

# Default setting of the Standard preset (15 steps)
PY scripts/generate.py --gen-setting default --prompt "a lighthouse on a rocky coast at dusk, photorealistic" --out ./outputs --name lighthouse

# Custom input on the Standard preset (8 steps, the other values from the default setting)
PY scripts/generate.py --gen-setting custom --steps 8 --prompt "a lighthouse on a rocky coast at dusk, photorealistic" --out ./outputs --name lighthouse_8

# Default resolution of the flat preset (512x512)
PY scripts/generate.py --preset tiny-sd --resolution default --prompt "flat vector illustration of a single lighthouse, muted blue palette, plain background" --out ./outputs --name lighthouse_flat

# Three images of one prompt (target 1, candidate multiplier 3x), the model loads once and the seed increases by 1
PY scripts/generate.py --preset sdxs --prompt "a stone staircase, digital painting, soft light, plain background" --out ./outputs --name stairs --count 3

# Precise preset, output written to a log file. The high-quality preset runs the same way with --preset z-image-turbo
PY scripts/generate.py --preset flux2-klein-4b --prompt "an adult woman in a black coat standing on a city street at night, photorealistic" --out ./outputs --name street > ./outputs/street.log 2>&1

# Graphic preset. The command with a layout draft and the text overlay commands are in references/text.md
PY scripts/generate.py --preset moss-image --prompt "A cel-shaded illustration of an adult woman with short silver hair reading a book in a sunlit cafe." --out ./outputs --name cafe > ./outputs/cafe.log 2>&1
```

- Generation follows the size and ratio rules of the generation resolution section. Generating Standard, Light, or Flat as a rectangle repeats or stretches the subject.
- When `--width` and `--height` are given together, the result is cropped to that ratio and then resized to that size. Precise, High quality, and Graphic generate at that ratio, so only the rounding to multiples of 16 is cropped. Enlarging adds only pixels and no detail, so when delivering at a size larger than the generation size, also mention at delivery that blur may appear.
- `--anchor-x` and `--anchor-y` set the crop anchor: 0.0 is left and top, 0.5 is the center, and 1.0 is right and bottom. Choose the anchor by the target ratio. In tall or near-square formats, keep the top of an upright subject such as a person, a tower, or a lighthouse with `--anchor-y 0.0`. In formats at least twice as wide as they are tall, half or more of the height is cut away, so an upright subject cannot fit whole. In that case, add an expression that keeps the subject small, such as `wide shot` or `in the distance`, to the prompt and start from `--anchor-y 0.4`. The model often places the horizon near the middle of the frame, so at this value the horizon lands slightly below the middle of the cropped frame. The actual horizon position is unknown before generation, so in settings where results are opened, adjust after viewing the result.
- Open a cropped result only when candidate selection or regeneration is on. If the subject was cut off, run again with the same seed and only a different anchor, writing to the same file with `--overwrite`. The model output stays the same and only the crop position changes, so count this separately from regenerations.
- Without a size, the image is saved at the size of the generation resolution.
- Generate several images with `--count`. Calling the script repeatedly adds model loading time to each call. If each target image has a different prompt, run once per prompt and set `--count` to the candidate multiplier.
- If a file exists at the same path, the new file is saved with a number appended. Use `--overwrite` only when overwriting is intended.
- stdout prints one JSON line per image with the path, prompt, seed, preset, generation setting, device, generation resolution and generation size, size, and seconds taken. Progress messages and warnings go to stderr. The warning that needs action is the 77-token overflow warning that starts with `WARNING: prompt has`.
- If the script exits with code 7 (automatic check failed), run again as the Failures section says. No result image exists in this case, so count it separately from regenerations.
- For a background run of the precise, high-quality, or graphic preset, confirm completion from the step progress display in the log (`1/4` to `4/4` for Precise, `1/8` to `8/8` for High quality, up to the step count of the generation setting for Graphic) and the JSON on the last line. Do not run it at the same time as another generation process. Running them together can end in termination for lack of memory.

## Adoption criteria

Candidate selection and regeneration compare images by the criteria below. Open images only when at least one of the two procedures is on. The criteria are in priority order from the top. If no image meets every criterion, pick the image that meets more of the upper criteria.

1. The specified subject or scene elements are recognizable in the frame at a glance.
2. The requested style and color family are reflected.
3. No typical diffusion model defects are visible (wrong numbers of fingers or limbs, smeared or missing eyes, nose, or mouth, broken or tangled structures, duplicates of the same subject, unintended text-like shapes, and so on).
4. No unrequested person or object occupies the center of the frame.

- Treat a criterion with an unclear judgment as not met.
- Record the comparison in one line per image. Example: `stairs_02: 1 met, 2 met, 3 not met (the stair railing breaks off midway), 4 met`
- For a request that needs text in the image, open the result and apply the text check of references/text.md, whatever the answers on the candidate multiplier and the regeneration limit are.

## Candidate selection

If the candidate multiplier is 2 or more, compare all generated candidates by the adoption criteria and adopt the target number of images.

- Deliver the adopted images as the delivery section describes. Leave the spares in the folder where they were generated, and report their paths and seeds.
- State the reason for adoption in one line with the criterion numbers. Example: "I adopted stairs_01. It is the only candidate that meets all of criteria 1-4. stairs_02 has a broken railing, and stairs_03 has two overlapping staircases."
- If no candidate meets criterion 1 (subject recognition) and the regeneration limit is 0, deliver the best of them and report what was not met.

## Regeneration

If the regeneration limit is 1 or more, check by the adoption criteria before delivery. If the target image meets every criterion, do not regenerate. Otherwise, generate again with the same prompt and the same preset, changing only the seed.

- One regeneration is one new batch the size of the candidate multiplier. A multiplier of 1 generates 1 new image, and a multiplier of 3 generates 3.
- Start new seeds from the value after the last seed used, so that results already seen do not come back.
- If the user changes the request, treat it as a new request and count regenerations from the start.
- After each regeneration, compare all results so far and keep the best one. If a regenerated result is worse than the earlier one, keep the earlier one.
- If the limit is reached and no result meets every criterion, deliver the best result and report the unmet criteria in one line. The user decides whether to regenerate further.
- With unlimited, keep generating until every criterion is met. Every 3 rounds, report progress in one line (attempts, total time, criteria still unmet) and continue. If the user asks to stop, deliver the best result at that point.

## Delivery

- Name files in lowercase English with underscores that describe the content, for example `lighthouse_watercolor.png`.
- If the environment has a way to present files, use it. Otherwise give the absolute path.
- Record the reproduction details: prompt, seed, preset, generation setting, device, generation resolution and generation size, and size. The same seed gives a different image at another generation size.
- If the prompt replaced or described a word the model may not recognize, report the original word with the expression used.
- If a message request was drawn through substitution, report the substituted object.
- If the image was cropped to a requested size, report the crop direction and the anchor.
- If the candidate multiplier or regeneration was used, report the reason for adoption, the spare paths, and the regeneration count.
- If the candidate multiplier or the regeneration limit was decided automatically, record the decided values and the reasons in the reproduction details.
- For JPEG, generate with `--format jpg` or convert the PNG.
- For a request that needs text in the image, deliver the picture without text, the layout draft, the replaced wording, and the result of the text check along with the finished image, as the delivery section of references/text.md specifies.
- For a result delivered directly, add one line: "This is the model's output, delivered as is without review." For a request that needs text in the image, write "Everything but the text is delivered as is without review."

## Resources and cache

- Check free disk space right before downloading. If it is smaller than the download size in the preset table or the default-setting download size in the generation setting section, say so and offer smaller presets or the optimized setting as choices.
- Run generation processes one at a time. Running two at once can end in termination for lack of memory.
- If a process is terminated for lack of memory, clean up leftover processes and retry once. If memory is still insufficient, find out why a run that was judged to fit was terminated, and offer alternatives that suit the situation, such as a fix for the accurately identified cause, a smaller resolution, or a lighter setting or preset.
- The skill deletes only files inside its cache folder. It does not modify files outside it or the model caches of other programs. The one exception is this skill's models in the shared model folder that the user permitted to delete.
- Models are downloaded to a dedicated Hugging Face cache (`hf`) inside the cache folder or to the shared model folder. The actual location is `model_cache` in the `--check` output. Delete downloaded models only when disk space runs low or the user asks for it. Get the user's confirmation before deleting, and when `shared_model_cache` is true, also mention that other tools may use the models. Delete models by repository with the cache deletion feature of huggingface_hub (`delete_revisions(...).execute()` on the result of `scan_cache_dir` for the `model_cache` folder). The Hugging Face cache can keep the real files in a `blobs` folder common to the whole cache and only links in the `models--` folders, so deleting a `models--` folder alone may not free disk space. The repository names are in `PRESETS` of generate.py.
- The precise and high-quality presets share the text encoder repository (`unsloth/Qwen3-4B-GGUF`), the precise and graphic presets share the VAE repository (`black-forest-labs/FLUX.2-klein-4B`), and the three presets share the engine folder (`sdcpp`). While a preset is still in use, keep the repositories and the folder it shares. The default font of the text overlay is stored in `fonts` in the cache folder.
- When the skill is no longer used, deleting the whole cache folder removes every file the skill installed except the models in the shared model folder. Delete it only after the user confirms.
- In environments that wipe files when the session ends, set up the virtual environment and models again in the next session.

## Failures

| Symptom | Cause | Action |
|---|---|---|
| Exit code 2 | Missing argument or value out of range | Correct the argument as the message indicates |
| Exit code 3 | Model or engine download failed | Check the network and run again. If it fails repeatedly, explain the reason and offer possible alternatives |
| Exit code 4 | Missing dependency | Return to setup |
| Exit code 5 | Saving the result file failed (no write permission, insufficient disk space) | Check write permission and free disk space at the save path, then run again |
| Exit code 6 | Insufficient memory or disk | If the message names GPU memory, add `--device cpu` to the same command to generate on the CPU, and give the updated time estimate. For memory or disk, clean up as the resources and cache section describes, or offer a lighter preset. If the 8-bit files lack memory, include the optimized setting among the choices, and if a large generation resolution lacks memory, include the optimized resolution |
| Exit code 7 | Output check failed | Raise the seed by 1 and run again. If the message suggests `--device cpu` or GPU acceleration is in use, first run with the same seed and `--device cpu` |
| Exit code 8 | Hash mismatch of an engine file or the default font, a damaged engine file is deleted automatically | Run again to download a fresh copy. If it fails repeatedly, leave the precise, high-quality, and graphic presets out of the choices. For the default font, give a font the user provides with `--font` |
| Exit code 9 | The operating system does not support the precise, high-quality, and graphic presets, or the engine cannot start (an operating system older than the one the engine was built on, a missing Visual C++ Redistributable on Windows, and so on) | If the message names a missing component, tell the user how to install it. If that does not solve it, offer other presets |
| Style ignored | Non-English prompt or abstract style words | Rewrite in English and place a technique name first |
| Counts or states ignored | A limit of diffusion models | Remove those instructions and suggest adding the content in an editing tool |
| Text in the image is wrong or smeared | A limit of text drawn by a model | Check it against the requested wording as references/text.md specifies and draw every text again with text_overlay.py |
| The object the user specified is missing | A named subject was classified as a message request | Reclassify it as a named subject and regenerate with that object |
| The object the user specified appears as something else | The model does not recognize the name (proper noun, technical term, rare word) | Replace it with a similar common object or describe its components, as the prompt section specifies |
| Blurry result | Enlarged beyond the generation size | Deliver at the generation size without enlarging |
