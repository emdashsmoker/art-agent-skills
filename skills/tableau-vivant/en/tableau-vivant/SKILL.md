---
name: tableau-vivant
description: "Draws pictures with code: build a stage, pose people on it, then paint the scene. A parametric human body with correct hands and faces is posed, dressed and placed with props in 3D rooms, cities or landscapes, then painted in many media, from anime cel, manga and watercolor to ukiyo-e, oil, impressionism and charcoal. The results taste of a tableau vivant: smooth skin, crisp silhouettes, poses held as if breath were stopped, stage-like light, deliberate composition; the same spec and seed give the same picture. Use whenever asked to draw or paint people, scenes or still lifes in a style or art movement, on '/tableau-vivant' or 'draw with code', or where no image API exists. Not for charts, diagrams, UI mockups, logos or photo editing. References: references/planning.md (brief), references/spec.md (fields), references/figures.md (bodies, poses, outfits, pairs, groups), references/scenes.md (settings, props, camera, light), references/styles.md (styles, fixes), references/extending.md (extending, limits)."
license: GPL-3.0-or-later with an output exception. Terms in LICENSE and THIRD_PARTY_NOTICES.md
---

# tableau-vivant

> **Translation notice.** This skill is an English translation of the Korean original `tableau-vivant`. Meaning can shift in translation, so the logic, behaviour and performance of this version may differ from what the original intends.

An engine that draws pictures with code, and the procedure for using it

## Principle

- A picture is split into a form layer and a medium layer
    + (Form layer) Bodies, hair, clothing, props and terrain are built as 3D geometry. Five fingers are guaranteed by the mesh topology
    + (Medium layer) The same geometry buffers are redrawn as brushwork, bleeding washes, lines and paper grain. Changing the style is a one-line change of medium
- The model plays the painter's judgement
    + Decide what to draw, with which composition, light and style, and record it as a spec (JSON)
    + Look at the rendered result yourself and fix it. A picture is rarely finished in one pass

## Shared drawing standards

This section applies to every request, whatever the subject and style. Conditions the user specified and the content restrictions of this skill (protection of minors and the like) take precedence over the extension, discretion and approach changes in this section.

### Scope extension

The rigs, catalogs and examples of this skill are starting points for drawing ordinary people, still lifes, objects and landscapes. When a request asks for a subject, pose, garment, prop or background that they do not cover, build it anew in the same way, with the existing implementation closest in form or structure as the model.

- Pick the model from the reference documents, examples and scripts (for example, the limb joint structure of the figure rig for a four-legged animal, or an existing object built from circles and bars for a bicycle).
- Proceed with the extension without asking first.
- Apply the style rules of this skill and the defect review below to new implementations by the same standard.
- Subjects, poses and garments recorded as unsupported in this skill's documents mark the range of the existing implementations. Extend those requests by this section as well.

### Defect review

The standard for form is the style of this skill. Judge the human body by the deformation this skill defines (head-to-body ratio, size of the features, degree of simplification). Among forms that differ from the style, a form that nothing visible in the frame explains is a defect. Visible causes are occlusion (something visibly covering the part), the frame edge, the angle and pose, and omissions and exaggerations the style intends. If uncertain, treat it as a defect.

After viewing the full frame, enlarge the face, hands and feet, body parts that touch each other, borders between clothing and skin, and joints between object parts, one part at a time, and inspect them again. Count fingers and toes one by one on the enlarged view, for each hand and foot. An enlarged view that holds several parts has a low zoom, so small defects stay hidden.

Check the items below one by one. The items in parentheses are examples.

- (Body) Does the number of body parts match the count of the style (5 fingers per hand, 5 toes per foot, 2 arms, 2 legs, 2 eyes)?
- (Body) Do the body parts connect without breaks (neck and shoulders, arms and torso, waist and pelvis, ankles and feet, a limb that vanishes midway with nothing covering it)?
- (Body) Are body parts that touch each other separated by a contour or shading (two legs held together merged into one mass, an arm sunk into the torso, fingers stuck together beyond counting)?
- (Body) Do joints and proportions follow the style (the bending direction of elbows and knees, the facing of palm and back of the hand, the position and spacing of the features)?
- (Clothing) Is the border between clothing and body clear (skin and clothing melted into one contour, skin poking through clothing, clothing floating off the body)?
- (Clothing) Is the clothing worn along the body (sleeves that follow the arms, sleeves and trouser hems that end at wrists and ankles, inner layers that stay inside outer layers, straps that run unbroken over the body)?
- (Objects) Do the parts have the right count and connections (a bicycle frame joining both wheel axles to the saddle and the handlebar, chair legs that reach the floor, unbroken glasses frames)?
- (Staging) Does each subject touch the surface it should (feet planted on the floor, hips on the seat, fingers wrapped around a held object, an elbow that stays outside the body)?
- (Staging) Do occlusion and size match the spatial layout (front objects covering those behind, figure size matching the horizon height, lines converging on the vanishing point)?
- (Staging) Do all shading and shadows follow one light source (shadows on the side away from the light, floor shadows attached to their objects)?
- (Staging) Does the frame show what was requested (number of people and objects, action, expression, gaze, mood)?
- (Composition) Is the subject large enough to draw the eye (the most finished part matching where the eye goes, a background with lower contrast than the subject)?
- (Composition) Do the frame edges crop naturally (joints such as wrists, ankles and knees, or fingertips, toes and the crown, clipped by a hair)?
- (Composition) Are margins and contours balanced (headroom and room in the direction of the gaze, left and right visual weight, contours that barely touch each other)?
- (Finish) Is the surface clean (seams and gaps between shapes, floating pieces, broken lines, stripes and dots at the edges, unintended blotches and stair steps)?
- (Finish) Do the traits of the chosen style read evenly across the frame (lines, shading edges, brushwork, texture)?

Record the result of each render on one line. Write the enlarged parts, the body part counts for each part, and each defect found with its position. For items without defects, briefly write the grounds.

- Example: `draft-2: enlarged (face, left hand, right hand, knees), fingers (left hand 5, right hand 3 in front of the cup and 2 behind it), legs 2 (separated by the shading line between the closed knees), defects (right sleeve end blends into the wrist skin, white stripe at the top-left edge)`

### Drawing discretion

- The review items are examples of defects that occur often. Judge any other area that looks awkward to a painter's eye as a defect as well, and fix it.
- When a result that departs from a drawing rule such as proportion, numeric defaults, color or placement looks better than the result that follows the rule, adopt the departing result.
- Compare both results side by side before adopting one.
- Treat a rule departure adopted by discretion as a variation the style intends.

### Delivery condition

- Repeat review and fixes, however many times it takes, until every defect is resolved. Deliver only a render that passes the defect review.
- Fix a defect at its cause. The cause is the coordinate, value, drawing order or part implementation that produced the defect. Most defects in code drawing are resolved by a fix at the cause.
- Apply the whole defect review again to every revised render. A fix in one area can create a new defect in another.
- If the same defect survives repeated fixes at its cause, consider an approach change that alters the pose, crop or composition. Before changing the approach, identify the cause again and try another fix. An approach change alters the requested scene, so decide on it conservatively.
- On delivery, state the newly built elements, the rules departed from by discretion with the reasons, and any approach change.

## Procedure

Each step's output is the next step's input. Skipping ahead makes rework expensive

### 0. Install (first)

```bash
bash scripts/install.sh        # once. Installs PyTorch CPU, the body model and the rest. The first run builds a model cache in about 1 minute
```

- Run this before anything else. If installation fails, report the error to the user and stop
- In a local environment, follow the user's own virtual-environment rules before running it

### 1. Planning

- Separate what the request already fixes from what it leaves open
- Ask about the open items in one batch, using the option tables in `references/planning.md`
    + Axes: purpose, subject and genre, style, figures, composition, lighting, colour, detail, background
    + Mark a recommended default on each axis. If the user says "you decide", go ahead with the defaults and state the values applied
- If the user has already specified enough, skip the questions and proceed

### 2. Design

- Write the design direction document (`brief.md`) first. The template is at the end of `references/planning.md`
    + Record one core impression, the composition, colour and tone, light, and the reason for the style chosen
- Turn the direction document into a spec file (`spec.json`). Fields are in `references/spec.md`
    + Starting from the nearest example in `examples/` is fastest

### 3. Check the underdrawing

```bash
python scripts/render.py spec.json -o check.png --preview     # seconds. Checks pose, composition and light only
python scripts/pose_sheet.py -o pose.png --spec spec.json     # checks the pose from the front and the side
```

- Open the result image and look at it. Settle pose and composition before painting, or the painting gets redone
- If a hand sinks into the body or floats in the air, fix it with `reach` (a target point for the hand). A hand resting on a body takes `"lay": true` to lie palm flat. See `references/figures.md`
- A person holding a book, cup or phone holds it through the prop's `held_by`. Do not guess coordinates
- For people facing each other, give `facing` the name of the other person or of the table
- Two people touching each other use `pairs`; a row of three or more touching their neighbours uses `groups`. For people in a landscape, frame them with the camera's `fit: "people"`

### 4. Painting

```bash
python scripts/render.py spec.json -o picture.png
python scripts/render.py spec.json -o sheet.png --styles anime,watercolor,oil   # when styles need comparing
```

### 5. Review and fix

Open the finished image, apply the defect review of the shared drawing standards section first, then check the items below. If there is a defect, fix the spec and render again

- Is any face hidden by hair, hands or shadow?
- Are hands and feet where they were meant to be, without passing through the body?
- Are garment cut lines and hair ends clean?
- Is the subject large enough in the frame and not cropped?
- Does the light and dark contrast gather toward the subject?
- Can the style's own traits (line, brushwork, bleeding) be read?
- Is every condition the user gave (figure traits, colours, props) reflected?

For how to fix things, see the "Problems and fixes" table in `references/styles.md`

### 6. Delivery

- Deliver the finished image together with the spec file and the design direction document
    + With the spec file the user can re-render with only the seed, style or composition changed
- State plainly whatever was not achieved

## Reference documents

| Document | When to read |
| --- | --- |
| `references/planning.md` | When preparing planning questions, when writing the design direction document |
| `references/spec.md` | When writing a spec file (all fields) |
| `references/figures.md` | When people appear (female and male builds, face stylisation, expressions, poses, hands, held props, pairs and groups, hair, beards, outfits) |
| `references/scenes.md` | When choosing backgrounds, props (from classical still life to computers and modern furniture), camera (including low angle, dutch tilt, over the shoulder) and lighting |
| `references/styles.md` | When choosing or tuning a style, recreating art movements, the doomer family, fixing problems |
| `references/extending.md` | When a form or style is not in the catalogue, checking limits |

Print every option with `python scripts/catalog.py [figures|poses|hair|outfits|props|environments|light|styles|post|shapes]`

## Dependencies and licences

- Runtime: Python 3.10 or later, CPU only. No GPU and no external API calls
- Packages: numpy, scipy, opencv-python-headless, pillow, numba, torch (CPU), anny 0.6.1, roma, safetensors, trimesh, pyyaml
- The body model Anny is Apache-2.0; the MakeHuman meshes it is built on are CC0
    + No further restrictions on using the pictures produced

## Ground rules

- Age is not limited. Children and teenagers can be drawn clothed
- Figures under 18 are never drawn unclothed, in underwear or in a sexual staging
    + The engine refuses outfits that leave the chest or pelvis of an under-18 body bare (unclothed, underwear, bikini, `perizoma`). Swim trunks and shorts on a boy are allowed
    + Age follows the body model's own age calibration (`age` 0.77 is 18 years). A figure the request sets up or introduces as a minor is treated as under 18 as well
    + Adult presets' bust shaping is not applied to an under-18 body
- Figure studies of adults 18 and over are supported. The body model has no pelvic detail, so that area is rendered smooth
    + Anime-style or youthful faces, a small build and a short height are not restricted
    + Male figure studies look natural when composed with the classical `perizoma` or with `briefs`
- The same spec and seed reproduce the same picture. Vary it by changing `canvas.seed`
- Treat the limits honestly. Complex folds, realistic hair strands and photographic texture are currently out of scope. Details in `references/extending.md`
