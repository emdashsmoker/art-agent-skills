# Picture Inspection

Inspection criteria shared by every picture drawn with code. Read this file before writing the scene code or spec, and apply it at every render. The inspection items in SKILL.md and the other reference files are specific to this skill's rigs and styles, so apply them together with this file.

## Contents

- What counts as a defect
- Inspection order
- Zoomed inspection
- Defect items
- Defect-prone subjects
- Fixing defects
- Adjusting the staging
- Delivery conditions

## What counts as a defect

- Decide whether a defect exists by opening the rendered image and looking at it
    + Use the code, the coordinates, and the output of automatic checks as material for finding the cause of a defect
    + For proportions that are hard to judge by eye, measure lengths on the rendered image and compare them with the style's reference unit, such as the head height
- A defect is a shape that looks wrong to a first-time viewer and that no cause visible on screen explains
    + The visible causes are occlusion (the object covering the part is on screen), the picture edge, the viewpoint, the pose, and the omission and exaggeration that the style intends
    + The items in this file and in the skill are examples, so apply the same criterion to shapes that no item lists
- Judge the shapes of bodies and objects against the proportions, omissions, and exaggerations that this skill's style defines
    + Omission and exaggeration applied consistently across the whole picture are expressions the style intends
    + A shape that looks grotesque beyond the style's range of exaggeration is a defect, such as a fist flipped at the wrist or a head turned to face the opposite side of the torso
- The skill's drawing rules (proportions, recommended values, symptom fixes) are means to a good-looking picture
    + When a result that follows a rule looks wrong, render an alternative that departs from the rule, compare the two, and adopt the one that looks more natural
    + Record a setting that departs from a rule in the scene code together with the reason

## Inspection order

1. (Whole picture) Check the image reduced to the size it will be used at, then the image at full size
2. (Zoom) Zoom in on each target area of the Zoomed inspection section and check it
3. (Record) Record the location and the target state of every defect found
4. (Fix) Fix the defects as the Fixing defects section describes, then zoom in again on each fixed area and its surroundings
5. (Final check) When no defect remains, apply steps 1 and 2 again to the picture rendered at the final size

- Check the defect items in the order of request, picture, form, relation, and surface
    + A fix to a larger unit changes the shapes of smaller units, so settle the larger units first
    + A target state is a sentence that describes how the area looks after the fix, such as "four fingers wrap around the railing"
- Apply the final check to a picture that passed at draft size as well
    + Thin lines and small blotches first show at the final size
    + In the final check, also look at whether the earlier fixes changed areas that had passed

## Zoomed inspection

A defect in an area drawn small does not show on the whole picture. Zoom in on the target areas below even when the whole picture shows no defect.

- (Target areas) Zoom in on the following areas when they appear on screen
    + The face and the boundary of the hair
    + Hands and feet
    + Joints (neck and shoulder, elbow, wrist, pelvis and thigh, knee, ankle)
    + Edges of clothing and worn items (collar, cuff, hem, strap, shoe)
    + Points where a hand touches an object or the body
    + Boundaries where two elements overlap or lie close together
    + Objects with a precise structure, such as wheels, strings, and machine parts
- (How to zoom) Crop the full-size final render so that one area nearly fills the frame, then enlarge the crop
    + Zoom in on one area at a time, because several areas in one frame lower the magnification
    + Use the skill's zoom tool when the skill has one
    + Without a zoom tool, crop the area with an image library and save it
- (Counting) Count fingers and toes on the zoomed image, one hand or foot at a time
    + Count arms and legs on the whole picture
    + Check each finger boundary of a hand that touches the body, clothing, or an object, because the boundaries blend into the contact surface easily
    + For a distant figure so small that fingers are not drawn one by one even when zoomed, check the silhouette and the pose

## Defect items

Parentheses hold examples. The items run from the largest unit of inspection to the smallest.

### Request

- Does the picture reflect every subject, head count, feature (build, impression, hairstyle, clothing, props), style, and mood that the user specified?
- Have the specified features stayed as strong and as specified through the fixes?
- When several pictures form a series, do the features of the same person stay the same from picture to picture?

### Picture

- (Composition) Is the subject large enough, with margin left at the picture edges?
    + Are figures and objects cut off only at places that look natural?
    + Do the subject and the action still read at the size the picture will be used at?
- (Camera) Do the camera height and angle show the pose and the action?
- (Pose) Is the pose one the person would take in that situation?
    + Do the weight-bearing side, the shoulder tilt, and the pelvis tilt fit the pose?
    + Is the pose free of stiffness and of twisting beyond what the requested situation calls for?
- (Acting) Do the person's gaze and body face the thing being worked on or the other person?
- (Focus) Do the silhouette and the contrast of the subject stand out from the surroundings?
- (Series) When several pictures form a series, do the composition, the pose, and the text position differ from picture to picture?

### Form

Check the form of each single thing.

- (Count) Are the numbers of body parts and object parts right (five fingers on a hand, five toes on a foot, two arms, two legs, the number of wheels)?
    + When a part is absent from the picture, is the object that covers it visible?
    + Are fingers and toes separated so that each one can be counted?
- (Proportion) Are the length and the thickness of each part within the style's proportions (arm and neck length, the size of hands, feet, and shoes, thumb length, limb thickness)?
- (Direction) Does each part point in a direction that fits the body's direction and the pose?
    + Are the palm and the back of the hand, the thumb position, the direction the fingers extend, and the left and right of the feet correct?
    + Are the bending direction of elbows and knees and the rotation of the neck, the waist, and the wrists within the range of the joints?
    + Do the facial features follow the direction of the head?
- (Volume) Do the curves of the body look as if they grow out of the neighboring parts?
    + Does each volume sag toward the side that bears its weight (a mass stuck on like a ball or a box is a defect)?
    + Does the thickness of each limb change gently toward the joints?
    + Is the outline free of unintended bumps, dents, steps, and corners?
- (Face) Does the face read as the requested impression?
    + Do the two eyes match in size and height?
    + Do the nose and the mouth sit on the center line of the face?
- (Hair) Does the hair have a volume that follows the skull?
    + Do the direction of the locks and the line of the ends fit the hairstyle?
    + Are the forehead and the temples free of unintended empty areas?
- (Identity) Do clothing and objects read as the requested things?
    + Are the elements that form the structure of the thing and the parts that identify it present (the front panel and side seams of a garment, the handle of a cup, the heel of a shoe sole)?
    + Do natural things such as clouds, shorelines, and rocks have irregular outlines?
- (Viewpoint) Are clothing and objects drawn at the angle seen from the scene's camera?
    + Are only the faces and pieces visible from that viewpoint and in that pose drawn?
    + Do the top faces of objects on the same plane show the same tilt?

### Relation

Check the relation between two neighboring elements. A picture drawn with code computes its elements separately and stacks them, so defects of this kind are the most frequent.

- (Connection) Do the outline and the shading of parts that form one body continue without a break (neck and shoulder, arm and torso, pelvis and thigh, wrist and hand)?
    + Is every part on screen attached, with none vanishing without occlusion or floating apart?
    + Are the joints free of seam lines, rings, and ball-shaped bumps?
    + Do thin, long elements such as straps, cords, and frames reach the anchor points at both ends?
- (Separation) Does the boundary read where two different elements touch or overlap (legs held together, clasped hands, a hand resting on the body, body and clothing)?
    + Are the creases and folds between touching areas of skin shown?
    + Is the boundary shown by at least one of an outline, a contact shadow, and a difference in value?
- (Front and back) Does the element in front fully cover the element behind?
    + Does the body stay inside the clothing, and do the limbs stay clear of furniture and props?
    + Is the outline of the element behind hidden where the element in front covers it?
- (Contact) Do two elements that should touch actually touch (foot and floor, hips and seat, a leaning body and a wall, hand and object)?
    + Is there a contact shadow where they touch?
    + In a gripping hand, do the fingers wrap around the object, with part of the object hidden behind the fingers?
    + Does a place that bears weight look pressed?
    + Do two elements that should stay apart keep clear of each other's outlines?
- (Wearing) Do clothing and worn items wrap the body?
    + Does the collar circle the neck as a ring?
    + Do sleeves and trouser legs wrap the limbs as tubes?
    + Does each shoe hold the foot and the ankle inside it?
    + Do the edges and straps of close-fitting clothing curve along the body surface and pass behind the body at the body outline?
- (Scale) Do the sizes of people, furniture, props, and the background fit one another?
    + Does the leg length of a seated or leaning person fit the height of the furniture?
    + Does the size of each person fit the perspective of the background?

### Surface

- (Light) Do the lit faces and the shadows of every element follow one light direction?
    + Does each cast shadow start at the point where the object meets the ground?
    + Do light effects, textures, and patterns stay inside the area they apply to?
- (Shading) Is the shading organized into faces that follow the curves of the form?
    + Is the picture free of shading unrelated to the form, such as blotches, bands, and scattered pieces?
    + Do the shading and the highlight of one part continue across the joints?
    + Is the color of a shaded face in the same color family as the lit face?
- (Line) Is the outline smooth and free of unintended lines, dots, and fringes (stepped outlines, lines broken like dotted lines, a bright fringe outside the outline)?
- (Style) Are the lines, the faces, and the shading of every element drawn in the same style, including newly built elements?

## Defect-prone subjects

In the subjects below, several conditions of form and relation meet in one place, so defects are frequent. Decide the items in the table during planning, and zoom in on these subjects at every render.

| Subject | Examples | Decide first |
|---|---|---|
| A hand gripping an object | Cup, phone, railing, tool | The fingers in front of the object, the fingers behind it |
| Body parts in contact | Held hands, interlocked fingers, crossed arms, legs held together, crossed legs, contact between two people | The front-to-back order of each part, the way each boundary is shown |
| Thin, long props | A cigarette, pen, or straw held in the mouth or between the fingers, glasses, straps | The points the prop touches, the length and the thickness of the prop |
| Smoke and flame | Cigarette smoke, steam, a candle | The starting point, the value of the background behind it |
| Poses with large motion | Running, jumping, a twisted body, limbs extended toward the camera | The weight-bearing point, the bending direction of each joint |
| Objects with a precise structure | Bicycle, musical instrument, machine, furniture legs | The number of parts, the points where the parts connect |

- A cigarette is an example in which several conditions meet in one scene
    + A cigarette held in the mouth starts between the lips
    + Two fingers hold a cigarette between them from the front and the back
    + The ember is at the end away from the mouth or the hand
    + The smoke starts at the ember

## Fixing defects

- Resolve a defect by fixing the step that caused it in the scene code or the spec, then rendering again
    + A fix painted over the pixels of the finished image leaves a trace and cannot be reproduced from the same code
    + Narrow the fix to the defective area and leave the code of the areas that passed as it is
- Compare the fixed render with the previous render and check that the areas that passed are preserved
    + Keep the previous render and its code without overwriting them
    + Check at the same time that the features the user specified are preserved after the fix
- Keep fixing and rendering while defects remain
    + The same code reproduces the same picture, so a defect fixed once stays fixed in the next render
    + Continue the repetition until every defect is resolved
- When making several pictures, carry the defects found in earlier pictures and the user's comments over to the next picture
    + Rewrite the defects and the comments as target states
    + Use those target states in both the planning and the inspection of the next picture

## Adjusting the staging

When repeated fixes to the same defect bring little improvement, adjust the staging that produces the defect. Do the same when a fix to one area keeps leading to a defect in another area. Apply the adjustments in order, starting with the one that preserves the most of the request and the direction set at the start.

1. Change the way the defective area is drawn (splitting the piece, a different primitive, a different rig path)
2. Adjust the pose of the defective area within a narrow range (hand position, elbow bend, distance between the legs)
3. Adjust the camera height, the camera angle, or the crop
4. Replace the pose or the composition with another one that conveys the same situation

- Keep the subject, clothing, props, pose, and composition that the user specified
    + When the defect can be resolved only by changing a specified element, present the best render and the remaining defect
    + Then ask the user whether to make the change
- After an adjustment, start again from step 1 of the inspection order
- At delivery, report the adjustment as well

## Delivery conditions

- Deliver a picture that shows no remaining defect in the whole-picture inspection and the zoomed inspection
- Resolve small defects that show only when zoomed in before delivery as well
- Check that the delivered picture is the same as the result of running the delivered code or spec
- When the user asks to stop or the execution environment reaches its limit, deliver the best render together with the locations of the remaining defects
