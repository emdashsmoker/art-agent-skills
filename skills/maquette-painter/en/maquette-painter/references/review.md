# Common Drawing Review

These are the drawing and review guidelines shared by the code-drawing skills. Read this document during planning and apply it again during review. The skill's own review items and defect fixes are in SKILL.md and its references; apply them together with the items here. If the content read earlier in the same conversation is still available, do not read it again.

## Subjects Outside the Catalog

The skill's rigs, presets and examples cover the people, still lifes, objects and landscapes that are drawn often. Build a subject or staging that is not in the catalog by combining existing resources.

- Break the subject into large masses and the connections between them.
- For each mass, find the existing part, example or drawing principle closest in form and structure. For example, start an animal's legs from the joint connections of a human limb, and a bicycle from a combination of circles and cylinders.
- Adapt or combine existing parts, and draw any missing form with the skill's low-level drawing functions. Use the same coordinate system, light and style finish as the existing elements so that everything reads as one scene.
- If the skill has an extension document, follow its procedure.
- When work starts, tell the user what will be extended. At delivery, explain what was extended and the limits that remain.

## Planning

Many defects can be prevented by the choices made while setting the composition and pose.

- When a defect-prone area (next section) is visible, choose a composition and pose that show it at a size and angle where it reads clearly.
- Record the settled design (the figure's build, face, hairstyle, outfit and colors) in the planning document. This record is the reference for checking whether the design changed unintentionally during fixes.
- In a request for several pictures, carry the defects found in earlier pictures into the planning of the next ones as target states.

## Defect-Prone Areas

Code drawing places forms by coordinates, so forms often break apart or misalign. Check the whole picture first, then zoom into each area below and check it again. The list gives examples.

- Faces (position, size and left-right balance of the eyes, nose and mouth, and their match with the head direction)
- Hands and fingers, feet and toes (count, direction, connection at the wrist and ankle)
- Joints and seams (neck, shoulder, elbow, wrist, hip, knee, ankle)
- Areas where body parts touch or fold (legs held together, crossed arms, interlaced fingers, a hand resting on the body)
- Garment edges and fitting areas (collar, sleeves, hem, straps, shoe openings)
- Small props held in the hand or the mouth (cigarette, cup, phone, pen)
- Effects such as smoke, flame, steam and light glow
- Objects with many parts (bicycle, chair, glasses, musical instrument)
- Areas where two figures touch or a figure touches an object

Scenes where several of these elements overlap, such as a dynamic pose or a figure with a cigarette in the mouth, have especially frequent defects. Zoom into more areas in such scenes and review them more closely.

## Review Procedure

1. Open the rendered image and check the overall impression, composition, silhouette and value masses on the whole picture. Also check that the subject and action read when the picture is reduced to its display size.
2. On the whole picture, follow the contours of large parts such as the torso, waist, thighs and limbs, and look for breaks, bumps, ledges and boundaries that melt together.
3. Zoom into each defect-prone area one at a time. Set the crop so that the area nearly fills the zoomed view. Putting several areas in one crop lowers the magnification and hides small defects. Use the skill's zoom tool if it has one; otherwise use code that crops and enlarges the image.
4. Count arms and legs on the whole picture. Count fingers and toes one by one for each hand and foot on the zoomed views. Record hidden fingers together with the object that hides them.
5. Apply the defect categories below and the skill's own review items.
6. After a picture passes at draft size, render it at final size and apply steps 3 to 5 again. Thin lines, stair-stepping and seams sometimes appear only at final size.

- Judge from the rendered image. Use the intent of the code and its numeric output to find causes.
- To check proportions or positions numerically, measure them with code from the rendered image or the scene data.
- In an environment where images cannot be viewed, use the skill's numeric check output, and tell the user which items could not be checked by eye.

## Defect Criteria

A defect is a form that differs from what the skill's style intends and that no visible cause explains. Visible causes are an object covering the area, the edge of the frame, the pose and camera angle, and the omission and exaggeration the style intends.

- Judge the proportions and forms of the body against the deformation the skill's style defines. Treat exaggeration the style intends, such as large eyes, simplified hands or elongated legs, as normal form.
- A form that viewers can hardly accept as exaggeration, even allowing for the deformation, is a defect. Examples are a joint bent in a direction it cannot bend, a neck or waist turned far against the torso, and a fist flipped over at the wrist.
- If a judgment is unclear, zoom in and look again; if it still looks awkward, treat it as a defect.

## Defect Categories

Items in parentheses are examples. Treat any awkwardness not in the list as a defect of the closest category.

### Request Fidelity

- Are the requested subject, number of people, outfits, props, colors and style all present?
- Do each figure's gender, apparent age, build and expression read as intended from the face and silhouette?

### Composition and Staging

- Does the subject sit in the frame at a sufficient size with balanced margins? (a figure that crowds the frame, a figure lost at a small size, a key prop cut off by the frame)
- Is the pose natural for weight, balance and the purpose of the action? (legs placed side by side, arms stretched out horizontally, an acrobatic pose unrelated to the situation)
- Does each figure face the object of its action or the other figure? (two figures standing side by side, both looking straight ahead)
- Do the camera height and angle show the pose and action in an easily readable way?
- Are objects, furniture and background drawn from the same viewpoint (eye level, vanishing points) as the figures?
- In a request for several pictures, does each picture differ in composition, pose and text position so the pictures are distinguishable?

### Body

- (Count) Does each hand and foot have five fingers or toes, and are there two arms and two legs?
- (Continuity) Does the body continue without breaks inside the frame? (a limb that vanishes with nothing covering it, a hand detached from the body, a gap in the contour)
- (Joining) Do connected parts read as one mass? (doll- or figure-like joint seams, ball-shaped bumps at joints, ring-shaped shading, hands or feet in a different value from the limb)
- (Separation) Are parts that touch or overlap separated by contour lines, shadows or value differences, and do the clefts and creases at folding areas follow the form? (two legs merged into one mass, interlaced fingers that lost their shape, an arm melted into the torso)
- (Direction) Do the palm, back of the hand, fingers and toes point in a direction that fits the limb and the pose? (hands, feet or thumbs swapped left and right)
- (Joints) Do joints bend within the style's range of exaggeration, and do the turns of the head, chest and pelvis follow on from one another? (an elbow bent backward, a neck turned far while the chest stays still)
- (Proportion) Do the lengths and thicknesses of the upper arm and forearm, neck, hands and feet fit one another within the style's proportions?
- (Contour) Does the body contour flow smoothly from part to part, and do soft parts sag or press according to gravity and contact? (masses swollen separately like balloons or balls, bumps, dents and steps in the contour)
- (Face) Do the eyes, nose and mouth face the same way as the head, with correct position, size and left-right balance? (a face attached beside the back of the head, two eyes at different heights)

### Garments

- Do garments wrap the body? (a collar separated from the neck, a collar that fails to cover the neck, a shoe that has slipped off the foot, cloth floating off the body)
- Do garments sit outside the body with a visible boundary between garment and body? (skin poking through a garment, muscles or toes showing through cloth, a garment melted onto the body)
- Do straps and bands follow the body surface from one anchor point to the next? (a strap reaching into the air, a neck strap bent at a right angle, a shoulder strap broken partway)
- Do garments and straps show only the faces visible from the current viewpoint and pose? (cloth that should wrap behind the body drawn outside the contour, a front panel stamped onto the back of a turned body)
- Is the front-to-back order of layered garments correct, with clean edges? (a shirt sticking out beside the jacket neckline, broken edges)
- Do folds and drape follow the pose and gravity?

### Objects and Placement

- Do the fingers of a gripping hand wrap the object, with the object sitting in the hand? (an object floating apart from the hand, a mitten-like hand)
- Are small props fixed at their contact points? (a cigarette held between the lips, a cigarette held between two fingers)
- Do smoke, flame and steam start at their source and spread in one flow?
- Do two nearby elements keep their own contours while touching or keeping a gap? (a leg passing through a bed, a boot stepping on a bare leg, a piece overflowing its contour)
- Is each element at its intended coordinates, with an occlusion order that matches depth? (a hand floating in front of the belly, a hand vanishing behind the body)
- Do figures and objects touch the floor, seat or table, with contact shadows?
- Do the size and height of objects fit the figure's body? (oversized shoes, a bed that does not fit the leg length)
- Does each object read as the intended object? (features that identify it, such as a handle, rim or printed surface)
- Do the parts of a many-part object connect in order? (tangled spokes, a broken chain, a broken glasses frame)
- Do the contours of natural forms such as clouds, shorelines and trees vary irregularly? (a perfectly circular cloud, a shoreline drawn with a ruler)

### Light and Surface

- Do all forms and shadows follow the same light direction?
- Do shadows and highlights continue along the form? (a highlight broken at a joint, a dark band cutting across a form)
- Do shadow colors stay within the object's own hue family? (gray or purple patches on skin)
- Are important parts separated from the background or darkness by value contrast?
- Are light effects and textures applied only to the intended surfaces? (forms showing through an opaque object, a lighting effect spilling onto another object)
- Is the surface clean? (unintended stray lines, dots, smudges, seam lines, bright fringes outside the contour, stair-stepping)

## Review Record

Write one line for each reviewed render. List the zoomed areas, the judgment for each category and the location of each defect, and give a short basis for categories without defects.

- Example: `cafe-03: zoomed (face, left hand, right hand, cigarette, both feet), body defect (right hand has 4 fingers, thumb vanishes behind the palm), no garment defect (collar wraps the neck, ankles sit in the shoe openings), objects and placement defect (cigarette floats between index and middle fingers), no light and surface defect (shadow directions agree)`
- If the record of a picture to be delivered has no zoom entry, treat its review as unfinished and start with the zoom.

## The Painter's Judgment

The lists and the skill's rules are a starting point that summarizes frequent defects and proven defaults. The basis of judgment is the finish of the picture as a painter sees it.

- Treat any form that looks awkward as a defect, even if it is not in a list.
- If a result that departs from a drawing rule (proportions, recommended values, process order) looks better than the result that follows it, adopt the better-looking result. Note the reason in the review record so the result can be reproduced.

## Fix Iteration

In code drawing the same code reproduces the same picture, so the effect of each fix accumulates. Set the direction carefully during planning, then keep fixing defects until they are solved.

- If a defect remains, diagnose its cause again and try a different fix.
- Fix a defect in the code or settings of the process stage where it arose, then render again. Painting pixels directly on the finished image breaks reproducibility and leaves boundary marks.
- Narrow the fix to the defect area. A wider fix also changes parts that already passed.
- Keep the result and code from before each fix. If a fix breaks another part, return to the kept state.
- After a fix, apply the whole review procedure again. Check for new defects, regressions in parts that passed earlier, and changes that drift from the design recorded during planning.
- Adjusting the composition or staging partly changes the original intent, so use it conservatively. Adjust the composition or staging of an area when fixes that target different causes stop improving the same defect, or when fixing one part repeatedly breaks another.
- Try adjustments in the order that changes the original intent least: camera distance and angle, then the pose of the defective area, then the staging of the scene.
- If no fix remains to try after the adjustments, present the best result with the defect locations and the methods tried, and ask the user which direction to take.

## Delivery

- Deliver after the review record confirms that every defect is solved.
- If a subject outside the catalog was extended or a result that departs from a drawing rule was adopted, explain this at delivery.
