# Review guide

A review guide that applies to every picture. Read it before reviewing a render. The checklist items and the fixes specific to this skill are in SKILL.md and the other reference files, and they apply together with this guide.

## Review order

1. Open the rendered image and look at the whole picture.
2. Zoom in on the defect-prone areas one at a time (see Zoomed review).
3. Apply the checklist to the full view and the zoomed views in the order picture, form, relation, surface.
4. Fix the defects found, render again and repeat from step 1 (see Fix loop).
5. Deliver the result once every defect is resolved (see Delivery).

Fixing a picture-level defect changes the details with it, so apply the items with the larger scope first.

## Checklist

The items are grouped by the scope they cover: picture, form, relation and surface. The parts and objects in parentheses are examples.

### Picture

Check the image as a whole.

- (Request) Is every subject, staging choice, style and condition the user specified reflected?
- (Composition) Do the subject's position and size, the margins and the places where the frame crops the subject match the planned composition?
- (Viewpoint) Are the figures, clothes, objects and background all drawn as seen from the same camera angle and perspective? Do clothes and objects show only the faces visible from that pose and viewpoint? (A front pocket drawn on a body turned away and a front-on shape drawn on an object seen from the side are defects.)
- (Staging) Do the pose, expression, gaze and action read as the intended scene? Does the body's centre of gravity fit the pose?
- (Light and colour) Do the shadows and highlights follow one light direction? Does the subject stand apart from the background?

### Form

Check each body part, garment and object on its own.

- (Count) Are the counts of body parts and object parts right? (five fingers on a hand, five toes on a foot, two arms, two legs, two wheels on a bicycle, four legs on a chair)
- (Continuity) Do body parts and object parts continue without a broken stretch or a step? (neck and shoulders, elbows and knees, wrist and hand, a glasses frame, straps, a bicycle frame)
- (Proportion) Do the size, length and thickness of body parts and object parts match the proportions of the style? Do paired limbs and the two eyes match each other in size?
- (Direction) Do the bend of each joint, the palm and back of each hand, and the front, back, top and bottom of each object fit the pose and the use?
- (Face) Are the eyes, nose and mouth all present? Do their position, spacing, size and gaze match the face proportions of the style?

### Relation

Check how two forms meet.

- (Separation) Can the boundary between two forms that touch or overlap be told apart? (legs held together, interlaced fingers, crossed arms, an arm held against the torso, body and clothes, hair and clothes)
- (Clothing fit) Do the collar, sleeves, waistline and hem wrap around the body? Is the picture free of places where the body pokes out of the clothes or a garment covers a body part that should show?
- (Contact) Do a gripping hand and its object, a hand resting on the body, a leaning body and its support, the feet and the floor, and an object and the surface under it actually touch? Do the fingers of a gripping hand wrap around the object?
- (Overlap) Do two forms placed close together stay clear of passing through each other and of intruding on each other's area? Does the front-to-back occlusion order match the depth?

### Surface

Check the finish of the lines and colour areas.

- (Artifacts) Is the picture free of gaps, stray pieces, seam lines, blotches, broken lines and streaks along the edges?
- (Style) Do the traits of the style show? Does the form of the focal area hold after the style finish?

## Zoomed review

Defects gather in parts drawn small and in places where several forms meet, and they rarely show in the full view. When any area below is in the picture, zoom in on each one and apply the checklist again.

| Area to zoom in on | Main checks |
|---|---|
| Face | Placement of the eyes, nose and mouth, gaze, boundary between hair and face |
| Hands and feet | Number of fingers and toes counted on each hand and foot, bend direction of the knuckles, joins at the wrists and ankles |
| Places where the body touches itself (interlaced fingers, hands held together, crossed arms, legs held together, crossed legs, a hand resting on the body) | Boundary between the touching parts, number and order of the fingers |
| Edges of clothes (neckline, sleeve ends, waistline, hem, straps) | Shape wrapping the body, body parts poking out, clothes fused with the body |
| A hand gripping or holding an object | Fit between the fingers and the object, direction of the object |
| Parts that touch the floor or a supporting surface | Whether they touch, the contact shadow |
| Objects with many parts (a bicycle, a chair, glasses, an instrument) | Number of parts, joins between parts, shape that fits the viewpoint |
| Elements newly constructed because the tools and examples of this skill lack them | The whole checklist |

- Make a separate zoomed image for each area and set the region so that the area nearly fills the zoomed view. Putting several areas in one view lowers the magnification and hides small defects.
- Zoom with the zoom tool this skill provides. If it has none, crop the region from the render and save an enlarged file.
- Count fingers and toes one by one in the zoomed view of each hand and foot. Count limbs and object parts in the full view.
- For large parts such as the torso and limbs, follow the outline in the full view and look for stretches that break off or fuse into another form.
- Check in the render even the items whose structure the engine guarantees. Overlap, occlusion, drawing order and the style finish change the form that shows in the picture.
- For each render, record the areas zoomed, the counts and the location of each defect found. The record is the basis for comparing whether the same defect improved in the next render.

## Judgement

- (What a defect is) A defect is a form that differs from the standard of the style and that no cause visible in the picture explains. The visible causes are occlusion, the edge of the frame, and the pose and viewpoint.
- (Standard of the style) Judge anatomy and form by the stylisation of this skill's style. Find that stylisation in the proportions built into the engine, the examples and the reference files. Expressions the style intends, such as large eyes, simplified hands and feet or exaggerated proportions, are correct even where they differ from real life.
- (The painter's eye) Treat an area as a defect when it looks awkward to someone seeing the picture for the first time, even if neither the checklist nor the rules of the skill mention it.
- (Choose the better-looking result) When a result that departs from the drawing rules of the skill looks better than the one that follows them, choose the better-looking result. The drawing rules are the proportion figures, recommended ranges, recommended settings and defect fixes. They are a means of getting a good-looking picture.
- (Comparison render) When it is hard to judge whether something is a defect or which of two renditions is better, render both and compare them.

## Fix loop

- Settle the composition and staging at the planning stage. Resolve later defects while keeping the settled composition and staging.
- Fix a defect at the stage where its cause arises. Fix form defects in the coordinates, setting values and drawing order. Fix colour and texture defects in the colouring and style settings.
- After a fix, render again, zoom in on the same area and apply the whole checklist again. A fix to one area can create a new defect in the area next to it.
- The number of fixes has no upper limit. Repeat fixing and rendering until every defect is resolved. The same input reproduces the same picture, so comparing each fix with the previous render narrows down the cause.

When different fixes to the same defect keep failing to improve on the previous render, change the approach in the order below. If an earlier step resolves the defect, do not go on to the next.

1. (Change the construction method) Keep the composition and staging and change how the element is built. The options are splitting the form into several pieces, using another tool or path, and constructing it directly from basic shapes.
2. (Adjust the composition and staging) Within the range that keeps the requested subject and the impression of the picture, adjust the pose, hand position, props, camera angle or framing of the defective area as little as possible.
3. (Ask the user) For a defect that can only be resolved by changing an element the user specified, show the current result and the remaining defect and ask which way to go.

- Adjust the composition and staging only for defects that a change of construction method does not resolve.
- Tell the user what was adjusted when delivering.

## Delivery

- Deliver a result for which the review of the full view and the zoomed views has confirmed that no defect remains.
- If the render to deliver differs in size or style finish from the render reviewed, review the render to deliver again. Thin lines and small defects that a preview hides show at final size.
- When a result is delivered with a defect remaining because of a limit of the environment or at the user's request, state where the remaining defect is and what it is.
