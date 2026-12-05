# Painting Quality Guide

- Scope extension, review and revision standards that apply to every subject and style
- The skill's own review items and symptom fixes apply on top of these standards

## Scope extension

- (Starting point) The rigs, presets and examples in the skill are starting points for a picture
    + Subjects and poses that the skill does not include are built anew by combining the shapes, projection, shading and recipes of the existing reference files
    + Subjects and poses that a limitations section lists as unsupported are also extension targets (they are items that the rigs and presets do not cover)
    + Examples of extension targets are animals, vehicles, musical instruments, special costumes, and poses and contact actions that the skill does not include
- (Structure first) Write down the part layout, connections and proportions of a new subject before writing coordinates
    + The written structure is the reference for checking missing parts and broken connections during review
    + For example, a bicycle consists of two wheels, a front and a rear frame triangle, a front fork, handlebars, a saddle, a crank with two pedals, and a chain
- (Unified style) Paint extended elements with the same light, line and color functions as the existing parts
- (Way of working) Extend without asking a separate question
- (Report) List the extended elements and the expected level of finish in the result report

## Review procedure

- (Full frame) First check request fidelity, composition, silhouette and value contrast on the full frame at the size of use
- (Zoomed crops) Crop the areas where defects are frequent one at a time and enlarge them to the original resolution or more
    + Target areas are the face, hands, feet, joints, boundaries where body masses meet, the neckline, sleeves, hems and straps of clothing, contact points between hands and objects, and boundaries where objects meet
    + Set each crop so that one area nearly fills it (a crop that holds several areas has a low magnification and hides small defects)
    + Count fingers and toes on the zoomed crop, one hand or foot at a time (for hidden fingers, confirm the covering object and add them)
- (Measurement) Measure proportions, spacing and positions on the rendered image with code (convert widths and lengths into a base unit such as the head height)
- (Preview review) Fix structural defects quickly at preview resolution
- (Final review) Repeat the zoomed review after rendering at the final resolution (thin lines, small fingers and grain defects appear at the final resolution)
- (Regression check) After each fix, check the full frame and the crop of the fixed area again
    + Keep the result before a fix under another file name for comparison and restoration
    + Compare the effect of a local fix on other areas by placing the previous result side by side
- (Record) Record the zoomed areas and the observed state in one line per image
    + Record the observed state for items without defects as well
    + Example: `stair-01: zoom(face, hand_l, hand_r, feet), fingers(left hand 5, right hand 4 and 1 behind the railing), connection(right shoulder seam visible), clothing(collar wraps the neck)`
- (Series review) Compare several pictures together on one screen
- (Carry forward) Write repeated defects into the planning document of the following pictures as target states

## Defect types

- (Reference form) The reference for judgment is the form that the skill's style defines (rig proportions, deformation, intended omissions)
- (Anatomy reference) Real human anatomy applies to the properties that hold regardless of style (the direction in which joints bend, the number of body parts, the center of gravity)
- (Defect) A form that differs from the reference form and that no visible cause explains
    + Visible causes are a covering object in front, the frame edge, pose and angle, and an intended omission of the style
    + A form that a viewer finds awkward is a defect even when it falls outside the list below
- (Frequency) The most frequent defects of code painting are connection defects (breaks, segmentation, fusion) and the relation defects (contact, overlap) that come from misplaced coordinates

### Form

- (Count) Body parts and object parts follow their real number
    + Five fingers and five toes on each hand and foot, two arms and two legs
    + Objects follow their real number of parts (two wheels and two pedals on a bicycle, four legs on a chair and so on)
- (Proportion) Sizes and ratios follow the reference form of the style
    + Measure arm length, hand and foot size, neck length, and shoe and prop size against the head height
    + In a series and in repeated revisions, fix the target body measurements in the planning document (the body drifts little by little as fixes accumulate)
- (Direction) Joints, hands, feet and faces point the way the pose requires
    + Joints bend in the directions real joints bend, even within the exaggeration of deformation (an elbow or knee bent backward, a fist turned inside out, and an over-rotated neck or waist are defects)
    + Palms, fingers and thumbs point in the direction that fits the hand's action and its side
    + Facial features face the same direction as the skull
    + The neck, upper body and pelvis share a large rotation

### Connection

- (Break) Forms that should continue break only where a covering object is visible
    + Targets are limbs, body contours, straps, collars, outlines and shadows
    + A limb that passes behind the body enters and reappears at anatomically continuous points
    + A strap runs along the body surface from the edge of the fabric to its anchor (where the body hides it, it passes behind the body at the contour edge)
- (Segmentation) A continuous form reads as one contour and one shading
    + Paint shoulders, elbows, wrists, hips, knees and ankles without seams (ring lines at joints, limbs that look like plugged-in cylinders, and shading that changes at joints are defects)
    + The contour from the neck over the shoulder to the arm, and from the pelvis to the thigh, is one curve
- (Fusion) Forms that should be separate show their boundaries
    + Two legs that touch, fingers held together and clasped hands each have their own contour and a shadow between them
    + Adjacent body masses are separated by boundary lines, creases and cleft shadows
    + Body and clothing are separated by a boundary line and a value difference
    + Adjacent elements of the same color are separated by a value difference or an outline

### Relation

- (Contact) Elements that should touch actually meet
    + Clothing is the outermost layer that wraps along the body's curved surfaces (a collar is a ring wider than the neck, a shoe holds the ankle inside its opening)
    + The fingers of a gripping hand wrap around the object (the gripped section of the object is hidden behind the fingers)
    + Where feet, buttocks or a back meet a supporting surface, there is a contact shadow
- (Overlap) Two overlapping elements have a clear front-to-back order
    + The body stays inside the clothing (a body sticking out of clothing or a clothing edge spilling outside the body contour is a defect)
    + Limbs overlap furniture and other people's bodies front to back without passing through them
    + Two elements placed close together either touch or keep a clear gap (a partial overlap or spill-over is a defect)
    + An opaque element in front hides the contour lines behind it
- (Viewpoint) Every element is drawn from the same camera viewpoint
    + The tilt of object tops and their vanishing directions match the scene's viewpoint
    + An object resting on the body or on a tilted surface follows the tilt of that surface
    + Draw only the sections of clothing that are actually visible from the viewpoint (front elements of the body are omitted in a back view, and the inner sections of fabric hidden by the body are omitted)

### Surface

- (Stray marks) Only intended lines and shading remain in the frame (lines crossing the skin, ink dots, unexplained blotches and bands, bright rims outside the contour, and stair-stepping are defects)
- (Light) All shading and shadows follow the direction of one light source
    + Highlights and shadows continue across joints and part boundaries
    + Shaded skin is a darker tone of the same skin color family
    + A cast shadow starts where the object meets the ground

### Composition

- (Readability) The figure's action and props read at the size of use
    + In a scene where the action reads weakly, adjust the camera distance or the figure's share of the frame
    + The subject and the background are separated by value
- (Pose) The pose fits the situation and the center of gravity
    + The liveliness of a standing pose comes from weight on one leg and a pelvis and shoulders tilted in opposite directions
    + An acrobatic pose that the request does not ask for is replaced with a relaxed everyday pose
    + Figures who appear together turn their bodies toward the task or toward each other
- (Margins) Keep margins around the subject and at the frame edges
- (Frame edges) The frame edge passes between joints (a frame cut at a joint is a defect)
- (Series variety) In a series, vary the composition, viewpoint and text position from picture to picture

## Difficult expressions

- (Targets) Hands gripping small objects, clasped or folded hands, legs held together or crossed, dynamic poses, contact between two figures, and smoking scenes
- (Planning) Write finger placement, front-to-back order and contact points into the planning document in advance
- (Review) Always check the areas that hold difficult expressions on zoomed crops
- (Cigarettes) A smoking scene brings together mouth and hand contact, an ember and translucent smoke in one frame
    + A cigarette in the mouth starts between the lips (the lips lightly wrap around the cigarette)
    + A cigarette between the fingers sits between the index and middle fingers (the two fingers press the cigarette from both sides)
    + The ember sits at the tip of the cigarette (in a dark scene, warm reflected light on the nearby fingers and face)
    + Smoke starts from the ember as a thin stream (it becomes a wider, fainter, translucent shape as it rises)

## Painter's judgment

- (Purpose) The skill's numbers, presets and checklists are means to a good-looking picture
- (Painter's eye) Treat awkwardness that no list names as a defect, even in a result that follows every rule
- (Departing from rules) When a form that departs from a craft rule looks better, adopt that form
    + This applies to craft rules such as proportion values, color, shading and composition (conditions that the user specified are kept)
    + List the rule that was departed from and the reason for the choice in the result report
- (Comparison) When it is unclear which option is better, render both side by side and compare

## Persistent revision

- (Direction setting) Settle composition, viewpoint, pose and palette carefully at the planning stage
- (Persistence) Repeat fixes within the settled direction until every defect is resolved (the same input produces the same picture, so the effect of each fix accumulates)
- (Fix order) Fix form, connection and relation defects before surface defects (fixing a form repaints the surface)
- (Fix unit) For each defect, fix the script or spec that caused it, then render again
    + Narrow the scope of a fix to the defective area (a broad fix unsettles areas that were already resolved)
    + Limit the number of items changed at once to a number whose effect can be traced
    + Apply fixes by rendering again (pixel overpainting leaves boundary marks)
- (When to change strategy) When the improvement on the same defect keeps shrinking, or when local fixes keep breaking other areas
- (How to change strategy) Apply the means with the smallest change first, conservatively
    + The order is part construction, the pose of the defective area, the whole pose and camera angle, then composition and staging
    + The subject and intent that the user requested are kept after the change
- (Delivery condition) Deliver after confirming that every defect found in review is resolved
- (Remaining defects) List the location and cause of any defect that remains after a strategy change in the result report
