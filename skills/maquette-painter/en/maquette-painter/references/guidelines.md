# Drawing guidelines

This document applies on top of the skill's workflow and review checklist. Read it before planning starts, because it holds the items to fix during planning and the review criteria.

## Extending the range of subjects

The rigs, presets and examples in the skill are starting points for subjects that are drawn often. Build any subject, pose, outfit, prop or composition outside them as a new element, and keep the style of the skill.

- Find the subject with the closest structure in the reference documents and examples. Apply its proportion references, its way of splitting parts, its drawing order and its shading to the new element.
- If the skill has a document on extension steps, follow those steps.
- Check the proportions, counts and joins of a new element directly on the rendered image. Include the element in the zoomed check.
- Report the new elements at delivery.

## Items to fix during planning

For elements where defects are frequent, write the target state as a sentence before writing scene code or settings. The more concrete the first setup is, the fewer fixes follow.

| Item | What to fix |
|---|---|
| Pose | Where the weight rests, where the body meets the floor or furniture, which way each joint bends |
| Hands and feet | For each hand and foot, where it rests, what it touches, and which way the palm or toes point |
| Viewpoint | For each element, the faces seen and the faces hidden from the camera position |
| Overlap | The front-to-back order of overlapping elements |

- Draw only the pieces of clothing and props that are actually seen from the chosen viewpoint.
- Fix these items in more detail for scenes with large movement, contact or many overlaps, because defects increase in such scenes.

## Review criteria

- The rendered image is what gets reviewed. Numbers in the code, automatic check results and reports received from others are supporting material.
- The reference for the shape of bodies and objects is the stylization that the skill's style defines. Omission and exaggeration intended by the style count as the normal shape of that style.
- A defect is a shape that differs from the reference of the style and is not explained by a cause visible on the picture. Visible causes are occlusion, the picture edge, pose and angle.
- Look for awkward areas outside the defect types below as a painter looks over their own picture, and treat them by the same criteria.

## Defect types

Check the types below in order on the full view and on the zoomed views. The examples are typical cases.

| Scope | Type | What to check | Example defects |
|---|---|---|---|
| Part | Count | Does the number of body parts and components match the reference count? | A hand or foot with 4 or 6 digits, a far arm or leg that has vanished, a wrong number of wheels or chair legs |
| Part | Shape | Does each body part and object read as what it is, with proportions inside the reference of the style? | A hand like a mitten, a foot like a sock, a mass that looks like a balloon or a wedge, bumps and dents on a contour, a prop that reads as another object |
| Part | Direction | Do hands, feet, joints and the head point the way the pose needs, within the range a person can reach? | A hand with palm and back swapped, a fist turned against the arm, a thumb on the wrong side, an elbow or knee bent backward, a neck or waist turned too far, facial features that do not match the head direction |
| Boundary | Break | Does a shape that should continue run without a gap? | A hand detached from the arm, a strap cut off midway, a floating piece |
| Boundary | Over-separation | Does an area that is one surface look like one shape without a seam? | A seam like a doll joint, shading that changes at a joint, a limb that looks plugged into the torso |
| Boundary | Fusion | Does the border between two different areas read? | Two legs merged into one mass, fingers clumped together, clasped hands whose shape has collapsed, a lost border where skin meets skin, clothing melted into the body |
| Between elements | Wearing | Do clothes, shoes and accessories wrap the body and follow its curved surface? | A collar detached from the neck, a shoe that does not hold the foot, the body poking through clothing, clothing that floats off the body or sinks into it, a strap that runs off the body, a strap that ends without an anchor point |
| Between elements | Contact | In gripping, leaning, sitting and standing, do the two elements meet at their surfaces? | Fingers that do not hold the object, a hand floating in the air, a foot floating above the floor, a leg sunk into furniture, a shadow detached from the foot |
| Between elements | Overlap | Is the occlusion order of elements placed front and back correct? | A reversed front-to-back order, the contour of a rear element showing through a front one, a shape that spills over its neighbor |
| Scene | Viewpoint | Do all elements follow one camera position and one perspective? | An object drawn at an angle that differs from the composition, clothing drawn with pieces that are not seen from that viewpoint, a size that does not match the distance |
| Scene | Light | Do shading and shadows follow the chosen light source? | A shadow that disagrees with the light, skin color that changes across one body, a patch of light that differs from the surrounding lighting |
| Scene | Surface | Do fills and lines hold only the intended shapes? | Blotches, bands, stray lines, dots, a halo outside a contour, a stair-stepped contour |
| Picture | Staging | Is the pose natural for the situation, and does the action read? | A stiff symmetric stance, a body twisted like an acrobat, a hand floating without purpose, a body and gaze that do not face their target |
| Picture | Composition | Do the size, position, margins and cropping of the subject match the intent? | A figure that fills the frame edge to edge, a body cropped at a joint, an action too small to read, the same composition repeated across several pictures |

## Zoomed check

Defects in small parts do not show on the full view. After checking the full view, zoom into the parts where defects are frequent and check again.

- Zoom on the render at delivery size. Crop each part separately so that one part nearly fills the zoomed view.
- If the skill has a zoom tool, use it. If not, crop and enlarge the area with whatever the environment provides.

| Subject | Parts to zoom into |
|---|---|
| Face | Facial features, the border between hair and skin |
| Hands and feet | Each hand and each foot |
| Joints | Neck and shoulders, elbows, wrists, pelvis and thighs, knees, ankles |
| Clothing | Neckline, sleeve ends, hem, both ends of each strap and the path it runs along |
| Contact | A hand holding an object, the seat surface, feet and floor, body parts touching each other |
| Objects | The joins of an object that is recognized by how its parts connect (bicycle, chair, glasses and so on) |
| New elements | Every element built by extending the range of subjects |

- Count fingers and toes on the zoomed view, one hand or foot at a time.
- For a hand or foot that touches or presses against another surface, check down to the borders between the fingers. The borders blend into the contact surface, so defects are easy to miss.
- Zoom into more parts for scenes with large movement, contact or many overlaps.
- For a small prop held in the mouth or between the fingers (a cigarette, a pen, a straw and so on), zoom into every point of contact. Elements that are hard to draw, such as fingers, the mouth, the prop and smoke, gather at one point.

## Fixing

In drawing with code, the same code makes the same picture again. The effect of a fix stays in the next render, so keep fixing a defect until it is solved.

- Record a defect as a location and a target state. Example: the right palm rests on the side of the waist
- Apply the fix to the code or settings of the stage where the cause arose, then render again.
- Narrow the fix to the defective part. After rendering again, zoom into the fixed part and compare the surrounding parts with the previous render.
- If repeated fixes to the same defect bring little improvement, change how that part is built. What can change is the way the parts are split, the drawing order and the method of making the shape.
- Adjust the composition and staging only for a defect that remains after the build method has changed. Keep the subject of the request and the elements the user specified. Apply adjustments from the smallest change upward. An example order is the hand position, a simpler pose, the camera distance and angle, then the crop.
- In a job with several pictures, carry the defects found in one picture into the planning and review of the others as target states.

## Latitude in drawing rules

Drawing rules such as proportion figures, remedy figures, presets and checklist items are starting points for getting a good-looking picture.

- Render the result that follows a rule and the result that departs from it, and compare them. Adopt the better-looking result.
- The criterion for adoption is how natural and appealing the picture is within the requested subject and style.

## Delivery

- Check the full view and the zoomed views again on the render at delivery size.
- Deliver after confirming that every recorded defect is solved.
- For a defect that remains after the composition and staging were adjusted, report its location and the fixes that were tried.
- Report the new elements and the adjusted composition and staging as well.
