# Input images: sketch to picture, content edit, style change, partial change

This document describes in detail the requests with an input image in the request types section of SKILL.md. Read it before the pre-generation questions when the request comes with an input image, such as a doodle, a picture, a photo, or a finished output. The task determines the questions, the preset, the command, and the range of defect handling. Procedures not covered here follow SKILL.md and the other references as they are.

## Tasks

Determine one task by the result the user wants from the input image.

| Task | Criterion | Recommended tool | Other presets to choose | `--task` |
|---|---|---|---|---|
| Partial change | One part changes and the rest stays | region_fix.py | Precise | `region` |
| Sketch to picture | A sketch of lines or flat colors is finished into a picture | Precise | None | `sketch` |
| Content edit | The edit is told in words, such as changing the season or adding an object | Precise | None | `edit` |
| Style change | The composition stays and only the art style changes | Precise | High quality, Standard | `style` |

- If it is unclear whether the user wants the input image changed or a new picture inspired by it (for example, "in the feel of this photo"), ask in one line. For inspiration, describe the style and colors of the input image in the prompt and follow the procedure for a text request.
- Adding or replacing an object with a demand to leave the rest as it is counts as a partial change. Without such a demand, it is a content edit.
- Finishing a sketch in a specific art style is a sketch-to-picture task. State the style in the prompt.
- Changing both the content and the style is a content edit. State both instructions in one prompt.
- Follow the preset the user specified. If it is in neither preset column of the task, present the presets that support the task and let the user choose.
- When Precise carries out a partial change, the pixels outside the instruction also change slightly. If the user specified Precise, state this difference first.
- For content, apply the protection of minors section of SKILL.md to the input image and the result as it is.

### How each preset works

- Precise reads the input image as a reference and redraws it as the prompt instructs. It does not use a strength value. In a style change, it also tends to keep a person's face and figure and the detailed shapes of objects and props while changing only the style.
- Standard and High quality mix noise into the input image and draw it again. The higher the strength, the less of the original remains and the more strongly the style appears.
- High quality keeps the overall composition, but a person's face and figure, and the kind or color of props, sometimes change.
- Standard is the fastest, but with a photo as the input it tends to keep the photographic texture even at a high strength. The tendency is clear in photos where a person appears large, and the style takes better on pictures and landscapes.

## Preparing the input image

The original file stays as it is, and a cleaned copy is used. Cleaning turns the image upright according to its orientation tag (EXIF) and fills transparent areas with white.

- The generation scripts clean the file given with `--image` themselves. Pass the original path.
- region_fix.py and grid_measure.py read a file as it is, so give them a copy cleaned with prepare_image.py. Use the same copy for measuring and redrawing so that the coordinates match.
- The scripts stop with exit code 2 when they cannot read the format. Ask for a file converted to PNG or JPEG.

```
PY scripts/prepare_image.py photo.jpg ./outputs/photo_clean.png
```

### Size and ratio

- The result is generated at the ratio of the input image. Standard does not crop it to a square either. The pixel count follows the generation resolution answer.
- In the tasks that use a generation script, the result may be smaller than the original. State the original size and the generation size in one line after the first line of the pre-generation questions. The generation size is the `size` under `resolution` in the probe.py output.
- Use final upscaling to enlarge the result to the original size. Give the original size to `--size` of finalize.py. If the original is more than 4 times the generation size, give a size within 4 times at the same ratio as the original.
- region_fix.py keeps the original size. It redraws a square area around the box at 512x512, so when that area is larger than 512px, the redrawn part may look softer than its surroundings.

## Pre-generation questions

Requests with an input image follow the items and the format of the pre-generation questions section of SKILL.md. Only the items below are handled differently.

| Item | With an input image |
|---|---|
| Upfront workaround | Record `off` without asking. Workaround staging changes the subject and the composition of the original |
| Model choice | Ask. Mark the recommended preset of the task table "(recommended)". For a style change, use Precise if the user stated that quality comes first, and Standard if the user stated that speed comes first. If Precise cannot run, mark Standard as recommended. Do not ask for a partial change handled by region_fix.py |
| Generation setting, generation resolution | For a partial change handled by region_fix.py, record `optimized` without asking. The step count and the size of region_fix.py are fixed |
| How much of the original to keep | Ask only for a style change, as the last number. It applies only to High quality and Standard, so state this condition with the actual item number in the first sentence. Do not ask when only Precise will be used |

- Keep the question, choices, recommended value, and order of edge trim as they are.
- State the estimated time per image and the first download size in every model choice. Calculate the time with the task and the ratio of the input image.
- When Standard is a choice for a style change, recommend the default setting for Standard. Standard runs only the step count multiplied by the strength, so the optimized setting leaves almost no steps. If probe.py suggests a custom input, recommend that suggestion.
- A partial change handled by region_fix.py downloads a model of about 2.3GB on first use. State the size in one line after the first line of the questions.
- The defect post-processing answer applies only to defects that appear in the result. Even if the answer is workarounds only, carry out the requested partial change with region_fix.py.
- A partial change has areas to preserve, so add a one-line warning to the final upscaling item. Example: "Upscaling also changes the texture of the areas that were not edited."
- Leave the descriptions of prompt workarounds and composition workarounds out of the choices of defect post-processing and finger redrawing. Requests with an input image do not use these two stages (defect handling section).

```
PY scripts/probe.py --estimate --task style --ratio 4000:3000    # the width and height of the input image in pixels can be given as the ratio
```

### How much of the original to keep

| Answer | `--source-keep` | Direction of the result |
|---|---|---|
| Original first | `source` | Keeps the shapes and the layout the most and applies the style lightly |
| Balanced | `balanced` | Keeps the overall composition and applies the style clearly |
| New style first | `style` | Applies the style the most strongly, and detailed shapes and props change |

- Mark balanced as recommended.
- The answer applies as the strength of High quality and Standard. The strength of each preset is in `IMAGE_STRENGTHS` of common.py.
- Precise has no strength value and tends to reflect little of the differences in the wording that asks it to keep shapes, so it does not use this answer. If the user needs a result further from the original, present High quality with the new style first as a choice.

### Example questions

This is an example for a request to turn a photo of objects into a watercolor. Items 1 to 6 are final upscaling, edge trim, candidate generation, candidate selection, spare candidate finishing, and the regeneration limit multiplier. Items 8 and 9 are the generation setting and the generation resolution, written as in the examples of models.md.

> 7. [Model choice] These models keep the composition of the photo and change its style. Times are estimates for this environment.
>    a) Precise (FLUX.2 klein 4B) (recommended): about 9 minutes per image. Keeps the shapes of the original the most. Downloads about 5.2GB on the first run
>    b) High quality (Z-Image Turbo): about 8 minutes per image. Detailed shapes and props may change. Downloads about 6.4GB on the first run
>    c) Standard (DreamShaper 8 LCM): about 30 seconds per image. Photographic texture tends to remain. Downloads about 4.3GB on the first run
> 10. [How much of the original to keep] Only if item 7 is not a. Decides whether the shapes of the original or the new style comes first.
>    a) Original first: keeps the shapes and the layout the most. The style appears lightly
>    b) Balanced (recommended): keeps the overall composition and applies the style clearly
>    c) New style first: applies the style the most strongly. Detailed shapes and props differ from the original

The times in the example only illustrate the format. Use the estimates of probe.py in actual questions.

## Recording answers

Record the task with `--task` of preflight.py, and for a style change with High quality or Standard also record how much of the original to keep with `--source-keep`. The other arguments are the same as for a text request.

```
# Style change with High quality, balanced
PY scripts/preflight.py --out ./outputs --subject other --display available --enhance none --trim same --candidates 1 --upfront-workaround off --regen-scale 1 --preset z-image-turbo --gen-setting default --resolution optimized --task style --source-keep balanced --user-reply "{user reply}"

# Partial change with region_fix.py, no preset given
PY scripts/preflight.py --out ./outputs --subject other --display available --enhance none --trim same --candidates 1 --upfront-workaround off --regen-scale 1 --gen-setting optimized --resolution optimized --task region --user-reply "{user reply}"
```

- A preset that does not support the task, and a style change with High quality or Standard that lacks the answer on how much of the original to keep, are refused with exit code 2. When a generation script receives `--image`, it also checks that the record has a task and that the preset supports it, and stops with exit code 2 otherwise.
- Rerun preflight.py when the same conversation moves on to a text request or the task changes.

## Prompt

Follow the prompt section of SKILL.md and write the prompt for each task as below.

| Task | How to write | Example |
|---|---|---|
| Sketch to picture | Describe the style of the finished picture and the look of the elements in the sketch, and instruct the model to keep the layout | `Turn this line drawing into a digital painting of a cottage with a red roof and a round leafy tree under a blue sky. Keep the layout of the drawing.` |
| Content edit | State the change first and then the elements to keep | `Change the season to snowy winter. Keep the house, the lake, and the composition.` |
| Style change, Precise | State the instruction to change the style and the elements to keep | `Repaint this picture as a loose watercolor painting. Keep the composition and the objects.` |
| Style change, Standard and High quality | Put the technique and materials of the style first and briefly describe the subject visible in the input image. Write it as a description of the finished picture | `watercolor painting, loose brush strokes, wet washes, white paper, a cottage by a lake` |
| Partial change | State only the finished state inside the box (region redrawing section of postprocess.md) | `a round red paper lantern hanging from a wooden beam, photorealistic` |

- Standard and High quality do not understand instructions and follow a description of the finished picture. If a subject in the input image is left out, it may turn into another object.

## Generation

```
# Sketch to picture, content edit, style change: Precise
PY scripts/generate_sdcpp.py "{English prompt}" ./outputs/cottage.png --preset flux2-klein-4b --image sketch.png --seed 42

# Style change: High quality
PY scripts/generate_sdcpp.py "{English prompt}" ./outputs/street_watercolor.png --preset z-image-turbo --image street.jpg --seed 42

# Style change: Standard
PY scripts/generate.py --prompt "{English prompt}" --out ./outputs --name street_watercolor --image street.jpg

# Partial change: measure the coordinates on the cleaned copy and redraw only the box
PY scripts/prepare_image.py street.jpg ./outputs/street_clean.png
PY scripts/grid_measure.py ./outputs/street_clean.png ./outputs/street_grid.png
PY scripts/region_fix.py ./outputs/street_clean.png ./outputs/street_region.png 387,173,460,267 "{English prompt}" 42 1.0
```

- The recorded answer on how much of the original to keep determines the strength. If the result differs from the direction of the answer, get the user's confirmation and generate again with a value above 0 and up to 1 in `--strength`. Precise does not take `--strength`.
- Two strengths give the same result when the step count multiplied by the strength, rounded down, is the same. Change the strength so that this value changes. Example: with 8 steps, 0.5 and 0.6 both give 4, and 0.7 gives 5.
- With `--image`, do not give `--ratio` to generate_sdcpp.py. The ratio comes from the input image.
- The output JSON adds the task (`task`), the input image path (`input_image`), and the strength (`strength`). The strength of Precise is null.
- The strength of a partial change follows the region redrawing section of postprocess.md: 0.65 to continue an existing shape, 1.0 to replace it with another material or object.
- When the candidate multiplier in force is 2 or more, also run region_fix.py once per image, with a different seed and file name each time.

## Defect handling

A request with an input image must keep the composition and the subject of the original, so handle defects with edge trimming, regeneration with a new seed, and post-processing. The trim-first check and the use of each tool follow defects.md and postprocess.md.

| Order | Tool | Use |
|---|---|---|
| 1 | Edge trim | Run it first when the defect touches or is close to an edge |
| 2 | Stage 1, regeneration with a new seed | Change only the seed with the same input image and prompt. For a partial change, change the seed of region_fix.py |
| 3 | Stage 3, post-processing | Correct only the defective part with region redrawing. Face restoration follows the face restoration scope answer |

- Do not use stage 2 prompt workarounds or stage 4 composition workarounds. They add clothing or props that the original does not have, or change the composition.
- The regeneration limit for shape defects is the stage 1 value in the regeneration limit table of defects.md multiplied by the regeneration limit multiplier, and the subtraction for candidate mode applies as it is. Calculate the count and the time of the notice before generation with this value as well. The limit for general defects follows defects.md as it is.
- When judging shape anomalies, exclude shapes that were already in the input image. Examples are the simple shapes of a sketch and the proportions the user drew.
- If an instruction was not applied or an element to keep changed, state that element directly in the prompt.
- If the style is weak, add words for the technique and the materials at the front. If it is still weak, present a higher strength or another preset as choices.

## Check and delivery

- Open the input image and the result side by side for the visual check. In addition to the visual check items of SKILL.md, check the position and number of the elements to keep and whether the instructed change was applied.
- For a partial change, check that color and texture continue across the edge of the box.
- Add the task, the input image path, and the strength or the box coordinates to the reproduction details.
- If the result is smaller than the original, state both sizes.
