# Common drawing guide

This guide applies to every picture, whatever the subject or style. Read it at the planning step and apply it again at the review step. How to use the rig and engine, the skill's own check items and the fixes for specific symptoms are in SKILL.md and the other reference files.

## Principles of judgment

- Review means looking at the finished picture with a painter's eye and judging whether it looks natural. The skill's rules and checklists are aids to that judgment.
- The standard for form is the proportion, omission and exaggeration set by the skill's style. Omission and exaggeration intended by the style count as correct form.
- Anything that looks awkward counts as a defect, even when no checklist names it.
- When a result that departs from a drawing rule (proportion values, recommended ranges, recommended settings) looks better than the result that follows it, choose the better-looking result.
- Elements the user specified take priority over the judgments above.

## Extending the range

The skill's rigs, presets and examples are starting points for subjects that are requested often. Subjects, poses, outfits, props and scenes outside the supported lists are drawn too, by extending the skill as follows.

- First work out the real structure of the subject. Cover the number of parts, how they connect and how they move.
- Take the construction principles from the closest reference file and example. They are the unit of proportion, the breakdown into forms, the drawing order and the shading method.
- Build with the extension procedures and basic shapes the skill provides.
- Give new forms the same line, shading and color treatment as existing forms so that the style matches.
- Check the structure of a new form with a simple render before adding detail. New forms have defects more often than a tested rig.
- Poses, outfits, props and arrangements that SKILL.md lists as unsupported or as limits are drawn directly in the same way.
- When work proceeds by extension, tell the user so in one line and continue without waiting for confirmation.

## Review

Open the rendered image and check the whole picture first, then the enlarged views. Apply the skill's own check items together with the defect types below. Where images cannot be viewed, tell the user and use the numeric checks and stage outputs the skill provides instead.

### Defect types

Defects in code-drawn pictures come mainly from errors in coordinates and stacking order. They appear as breaks and misalignments at the boundaries where forms meet. Hands, feet, the human body and objects with many parts (a bicycle, for example) are especially prone to them.

| Scope | Type | Correct state | Common defects |
|---|---|---|---|
| Within a form | Count | Each hand and foot has five fingers or toes. Limbs, eyes, ears and object parts (wheels, legs, handles and so on) match the real count. The number of people and objects matches the request | A hand with four or six fingers, missing or doubled parts |
| Within a form | Shape | The size, length and bending direction of each part fit the style's standard. The position and left-right balance of the eyes, nose and mouth fit the angle of the face. Interlaced or joined hands keep their shape and show each finger | A joint bent backwards, a collapsed hand shape |
| Between forms | Continuity | Forms that should be continuous connect without a break (neck and torso, limbs and joints, straps and cords, the joints of an object). A joint reads as part of one smooth body | Broken limbs and straps, floating pieces, joints segmented like those of a doll |
| Between forms | Separation | Different forms are told apart by an edge line or by shading (body and clothes, legs held together, the creases and fold lines between body parts that touch) | A body melted into its clothes, legs fused into one |
| Between forms | Contact | Clothes wrap the body (neck and collar, foot and shoe, arm and sleeve, where a strap sits). Fingers wrap the object they hold. Feet and hips rest on the floor and the seat. Two nearby forms stay clear of each other | A collar detached from the neck, a shoe off the foot, a body poking through clothes, a hand apart from the object it holds |
| Whole scene | Consistency | Every form follows the same viewpoint, perspective, scale and light source. Clothes and objects show only the surfaces visible from that viewpoint and pose | An object drawn at an angle that differs from the composition, a garment attached whole including surfaces that should be hidden |
| Whole scene | Staging | The pose, gaze, expression and action read as the requested situation. The center of gravity and the joint directions are natural. Every element the user specified is present | A stiff pose, a gaze that misses its target, a requested element left out |
| Whole scene | Composition | The focus reads as one point. The size of the subject and the margins are suitable. The picture edges pass clear of faces and joints. The silhouette of the subject separates from the background | A figure cut at a joint, a subject lost in the background |

- The items in parentheses and in the common defects column are examples. Other defects of the same type are handled by the same standard.
- Count the parts in the picture itself, even those whose count the rig guarantees. Overlap and occlusion change the count that shows.
- An appearance explained by occlusion, the picture edge, the pose and angle, or an omission of the style counts as correct form. Occlusion counts only when the form in front is visible in the picture.

### Enlarged review

Defects in parts drawn small do not show in the whole picture. After checking the whole picture, enlarge the defect-prone parts and check them again.

- The parts to enlarge are the face, hands, feet, joints (shoulder, elbow, wrist, hip, knee, ankle), edges of clothing (neckline, sleeve ends, hems, straps, shoes), contact areas (a held object, body parts that touch, contact between figures, the floor and the seat) and the joints of objects.
- Enlarge one part at a time and let it nearly fill the enlarged view. Several parts in one view lower the magnification, and small defects stay hidden.
- Use the enlarging tool the skill provides. Without one, crop that area from the rendered image and enlarge it.
- Check the number of limbs and the outlines of large parts (torso, waist, thighs and so on) in the whole picture. Follow each outline and look for stretches that break, that blend into clothes, the background or another part, or that twist against the pose.
- Count fingers and toes in the enlarged view, one hand or foot at a time. For a hand or foot that touches the body, clothes, hair, an object or the floor, enlarge the contact surface with it. The boundary of a hand or foot easily blends into the surface it touches.
- Always enlarge new forms and the parts fixed in the previous round.
- Enlarge only parts that appear in the picture. For a small distant figure, check the silhouette and the number of limbs.
- After rendering at final resolution, enlarge the same parts again. Thin lines and gaps that the preview hid show at final resolution.
- Record each defect with its location and type. The record is the basis for comparing before and after a fix.

## Fixing

- Decide the expression strategy (composition, pose, viewpoint, outfit) at the planning step to fit the request, and keep it through the fixing step. The same input renders the same picture again, so the effect of each fix accumulates.
- Fix a defect at the step where its cause arose (form, coordinates, stacking order, shading, finish).
- Keep fixing and re-rendering until every defect is resolved, however many rounds it takes.
- When the same kind of fix stops reducing a defect, change the kind of fix. The recommended order is adjusting values, changing the construction (the breakdown into forms, the drawing order, merging masks), then redrawing the form from basic shapes.
- Adjust the expression strategy only for a defect whose improvement has stalled even after the kind of fix was changed. Judge stalling by comparing the review records before and after the fixes.
- Try adjustments in the order that keeps the most of the original intent. The order is the angle and position of the defective part, then a simpler pose or prop, then the viewpoint and crop.
- When an element the user specified would have to change, get the user's confirmation before changing it. Where confirmation is not possible, keep the specified element.
- After a fix, review the fixed part and the parts next to it again. A fix to one part changes the continuity and overlap of the forms next to it.

## Delivery

- Deliver the output after confirming, in the whole picture and the enlarged views, that every defect is resolved. Use the final render that will be delivered for this check.
- When the expression strategy was adjusted, report the adjustment at delivery.
- Report the location and nature of any defect that remains after the adjustment or that the limits of the runtime environment left unresolved.
