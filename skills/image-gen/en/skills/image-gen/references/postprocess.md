# Post-processing: face restoration and region redrawing

This covers stage 3 of the fragile-subject procedure and always-on face restoration. When defect post-processing is automatic post-processing or ask each time, or the face restoration scope is always, read this once generation ends, before the check and before always-on face restoration, because it specifies which defects post-processing can and cannot fix. Post-processing redraws only the defective part and keeps the rest of the image unchanged. It preserves the original intent at the cost of installation size and time.

## Tools

| Defect | Tool | Script | Extra download |
|---|---|---|---|
| Blurry face (pupils, lashes, teeth) | The answer on the face restoration tool (GFPGAN v1.3, SD 1.5 inpainting, Precise, Graphic, or a combination) | face_fix.py for GFPGAN, region_fix.py for the others | about 0.6GB of packages and about 0.6GB of weights for GFPGAN, about 2.3GB for SD 1.5 inpainting, about 5.2GB for Precise, about 11.8GB for Graphic |
| Distorted face (asymmetry, misplaced features) | As above | As above | As above |
| Small defects in clothing and accessories, precise objects | Region redrawing (basic method, Precise, or Graphic) | region_fix.py | about 2.3GB for the basic method, about 5.2GB for Precise, about 11.8GB for Graphic |
| Number and shape of hands, toes, and limbs (when selected) | Region redrawing (the method for each defect is in the finger and limb redrawing section) | region_fix.py | Same as region redrawing |

These defects are excluded from post-processing by default.

- Finger, toe, and limb defects: redrawing can change the shape and the pose, and the results vary. Apply it once, only after edge trimming and the stage 2 workarounds are exhausted, and only if the user selected it in the pre-generation questions.
- Animal faces and background crowds: restoration showed no benefit. Handle them with stages 1, 2, and 4.
- Broken connection between upper and lower body: redrawing a region does not correct it. Handle it with stages 1 and 4.

## Defect post-processing policy

For requests with a person or a precise object, ask about the policy once before the first image. Apply the answer to later images in the same conversation. If the user changes it, apply the new value from the next defect onward.

- Automatic post-processing (`auto`): once stage 2 is exhausted, enter stage 3 without asking and adopt the corrected result. This answer also counts as consent to install the dependencies.
- Workarounds only (`bypass`): stage 3 is skipped, so the post-processing dependencies are not installed. With the face restoration scope always, only the face restoration tool is installed. Edge trimming requires no installation, so it remains available if the trim answer allows it.
- Ask each time (`ask`): ask about the tool and whether to proceed each time stage 3 is reached. List the answer on the face restoration tool first for a face defect, and the answer on the region redrawing method first for any other defect.

## Face restoration scope

For requests with a person, the same questions offer three choices: only on defects, always, or off. This item is independent of the defect post-processing policy. In 512px outputs, even faces judged defect-free have blurry pupils and teeth, so some users want restoration regardless of defects.

- Only on defects (`defect`): apply at stage 3, following the defect post-processing policy, only when a face defect is found.
- Always (`always`): apply face restoration once to every output with a person right after generation, and perform the visual check on the restored image. Apply it to regenerated results too. Install the packages and the model that the face restoration tool answer needs even when the defect policy is workarounds only. Region redrawing of parts other than the face is not used in that case. The order is generation, face restoration, final upscaling. A face for which 4x result restoration is adopted is restored after final upscaling (the 4x result restoration section under Using face restoration).
- In candidate mode, always (`always`) follows the spare candidate finishing value in force (`spare_finish_resolved`). With `adopted`, apply it to adopted images only. With `all`, apply it once to every candidate.
- Off (`off`): do not install a face restoration tool. Handle face defects with stages 1, 2, and 4. Off covers face restoration only, so region redrawing of clothing, accessories, and precise objects still follows the defect post-processing policy.

For non-photographic styles (flat vector, line art, cel shading and so on), mark off as recommended in the questions. GFPGAN was trained on real photographs of faces, so only the restored area becomes photographic and does not match painted hair. If the user nevertheless selected restoration in such a style, present before and after side by side and ask whether to adopt, even in automatic mode and in always-on scope. In candidate mode, compare adopted images only. Without a display path, select the version that suits the style yourself and give a one-line reason on delivery (display path judgment in the delivery section of SKILL.md).

When face restoration is applied to a face whose angle the visual check judged as a three-quarter view or profile (a non-frontal face), compare the original and the restored image by the same visual check criteria and adopt the one with fewer defects. GFPGAN was trained mostly on frontal face photographs and aligns faces to a frontal reference before restoring them, so a non-frontal face can come out with unnatural features or texture errors. If both show the same defects, adopt the restored image, whose pupils and teeth are sharper. If the original is adopted, use it in place of the restored image in all later steps. Under every answer, including automatic mode and always-on scope, make this comparison yourself without asking the user. Three-quarter views are a common face angle, so asking at each comparison would often interrupt automatic progress. In non-photographic styles, the before-and-after question above takes the place of this comparison. For a face restored with SD 1.5 inpainting, Precise, or Graphic, make the same comparison at every face angle, because all three draw the whole face anew and its look and expression can change. Record the comparison result and the reason for the choice in one line in the adoption record.

Outputs where no face is detected (back views, distant figures) are saved with the same pixels as the input. Use them as normal outputs. Run SD 1.5 inpainting, Precise, and Graphic only on outputs with a face to set a box on.

## Face restoration tool

Face restoration uses the tool answered in the pre-generation questions (`face_tool`). The scopes only on defects and always use the same tool.

| Tool | Defects it corrects | Characteristics |
|---|---|---|
| GFPGAN (`gfpgan`) | Blur | Detects faces automatically and restores them within a minute. It keeps the position of the features and the original look, so part of a distortion remains |
| SD 1.5 inpainting (`sd15`) | Blur and distortion | Draws the given face box anew within a minute. It corrects the left-right placement, but the look, the skin color, and the lip color can change, and the result is less sharp than with GFPGAN |
| Precise (`precise`) | Blur and distortion | Draws the given face box anew. It takes from several minutes to tens of minutes per face, and the look and the expression can change |
| Graphic (`graphic`) | Blur and distortion | Draws the face box anew in the same way as Precise. Redrawn skin sometimes turns redder than its surroundings |

- Run GFPGAN as described in the using face restoration section below.
- Run SD 1.5 inpainting as described in the basic method section under region redrawing. Both items use the same model.
- Run Precise as described in the Precise section and Graphic as described in the Graphic section under region redrawing, and add `--face`. `--face` applies the resolution in the answer on the face restoration tool (`face_resolution`).
- Measure a box for SD 1.5 inpainting, Precise, and Graphic with grid_measure.py for each face in the image to restore. With several faces, run them one at a time and use each result as the input of the next run.
- Install and use only the tools in the answer. If a face defect remains after the selected tool and, where 4x result restoration applies, after that comparison, proceed to the next response stage, because stage 3 applies each tool once.

### Combination

If the answer is a combination, follow the tools and the order the user named, and apply each step once.

| Joint | Record | Procedure |
|---|---|---|
| The next tool if the tool before it fails | Comma (`gfpgan,sd15`) | Use the next tool only when a face defect remains after the restoration of the tool before it and, where 4x result restoration applies, after that comparison. The input is the unrestored image, so that a shape the tool before drew wrongly does not carry over into the next result |
| The next tool on the result before it | Plus (`sd15+gfpgan`) | Use the result of the tool before as the input of the next tool. The joined tools count as one restoration. An example is SD 1.5 inpainting to correct the placement and GFPGAN to sharpen it |

- Read an answer that does not show the joint (such as "GFPGAN, Precise") as the next tool if the tool before it fails.
- If the user also named a tool for each kind of defect, a condition to stop, and the like, that condition comes first.
- With several faces, apply the next tool only to the faces where a defect remains. The input is then the image in which the tool before was applied only to the faces without a remaining defect. For GFPGAN, name those faces with `--keep`.
- With the scope always, apply the first step, up to the first comma, to every image with a person and the next steps only to faces where a defect remains. Spares in candidate mode get the first step only. A combination with the scope always runs to its last step even when the defect policy is workarounds only. When the policy is ask each time, ask before using the next step.
- Compare the results of all the steps and adopt the one with the fewest defects. If the defects are equal between steps, adopt the one closer to the original look. Add the tools tried and the comparison result to the adoption record.
- If a face defect remains after the last tool, proceed to the next response stage.

## Using face restoration

GFPGAN v1.3 restores sharp pupils and lashes. On faces with misplaced eyes it follows the original, so part of the asymmetry remains. Areas outside the face, and hands, remain as in the original.

```
PY scripts/face_fix.py in.png out_face.png
```

- If a face defect remains after GFPGAN, check the condition of the 4x result restoration section below first.
- The weights download from a GitHub release on first use and are checked by SHA-256. facexlib downloads its helper models (face detection and face parsing) into the cache folder.
- The `detections` field of the output JSON records, for each detected area, its box coordinates (`box`), detection score (`score`), and whether it was restored (`restored`).

### Checking for false face detections

The face detection model now and then detects an area that is not a face (another body part, a fold of clothing, a background pattern, and the like) as a face. A falsely detected area is redrawn into a face shape the original did not have. After every restoration run, compare the boxes in `detections` with the positions and the number of faces confirmed in the visual check.

- If a box lies on an area that is not a face, discard that result. Run again with the same original as input and give `--keep` a box around each real face. Only detections whose box center lies inside a `--keep` box are restored, and every other area keeps the original pixels.
- With several faces, give one `--keep` per face.
- If it is hard to tell whether a box is a face, zoom into that area with grid_measure.py.
- Add the excluded detection boxes and the `--keep` boxes to the adoption record.

```
PY scripts/face_fix.py in.png out_face.png --keep 212,40,286,130
```

### 4x result restoration

GFPGAN and SD 1.5 inpainting redraw a face at a fixed size and paste it back at the original size. When a face is small at the working size, the restored face is also shrunk small and then goes through final upscaling. Depending on the model, the restoration effect then does not survive or new defects such as blotches around the eyes appear. On the 4x result of final upscaling the same face is four times larger, so the restoration result is shrunk less. Some models get clearer facial features from working-size restoration. Therefore apply face restoration at the working size first. Try 4x result restoration under the conditions below and compare it with the working-size restoration path.

- Apply 4x result restoration only to requests where final upscaling was chosen. If final upscaling is none, use working-size restoration only.
- The target is every adopted image that received working-size restoration with GFPGAN or SD 1.5 inpainting. A restoration that uses Precise or Graphic, including the tools joined to it with a plus, runs at the working size only, because it takes long. Try it after the post-upscaling recheck even when no face defect shows. Which restoration path gives the better result depends on the pixel size of the face and on the image. At the optimized resolution, the precise, high-quality, and graphic presets generate at a small size, so their results vary widely from image to image. With high quality they vary especially widely.
- Face anomalies that final upscaling creates (such as blotches around the eyes) are also filtered out by this comparison, because 4x result restoration runs regardless of the defect judgment of the post-upscaling recheck.
- The same conditions apply to always-on restoration and to response stage 3. It redraws only the face of the existing image, so try it before regeneration and before region redrawing.
- Spares in candidate mode do not go through the post-upscaling recheck, so they use the working-size restoration path only.

1. Run finalize.py with `--x4-out` on the image before face restoration to produce an unrestored 4x result. Keep the trimming and region redrawing results as they are. If the working-size restoration result has no 4x result yet, produce one the same way.
2. Run face restoration on the unrestored 4x result. Check for false face detections the same way. Coordinates are those of the 4x result. For SD 1.5 inpainting, multiply the box coordinates used at the working size by 4 and give the same prompt, seed, and strength. A face on the 4x result is often larger than the redrawn size and is enlarged before it is pasted, so add `--sharpen`. Apply tools joined with a plus to the 4x result in the same order.
3. Enlarge the face regions of the unrestored 4x result, the 4x result of the working-size restoration, and the 4x result restoration with grid_measure.py and compare them. Adopt the result with the fewest defects under the visual check criteria. If the defects are equal, adopt the result with sharper pupils, lashes, and teeth. On a face that shows no defect, the two paths differ in how much of the restoration effect remains. If the sharpness is also equal, keep the working-size restoration path.
4. If 4x result restoration is adopted, run finalize.py with `--x4-in` to produce the target-size result. Final upscaling is not applied again, so the texture does not accumulate.
5. If a defect remains in the adopted result, use the next tool of the combination. Without a next tool, proceed to the next step of defect handling.
6. If the working-size image is changed after 4x result restoration is adopted, start again from step 1.

```
PY scripts/finalize.py adopted.png final.png --size 768x1024 --x4-out adopted_x4.png
PY scripts/face_fix.py adopted_x4.png adopted_x4_face.png      # GFPGAN
PY scripts/region_fix.py adopted_x4.png adopted_x4_face.png 976,260,1308,728 "{the prompt used at the working size}" 42 0.65 --sharpen      # SD 1.5 inpainting
PY scripts/finalize.py adopted.png final.png --size 768x1024 --x4-in adopted_x4_face.png
```

- Add the restoration path (working size or 4x result) and the comparison result to the adoption record.

## Region redrawing

If the whole image is satisfactory except for one defect, redraw only that part. Examples: a broken glasses frame, a missing strap, tangled bicycle spokes.

The model follows the region redrawing method (`region_method`) of the pre-generation questions. A face follows the face restoration tool (`face_tool`). A partial change of an input image follows the answer on the partial change method.

| Method | Model | Characteristics |
|---|---|---|
| Basic method (`basic`) | SD 1.5 inpainting | Fast. Takes a prompt that describes the result and a strength |
| Precise (`precise`) | FLUX.2 klein 4B | Takes minutes per image. Takes a sentence that tells what to change and no strength. Draws fingers and complex shapes more accurately |
| Graphic (`graphic`) | MOSS-Image | Takes minutes per image. Takes an instruction and no strength, as Precise does. Can write text again where it was erased |

- For a part of an image generated or edited with Graphic, Precise is recommended. For other images, the basic method is recommended.
- For writing text again after wrong letters were erased, use Graphic whatever the answer on the region redrawing method is (the text on object surfaces section of text.md). If Graphic has not been downloaded, state the size in one line before running it.

### Basic method

- Extending: fixes that continue an existing shape, such as a broken frame or a strap that vanishes halfway, use strength 0.65. At 0.85 the shape is drawn over itself and the result deteriorates.
- Covering: fixes that put another material over skin, such as covering exposed skin with fabric or lengthening a short sleeve, use strength 1.0. Lower strengths follow the original colors and the material does not change.
- Face: use strength 0.65 when the answer on the face restoration tool holds SD 1.5 inpainting. At 0.85 and above, the look and the skin color change a lot. Fit the box to the face outline and exclude hair where possible. Hair and lighting inside the box are redrawn too and can change color from the original. In the prompt, describe the age range, the skin color, the expression, the head direction, the lighting, and the style as the original shows them.
- Measure box coordinates with the grid from grid_measure.py. For extending, keep the box tight around the defect. For covering, make it wide enough to show the fabric to continue on both sides.
- Parts attached inside the box (a mudguard, an object in a hand) disappear, so exclude them from the box.
- Describe only the desired result in the prompt, for example `thin gold metal sunglasses frame, round lens rim continuing into a straight temple arm, photorealistic`. Do not name what should be removed.
- The model input is a square no larger than the image's short side. If the box is longer than that on a wide trimmed image, region_fix.py stops with `BOX_TOO_LARGE`. Split the box and run each part.

```
PY scripts/region_fix.py in.png out_region.png 387,173,460,267 "thin gold metal sunglasses frame, round lens rim continuing into a straight temple arm, photorealistic" 42           # extending, default strength 0.65
PY scripts/region_fix.py in.png out_region.png 313,260,377,347 "white cotton t-shirt sleeve fabric covering the upper arm, soft fabric folds, photorealistic" 42 1.0      # covering
PY scripts/region_fix.py in.png out_region.png 117,167,227,267 "a natural open human hand with five fingers, palm facing the camera, photorealistic" 42 0.85          # fingers, when selected
PY scripts/region_fix.py in.png out_face.png 244,65,327,182 "a natural face of a man with short dark hair, serious closed mouth, two symmetrical clear eyes, straight nose, dim office light, photorealistic" 42 0.65      # face
```

### Precise

```
PY scripts/region_fix.py in.png out_region.png 176,48,372,322 "Repair the face. Draw clear and natural facial features with two symmetrical eyes, a nose and a mouth. Keep the same person, the expression, the head direction, the hair, the lighting and everything else unchanged." 42 --preset flux2-klein-4b --face
```

- A run takes from several minutes to tens of minutes, so start it with the background execution the runtime environment provides and monitor the log. If the agent environment can be reset between conversation turns, finish the run and the wait within the same turn.
- The model sees only the area cut out around the box. Name only what is visible in that area, and state both the repaired state and what to keep. Leave out wording that refers to something outside the area, such as the person on the right.
- Include the whole defective part in the box. For a face, set the box from the forehead to the chin. Measuring coordinates and splitting a large box work as in the basic method.
- The face is drawn anew, so its look, expression, and skin tone can change. State the expression to keep in the prompt as it is visible (an open mouth, visible teeth, the direction of the gaze, and the like), for example `She smiles with slightly open lips and her upper teeth are visible.` For a profile, name only the features that are visible. Open the result next to the original and compare.
- If the box reaches over a smooth background such as a sky or a wall, check at the original size whether a rectangle of a different color is visible. If it is, narrow the box or change the seed and run it once more.
- If an arm or a wrist crosses the edge of the box, check that the redrawn part continues into the original. If it looks displaced, widen the box along the arm and run it once more.
- The resolution follows the value in the answer on the region redrawing method (`region_resolution`). When Precise restores a face, give `--face` for the face box to apply the resolution in the answer on the face restoration tool (`face_resolution`). A partial change of an input image follows the answer on the generation resolution. If the area of the box and its margin is larger than the redrawn size, the result is enlarged and becomes blurry, and a higher resolution reduces this blur. If the area is smaller, the result is reduced, so the resolution has little effect.
- The generation setting follows the recorded value if the image was generated with Precise, and the optimized setting if another model generated it, because the user's answer is a value of the model that generated the image.

### Graphic

Apply the rules of the Precise section on background execution, boxes, prompts, checking the result, the resolution, and the generation setting as they are, and give `moss-image` to `--preset`. The points below apply to Graphic only.

- The optimized resolution is 512x512.
- Compare the color of redrawn skin with its surroundings at the original size. If a difference shows, change the seed and run once more.
- Before writing text again, erase the wrong letters first (the text on object surfaces section of text.md).

## Finger and limb redrawing

For requests with a person where the defect policy is automatic or ask each time, the same questions ask whether to use it, once for fingers and limbs (`finger_inpaint`) and once for toes (`toe_inpaint`). The recommendation is off for both, and before listing the choices the question states that the shape and the pose can change and that the results vary.

- Even when selected, exhaust stage 1 seed changes, edge trimming, and stage 2 workarounds first. Then apply it once at stage 3.
- If the defect remains, do not repeat it with other strengths or seeds. Go to the stage 4 composition workaround.
- The shape and the pose can change significantly, so even in automatic mode present before and after side by side and ask whether to adopt. This comparison is required, so without a display path remove the on choice from the pre-generation questions (display path judgment in the delivery section of SKILL.md).
- In candidate mode, apply it only to adopted candidates.

| Defect | Method | Reason |
|---|---|---|
| A hand that overlaps nothing | The answer on the region redrawing method | Precise draws the fingers more clearly. With the basic method, fingers sometimes merge or the size of the hand changes |
| A hand that holds an object | Precise or Graphic, excluded if the answer is the basic method | The basic method erases or changes the object inside the box |
| Toes | The answer on the region redrawing method | A choice for users who would like to try it. In the tests of this skill, the success rate of correcting toe defects was extremely low |
| An extra limb, a missing or transparent limb | The basic method, whatever the answer is | The basic method fills only the box. Precise decides the position of the limb itself, so it often draws outside the box or leaves a part |

Exclude two overlapping hands even when the user selected this tool.

- For a hand with the basic method, the strength is 0.85. At 0.65 the wrong finger count stays, and at 1.0 the whole hand changes into another pose and no longer connects to the arm. Set the box from the fingertips to just before the wrist and describe the desired result in the prompt.
- For a hand with Precise or Graphic, include the whole hand and the wrist in the box, and the object if the hand holds one. State the number of fingers and the thumb, the direction of the palm, the connection to the wrist, the skin tone of the arm, and what to keep. Leave out the names of light colors, because they are sometimes applied to the skin too strongly.
- For toes, apply the rules for hands to the foot. Set the box from the toe tips to just before the ankle for the basic method, and around the whole foot and the ankle for Precise and Graphic. In the prompt, state five toes, the position of the big toe, the direction of the foot, and the skin tone of the leg.
- For a limb, the strength is 1.0. A missing limb often lacks its hand or foot as well, so redraw the limb together with the hand or foot. Set the box from where the limb starts or breaks off to the fingertips or the toe tips. To erase it, describe the background that should be visible there. To draw it, describe the limb with its hand or foot and the background. A foot drawn this way belongs to the limb repair, so draw it whatever the answer on toes is.
- If the answer is Precise or Graphic, the model of the basic method is downloaded on the first run. State the size in one line.

```
PY scripts/region_fix.py in.png out_region.png 450,150,503,243 "Repair the raised hand. Draw one natural human hand with four fingers and one thumb, five digits in total, all clearly separated, palm facing the camera, correct joints, connected to the wrist. Match the skin tone of the arm. Keep the arm, the background, the light, the focus of the photo and everything else unchanged." 42 --preset flux2-klein-4b   # hand, Precise
PY scripts/region_fix.py in.png out_region.png 272,170,372,218 "blurred park trees in daylight, photorealistic" 42 1.0      # erase an extra arm, basic method
PY scripts/region_fix.py in.png out_region.png 185,335,255,485 "a bare lower leg and foot on a wooden floor, indoor daylight, photorealistic" 42 1.0      # draw a missing leg, basic method
```

## Checking and recording

- Open the post-processed result next to the original and check that the defect is resolved, that the texture at the boundary matches, and that the style has not changed. Then adopt it.
- The strengths and settings in the scripts are recommended values. If you change one, record the new value and the reason in the adoption record.
- Add the defect post-processing policy, face restoration scope, face restoration tool, finger and limb redrawing choice, region redrawing method, tool, strength, box coordinates, and seed to the adoption record.

## Installation

Install only when post-processing is selected, and before any other post-processing work.

```
PY -m pip install --no-cache-dir --extra-index-url https://download.pytorch.org/whl/cpu gfpgan   # when the answer on the face restoration tool holds GFPGAN
PY scripts/patch_basicsr.py                                                                      # once, right after installing
PY scripts/patch_torch_load.py                                                                   # once, right after installing
```

- SD 1.5 inpainting, Precise, and Graphic use the same packages as generation (diffusers, transformers, accelerate, peft, huggingface_hub), so no extra installation is needed. Only the model is downloaded on first use.
- Pass the CPU index with `--extra-index-url` when installing the GFPGAN packages. basicsr builds from source during installation and downloads torch again into a separate build environment. Without the index it downloads a CUDA build of torch and related packages totaling several GB, which can exhaust the disk. The torch and torchvision installed in the setup section meet the requirements of gfpgan, so they stay as they are.
- patch_basicsr.py replaces a module path that torchvision removed, only inside the basicsr package. It modifies no other package.
- patch_torch_load.py passes `weights_only=False` to the `torch.load` calls inside the gfpgan and facexlib packages so that they still read legacy-format weights, which recent PyTorch refuses by default. It modifies no other package.
- If the gfpgan install fails with `KeyError: '__version__'`, the version reader in basicsr's setup.py is at fault (seen on Python 3.13 with basicsr 1.4.2). Apply the steps below only in that case.
  - `pip download` runs the same setup.py, so download the basicsr source archive (.tar.gz) directly from PyPI. `https://pypi.org/pypi/basicsr/json` lists its URL. Extract it into a temporary folder.
  - In `get_version()` of setup.py, pass a new empty dict to `exec` as its globals, and read `__version__` from that dict instead of `locals()`.
  - Install from the extracted folder with `PY -m pip install --no-cache-dir --extra-index-url https://download.pytorch.org/whl/cpu <folder>`, then run the gfpgan install again.
  - Delete the temporary folder afterwards.
  - If the install still fails, try once more with an earlier Python (3.12 or 3.11, both confirmed to install). Recreating the virtual environment deletes it, so ask the user first. If no earlier Python exists or the install fails again, explain the reason and offer possible alternatives, such as another face restoration tool that needs no extra installation.

## Cleanup

Delete the post-processing caches only when disk space runs low or the user asks for it (the resources and cache section of SKILL.md).

```
PY scripts/cache.py delete face
PY scripts/cache.py delete inpaint
```

If the user asks to remove the packages as well, run `PY -m pip uninstall gfpgan basicsr facexlib`. Only packages inside the virtual environment are removed.

## Validation

After upgrading a tool or package, produce defects intentionally with the prompts below, apply the tool, and compare before and after. Defects differ between model and package versions even with the same prompt and seed, so if no defect appears, change the seed until you find a sample with one.

| Tool to check | Prompt | Check for |
|---|---|---|
| Face restoration (distortion) | a businessman pointing his finger toward the camera, arm extended forward, waist up shot, office at night, photorealistic | Less asymmetry with the look preserved |
| Face restoration (blur) | a young woman smiling, waist up portrait, office daylight, photorealistic | Sharper pupils and teeth |
| Face restoration (non-frontal) | a middle aged man in three quarter view, waist up portrait, city street daylight, photorealistic | Whether the features shift toward a frontal look, texture errors |
| Small faces and hands | a construction worker in a safety vest holding a power drill, building site, full body, hands visible, photorealistic | Whether a small face gets restored, the hands and the tool |
| Broken limb connections | a gymnast in a handstand pose, one leg extended, gymnasium floor, full body, hands and feet visible, photorealistic | Confirms a defect post-processing cannot fix |
| Finger and limb redrawing | a woman waving her open hand at the camera, waist up, bare hands visible, park daylight, photorealistic | Finger count, changes in hand size and pose |
| Extending | close up portrait of a woman wearing thin metal frame sunglasses, three quarter view, daylight street, photorealistic | The broken frame joins without being drawn twice |
| Covering | a young woman in a plain white t-shirt standing on a daylight street, waist up, photorealistic | The sleeve extends as fabric, visible seams |
| Precise objects | a bicycle leaning against a brick wall, side view, full wheels visible, daylight, photorealistic | Rims and spokes are rendered cleanly |
