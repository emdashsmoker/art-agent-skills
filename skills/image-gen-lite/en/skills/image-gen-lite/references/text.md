# Text in the image: the text question, layout drafts, the text check, and the text overlay

This document describes the steps for a request that needs text in the image. Read it before the pre-generation questions when the request has wording to show in the image, such as a poster title, a sign, a cover title, the labels of a diagram, or writing on clothing or a blackboard. Who draws the text decides the question items, the prompt, the generation command, and the files to deliver. Steps this document does not cover follow SKILL.md as it is.

## Terms

| Term | Meaning |
|---|---|
| Model text | Text a model draws together with the image |
| Text overlay | text_overlay.py erases the text in a box and draws the wording with a font |
| Layout draft | A JSON file that states what to draw and the wording, look, and box coordinates of each text |
| Box | A rectangle given as `[left, top, right, bottom]` pixel coordinates from the top left |

## When this applies

- Use the wording in the spelling and language the user gave. If the request holds no wording, ask for it in one line after the first line of the pre-generation questions.
- Ask the text in the image item when Graphic, High quality, or Precise is the model in use or among the model choices. Standard, Light, and Flat do not draw readable text, so a request that uses only those three presets is generated without text. In that case, place the wording on the generated picture with `--box` of the text overlay if the user wants it.
- A diagram, an infographic, a poster, or another picture that places several texts at set positions is generated with the graphic preset and a layout draft. Only the graphic preset reads a layout draft.
- Model text has frequent misspellings in small text and long sentences, and Korean text has more misspellings than English text. The text overlay always draws the requested wording as it is.
- For a request that needs text, open the result image and check the text, whatever the answers on the candidate multiplier and the regeneration limit are. The text check and the text overlay correct an existing result, so they do not count as regenerations.
- A chart that reflects exact numbers and exact connections between elements are limits apart from text. If the direction or the number of the connectors differs from the request, state it at delivery.

## The question item

Place the item at the number after the generation resolution item. Korean and English text are asked as one item, and the default is off.

| Answer | `--text-render` | Who draws the text | Suitable requests |
|---|---|---|---|
| Off (default) | `off` | The model leaves the places of the text empty, and text_overlay.py draws every wording with a font | Text on a flat surface, as in diagrams, infographics, and posters |
| On | `on` | The model draws the text. It is checked against the requested wording, and if a letter is wrong, text_overlay.py draws every text again | Text that follows the surface of an object, such as a sign, clothing, or a blackboard |

- If the text of the request follows the surface of an object, mark on "(recommended)" and give the reason in one line. Text drawn with a font lies on a flat surface.
- Give the answer with `--text-render off` or `--text-render on` of generate.py. It is recorded in `text_render` of the output JSON, so include it in the reproduction details.
- If the user specified who draws the text, do not ask the item and use that value.

Example for questions where the model choice, the generation setting, and the generation resolution are items 1 to 3 (the candidate multiplier and the regeneration limit follow as items 5 and 6):

> 4. [Text in the image] Text drawn by the model can be wrong or smeared. This happens more often in small text and long sentences, and errors can remain after correction.
>    a) Off (default): the model leaves the places of the text empty and the program draws the text. You receive the finished image with the text, the picture without text, and the file of the text positions, so you can also edit the text yourself in an editing tool
>    b) On: the model draws the text itself. I check it against your wording letter by letter, and if a letter is wrong, the program draws every text of the image again. This suits text that follows the surface of an object, such as a sign, clothing, or a blackboard

## Layout draft

A layout draft states, for each box, what to draw, the wording, the look, and the coordinates. The graphic preset places the text and the objects at the boxes of the draft.

```json
{
  "width": 768,
  "height": 432,
  "bbox_coord_space": "abs",
  "bbox_format": "xyxy",
  "summary": {
    "caption": "A clean flat business diagram on a white background in navy and pale blue. A title is at the top. Two boxes are connected by one straight arrow from left to right."
  },
  "items": [
    {"label": "text", "caption": "Large bold navy title centered at the top.", "text": "Data flow", "bbox": [184, 14, 584, 62]},
    {"label": "text", "caption": "A flat pale blue rounded rectangle with bold navy centered text.", "text": "Collect", "bbox": [64, 180, 264, 260]},
    {"label": "text", "caption": "A flat pale blue rounded rectangle with bold navy centered text.", "text": "Analyze", "bbox": [504, 180, 704, 260]}
  ]
}
```

- Write `width` and `height` as multiples of 16. The ratio of the draft becomes the generation ratio, and the script scales the box coordinates to the generation size. Write the draft at a size that makes the coordinates easy to set, whatever the generation size is.
- Write `abs` for `bbox_coord_space` and `xyxy` for `bbox_format`. `bbox` holds `[left, top, right, bottom]` pixel coordinates from the top left and must lie inside the canvas.
- In `summary.caption`, describe the composition, the colors, and the style of the whole canvas in English. Describe the position and the direction of the connectors here as well, because coordinates do not set connections.
- Each entry of `items` has `label`, `caption`, and `bbox`. `label` is `object` for an object or a shape, `character` for a person, and `text` for text. In `caption`, describe in English the look and the colors of what that box holds.
- A `text` entry holds the wording to show in `text`. Write a line break as `\n`. Size the box to hold the length of the wording at its text size. For text too small to read, widen the box or reduce the layout.
- A box sets a position. Borders, panels, and colors are drawn as `caption` describes them.
- The script stops with exit code 2 for an entry with an undefined name, a size that is not a multiple of 16, or a box outside the canvas. Correct the entry the message names.
- More entries make the prompt longer and the generation time longer. State this in one line in the notice before generation.
- Keep the draft file in the folder of the result image. The text overlay and a regeneration use it again.

```
# Off: generate with the draft for generation, whose text entries are replaced with empty panels
PY scripts/generate.py --preset moss-image --layout ./outputs/diagram_blank.json --text-render off --out ./outputs --name diagram

# On: generate with the original draft
PY scripts/generate.py --preset moss-image --layout ./outputs/diagram_layout.json --text-render on --out ./outputs --name diagram
```

- Give `--layout` with the graphic preset, without `--prompt` and `--image`.
- When `--width` and `--height` are given together, the result is resized to that size. Give a size at the ratio of the draft so that no text place is cut off.
- Check the generation size and the converted prompt in `generation_size` and `prompt` of the output JSON.

## Steps for off

1. Write the layout draft and keep it as the original draft.
2. Write the draft for generation as a separate file. Replace each `text` entry of the original draft with an `object` entry that describes an empty panel or an empty space, and state in `summary.caption` that the picture has no text. Example: `A flat pale blue rounded rectangle, completely empty and plain.` for an entry, and `... without any writing. No text, no letters.` for the summary.
3. Generate the picture with the draft for generation. Candidate selection and regeneration follow the answers given.
4. Run the text overlay with the original draft to place every wording.
5. Deliver the picture without text, the finished image, and the original draft together.

- High quality and Precise do not read a layout draft. Generate with a prompt that describes the surface of the text as left empty, then measure the box of each text place in pixel coordinates on the result image. Write the measured boxes and the wording into a file for the text overlay (`width`, `height`, and the `text` entries of `items`) and place them with `--layout`. For a single wording, place it with `--box` and `--text`.

## Steps for on

1. Generate with the original draft, or with an English prompt that gives the wording in double quotes.
2. Check the text of the image against the requested wording as the text check section specifies.
3. If every text matches, use the model text as it is.
4. If a letter is wrong, replace every text of the image with the text overlay. Replacing only some would leave model text and a font together in one image. Use `--layout` if the image was generated with a layout draft, and boxes measured on the result image otherwise.
5. Write text that a font can hardly stand in for, such as handwriting, brush lettering, or a textured sign, again as the writing again with the model section specifies.
6. Check the result again and state the replaced wording in the delivery notice.

Write the prompt as follows, in addition to the prompt section of SKILL.md.

- Write the wording inside double quotes in the language and spelling of the request, and describe the position, size, and color of the text and the surface it lies on in a sentence. Example: `A photorealistic photo of a bakery storefront. A wooden sign above the door reads "BREAD & COFFEE" in white serif letters.`
- For the graphic preset, write parentheses and square brackets as they are. generate.py makes them pass as written. For High quality and Precise, put a backslash before `(`, `)`, `[`, and `]` inside the wording, because the engine reads these marks as weighting syntax.
- Write the instructions other than text (subject, style, color, framing) by the same rules as for a request without text.

## Text check

- Open the result image and check every text against the requested wording letter by letter. Enlarge the area of small text to check it.
- Record the result in one line for each wording. Example: `poster_01: text check ("Spring Festival" matches, "April 12" differs: the image shows "Aprll 12")`
- If text that was not requested appears in a broken form, replace it with wording that suits the scene or erase the text only, and state what you did at delivery.
- A missing box and a shifted position are defects apart from text. Generate again with another seed within the regeneration limit, and state at delivery what remains.

## Text overlay

text_overlay.py finds the text in a box, erases it with the color of the surface around it, and draws the new wording at the same place in the same color. In a box without text, it draws the wording in the center of the box in a color that stands out from the surface.

```
# Every wording of a layout draft
PY scripts/text_overlay.py ./outputs/diagram.png ./outputs/diagram_text.png --layout ./outputs/diagram_layout.json

# One wording, in a font the user provided
PY scripts/text_overlay.py in.png out.png --box 412,153,556,277 --text "Sample" --font brand.otf

# Erase the text only
PY scripts/text_overlay.py in.png out.png --box 412,153,556,277
```

- Apply the text overlay last, to the image saved at the delivery size. The script scales the boxes of `--layout` to the image size.
- An image cropped to a ratio other than that of the draft no longer matches the boxes of the draft. Measure the boxes again on the result image and write a file for the text overlay.
- Include the whole text and some of the surface around it in the box of `--box`. A border that touches the edge of the box and neighboring shapes stay as they are.
- `--layout` draws wordings of a similar height at the same text size, so text of the same role, such as titles and labels, shares one size.
- `--align left` draws the wording from the left of the box, for text aligned to the left such as a list. `--color` sets the text color, and without it the color of the old text is used.
- Give a font file the user provided with `--font`. Without one, the script downloads Pretendard Bold to the cache folder on first use and checks it by SHA-256. A font the user provides must hold every character of the wording.
- `texts` of the output JSON lists the drawn wordings in order.
- If a wording is longer than its box, the script stops with exit code 2. Widen the box or add a line break to the wording.

## Writing again with the model

For text that a font can hardly stand in for, erase the wrong text first and write it again with a partial change of the graphic preset. If the wrong text stays, the model follows it.

```
PY scripts/text_overlay.py in.png erased.png --box 412,153,556,277
PY scripts/generate.py --preset moss-image --image erased.png --task region --prompt "Write \"Spring Festival\" on the blank wooden sign in white brush lettering. Keep the sign, the wall and everything else unchanged." --out ./outputs --name sign_rewritten
```

- In the prompt, instruct the wording, the look and the color of the text, and the elements to keep. A partial change can alter the whole picture slightly, so open it next to the original to check.
- Check the text written again as the text check section specifies. If a misspelling remains, ask the user whether to replace the text with the text overlay.
- Where the graphic preset cannot run, replace the text with the text overlay.

## Delivery

- Off: deliver the finished image, the picture without text, and the original draft together. The picture without text and the original draft serve a user who places the text in an editing tool.
- On: deliver the finished image. If text was replaced, state the replaced wording and the font used.
- If a misspelling remains after correction, state its position and wording.
- Add the answer on text in the image, the path of the layout draft, and the font used to the reproduction details.
- State the result of the text check in one line in the delivery notice. Example: "I checked the 3 texts of the image against your wording, and all of them match."
