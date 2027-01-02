# Text in images: question, layout draft, check, text overlay

The procedure for putting text inside an image. Read it before the pre-generation questions when the request needs text inside the image, such as a diagram request, a poster or a cover with wording, or letters on a sign or a blackboard. For a diagram request drawn as a substitute picture, follow composition.md in place of this file.

## Text by model

| Preset | Text | Position of the text |
|---|---|---|
| Graphic | English is mostly correct, and some Korean syllables are wrong | A layout draft sets a box for each piece of text |
| High quality, Precise | Short English appears correctly, and Korean and long sentences are often wrong | Described in the sentences of the prompt |
| Standard, Light, Flat | No readable text | Not applicable |

- The model choices for a request that needs text are Graphic, High quality, and Precise, with Graphic recommended.
- Where none of the three presets can run, do not ask this item. Give the reason in one line, continue a diagram request with the substitution procedure of composition.md, and generate any other request as a picture without text. Text can still be added to an empty area of the finished image with `--box` of text_overlay.py.

## Question

Write the item on text inside the image of the pre-generation questions in SKILL.md by this section. Text drawn by a model varies from run to run and correcting it takes time, so the user chooses who draws it.

- Ask one item for Korean and English together. Order the choices as a) off, b) on. Off is the default.
- If the request already names who draws the text, leave the item out and record that value.
- If the wording is not settled, ask for the wording to put in the image in the same message.

Example that follows item 10, the generation resolution, in a request with objects only:

> 11. [Text inside the image] Text drawn by the model can be misspelled or smeared. This happens more often with small text and long sentences, and errors can remain after correction.
>    a) Off (default): the model leaves the places for the text empty and a program draws the text. You receive the finished image, the picture without text, and the file with the text positions, so you can also edit the text yourself in an editing tool
>    b) On: the model draws the text itself. I check every letter against your wording, and if any is wrong, a program redraws all text in the image. Suited to text that follows a surface, such as a sign, clothing, or a blackboard

Record the answer with `--visible-text` in `preflight.py`.

```
PY scripts/preflight.py --out ./outputs --subject other --display available --enhance general --trim same --candidates 1 --upfront-workaround off --regen-scale 1 --preset moss-image --gen-setting optimized --resolution optimized --visible-text --text-render off --user-reply "{user reply}"
```

## Layout draft

A layout draft is a JSON file with a description of the whole picture and a box for each element. Use it for requests that place several pieces of text at set positions, such as architecture diagrams, infographics, and posters. Only the graphic preset reads a draft. Generate a request with little text and no exact position, such as a sign in a photo, from the sentences of a prompt.

```json
{
 "width": 768, "height": 432, "bbox_coord_space": "abs", "bbox_format": "xyxy",
 "summary": {"canvas": "single", "caption": "A clean flat diagram on a white background in navy and pale blue. A title is at the top. Two rounded panels sit side by side, joined by one arrow."},
 "items": [
  {"label": "text", "caption": "Large bold navy title centered at the top.", "text": "DATA PIPELINE", "bbox": [184, 24, 584, 76]},
  {"label": "text", "caption": "A flat pale blue rounded rectangle with bold navy centered text.", "text": "Collect", "bbox": [64, 168, 304, 264]},
  {"label": "text", "caption": "A flat navy blue rounded rectangle with bold white centered text.", "text": "Analyze", "bbox": [464, 168, 704, 264]},
  {"label": "object", "caption": "Navy arrow pointing right.", "bbox": [324, 200, 444, 232]}
 ]
}
```

- `width` and `height` are multiples of 16, and their ratio becomes the ratio of the result. Choose a ratio from 1:2 to 2:1.
- `bbox` holds pixel coordinates `[left, top, right, bottom]` with the origin at the top left. Write them for the size of the draft. generate_sdcpp.py converts them to the generation size, so the same draft works at every generation resolution.
- `label` is `object` for objects and shapes, `character` for people, and `text` for wording. A `text` item holds the wording to show in `text`, spelled as in the request. Write a line break in the wording as `\n`.
- A box sets only the area and draws no outline or shape. Describe the shape and its color, and the weight and color of the letters, in English in the `caption` of the item.
- Describe the composition, background, colors, and style of the whole picture in English in `summary.caption`. `canvas` is `single` for one scene, `multi_panel` for a picture divided into panels, and `collage` for a picture of collected pieces.
- Make the box of a text large enough for the size and the length of the wording. If the letters are too small to read, enlarge the box or shorten the wording.
- Give texts of the same role, such as the names of boxes in one layer, the same `caption` and the same box height. The text overlay gives one letter size to texts whose `caption` and box height match.
- Coordinates do not set how boxes are connected. Add arrows as items, and compare their directions and number with the draft after generation.
- More items make the prompt longer and the generation slower. State this in the pre-generation notice for a draft with many items.
- With an unknown field name or a box outside the canvas, the script stops with exit code 2 and names the location.

Save the draft in the same folder as the result, because the check, the text overlay, and a regeneration use it again. With a draft, give no prompt, `--ratio`, or `--image`.

```
PY scripts/generate_sdcpp.py ./outputs/stages.png --preset moss-image --layout ./outputs/stages_layout.json --seed 42
```

## Prompt

Without a draft, write the wording to show in double quotes inside the English prompt, together with the size, color, and position of the letters and the surface they are on. Keep the language and the spelling of the request without translating the wording. Escape the double quotes on the command line by the rules of the shell in use. For the graphic preset, the script passes parentheses and square brackets as they are written.

```
PY scripts/generate_sdcpp.py "A photorealistic photo of a small bakery storefront. A wooden sign above the door reads \"OPEN\" in large white letters." ./outputs/bakery.png --preset moss-image --ratio 4:3 --seed 42
```

## Text drawn by a program (off)

1. Write a layout draft and keep it as the original. Write it for a preset that cannot read a draft as well, to record the boxes of the text.
2. Make a second file for generation. Replace each `text` item of the original with an `object` item that describes an empty panel or empty space (example: `An empty flat pale blue rounded rectangle.`), and state in `summary.caption` that the picture holds no text (example: `There is no text, no letters and no numbers anywhere.`).
3. Generate the picture from the second file and finish defect handling and final upscaling. For High quality and Precise, describe the positions of the empty panels and spaces in the sentences of the prompt in place of a draft.
4. Place the text with the original draft.
5. Check the placed text, then deliver.

```
PY scripts/text_overlay.py ./outputs/stages_blank.png ./outputs/stages.png --layout ./outputs/stages_layout.json
```

## Text drawn by the model (on)

1. Generate from the original draft, or from a prompt that holds the wording.
2. Check all text in the image against the requested wording.
3. If everything matches, use the letters the model drew.
4. If any letter is wrong, finish defect handling and final upscaling, then replace all text as described in the next section.

## Check and replacement

- Open the image, compare each piece of text letter by letter, and write the result in the check record. Enlarge small letters with grid_measure.py.
- If even one letter is wrong, replace all text in the image. Replacing only a part mixes different typefaces in one picture.
- For an image generated from a layout draft, give the original draft to `--layout`. The boxes are converted to the size of the image, so the same draft works for an image enlarged by final upscaling.
- Measure the boxes with grid_measure.py if the image was generated without a draft, if trimming or cropping changed its ratio, or if the letters lie outside the boxes of the draft. Set a box around the whole text with some of the surface around it. For several pieces of text, write the image size (`width`, `height`) and the measured boxes in the `items` form of a draft and give that file to `--layout`, so that text of the same role gets one letter size.
- Check the replaced text again. If an error remains, correct the box or the wording and run again.
- Do not count a text replacement as a regeneration. Handle missing shapes, misplaced elements, wrong arrows, and the like as general defects.
- If text appears that was not requested, replace it with wording that suits the scene or erase it, and report it on delivery.

```
PY scripts/text_overlay.py in.png out.png --layout layout.json                                   # all text of the draft
PY scripts/text_overlay.py in.png out.png --box 412,153,556,277 --text "Trial run" --font brand.otf   # one text, in a font the user provided
PY scripts/text_overlay.py in.png out.png --box 412,153,556,277                                   # erase the text
```

| Argument | Use |
|---|---|
| `--font` | The font file the user provided. Without it, Pretendard Bold is downloaded once and used. If the wording holds characters the default font lacks, such as Chinese characters, give a font that has them |
| `--align left` | For text that lines up on the left, such as a list. The default is centered |
| `--color` | The color of the letters. Without it, the color of the old letters is kept, and an empty box gets a color that stands out from its surface |

### Text on object surfaces

text_overlay.py draws horizontal text on a flat surface that faces the viewer. Write text again with the model where a font cannot stand in for it, such as a tilted sign, folds of clothing, handwriting, or textured letters.

1. Erase the letters first. On an even surface, give only `--box` to text_overlay.py. On a tilted or textured surface, instruct region_fix.py to leave the surface without letters. The model copies wrong letters that are still there.
2. Write the wording again where the letters were erased.
3. Check the result. Small surfaces and Korean wording often come out wrong again. If the wording does not match after a change of the seed, offer the image with the text erased, or a shorter wording, as choices.

```
PY scripts/region_fix.py sign.png sign_blank.png 210,80,420,170 "Remove all letters from the sign and leave a clean, empty wooden surface. Keep everything else unchanged." 42 --preset moss-image
PY scripts/region_fix.py sign_blank.png sign_text.png 210,80,420,170 "Write \"OPEN\" on the sign in large white painted letters that follow its surface. Keep everything else unchanged." 42 --preset moss-image
```

## Delivery

- With off, deliver the finished image, the picture without text, and the original draft. The user can use the box coordinates of the draft to edit the text in an editing tool.
- With on, deliver the finished image and report the replaced wording and the font.
- Report the position and the wording of any misspelling or other text that remains.
- Add the path of the layout draft, the answer on text inside the image, and the font to the reproduction details.
