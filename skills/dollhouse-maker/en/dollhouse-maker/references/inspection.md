# Picture inspection criteria

Inspection criteria that apply to every picture drawn with code. Read this file once before designing the forms and follow it again when inspecting a render. Knowing the areas where defects are frequent lets you decide how to construct those areas at the design stage. The defects and fixes specific to this skill's engine are in the defect tables of SKILL.md and the other reference files.

## What counts as a defect

- A defect is a form that looks wrong to a viewer and that no cause visible in the picture explains.
    + Visible causes are the omissions and exaggerations the style intends, an object in front, the edge of the picture, and the pose and viewpoint.
    + A form that still looks wrong when zoomed in counts as a defect.
- The standard for the human body is the proportion and omission set by this skill's style.
    + Deformations the style intends, such as large eyes, a short head-to-body ratio, a simplified nose, and smooth joints, are normal.
    + The count and connection of body parts follow the real human body in every style.
    + Do not count the fingers of a hand whose fingers are not drawn one by one because of the style or its size, such as the hand of a small figure in the distance.
- Inspect with the eye of a painter looking over their own picture.
    + The checklist below and the skill's defect tables are examples of frequent defects. Treat an awkward form that is on no list as a defect and fix it.
    + When a result that departs from the skill's drawing rules (value ranges, recommended values, process order, and so on) looks better than a result that follows them, choose the better-looking result. The drawing rules are a means to a good-looking picture.
- Check again on the rendered image even the parts whose structure the rig and the automatic checks guarantee.
    + Occlusion, overlap, and parts you constructed yourself are outside what the rig and the automatic checks guarantee.

## Areas where defects are frequent

A picture drawn with code computes coordinates and overlap order directly, so defects are frequent in the areas below. For each area that appears in the requested scene, decide how to construct it when designing and zoom in on it when inspecting.

| Area | Examples |
|---|---|
| Face | Eyes, nose, and mouth; the boundary between hair and face |
| Hands and feet | Fingers, toes, wrists, ankles |
| Joints | Neck and shoulders, elbows, waist, pelvis and thighs, knees |
| Garment edges | Collar, neckline, cuffs, waistline, hem, straps |
| Contact points | A hand holding an object, joined hands, interlaced fingers, crossed arms, an embrace, a seat, a foot on the ground |
| Overlapping areas | Legs held together, an arm against the body, figures that overlap, clothes tight against the body |
| Precise objects | Wheels and spokes, furniture legs, handles, joints between parts |
| Newly constructed parts | A subject, pose, garment, or prop that the skill does not include and that you built yourself |

## Checklist

Check in this order: the whole picture, the relation between two elements, the form of a single part, and the conditions of the request. Parentheses hold examples.

| Scope | Item | What to check |
|---|---|---|
| Picture | Viewpoint | Are all figures, clothes, and objects seen from the same camera angle? Is every surface hidden at that angle left undrawn (a tie on a figure seen from behind, the whole front panel of a garment on a figure in profile)? |
| Picture | Composition | Do the size, position, and margins of the subject match the intent? Do the forms cut by the picture edge look natural? |
| Picture | Staging | Do the pose, gaze, expression, and props fit the situation of the scene? Is a weight-bearing pose balanced? |
| Picture | Light | Do shadows and highlights follow the same light source? Does the subject separate from the background? |
| Relation | Separation | Are the boundaries between body and clothes, between touching body parts (legs held together, an arm against the body), and between figure and background told apart by line, shading, or hue? |
| Relation | Fit of clothes | Do the clothes wrap the body without gaps (collar and neck, sleeve and arm, waistline and waist)? Does the body stay inside the clothes? Do the clothes stay outside the body? |
| Relation | Contact | Do the gripping fingers wrap the object? Can the front-to-back order of fingers and arms be read in joined hands, interlaced fingers, and crossed arms? Do feet, hips, and hands touch the surfaces they should touch? |
| Relation | Proximity | Do two elements placed close together stay out of each other's area? Does the occlusion order match the front-to-back order? |
| Form | Count | Does each hand have 5 fingers and each foot 5 toes? Do arms, legs, eyes, ears, and the repeated parts of objects (wheels, furniture legs) match the real count? |
| Form | Connection | Do body parts connect at the joints without breaks or offsets? Do the parts of objects (glasses frames, straps, spokes) connect to each other? |
| Form | Proportion | Do the size, length, and left-right balance of each part match the proportions of the style? Do the joints bend in a natural direction? |
| Form | Face | Are the eyes, nose, and mouth all present? Do their position, spacing, and size match the direction of the face? |
| Request | Match | Are the subject, number of people, features, clothes, props, palette, and style that the user specified all reflected? |

- Draw clothes and objects only as far as they are visible from the camera angle of the requested composition.
    + A front-view design pasted unchanged onto a body or surface at another angle is a viewpoint defect.

## Zoomed inspection

- Check the whole picture first, then zoom in on the areas where defects are frequent, one at a time, and check again.
    + A defect in a part drawn small does not show at full view.
- Set the zoom region so that one area nearly fills the zoomed image.
    + Several areas in one region lower the magnification, and a small defect then looks as small as it does at full view.
- Zoom with the skill's zoom tool.
    + In a skill without a zoom tool, crop the region and enlarge it with the installed image library.
- Count arms and legs at full view. Count fingers and toes in the zoomed image, one by one for each hand and foot.
    + Treat a finger that is not visible as a hidden finger only when the object in front of it is visible in the picture.
    + A hand that touches the body, clothes, hair, the ground, or an object easily blends its finger boundaries into the contact surface, so trace each boundary while counting.
- Check large parts such as the torso, waist, and thighs by following their contours at full view.
    + A stretch where the contour breaks or blends into clothes, the background, or another body part is a defect.
- Record the inspection result briefly: the areas zoomed and the state found.
    + Record fingers and toes as the number counted for each hand and foot.

## Fixing defects

- Fix a defect at the stage where its cause lies (coordinates, parameters, drawing order, part construction).
- Repeat fixing until every defect is resolved.
    + The same input produces the same picture, so the result improves by as much as the cause is fixed.
- After each fix, render again and recheck both the zoomed image of the fixed area and the whole picture.
    + A fix in one area can change the overlap and proportion of the adjacent areas.
- When repeated fixes do not reduce the same defect, or a fix creates a new defect, widen the means in the order below.

| Order | Means | What to do |
|---|---|---|
| 1 | Adjust values | Adjust coordinates, angles, sizes, and drawing order |
| 2 | Change the construction | Rebuild the defective part with a different construction method (split the part, use another primitive, write a new part) |
| 3 | Adjust the staging | Change the pose, hand shape, prop position, or garment detail of the defective area to another form close to the original intent |
| 4 | Adjust the composition | Change the camera angle, the distance, or the range shown in the picture |

- When a means earlier in the order resolves the defect, do not use the later means.
- Consider adjusting the staging or the composition only after adjusting values and changing the construction have been tried thoroughly.
    + Adjust within the range that keeps the most of the original request.
    + Keep the elements the user specified and adjust the unspecified elements first.
- When a defect cannot be resolved while keeping an element the user specified, show the user the best result together with the defect and ask for the next direction.

## Delivery conditions

- Deliver the output after confirming, at full view and in the zoomed images of the final render, that every defect is resolved.
- Inspect a picture rendered again at final size by the same criteria.
    + Thin lines and small gaps that did not show at preview size can appear at final size.
- When the staging or the composition was adjusted, report the changed elements and the reason.
- When an unresolved defect remains, report its position and what it is.
