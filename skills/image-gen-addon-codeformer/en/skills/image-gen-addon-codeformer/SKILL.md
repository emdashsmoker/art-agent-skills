---
name: image-gen-addon-codeformer
description: "Add-on that adds CodeFormer to the face restoration of the image-gen skill. If installed, it adds CodeFormer choices to the face restoration tool item of image-gen's pre-generation questions and changes image-gen's face restoration so that asymmetric faces and misplaced features are corrected with CodeFormer. Whenever the image-gen skill generates an image with a person, or restores, fixes, or corrects a face, and this add-on is installed, always load it together with image-gen. It does not function without the image-gen skill. CodeFormer is distributed under a license that allows non-commercial use only (S-Lab License 1.0), so obtain the user's consent in the pre-generation questions."
license: GPL-3.0-or-later with an output exception. Terms in LICENSE and NOTICE.md
---

# image-gen add-on: CodeFormer face restoration

> This English edition is a translation of the Korean original. Its behavior may differ from what the original intends.

This add-on extends the face restoration of the image-gen skill. image-gen sharpens blurry faces with GFPGAN, but faces with misplaced eyes or left-right asymmetry follow the original and retain part of the defect. CodeFormer reconstructs the face from a learned dictionary of face parts (a codebook), so it also corrects asymmetry judged as a defect and misplaced features. A lower fidelity weight w makes the reconstruction rely more on the dictionary of face parts and gives a stronger correction, and a higher one preserves more of the original look.

If loaded together with image-gen, the pre-generation question rules below always apply. The other rules replace the matching rules of image-gen when the answer on the face restoration tool holds CodeFormer. Rules not mentioned here follow image-gen unchanged.

## Terms of use

CodeFormer is distributed under the S-Lab License 1.0. The license allows use and redistribution for non-commercial purposes only and requires anyone with a commercial purpose to contact the authors. Include this condition as one line in the pre-generation questions and obtain consent in the same answer (pre-generation questions section). image-gen completes all questions before generation so that automatic progress is not interrupted, so do not ask again at installation time. If the user declines or states that the purpose is commercial, do not use this add-on and continue with image-gen alone. In that case record the tools of the answer without CodeFormer, or GFPGAN if none is left, and tell the user the recorded tool in one line.

- License text: https://github.com/sczhou/CodeFormer/blob/master/LICENSE
- Package: codeformer-pip (https://github.com/kadirnar/codeformer-pip), which states the same license.

## Changed rules

### Pre-generation questions

Add two CodeFormer choices to the end of image-gen's face restoration tool item. The item numbers, the conditions of other items, and the recommendation marks are the same as in image-gen.

- Ask under the same condition as image-gen's face restoration tool item.
- Add combinations with CodeFormer to the examples of the combination choice. The user can combine CodeFormer with the other tools freely.
- Add the one-line terms of use to this item's description. Selecting a CodeFormer choice or a combination with CodeFormer counts as consent.
- If the request already names CodeFormer together with its strength (stepwise or aggressive), do not ask for the choice. Still present the one-line terms of use and confirm consent in the same questions.
- For delegated answers, present image-gen's recommended combination as it is. Its face restoration tool is GFPGAN, so it does not state the terms of use.

Example (add to item 5 of image-gen's example, and continue the choice letters after the last choice of image-gen):

> 5. [Face restoration tool] (after image-gen's item description) CodeFormer is distributed under a license that allows non-commercial use only (S-Lab License 1.0). Selecting j or k, or naming CodeFormer in a combination in i, indicates that you agree to this condition. For a commercial purpose, or if you do not agree, select a choice without CodeFormer. For a person whose face is turned at an angle or to the side, CodeFormer uses w=0.5.
>    i) Combination: (after image-gen's examples) 5-i GFPGAN, then CodeFormer if it fails; 5-i CodeFormer, then SD 1.5, Precise, or Graphic if it fails; 5-i SD 1.5, then CodeFormer on its result
>    j) CodeFormer, stepwise: corrects blur, asymmetry, and misplaced features with CodeFormer only. Starts at w=0.5 and lowers to 0.25, then 0.0, while a defect remains. Downloads about 0.8GB on the first run
>    k) CodeFormer, aggressive: corrects in one pass with w=0.0 from the start. The look of the face may change from the original. The download size is the same as for j

If the answer holds CodeFormer, run image-gen's preflight.py, then run this add-on's record script right after it. In image-gen's `--face-tool`, give the tools without CodeFormer in the same order, or `gfpgan` if none is left. The record script changes `face_tool` in the same record to the whole answer with CodeFormer and adds the strength. Run it again whenever image-gen's record is rewritten.

```
PY scripts/preflight_codeformer.py --out ./outputs --face-strength stepwise --user-reply "1-b, 2-c, 3-a, 4-b, 5-j, 6-a-a, 7-d, 8-b, 9-c, 10-a, 11-a, 12-b, 13-a"
PY scripts/preflight_codeformer.py --out ./outputs --face-tool gfpgan,codeformer --face-strength stepwise --user-reply "1-b, 2-c, 3-a, 4-b, 5-i GFPGAN, then CodeFormer if it fails, 6-a-a, 7-d, 8-b, 9-c, 10-a, 11-a, 12-b, 13-a"
```

- `scripts/` is the scripts folder inside this add-on's folder. `PY` is the Python of image-gen's virtual environment.
- Give `--face-tool` only for a combination, joined with commas and pluses as in image-gen, for example `gfpgan,codeformer` or `codeformer,sd15`. If the combination holds Precise (`precise`) or Graphic (`graphic`), record that tool and `--face-resolution` with image-gen's preflight.py first.
- `--face-strength` is `stepwise` for stepwise and `aggressive` for aggressive. If a combination names no strength, use stepwise and tell the user in one line before generating.
- If the answer does not hold CodeFormer, or the user states that the purpose is commercial, do not run the record script. From then on, do not use this add-on and continue with image-gen alone. image-gen's generation scripts work without this add-on's record.

### Restoration procedure

The restoration procedure of CodeFormer is the same as the GFPGAN procedure of image-gen. Every step and condition that the image-gen documents state for GFPGAN also applies to a face restored with CodeFormer, because those documents name only the tools that image-gen provides.

- 4x result restoration: when final upscaling was chosen, run image-gen's 4x result restoration on every adopted image restored with CodeFormer. Apply CodeFormer to the 4x super-resolution result of final upscaling, compare it with the working-size restoration path, and adopt the result with fewer defects. A combination that joins Precise or Graphic and CodeFormer with a plus is restored at the working size only, in either order, as in image-gen. The rule to run it even when no face defect shows, the images to compare, the adoption criteria, and the order of the steps are the same as in image-gen.
- Checking the restored image: check for false face detections, compare a non-frontal face with the original, and compare before and after in non-photographic styles by the same criteria.
- Scope: the order of always-on restoration, the scope in candidate mode, and the order of a combination are also the same. In a combination, use the tool after CodeFormer when a defect remains after every w that the rules below allow.
- Rules specific to CodeFormer: the choice of the tool and w, the script, and the installation follow the sections below. Replace face_fix.py in image-gen's commands with face_fix_codeformer.py of this add-on and give w.

```
PY scripts/face_fix_codeformer.py adopted_x4.png adopted_x4_face.png 0.5   # 4x result restoration, the same w as working-size restoration
```

### Choosing the face tool

If the answer on the face restoration tool is CodeFormer alone, use CodeFormer only, whatever the face restoration scope and the kind of defect are. For a combination, follow the tools and the order the user named. In both cases, choose the w of CodeFormer by the table and the rules below.

| Face before restoration | Starting value of w |
|---|---|
| A defect is visible (blur, asymmetry, misplaced features, and the like) | The starting value of the selected strength (0.5 for stepwise, 0.0 for aggressive) |
| No defect is visible (always-on scope) | 0.5 |

- If a defect remains after every w that the rules below allow, use the next tool of the combination. Without a next tool, proceed to image-gen's next response stage.
- To choose w for the always-on scope, examine the angle of the face and any defect in the generated original before restoration. The face defect judgment after restoration follows image-gen's rules.
- Stepwise starts at w=0.5 and lowers to 0.25, then 0.0, while a defect remains. A lower w changes the original look more, but resolving the defect takes priority.
- Restoring again with a lower w is a defect repair in image-gen's stage 3. In candidate mode, restore again with a lower w on adopted images only. Follow image-gen's stage 3 rules as they are, including the defect post-processing answer. With defect post-processing set to workarounds only, do not lower w, and use the next tool of the combination. Without a next tool, proceed to image-gen's next response stage.
- When restoring again with a lower w, do not apply it to an image that was already restored. A result restored again from a restored image cannot be reproduced from the recorded w. In a combination that applies CodeFormer to the result of the tool before it, use that result as the input every time.
- The same rules apply to the tool and w of 4x result restoration. When lowering w in 4x result restoration, use the 4x result before CodeFormer was applied as the input.
- Use the same w on the working-size restoration path and the 4x result restoration path that image-gen compares. With different w values, it cannot be told whether a difference between the two results comes from the path or from w.
- When the conditions of image-gen's 4x result restoration are met, finish 4x result restoration and the comparison at the current w before lowering w. A comparison that keeps w preserves more of the original look. If a defect remains in the result adopted by the comparison, lower w by one step, run the restoration on both paths again, and compare.
- At w=0.0 the face can look like a different person. If the same person appears in several images, compare them.
- CodeFormer has the same problem of restored faces becoming photographic in non-photographic styles. Follow image-gen's rules for non-photographic styles as they are, such as the before-and-after comparison, the direct choice without a display path, and comparing only the adopted image in candidate mode.
- CodeFormer has the same problem of non-frontal faces coming out with unnatural features or texture errors after restoration. Follow image-gen's non-frontal face rule as it is, such as the comparison of the original and the restored image, adopting the one with fewer defects, and judging without asking the user.
- For a non-frontal face (a face in a three-quarter view or profile), do not lower w below 0.5. Use w=0.5 even when the selected strength is aggressive, and if a defect remains at w=0.5, use the next tool of the combination or proceed to image-gen's next response stage. At w=0.0, CodeFormer rebuilds the face only from the dictionary of face parts, learned mostly from frontal photographs, without the features of the input face. CodeFormer's path has a face detection confidence threshold of 0.8, so it also restores faces with lower confidence than image-gen's GFPGAN path (0.97) accepts.
- Exclude the natural asymmetry that a face angle creates (such as the far eye looking narrower) from correction, and do not treat it as a defect when choosing or lowering w. image-gen's definition of a shape problem does not count differences that the angle of the face explains as defects.
- On a severely broken face, CodeFormer may fail to reconstruct it and change only the texture.
- Areas outside the face, and hands, remain as in the original. Hand defects are not corrected.

```
PY scripts/face_fix_codeformer.py in.png out_face.png 0.5
```

- The package saves inputs with a short side under 512px at an enlarged size, so the script resizes the result back to the input size. Trimmed working images keep their size and grid coordinates before and after restoration.
- The `detections` field of the output JSON and `--keep` take the same form as in image-gen's face restoration script. Box coordinates are in pixels of the input image. The check for false face detections follows the image-gen procedure as it is. The CodeFormer path has a lower detection confidence floor, so it is more likely than the GFPGAN path to detect an area that is not a face. Give `--keep` after w (for example `in.png out_face.png 0.5 --keep 212,40,286,130`).
- Add the selected strength and the w used to the adoption record.
- Face restoration runs on the CPU, and it is accelerated automatically when a PyTorch build for an NVIDIA or AMD GPU is installed as the GPU acceleration section of image-gen says. With `--device cpu` it runs on the CPU. `device` in the output JSON records the device that was used.
- Exit codes follow image-gen's failure table: 2 for an argument error or a missing input file, 4 when codeformer-pip is not installed.

### Installation

If the answer on the face restoration tool holds CodeFormer, install it. If the answer is a combination with GFPGAN, finish image-gen's GFPGAN install first. If the answer is CodeFormer alone, do not install GFPGAN, even though image-gen's `--face-tool` was given `gfpgan`.

```
PY -m pip install --no-cache-dir --extra-index-url https://download.pytorch.org/whl/cpu codeformer-pip
PY <image-gen folder>/scripts/patch_basicsr.py   # only when GFPGAN was installed
PY scripts/patch_codeformer.py
```

- The CPU index is passed for the same reason as in image-gen's GFPGAN install.
- patch_basicsr.py edits the basicsr package that is installed with GFPGAN, and it stops when basicsr is missing. For an answer without GFPGAN, skip the GFPGAN install and this command.
- patch_codeformer.py deletes the `torch.jit.script` decorator, which PyTorch no longer provides, only inside the codeformer package, and passes `weights_only=False` to the same package's `torch.load` calls so that they still read legacy-format weights, which recent PyTorch refuses by default.
- Reinstalling codeformer-pip undoes these edits, so if a `torch.jit` attribute error or a `weights_only` error appears while importing codeformer or loading its weights, run this script and try again.
- If the answer is a combination with GFPGAN and GFPGAN cannot be installed, explain the reason and offer possible alternatives, such as proceeding with the other tools of the combination.
- On import, codeformer-pip downloads weights (about 0.6GB) under the current folder and writes results to `output/out.png`. Its face helper would also download the detection and parsing weights again into the package's install folder. face_fix_codeformer.py changes its working folder to a `codeformer` folder inside image-gen's cache folder and points the face helper to the same folder before importing it. All weights are stored in that one folder, and no files are created in the user's folders, the skill folder, or the virtual environment.
- The weights are downloaded from the releases of the GitHub repository `sczhou/CodeFormer`. If the runtime environment has a tool that attaches a GitHub repository to the session, call it before the first run. Pass the owner `sczhou` and the repository name `CodeFormer` as separate values. Follow any access route the tool's reply specifies. Skip this step when no such tool exists or the call is refused.

### Cleanup

```
PY scripts/face_fix_codeformer.py --cleanup
PY -m pip uninstall codeformer-pip
```

- The conditions for deletion are the same as in image-gen. Delete the cache folder only when disk space runs low or the user asks for it, and the package only when the user asks for it.
- `--cleanup` deletes only the `codeformer` folder inside image-gen's cache folder. image-gen's `cache.py delete all` also deletes that folder.
