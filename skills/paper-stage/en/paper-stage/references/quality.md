# Quality guide

These are the common standards for every picture, whatever the style or subject. They cover how to proceed with requests outside the skill's coverage, what counts as a defect, how to check and fix, and when to deliver. Engine-specific symptoms and fixes are in SKILL.md and the other reference files. Read this file when the work starts, because both planning and review follow these standards.

## Extending coverage

The parts, examples and reference files bundled with the skill are the basis for drawing people, still lifes, objects and landscapes. Subjects outside the bundled lists are drawn by writing new parts on the same principles.

- Find the bundled part or example closest in shape. A bicycle can start from the circles of wheels and the bars of a frame, and a four-legged animal can start from the joint chain of the figure rig.
- Make a new part follow the coordinate system, drawing order, shading method and line treatment of the part it is based on. Following the same method makes it read in the same style as the bundled parts.
- Break the real subject into large masses first and set their proportions and joins. Add details after the proportions of the masses are right.
- If the skill has an extension document, follow its procedure.
- Proceed with an extension without asking before you start. Report the extended parts at delivery.
- For a request whose style itself differs from the skill's aim, such as photographic realism, follow the guidance in SKILL.md.

## What counts as a defect

A defect is a shape that differs from the reference form and is not explained by a cause visible in the picture.

- The reference form is the proportion, simplification and exaggeration that the skill's style sets. Deformation that the style intends, such as large eyes, a large head, short limbs or simplified knuckles, belongs to the reference form.
- Forms that the style does not set follow real people and objects. Examples are the number of joints and the direction they bend, and the order in which parts join.
- Causes visible in the picture are an object covering the area, the frame edge, and the viewpoint and pose. Occlusion counts only when the covering object is visible in the picture.
- If it is unclear whether something is a defect, treat it as a defect and fix it.

## How to check

- Decide whether the picture is finished by opening the rendered image and looking at it. If the picture looks wrong, it has a defect even when the code and numbers are right.
- Look at the whole picture first, then zoom into each defect-prone area one at a time. Defects in small areas are hard to see in the whole picture.
- Crop each zoomed view so that the area nearly fills it. Putting several areas in one crop lowers the magnification.
- Count fingers hand by hand and toes bare foot by bare foot, one at a time in the zoomed view. Do not count the hands of distant figures whose fingers are not drawn individually.
- After a fix, look at the whole picture again along with the fixed area. A fix in one area can change another.
- Record the check result in one line per image. Write the observed state for items without defects as well.
    + Example: `zoom(face, left hand, right hand, both legs), no body defect (left hand 5 fingers, right hand 4 fingers and 1 behind the cup, edge line between the legs), clothing defect (right sleeve end melts into the wrist skin), no object defect (bicycle chain joins the front and rear sprockets)`

## Common defects

The defects below are common in code drawing. When a person or an object with many parts appears, zoom into the relevant areas and check them in every image.

| Defect | Common cause | Fix |
|---|---|---|
| Four or six fingers or toes | The loop count for drawing fingers and the occlusion handling do not match | Count both the loop count in the code and the number on screen, and end a covered finger behind the covering object |
| Body and clothing melt together | Skin and clothing have the same value, or the drawing order is reversed | Draw the body before the clothing, and make the boundary with a clothing outline and a shadow under the hem |
| Touching body parts read as one mass (legs held together, an arm against the torso, fingers held together) | Parts of the same color touch without a boundary | Put an outline, an occlusion shadow or a value difference, or more than one of these, between the two parts |
| A limb or the neck breaks off or floats | Each part's position is computed separately | Compute where a limb starts from the joint coordinates on the torso side, and overlap the parts at the joint |
| An object with many parts joins wrongly (bicycle, chair, glasses, umbrella) | Parts are placed without checking the real form | Set the order in which the real subject's parts join first, then check each joining point |

## Check items

Check from large units to small ones, because fixing the composition also changes the size and position of figures and objects.

- (Composition) Check the layout of the whole frame
    + Is the subject at the intended position and size?
    + Is there room above the head and at the frame edges?
    + Does the frame avoid cutting at joints such as wrists, knees and ankles?
    + Does the subject separate from the background in value or color?
    + Does the strongest value contrast gather on the subject?
    + Do the horizon, vanishing points and eye level agree on one viewpoint?
- (Staging) Check the relations between elements and the light
    + Are the requested subject, number of people, expression, action, props and mood all present?
    + Does the pose read as the intended action?
    + Do the gaze and the body direction fit the situation of the scene?
    + Do held hands, a seat on a chair, feet on the floor and held objects actually touch?
    + Do all shadows and highlights follow the direction of the scene's light source?
- (Body) Check against the reference form of the style
    + Are five fingers, five toes (bare feet), two arms, two legs and two eyes all visible or explained by occlusion?
    + Do the neck, shoulders, arms, hands, pelvis and legs join without breaks?
    + Does a covered limb continue at the same position and direction on both sides of the occlusion?
    + Do touching parts, such as legs held together or an arm against the torso, read as separate?
    + Are the left and right limbs the same length?
    + Do the elbows and knees bend in natural directions?
    + Is the center of gravity over the standing feet or the seat?
    + Do the height and size of the two eyes, the center line of the nose and mouth, and the gaze direction fit the angle of the face?
- (Clothing) Check clothes and worn items
    + Is the boundary between clothing and body visible?
    + Is the clothing free of unintended skin showing through?
    + Do sleeves and trouser hems follow the limbs?
    + Do necklines and hems curve around the body?
    + Are layered clothes in the right front-to-back order?
    + Is the back of a turned body free of front details such as pockets, buttons and lapels?
    + Do straps, fastenings, belts, shoelaces and glasses frames continue without breaking or ending in midair?
    + Do folds start at the points of tension (shoulders, elbows, knees, waist) and fall with gravity?
- (Objects) Check objects and space
    + Do the parts join in the order of the real subject (on a bicycle, the two wheels, the fork and handlebar, the saddle, and the pedals and chain join the frame)?
    + Do parts with a fixed number, such as wheels, chair legs and windows, have the right count?
    + Is the picture free of unrequested extra objects?
    + Do the objects in one scene follow the same vanishing points?
    + Does the size of each object fit its distance in the picture?
    + Do objects touch the surfaces they rest on?
    + Are floor shadows attached to their objects?
    + Does a held object pass between the fingers and read as gripped?
- (Finish) Check the picture surface
    + Do all elements, including parts drawn by extension, read with the same line, shading and texture rules?
    + Is the picture free of seam lines, gaps, floating pieces, unintended smudges and bands at the edges?
    + Can the shapes be identified when the picture is reduced to its use size?

## A painter's judgment

The check items and the skill's rules are tools that support judgment. The final judgment rests on whether the finished picture looks good.

- Treat awkwardness that is not on any list as a defect too.
- If a result that departs from a drawing rule of the skill (proportion values, color schemes, shading steps, composition defaults and similar) looks better than the result that follows the rule, adopt the better-looking result.
- Before adopting it, render both results side by side and compare them. The comparison remains as the basis of the judgment.
- Leave a comment in the scene code with the reason for a setting that departs from a rule. Whoever remakes the picture can then see the intent.
- This judgment applies to drawing rules such as form, color, shading and composition. Content standards follow the rules in SKILL.md.

## Fixing defects

The same code always makes the same picture. A defect in code drawing can be fixed by finding its cause in the code.

- Settle the composition, staging, pose and style carefully at the planning stage to fit the request. Keep the chosen direction while fixing.
- Fix a defect at the stage where its cause arises (form, color, shading, line or finish). A form defect covered with color or effects at the finishing stage shows again at another size or in another style.
- Change few settings at a time, so that you can tell which change had an effect.
- Set no limit on the number of fixes. Repeat fixing and rendering until every check item passes.
- If the cause is a form the engine lacks, write a new part by the method in the extending coverage section.
- Adjust the composition or staging only when several fixes from different readings of the cause and new parts still do not reduce the same defect.
- Start an adjustment with a small change close to the defect. Widen it in this order: the angle of a hand and the position of a prop, part of the pose, then the crop and camera angle.
- Keep the requested subject, number of people, action and mood during an adjustment.
- After an adjustment, apply all check items again from the start, because a change in composition or pose can create new defects.

## Delivery conditions

- Deliver after confirming that every check item in this file and in SKILL.md passes.
- Run the last check on the final render at the delivery resolution, because line widths and seams change with resolution.
- At delivery, report extended parts, choices that depart from rules, and adjusted composition or staging in one line each.
