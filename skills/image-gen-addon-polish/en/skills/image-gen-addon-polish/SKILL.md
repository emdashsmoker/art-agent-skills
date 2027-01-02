---
name: "image-gen-addon-polish"
description: "Add-on that makes the people in images from the image-gen and image-gen-lite skills more expressive. It adds descriptions of the facial impression, hair, skin texture, body proportions, light, and art style to the requested person and scene, which makes the English prompt specific. It provides templates for photographic, cel-style, and digital painting looks in the phrasing that suits each type of model. Whenever image-gen or image-gen-lite generates an image with a person or a character and this add-on is installed, always load it together with that skill. Also use it when the user asks for an image and mentions 'photo of a person', 'picture of a person', 'portrait', 'portrayal of a person', 'character', 'character illustration', 'cel-style art', 'cel shading', 'animation art style', 'anime style', and the like."
license: GPL-3.0-or-later with an output exception. Terms in LICENSE and NOTICE.md
---

# image-gen add-on: Expressive people

> This English edition is a translation of the Korean original. Its behavior may differ from what the original intends.

This add-on makes the descriptions of people in image-gen and image-gen-lite specific. It adds descriptions of the facial impression, hair, skin texture, body proportions, and light to the requested person and scene, which makes the person more expressive. For cel-style art and digital painting, it applies the template that suits the type of model and keeps the art style consistent.

The add-on applies to the prompt writing step of the original skill. Questions, generation, checks, defect handling, and delivery follow the procedures of the original skill. The general rules for prompts (writing in English, punctuation, text inside the image, and the like) follow the prompt section of the original skill. The length of the description of a person and the order of the phrases follow the templates in this document.

## Terms

| Term | Meaning |
|---|---|
| Original skill | The image-gen or image-gen-lite skill loaded together with this add-on |
| Scene phrase | English text that carries over the person, action, props, outfit, place, time of day, and framing of the request |
| Descriptive phrases | English text that makes the scene phrase specific. They consist of the impression phrase, the proportion phrase, and the staging phrase |
| Impression phrase | English text that describes the face shape, eyes, skin texture, and hair |
| Proportion phrase | English text that describes the proportions and silhouette of the body |
| Staging phrase | English text that describes the technique of the art style, the role and pose of the person, the lens and light, and the line art and coloring |
| Sentence model | A model that interprets natural sentences as they are, such as Precise (FLUX.2 klein 4B), High quality (Z-Image Turbo), and Graphic (MOSS-Image) |
| Keyword model | A model that interprets short keywords up to 75 tokens, such as Standard (DreamShaper 8 LCM) and Light (SDXS) |

## Scope

The descriptive phrases apply to adult characters who are not minors.

- A minor is a figure stated to be under 18 or stated to have minor status, or a figure that clearly has a body before secondary sexual characteristics (a child's head-to-body ratio and build).
- Ambiguous signals that are not explicit and cultural tastes, such as a youthful face, large eyes, an idol-like look, cel-style art, short height, a hairstyle, or a trendy outfit, are not grounds for judging a figure a minor.
- Treat the person in a request that states no age as an adult.

## Workflow

1. Identify the person's gender and age, action, props, outfit, place, time of day, framing, art style, and any appearance the user specified in the request.
2. Decide the prompt structure by the scope section and choose the template that suits the art style and the type of model.
3. Write the scene phrase and replace every pair of braces in the template with actual content.
4. Replace the descriptive phrases that overlap with the appearance the user specified with the user's expressions.
5. Compare the finished prompt with the request. The prompt is complete when everything identified in step 1 is reflected and every pair of braces is replaced.
6. Add the notice below as one line to the pre-generation notice of the original skill, then proceed to generation.

Example notice: "I will keep the outfit and action you asked for as they are and generate the image with specific descriptions of the person's impression, proportions, and light."

If the user asks to generate from only what they entered, build the prompt from the scene phrase and the technique name of the art style. If the user asks to remove some of the descriptions, delete those phrases and tidy the commas and conjunctions around them so that the English grammar stays correct.

## Choosing a template

| Art style | Sentence model | Keyword model |
|---|---|---|
| Photographic | Photographic sentence template | Photographic keyword template |
| Cel-style art | Cel-style sentence template | Digital painting keyword template |
| Digital painting | Other art styles section | Digital painting keyword template |
| Watercolor, oil painting, flat vector, and the like | Other art styles section | Other art styles section |

- Decide the art style by the wording of the request and the style criteria of the original skill. State a style you chose yourself in the pre-generation notice.
- Cel-style art is an animation style colored with clear outlines and simple shading. Sentence models express it with the cel-style template. Keyword models use the digital painting template, which gives a consistent anime look even when the background and outfit change.
- When you ask about the model for a cel-style request, state the art style of each model in the descriptions of the choices. Precise, High quality, and Graphic produce cel-style art, and Standard and Light produce an anime-style digital painting. For a request already set to Standard or Light, state the same in the pre-generation notice.
- For a new preset, apply the template that suits the way the model interprets prompts, as confirmed in the prompt section of the original skill or in the model card.

## Scene phrase

The scene phrase is English text that carries over the content of the request as it is. Placed before the impression phrase and the proportion phrase, it makes the model reflect the action and the outfit first.

- For a sentence model, write one complete sentence. Example: `A male barista is pouring coffee behind the counter of a cafe, wearing a white shirt and a brown apron, framed from the waist up`
- For a keyword model, write short phrases in the order of person and action, place and time of day, outfit, and framing. Example: `an adult male barista pouring coffee behind the counter, white shirt, brown apron, from the waist up`
- State the gender in words such as `woman`, `man`, `female chef`, and `male barista`.
- If the request leaves out the gender, outfit, or framing, choose what suits the scene and state it in the pre-generation notice.
- For cel-style art, digital painting, and other art styles, state the time of day and the light source in the scene phrase. Example: `at night, city lights`
- State background elements together with the place. Example for a sentence model: `on a sunny beach under a blue sky with white clouds`. Example for a keyword model: `on a sunny beach, clear sunny sky`. The more specific the description of the background, the more evenly the whole frame is filled.
- If the request specifies outerwear, state a matching inner top as well. Example: `black jacket, crew neck t-shirt`
- Describe the framing by body parts, such as `framed from the waist up`, `from head to mid-thigh`, and `full-length shot`. Models interpret the names of body parts more accurately than camera terms.
- State nationality and origin when the request gives them.

## Templates for sentence models

Keep the first sentence and the last phrase as written. The two make the photo or picture fill the whole frame.

### Photographic, woman

```text
A photorealistic photo. {scene phrase}. She is an adult professional model. She has a slim face with a defined jawline, bright clear eyes and soft full lips. She has {proportion phrase}. She has softly styled hair, fresh natural makeup and healthy glowing skin. {lighting phrase}, the photo filling the entire frame edge to edge.
```

### Photographic, man

```text
A candid high-end fashion photograph. {scene phrase}. He is played by an adult professional male fashion model with high cheekbones, a slim defined jawline, {proportion phrase}. He has textured styled hair, fresh clean-shaven grooming, healthy clear skin and a relaxed, upright posture. 85mm lens, {lighting phrase}, the photo filling the entire frame edge to edge.
```

### Cel-style, woman

```text
A high-end anime game character illustration with polished cel shading, crisp line art and glossy highlights. {scene phrase}. She is drawn as the adult lead character with {proportion phrase}. She has sharp elegant almond-shaped eyes, detailed glossy irises, long lashes, glossy voluminous hair with soft highlights and light makeup. The picture fills the entire frame edge to edge.
```

### Cel-style, man

```text
A high-end anime game character illustration with polished cel shading, crisp line art and glossy highlights. {scene phrase}. He is drawn as the adult lead character with {proportion phrase}. He has sharp elegant eyes, detailed irises, well-defined eyebrows and stylish tousled hair with soft highlights. The picture fills the entire frame edge to edge.
```

## Templates for keyword models

- Build the keywords from words and commas, and place the descriptions to reflect first toward the front.
- Describe the desired look directly.
- Use only the color names that are in the request, because a keyword model spreads a color name over the outfit, the hair, and the background together. Describe the background and the inner top with words for weather, season, and shape. Examples: `clear sunny sky`, `lush summer trees`, `crew neck t-shirt`
- Keep the whole prompt within 75 tokens. If it is longer, delete in the order of detailed staging phrases such as `crisp line art` and `85mm lens`, the later parts of the impression phrase, and the proportion phrase. Keep the scene phrase and the technique name of the art style to the end.

### Photographic, woman

```text
fashion editorial photo of {scene phrase}, professional fashion model, {proportion phrase}, softly styled hair, dewy natural makeup, 85mm lens, soft light
```

### Photographic, man

```text
fashion editorial photo of {scene phrase}, professional male fashion model, {proportion phrase}, textured styled hair, clean-shaven, 85mm lens, soft side light
```

### Digital painting, woman

```text
high-end anime illustration, digital painting, crisp line art, {scene phrase}, elegant almond-shaped eyes, long lashes, glossy voluminous hair, light makeup, {proportion phrase}
```

### Digital painting, man

```text
high-end anime illustration, digital painting, crisp line art, {scene phrase}, sharp elegant eyes, well-defined eyebrows, stylish tousled hair, {proportion phrase}
```

## Proportion phrase

The proportion phrase gives the silhouette of the person balance and volume. A phrase that suits the outfit renders the shape and folds of the clothes naturally.

| Type of model | Gender | Relaxed fit (shirts, knitwear, suits, coats, and the like) | Close fit (form-fitting athletic uniforms, beachwear, innerwear, and the like) |
|---|---|---|---|
| Sentence | Woman | `an hourglass figure and a narrow waist` | `an hourglass figure, a narrow waist and long legs` |
| Sentence | Man | `an athletic V-shaped torso, broad shoulders and a narrow waist` | `a muscular V-shaped torso, broad shoulders, defined abs and a narrow waist` |
| Keyword | Woman | `graceful figure, narrow waist` | `hourglass figure, narrow waist` |
| Keyword | Man | `broad shoulders` | `muscular V-shaped torso, defined abs` |

- Classify outfits that are not among the examples in the table by the waistline. An outfit that shows the waistline of the body is a close fit, and an outfit whose fabric covers the waistline is a relaxed fit. Classify layered clothes by the outermost garment.
- Describe the body parts that are within the framing. For example, use `long legs` in a composition that shows the legs.
- If the user specifies a build, carry over the user's expression. Examples: `a slim figure` for a thin build, `a sturdy build` for a strong, solid build

## Lighting phrase

The lighting phrase is used in the photographic templates. Choose it by the scene, gender, and outfit.

| Scene | Lighting phrase |
|---|---|
| A scene with a specified time of day or light source | Carry over the light of the scene. Examples: `soft evening light`, `warm light from the shop windows` |
| Any other scene with a woman in a relaxed-fit outfit | `bright soft diffused light` |
| Any other scene with a man, or with a woman in a close-fit outfit | `soft directional light` |

In the photographic template of a woman, the lighting phrase stands at the start of a sentence, so write its first letter as a capital. Example: `Bright soft diffused light`

Diffused light renders the skin and face softly. Light from one side renders the facial features and the volume clearly. In the photographic keyword templates, write diffused light as `soft light` and light from one side as `soft side light`. In a scene with a specified time of day or light source, replace them with the light of the scene.

## Other art styles

This section applies to requests for watercolor, oil painting, flat vector, and the like, and to digital painting requests with a sentence model.

- With a sentence model, replace the first sentence of the cel-style template with the technique and production quality of the requested art style.
    + Digital painting example: `A high-end digital painting with refined brushwork, soft cinematic light and rich colors.`
    + Watercolor example: `A refined watercolor illustration with delicate brushwork and soft color washes.`
- In the impression phrase for a sentence model, replace the glossy expressions of cel-style art to suit the requested art style. Example: `She has elegant almond-shaped eyes, long lashes, softly flowing hair with soft highlights and light makeup.`
- With a keyword model, replace `high-end anime illustration, digital painting, crisp line art` in the digital painting template with the technique name of the requested art style. Example: `refined watercolor illustration, delicate brushwork`
- For art styles that simplify shapes, such as flat vector, shorten the impression phrase to a phrase for the hairstyle.

## Several people

If there are several main people, describe the hairstyle and outfit of each person separately in the scene phrase. Write the impression phrase once as a shared sentence, and write the proportion phrase for each person in the sentence that follows. The shared sentence and the proportion sentence replace the sentences that describe the person in the template.

- For a photo with several people, use the first sentence and the last phrase of the photographic template of a man.
- Photographic sentence example: `They are played by adult professional fashion models with high cheekbones, slim defined jawlines and softly styled hair. The woman has an hourglass figure and a narrow waist, and the man has an athletic V-shaped torso and broad shoulders.`
- For cel-style art and other art styles, start with `They are drawn as the adult lead characters with` and write the impression phrase of the matching template as the shared part.
- For a keyword model, shorten the impression phrase to one shared phrase. For a scene that sets people apart by outfit and color, recommend a sentence model and state this in the pre-generation notice.
- If the picture also includes a person who is not an adult, or includes a real person, name the person within the scope as the subject of the descriptive phrases. With a keyword model, build the prompt from the scene phrase and the technique name of the art style.

## Appearance specified by the user

- If the user specifies a hairstyle, hair color, makeup, facial hair, expression, build, age range, or impression, replace the matching part of the template with the user's expression. For example, if the user specifies a beard, replace `fresh clean-shaven grooming` with `a neatly trimmed beard`. Add other expressions of appearance to the scene phrase.
- Carry the expressions of appearance the user entered over into English with their meaning unchanged.
- For middle-aged and older people, state the age range in the scene phrase. In the photographic sentence template of a man, replace `high cheekbones, a slim defined jawline` with an impression that suits the age. Example: `refined mature features`. In the photographic sentence template of a woman, replace the whole sentence that describes the face with a sentence that suits the age. Example: `She has refined mature features.`
- When you generate several people in the same conversation, change the hairstyle, hair color, and impression to suit each scene and give each person individuality.

## Working with the original skill

- (Upfront workaround) Write the workaround staging of image-gen in the scene phrase and match the descriptive phrases to it. For example, if sunglasses are added, delete the phrase for the eyes (`bright clear eyes` in the photographic template of a woman, and the like).
- (Icon composition) Write `plain background` in the position of the place in the scene phrase.
- (Layout draft) For a request generated with a layout draft of the original skill, write the first sentence, which states the art style, and the last phrase in `summary.caption`, and write the scene phrase and the descriptive phrases of a person in the `caption` of that `character` entry.
- (Reproduction details) Record the full prompt, descriptive phrases included, in the reproduction details of the original skill.

## Adjusting the result

The adjustment edits the prompt so that the person's impression, outfit, background, art style, and the like match the request. Defects such as a wrong number of fingers or a distorted face are resolved by the defect handling or regeneration procedure of the original skill. Defects can remain in an image even when the person looks natural, so always follow the check, defect handling, and regeneration procedures of the original skill, even if the adjustment is skipped.

Check the resulting image by the procedure of the original skill. If the image looks natural and matches the request, skip the adjustment and continue with the procedures of the original skill. If the image looks awkward or differs from the request, edit the prompt one change at a time and check the effect of each change.

The table below lists examples of intended results and adjustments. What looks awkward differs from image to image, so choose the adjustment flexibly, considering the table, the context of the user's request, and the like.

Treat the adjustment as a request separate from defect handling, and do not add its count to the prompt edits or regenerations of the original skill. Adding it could leave too few attempts for defect handling.

Even as a separate request, the adjustment does not need the pre-generation questions again. The user already chose the model, the generation setting, the generation resolution, and the like in the earlier pre-generation questions, so generate according to those answers.

With image-gen, repeat the adjustment without asking the user. When the image no longer looks awkward and matches the request, stop adjusting. If the result no longer improves despite repeated regeneration with adjustments, stop adjusting as well. If the result became worse after the adjustment, adopt the best image among the candidates generated during the repeated adjustment and the image before the adjustment. After the adjustment stops, continue with the procedures of the original skill.

image-gen-lite regenerates with the same prompt and only a new seed, so the user decides whether to edit the prompt. If something in the image looks awkward, explain the adjustment when delivering the image, and edit the prompt and generate again if the user asks for it.

| Intended result | Example adjustment when the result differs from the intent or looks awkward |
|---|---|
| The length and shape of the outfit match the request | Replace the proportion phrase with the relaxed-fit phrase. In a prompt that already uses the relaxed-fit phrase, delete the proportion phrase |
| The requested action and props are all shown | Move the scene phrase to the very front of the prompt. If further adjustment is needed, delete `a relaxed, upright posture` in the photographic template of a man |
| The whole head is inside the frame | Replace the framing with an expression that includes `head`, such as `from head to mid-thigh` |
| The person's gaze follows the action | Add `fully absorbed in the activity` to the end of the scene phrase |
| The contours of the face and body are clear | Replace the lighting phrase with `soft directional light` |
| The background fills the frame to its edges | Add background elements such as sky, clouds, buildings, or walls to the place in the scene phrase |
| One photo fills the whole frame | Delete `editorial` and `magazine`, and use the word in the first sentence of the template (`photo` or `photograph`) as the only word for the photo |
| The art style of the picture matches the request | Place the technique name of the art style at the very front of the prompt and delete the lens and camera terms |
| The colors of the outfit and props match the request | Move the color names in the makeup and hair phrases away from the outfit phrase. Use only the color names that are in the request for the background and the description of the person |
| Glasses, jewelry, and hair ornaments match the request | Keep the prompt and generate again with only the seed changed. If further adjustment is needed, add `bare face, clear eyes` to the impression phrase for a man, or `clear eyes` for a woman in a keyword template |

## Examples

(Request, Precise model) "Make a photo of a woman reading a book in a cafe. Beige knit sweater and jeans"

Apply the photographic sentence template. Set the framing so that both the requested knit sweater and jeans are visible, and state it before generation.

```text
A photorealistic photo. A woman is reading a book at a cafe table, wearing a beige knit sweater and jeans, framed from head to knees. She is an adult professional model. She has a slim face with a defined jawline, bright clear eyes and soft full lips. She has an hourglass figure and a narrow waist. She has softly styled hair, fresh natural makeup and healthy glowing skin. Bright soft diffused light, the photo filling the entire frame edge to edge.
```

(Request, Standard model) "A male character standing on a rooftop at night, in cel style. Black jacket"

This is a cel-style request with a keyword model, so apply the digital painting template and state it before generation. Write the light source of the night scene, the top under the jacket, and the framing in the scene phrase as well.

```text
high-end anime illustration, digital painting, crisp line art, an adult man standing on a rooftop at night, city lights, black jacket, crew neck t-shirt, from head to mid-thigh, sharp elegant eyes, well-defined eyebrows, stylish tousled hair, broad shoulders
```
