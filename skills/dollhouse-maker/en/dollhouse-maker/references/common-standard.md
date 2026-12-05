# Common quality standard

This standard applies to every picture, whatever the style or subject. Read it when the work starts. At the review step, check the review procedure and the defect types again. Apply this standard on top of the review items and defect fixes in SKILL.md and the other reference documents.

## Terms

| Term | Meaning |
|---|---|
| Defect | A form that differs from the real appearance or from the appearance the skill's style intends, and that no cause visible on screen explains |
| Cause visible on screen | An object that covers the part, the edge of the frame, the pose and viewpoint, or an omission or exaggeration the style intends |
| Reference form | The proportions and forms the skill's style defines. A human body follows the skill's own stylized proportions |
| Expressive range | The subjects, poses, outfits, props and compositions that the skill's rigs, presets and examples cover |
| Specified condition | A subject, character trait, body type, outfit, prop, pose, composition or style that the user stated directly in the request |

## Extending the expressive range

The rigs, presets and examples bundled in the skill are a starting point for frequently requested subjects. Draw a request outside the expressive range by combining the bundled elements or by writing new elements. Apply the same policy to poses, outfits, props, subjects and compositions that the skill documents list as unsupported.

- Before extending, read the example and the reference document closest to the request.
- Try the extension in the order below. When an earlier method expresses the request, draw with that method.
    1. Combine existing parameters and presets
    2. Modify the closest rig, part or example
    3. Write a new element with the skill's extension procedure or basic shapes
- For a subject the skill holds no information about, first work out its real structure: the proportions of the large masses, the number of parts, the order in which the parts connect, and the faces visible from the chosen viewpoint.
- Draw a new element with the same coordinate system, camera, light source, line treatment and shading method as the existing elements. An element built in a different way looks pasted onto the picture.
- Extend without asking the user. Report the extended elements and the remaining limits at delivery.
- An extended element has no verified example, so include it in the zoom check.

## Design before drawing

Decide the items below before setting coordinates. Changing a relation between forms later means setting every related coordinate again.

- (Viewpoint) Fix one camera position and direction. Draw only the faces and pieces of clothing and objects that are visible from that viewpoint.
- (Front-to-back order) For each pair of overlapping elements, decide which one lies in front. Clothing lies outside the body. A hand holding an object overlaps in the order palm, object, fingers.
- (Contact points) For each pair of touching elements, decide where they touch. This covers a hand and an object, a foot and the floor, the body and furniture, a garment edge and the body, and both ends of a strap.
- (Paths) For a continuous form, decide the path from its start to its end. An arm runs from the shoulder to the fingertips, a leg from the pelvis to the toes, and a strap from one anchor point to the other.
- (Specified conditions) List the specified conditions. For a condition that can be expressed as a number, such as a proportion, write the target number as well.

The elements below are prone to defects, so mark them for the zoom check from the first render.

- Hands, feet and joints
- Poses in which body parts touch or overlap
- Garment edges, straps, bands, shoes and accessories
- Objects held in the hand, objects held in the mouth, and furniture the body leans on
- Thin or repeated structures such as wheels, spokes, cords and window bars
- Dynamic poses, and body parts that point toward the viewer and look shortened
- Elements without a fixed shape such as smoke, flame, water and cloth

Staging in which a thin object sits between two fingers or in the mouth brings these elements together in one frame, so it is the hardest case. A cigarette is the typical example. For this staging, check each of the following: the number and bend of the fingers, the place where the object touches the fingers or lips, the direction of the object as seen from the viewpoint, the place where the smoke starts, and the value difference between the smoke and the background.

## Review procedure

Review by opening the rendered image. Numbers in the code, a passing automatic check and a report from another worker support the image check.

1. (Full frame) On the image reduced to the size it will be used at, check the subject, the composition, the staging and whether the specified conditions are met.
2. (Zoomed view) Zoom in on the defect-prone parts one at a time, following the zoom check section below.
3. (Defect check) Apply the check questions of the defect types section to each part.
4. (Record) Write down the parts zoomed and the result of each check. For a defect, write the part, the symptom, the cause and the fix.
5. (Fix) Fix the defects following the fixing section.
6. (Recheck) Check the fixed part, its surroundings and the full frame again.

### Zoom check

- (Targets) Zoom in on the face, hands, feet, joints, contact areas, garment edges, the full path of straps and bands, shoes, objects held in the hand or mouth, extended elements, and the part fixed in the previous round. The joints are the shoulder, elbow, wrist, the place where the pelvis meets the thigh, the knee and the ankle. The garment edges are the neckline, the sleeve ends, the waist and the hem.
- (Magnification) Put one part in each view. Choose the area so that the part nearly fills the zoomed view. When several parts share one view, a small defect looks as small as it does in the full frame.
- (Tool) Use the zoom tool the skill provides. For a skill without a zoom tool, crop and enlarge the area with an image library.
- (Counting) Count elements with a fixed number, such as fingers, toes and spokes, one by one in the zoomed view.
- (Measuring) Check an item that can be checked as a number, such as a proportion, with a number measured from the image or the coordinates.
- (Final size) Fix rounds may run on a preview or at low resolution. After rendering at the final size, check the full frame and the zoomed views again. Thin lines and small defects that were not visible at low resolution appear at the final size.
- (Several pictures) In a task with several pictures, check a defect found in one picture on the same part of the other pictures. Carry the defects found into the plan of the next picture as target states.

## Defect types

Check defects in four groups: single form, relation between forms, scene consistency and picture staging. The examples in the table are examples. Treat a form that is not in the table as a defect when it fits the definition of a defect.

| Group | Criterion | Check question | Examples of defects |
|---|---|---|---|
| Single form | Count | Does the number of body parts and components equal the real number? Is the object that covers a hidden part visible on screen? | Four or six fingers or toes, a limb missing with nothing covering it, wheels or spokes that differ from the real number |
| Single form | Proportion and contour | Do the length, thickness and size fit the reference form and the specified conditions? Is the contour smooth from its start to its end? | Arms or a neck that are too long, a thumb as long as a finger, balloon-like or stick-like limbs, bumps and steps in a contour, a specified body type weakened during fixes |
| Single form | Direction | Do the direction and bend of each part stay within the range the skeleton allows? | A swapped palm and back of the hand, a thumb on the wrong side, a fist turned against the forearm, an elbow or knee bent backward, a neck or waist turned further than the torso allows, facial features that disagree with the direction of the head |
| Relation between forms | Connection | Do forms that should connect run on without a break? Does a seam read as one surface? | A limb cut off from the body, a hand growing from the body without a forearm, shoulders and knees divided like doll joints, a strap that breaks midway or ends in mid-air, shading that breaks at a joint, a wheel or handle detached from its body |
| Relation between forms | Separation | Is the boundary between different forms marked by an outline, a value difference or a contact shadow? | Two legs fused into one mass, fingers clumped so they cannot be counted, interlocked hands whose form has collapsed, a boundary where body and clothing blend, a boundary that disappears between body parts that touch, garment pieces merged into one |
| Relation between forms | Overlap | Does the front-to-back order match the design? Does the form in front fully cover the form behind it? | A body poking through clothing, a limb passing through furniture or the floor, an outline from behind showing over the form in front, the edges of two close elements spilling over each other |
| Relation between forms | Contact | Do elements that should touch meet at the contact point? Is there a contact shadow? Does a wrapping element go around its target? | A hand floating in front of the body, a shoe off the foot, a collar detached from the neck, clothing lifted off the body, fingers set apart from the object they hold, a foot floating above the floor or sunk into it |
| Scene consistency | Viewpoint | Is every element seen from one camera? Are only the faces visible from that viewpoint drawn? | An object set at an angle that differs from the composition, a garment piece that is not visible from that viewpoint, edges that do not meet at one vanishing point, a size that does not fit the distance |
| Scene consistency | Light | Do the shading and shadows follow one lighting design? Does a shadow start at the object that casts it? | Shadow directions that differ between elements, a shadow detached from its object, color patches unrelated to the light source, a part that sinks or stands out with a brightness different from the surrounding light |
| Picture staging | Composition | Is the subject inside the frame at a sufficient size? Do the margins and crops match the intent? | A subject that fills the frame or is too small, a figure cropped at a joint, a prop that runs out of the frame, a composition repeated within a series |
| Picture staging | Pose and staging | Is the pose natural for the situation? Do the figures, objects and gazes relate to one another? | A stiff symmetrical pose, a pose twisted like an acrobat's, a gaze that does not look at its target, a prop placement that does not suit the situation |
| Picture staging | Recognition | Does a first-time viewer recognize each element as the intended subject? | A prop that looks like a different object, a figure that reads as a different sex or impression from the one intended, a hand position that reads as an unintended action |
| Picture staging | Finish | Is the surface free of unintended marks? Do the traits of the style show? | Stray lines and bands across a form, stains and dots, stair-stepping, a rim outside the outline, traces of retouching |

- Defects in the relation between forms increase with dynamic poses, overlapping figures and staging with many contacts. Widen the zoom targets for such pictures.
- Treat an omission or exaggeration the style intends as normal expression. Treat an omission or exaggeration that looks grotesque even within the style as a defect.

## The painter's judgment

- Review with the eye of a first-time viewer as well as against the rules. Treat an area that looks awkward at first sight as a defect even when no rule in the documents covers it.
- The skill's drawing rules are a means to a good-looking picture. The drawing rules are the proportion numbers, recommended ranges, defect fixes and recommended compositions. When a result that departs from a drawing rule looks better than the result that follows it, choose the better-looking result.
- Compare the two results as images rendered under the same conditions. Keep the numbers of the chosen result in the scene code or the settings.
- Keep the specified conditions through judgment and fixing. After each fix, check that no specified condition has been weakened.

## Fixing

- Fix a defect in the scene code or the settings of the step where its cause arose, then render again. The finished image must be reproducible from the scene code and the settings alone.
- Narrow the fix to the defective part. Keep the scene code, the settings and the render from before the fix, and compare them with the result after the fix. When a fix makes another part worse, start again from the kept state.
- Continue fixing and reviewing while a defect remains. A picture drawn with code gives the same result from the same input, so defects decrease as each cause is narrowed down and fixed. Read an iteration count written in the skill documents as a minimum or an estimate.
- Widen the means of fixing in the order below. A later means moves further from the requested picture, so try the earlier means thoroughly before moving on.
    1. Adjust parameters and coordinates
    2. Change how the defective part is built. This covers splitting a part, using another tool and writing a new part
    3. Adjust the pose of the defective part. This covers the position of a hand, a joint angle and the position of a prop
    4. Adjust the camera and the framing
    5. Replace the pose or the staging
- Two conditions allow a move to the next means. The first is that the defect does not decrease after repeated fixes aimed at different causes. The second is that fixing one part repeatedly creates defects in another part.
- For means 3 and later, first try adjustments that keep the specified conditions. When a specified condition is changed, report the changed element and the reason at delivery.

## Delivery

- The condition for delivery is that no defect remains in the full frame and the zoomed views of the final-size render.
- At delivery, report the extended elements, the choices that depart from the drawing rules and the changed specified conditions.
- When a picture is delivered with a defect remaining because of a limit of the execution environment or a stop request from the user, report the location and state of the defect and the fixes tried.
