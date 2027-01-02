# Input images: sketch to picture, content edit, style change, partial change

This document describes in detail the requests with an input image in the request types section of SKILL.md. Read it before the pre-generation questions when the request comes with an input image, such as a doodle, a picture, a photo, or a finished output. The task determines the questions, the preset, the command, and the range of defect handling. Procedures not covered here follow SKILL.md and the other references as they are.

## Tasks

Determine one task by the result the user wants from the input image.

| Task | Criterion | Recommended tool | Other presets to choose | `--task` |
|---|---|---|---|---|
| Partial change | One part changes and the rest stays | region_fix.py | Precise, Graphic | `region` |
| Sketch to picture | A sketch of lines or flat colors is finished into a picture | Graphic | Precise | `sketch` |
| Content edit | The edit is told in words, such as changing the season or adding an object | Precise | Graphic | `edit` |
| Style change | The composition stays and only the art style changes | Precise | Graphic, High quality, Standard | `style` |

- If it is unclear whether the user wants the input image changed or a new picture inspired by it (for example, "in the feel of this photo"), ask in one line. For inspiration, describe the style and colors of the input image in the prompt and follow the procedure for a text request.
- Adding or replacing an object with a demand to leave the rest as it is counts as a partial change. Without such a demand, it is a content edit.
- Finishing a sketch in a specific art style is a sketch-to-picture task. State the style in the prompt.
- Changing both the content and the style is a content edit. State both instructions in one prompt.
- Follow the preset the user specified. If it is in neither preset column of the task, present the presets that support the task and let the user choose.
- A partial change uses the basic method (SD 1.5 inpainting), Precise, or Graphic. With all three, region_fix.py pastes only the box and a margin around it, and the other pixels stay as they are in the original.
- For content, apply the protection of minors section of SKILL.md to the input image and the result as it is.

### How each preset works

- Precise reads the input image as a reference and redraws it as the prompt instructs. It does not use a strength value. In a style change, it also tends to keep a person's face and figure and the detailed shapes of objects and props while changing only the style.
- Graphic reads the input image as a reference and draws anew as the sentence instructs, as Precise does. It uses no strength value. In a sketch to picture task it finishes the picture and keeps the layout of the sketch. It reads the reference reduced to a long side of 384 pixels, so small details of the input image can differ in the result.
- Standard and High quality mix noise into the input image and draw it again. The higher the strength, the less of the original remains and the more strongly the style appears.
- High quality keeps the overall composition, but a person's face and figure, and the kind or color of props, sometimes change.
- Standard is the fastest, but with a photo as the input it tends to keep the photographic texture even at a high strength. The tendency is clear in photos where a person appears large, and the style takes better on pictures and landscapes.

## Preparing the input image

The generation scripts, region_fix.py, grid_measure.py, edge_trim.py, and finalize.py clean the input image themselves. Cleaning turns the image upright according to its orientation tag (EXIF) and fills transparent areas with white. The original file does not change.

- Pass the original path. These scripts all clean the image in the same way, so the coordinates measured with grid_measure.py match in the other scripts.
- The scripts stop with exit code 2 when they cannot read the format. Ask for a file converted to PNG or JPEG.

### Size and ratio

- The result is generated at the ratio of the input image. Standard does not crop it to a square either. The pixel count follows the generation resolution answer.
- In the tasks that use a generation script, the result may be smaller than the original. State the original size and the generation size in one line after the first line of the pre-generation questions. The generation size is the `size` under `resolution` in the probe.py output.
- Use final upscaling to enlarge the result to the original size. Give the original size to `--size` of finalize.py. If the original is more than 4 times the generation size, give a size within 4 times at the same ratio as the original.
- region_fix.py keeps the original size. It redraws a square area around the box, at 512x512 with the basic method and at the size of the generation resolution answer with Precise and Graphic. When that area is larger than the redrawn size, the redrawn part may look softer than its surroundings. The enlargement sharpness item makes up for this difference.

## Pre-generation questions

Requests with an input image follow the items and the format of the pre-generation questions section of SKILL.md. Only the items below are handled differently.

| Item | With an input image |
|---|---|
| Upfront workaround | Record `off` without asking. Workaround staging changes the subject and the composition of the original |
| Model choice | Ask. Mark the recommended preset of the task table "(recommended)". For a style change, use Precise if the user stated that quality comes first and Standard if the user stated that speed comes first, and mark Standard as recommended if Precise cannot run. Precise and Graphic support a sketch-to-picture task and a content edit, so follow the rule on alternatives below the table if neither can run. For a partial change, offer the basic method, Precise, and Graphic, and mark the basic method as recommended |
| Generation setting, generation resolution | They do not apply to a partial change with the basic method, so state this condition with the actual item number in the first sentence. Do not ask when the user specified the basic method. Record `optimized` for the basic method |
| Region redrawing method | Do not ask for a partial change. If a defect other than a face defect appears in the result, use the answer on the partial change method, and cite the item number of the partial change method in the finger and limb redrawing item. For the other tasks, ask under the condition in SKILL.md |
| Enlargement sharpness | Ask for a partial change when the longer side of the box is larger than 320px, as the last number |
| How much of the original to keep | Ask only for a style change, as the last number. It applies only to High quality and Standard, so state this condition with the actual item number in the first sentence. Do not ask when only Precise or Graphic will be used |

- When neither Precise nor Graphic can run and the requested task cannot be carried out as it is, offer alternatives based on what the input image shows and on the purpose of the request, and proceed as the user chooses. Examples are describing the subject, layout, and colors of the input image in a prompt to generate a new picture with another model (the procedure for a text request), or a partial change with the basic method when only one part changes. For each alternative, also state what may differ from the original.
- Keep the question, choices, recommended value, and order of edge trim as they are.
- State the estimated time per image and the first download size in every model choice. Calculate the time with the task and the ratio of the input image.
- When Standard is a choice for a style change, recommend the default setting for Standard. Standard runs only the step count multiplied by the strength, so the optimized setting leaves almost no steps. If probe.py suggests a custom input, recommend that suggestion. For a change to flat vector, recommend the default setting by the flat vector rule in the generation setting question section of models.md.
- Calculate the estimated time of a partial change with Precise or Graphic with `--task region --ratio 1:1`. The basic method runs a model of the same family as Standard in 6 steps or fewer, so it is much faster than the two presets.
- The defect post-processing answer applies only to defects that appear in the result. Even if the answer is workarounds only, carry out the requested partial change with region_fix.py. The answer on the enlargement sharpness also applies only to the requested partial change.
- A partial change has areas to preserve, so add a one-line warning to the final upscaling item. Example: "Upscaling also changes the texture of the areas that were not edited."
- Leave the descriptions of prompt workarounds and composition workarounds out of the choices of defect post-processing and finger and limb redrawing. Requests with an input image do not use these two stages (defect handling section).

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
- Precise and Graphic have no strength value, so they do not use this answer. Precise also tends to reflect little of the differences in the wording that asks it to keep shapes. If the user needs a result further from the original, present High quality with the new style first as a choice.

### Partial change method

| Method | Suitable requests | Notes |
|---|---|---|
| Basic method | Replacing a simple object or material in bright, even light, erasing an extra limb or drawing a missing one, a quick check | Complex shapes and connections of thin lines often need several seeds. In a dark scene or colored light, the new object sometimes differs in brightness from its surroundings |
| Precise | Connecting thin rims or straps, complex objects, dark scenes or colored light, small smeared faces, removing objects, replacements told in a sentence | Takes long per image. In a small part with few pixels, the instruction is sometimes applied only in part. A faint color difference may remain at the edge in a smooth background, such as a sky or a wall |
| Graphic | Replacements told in a sentence, replacements that write text in the image again | Takes long per image. It reads the area as a reference with a long side of 384 pixels, so small details of a wide area can differ |

- With every method, include in the box the whole range the new object will take. An object larger than the box is cut at the edge.
- Write the prompt for Precise and Graphic as a sentence that instructs what to change and what to keep.

### Enlargement sharpness

region_fix.py enlarges the redrawn area plainly when it is smaller than the original area. Enlargement sharpness is an optional feature that replaces plain enlargement with super-resolution. Off is recommended.

- In a picture or a clean photo without grain, the outlines become sharper.
- In a photo with film grain or noise, only the redrawn part becomes smooth, and its texture differs from the surroundings.
- If the user chooses it, add `--sharpen` to region_fix.py.

### Example questions

This is an example for a request to turn a photo of objects into a watercolor. Items 1 to 6 are final upscaling, edge trim, candidate generation, candidate selection, spare candidate finishing, and the regeneration limit multiplier. Items 8 and 9 are the generation setting and the generation resolution, written as in the examples of models.md.

> 7. [Model choice] These models keep the composition of the photo and change its style. Times are estimates for this environment.
>    a) Precise (FLUX.2 klein 4B) (recommended): about 9 minutes per image. Keeps the shapes of the original the most. Downloads about 5.2GB on the first run
>    b) Graphic (MOSS-Image): about 12 minutes per image. Changes the style as the sentence instructs. Downloads about 12.1GB on the first run
>    c) High quality (Z-Image Turbo): about 8 minutes per image. Detailed shapes and props may change. Downloads about 6.4GB on the first run
>    d) Standard (DreamShaper 8 LCM): about 30 seconds per image. Photographic texture tends to remain. Downloads about 4.3GB on the first run
> 10. [How much of the original to keep] Only if item 7 is c or d. Decides whether the shapes of the original or the new style comes first.
>    a) Original first: keeps the shapes and the layout the most. The style appears lightly
>    b) Balanced (recommended): keeps the overall composition and applies the style clearly
>    c) New style first: applies the style the most strongly. Detailed shapes and props differ from the original

This is an example for a request to replace a part of a photo. The items before it are the same as in the example above. Items 8 and 9 are the generation setting and the generation resolution, written as in the examples of models.md, and their descriptions begin with "Only if item 7 is b or c."

> 7. [Partial change method] Redraws only the part you specified and keeps the rest as in the original. Times are estimates for this environment.
>    a) Basic method (recommended): within 1 minute per image. Complex shapes may need several attempts. Downloads about 2.3GB on the first run
>    b) Precise (FLUX.2 klein 4B): about 9 minutes per image. Draws thin lines and complex shapes more accurately. Downloads about 5.2GB on the first run
>    c) Graphic (MOSS-Image): about 12 minutes per image. Redraws as the sentence instructs and suits a replacement that writes text in the image again. Downloads about 12.1GB on the first run
> 10. [Enlargement sharpness] The part to replace is large, so the redrawn result is enlarged before it is pasted.
>    a) Off (recommended): keeps a texture close to the original. The redrawn part may be slightly soft
>    b) On: sharpens the outlines. In a photo with grain, only the redrawn part may look smooth

The times in the examples only illustrate the format. Use the estimates of probe.py in actual questions.

## Recording answers

Record the task with `--task` of preflight.py, and for a style change with High quality or Standard also record how much of the original to keep with `--source-keep`. The other arguments are the same as for a text request.

```
# Style change with High quality, balanced
PY scripts/preflight.py --out ./outputs --subject other --display available --enhance none --trim same --candidates 1 --upfront-workaround off --regen-scale 1 --preset z-image-turbo --gen-setting default --resolution optimized --task style --source-keep balanced --user-reply "{user reply}"

# Partial change with the basic method, no preset given. Add --preset flux2-klein-4b for Precise or --preset moss-image for Graphic, and record the answers on the generation setting and the generation resolution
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
| Style change, Precise and Graphic | State the instruction to change the style and the elements to keep | `Repaint this picture as a loose watercolor painting. Keep the composition and the objects.` |
| Style change, Standard and High quality | Put the technique and materials of the style first and briefly describe the subject visible in the input image. Write it as a description of the finished picture | `watercolor painting, loose brush strokes, wet washes, white paper, a cottage by a lake` |
| Partial change, basic method | State only the finished state inside the box (region redrawing section of postprocess.md) | `a round red paper lantern hanging from a wooden beam, photorealistic` |
| Partial change, Precise and Graphic | Instruct what to replace and then state the elements to keep | `Replace the lamp with a round red paper lantern hanging from the beam. Keep everything else unchanged.` |

- For a sketch filled with colors, add an instruction to keep the colors as well as the layout. Example: `Keep the layout and the colors of the drawing.`
- For cel shading with Standard, put `digital painting, 2d illustration` first. The result is close to a semi-realistic digital painting. If clear line art and flat colors are needed, use Precise or Graphic.
- Standard and High quality do not understand instructions and follow a description of the finished picture. If a subject in the input image is left out, it may turn into another object.

## Generation

```
# Sketch to picture, content edit, style change: Precise
PY scripts/generate_sdcpp.py "{English prompt}" ./outputs/cottage.png --preset flux2-klein-4b --image sketch.png --seed 42

# Sketch to picture, content edit, style change: Graphic
PY scripts/generate_sdcpp.py "{English prompt}" ./outputs/cottage.png --preset moss-image --image sketch.png --seed 42

# Style change: High quality
PY scripts/generate_sdcpp.py "{English prompt}" ./outputs/street_watercolor.png --preset z-image-turbo --image street.jpg --seed 42

# Style change: Standard
PY scripts/generate.py --prompt "{English prompt}" --out ./outputs --name street_watercolor --image street.jpg

# Partial change, basic method: measure the coordinates and redraw only the box. --count loads the model once and adds 1 to the seed each time
PY scripts/grid_measure.py street.jpg ./outputs/street_grid.png
PY scripts/region_fix.py street.jpg ./outputs/street_region.png 387,173,460,267 "{English prompt}" 42 1.0 --count 2

# Partial change, Precise: no strength given. Graphic takes --preset moss-image
PY scripts/region_fix.py street.jpg ./outputs/street_region.png 387,173,460,267 "{English prompt}" 42 --preset flux2-klein-4b
```

- The recorded answer on how much of the original to keep determines the strength. If the result differs from the direction of the answer, get the user's confirmation and generate again with a value above 0 and up to 1 in `--strength`. Precise and Graphic do not take `--strength`.
- Two strengths give the same result when the step count multiplied by the strength, rounded down, is the same. Change the strength so that this value changes. Example: with 8 steps, 0.5 and 0.6 both give 4, and 0.7 gives 5.
- With `--image`, do not give `--ratio` to generate_sdcpp.py. The ratio comes from the input image.
- The output JSON adds the task (`task`), the input image path (`input_image`), and the strength (`strength`). The strength of Precise and Graphic is null.
- The strength of a partial change with the basic method follows the region redrawing section of postprocess.md: 0.65 to continue an existing shape, 1.0 to replace it with another material or object.
- When the candidate multiplier in force is 2 or more, give the multiplier to `--count` of region_fix.py. The results are saved with numbers, such as `street_region-01.png`.
- A partial change with Precise or Graphic reads the generation setting and the generation resolution from preflight.json in the output folder. Save the result in the folder that holds the record.

## Defect handling

A request with an input image must keep the composition and the subject of the original, so handle defects with edge trimming, regeneration with a new seed, and post-processing. The trim-first check and the use of each tool follow defects.md and postprocess.md.

| Order | Tool | Use |
|---|---|---|
| 1 | Edge trim | Run it first when the defect touches or is close to an edge |
| 2 | Stage 1, regeneration with a new seed | Change only the seed with the same input image and prompt. For a partial change, change the seed of region_fix.py |
| 3 | Stage 3, post-processing | Correct only the defective part with region redrawing. Face restoration follows the answers on the face restoration scope and the face restoration tool |

- Do not use stage 2 prompt workarounds or stage 4 composition workarounds. They add clothing or props that the original does not have, or change the composition.
- The regeneration limit for shape defects is the stage 1 value in the regeneration limit table of defects.md multiplied by the regeneration limit multiplier, and the subtraction for candidate mode applies as it is. Calculate the count and the time of the notice before generation with this value as well. The limit for general defects follows defects.md as it is.
- When judging shape anomalies, exclude shapes that were already in the input image. Examples are the simple shapes of a sketch and the proportions the user drew.
- If an instruction was not applied or an element to keep changed, state that element directly in the prompt.
- If the style is weak, add words for the technique and the materials at the front. If it is still weak, present a higher strength or another preset as choices.

## Check and delivery

- Open the input image and the result side by side for the visual check. In addition to the visual check items of SKILL.md, check the position and number of the elements to keep and whether the instructed change was applied.
- For a partial change, check that color and texture continue across the edge of the box and that the new object is not cut at the edge. If it is cut, widen the box and run it again.
- Add the task, the input image path, and the strength or the box coordinates to the reproduction details. For a partial change, also add the method and whether enlargement sharpness was used.
- If the result is smaller than the original, state both sizes.
