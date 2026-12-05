# Common Inspection Criteria

These criteria apply to every picture drawn with code. The inspection items in SKILL.md cover only the rigs and styles of that skill, and they apply together with these criteria. Read this document before the first inspection.

## Contents

- What counts as a defect
- Inspection order
- Inspection items
- Zoomed inspection
- Difficult subjects
- Fixing
- Delivery

## What counts as a defect

- A defect is a state that differs from the request or from the conventions of the style and that no visible cause explains.
- Visible causes are an object in front, the canvas edge, the pose and the camera view, and the omission and exaggeration that the style intends.
- Check the human body against the proportions and stylization that the skill's style defines. Proportions that differ from a real body are normal when they stay consistent within the style.
- Inspect from a painter's point of view: check whether the picture looks good as well as whether it meets the rules.
- The inspection items list the defects that occur often. Treat a state outside the list as a defect when it looks awkward to a person who sees the picture for the first time.
- Drawing rules and recommended values are means to a picture that looks good. When a result that departs from a rule on proportion, form, color, composition or process order looks better than the result that follows the rule, choose the result that departs from it.

## Inspection order

1. Open the rendered image and check the whole canvas against the inspection items.
2. Enlarge each defect-prone region and check it as the zoomed inspection section describes.
3. Fix the defects as the fixing section describes, render again, and repeat from step 1.
4. Confirm that no defect remains as the delivery section describes, then deliver.

- Apply the same items to previews and low-resolution renders. Defects in composition, pose and overlap are faster to fix at that stage.
- Where the image cannot be viewed, tell the user and use the numeric checks and stage outputs that the skill provides instead.

## Inspection items

Check from the widest scope to the narrowest. The defect examples in parentheses are examples, and other states of the same kind count as well.

### Whole canvas

- (Request) Every subject, body type, impression, outfit, prop and mood that the user specified is present. The body type, face and hairstyle chosen at the start stay the same after fixes.
- (Readability) Each subject is recognizable on a downscaled view. A prop has the features that identify it (the handle of a cup, the printed face of a book, the heel of a shoe).
- (Composition) The main subject has the intended size and position, and the margins at the edges are kept. A figure that crosses the canvas edge is cut between two joints. In a job with several pictures, each picture has a different composition and layout.
- (Staging) The pose is one that a person in that situation takes. The weight-bearing leg and the supporting surface are visible, and the shoulder line, the hip line and the bend of the joints vary (defect examples: a symmetric upright stance, both arms stretched level, an acrobatic twist). Several figures face each other and the thing they work on.
- (View) Every subject follows one camera view and one scale. Objects and garments show only the faces and pieces visible from that view. The sizes of furniture and props match the body dimensions of the figure.
- (Light) Form shading and cast shadows all follow one light direction. A shaded area keeps the local color family of the lit area.

### One subject

- (Count) Each hand has five fingers and each foot has five toes. Arms, legs, eyes, ears and the parts of an object (wheels, legs, handles, strings) match the real count. When fewer are visible, the object that covers them is visible too.
- (Proportion) The lengths and widths of the parts suit one another within the proportions of the style (upper arm and forearm length, hand size against the face, shoe size against the foot, neck length, thumb length). The left and right limbs differ in length and width only as far as the pose and perspective explain.
- (Connection) The neck, shoulder, arm and hand, and the pelvis, thigh, calf and foot, connect without a break as one contour and one shading. A joint reads as a continuous contour that bends once (defect examples: a ball-shaped joint, a ring line, a seam line, a step, a limb that looks attached to the torso as a separate piece). The parts of an object are attached to its body, and frames, strings and handles connect from the start point to the end point.
- (Direction) A joint bends in the direction and within the range in which it really bends. The palm and the back of the hand, the position of the thumb, and the left and right hands and feet agree with the direction of the limb. The rotation of the neck and waist stays within the range that the torso turns with. The facial features sit on the side that the head faces.
- (Form) A mass of flesh or muscle grows out of the body, sags toward the side that carries its weight and flattens against the surface that supports it (defect examples: a balloon, a ball, a box, a wedge). The contour connects as a smooth curve (defect examples: a bump, a notch, a stair step). The hair has volume that follows the skull, and it has locks.

### Between subjects

- (Separation) Two parts that touch or overlap show their boundary through at least one of an overlap contour, a contact shadow and a difference in value. Legs held together, an arm against the torso, joined hands and interlocked fingers, adjacent masses of flesh, and the body and its clothing can each be told apart and counted.
- (Overlap order) The subject in front covers the subject behind it opaquely. The contour of the subject behind ends at the edge of the subject in front. Figures, furniture, props and the floor stay clear of one another's volume.
- (Contact) The fingers of a holding hand wrap the object, and the object continues behind the fingers. A resting hand, a leaning body, a seated hip and a planted foot sit flush on the surface they touch, with a contact shadow or a compression. The ground shadow starts at the point of contact. A visible hand connects along the arm to the shoulder.
- (Wearing) Clothing, shoes and accessories wrap the body. A collar or neckline circles the neck as a ring, sleeves and trouser hems circle the limbs, and a shoe holds the foot and ankle. The contour of a garment lies outside the contour of the body and follows its surface (defect examples: the body showing through the garment, a garment detached from the body, a garment piece that juts out past the body contour). A strap starts at a corner of the fabric and follows the body surface to its anchor point or to the far side of the body.

### Surface

- (Line) Contour lines connect without breaks or stair steps. Inside a form, only the lines that explain its structure are present (defect examples: a line across the skin, a scratch mark, a dot).
- (Fill) One surface is painted with continuous shading (defect examples: a blotch, muddy shading, a retouching mark, a highlight that changes at a joint, a color stripe unrelated to the form).
- (Edges) The outline of each subject and the four sides of the canvas are clean (defect examples: a leftover piece of base color, a gap, a bright fringe).

## Zoomed inspection

The whole canvas does not reveal defects in small regions. After checking the whole canvas, crop each region below, enlarge it, and check it again.

- The face and the boundary of the hair
- Hands (including a hand that holds an object, a hand that touches the body or a surface, and joined hands)
- Feet and shoes
- The shoulder, elbow, wrist, hip, knee and ankle joints
- The neckline, garment edges and straps
- The boundaries of parts that touch or overlap (an arm and the torso, the two legs, a figure and furniture)
- Props and the points they touch
- Elements newly built outside the rigs and presets

Make and check the zoomed views as follows.

- Put one region in each zoomed view and crop so that the region nearly fills the view. Several regions in one view lower the magnification and hide small defects.
- Use the zoom tool of the skill when it provides one, and otherwise crop with a general image tool.
- Count fingers and toes one by one on the zoomed view of each hand and foot. Even in a skill whose rig guarantees the count, the visible count changes with overlap and occlusion.
- Measure widths and lengths on the image again to check a condition set as a number, such as a proportion.
- Zoom again on the final-size render into regions that passed on the preview. Thin lines and small blotches appear at the final size.
- Check a subject whose detail the style omits, such as a small distant figure, on the whole canvas only.
- Record the zoomed regions and what was confirmed in one line per picture (example: `face normal, left hand 5, right hand 4 plus 1 behind the cup, neckline circles the neck, both feet inside the shoes`).

## Difficult subjects

Defects concentrate in the subjects below. Decide how to construct the region at the planning stage, and check that region first on a low-resolution render.

- (Dynamic poses) In a pose where the limbs overlap the body, such as running, twisting or crouching, check the connection, direction and separation items at each joint.
- (Hands and objects) In an action where each finger bends differently, such as gripping, holding between fingers or pressing, check the count and contact items for each finger.
- (Contact between figures) In a pose where two bodies cross, such as linked arms, an arm over the shoulder or an embrace, check the overlap order and separation items for each arm.
- (Objects with many parts) For an object whose thin parts connect to one another, such as a bicycle, an instrument or a machine, compare the count of the parts and their connection points with the real structure.

Split a subject that gathers several items in one region and check each item separately. For a figure with a cigarette, check the finger count, the contact of the two fingers that hold the cigarette, the contact of the lips and the cigarette, the width and length of the cigarette, the position of the ember, the smoke that starts at the ember, and how plausible the pose is.

## Fixing

- Fix a defect in the code or settings of the process where it arose (form, color, shading, line, finish) and render again. A fix written into the scene code and settings lets the same input reproduce the fixed picture.
- Limit the fix to the defective region and keep the code of the regions that passed.
- Keep the image from before the fix and compare it with the image after the fix. Check the fixed region, its surroundings and the regions that passed earlier again.
- Set no upper limit on the number of fixes, and keep fixing until the defect is resolved. Code drawing gives the same result for the same input, so each fix narrows the range of the cause.
- Change the approach when repeated fixes to the same defect bring little improvement, or when a fix in one region keeps causing a defect in another. Try the changes in the order of the smallest change to the picture.
    1. Change how the region is constructed (split the piece, use other shapes and tools, draw it directly outside the rig)
    2. Adjust the pose of the region (hand position, limb angle, prop position)
    3. Adjust the camera and the frame (distance, height, angle, crop)
    4. Replace the pose and staging
- Keep the conditions that the user specified when the approach changes. For a defect that only a change to a specified condition resolves, present the best result with the location of the defect and confirm the direction with the user.
- Add the defects that the user pointed out and the defects that recurred in inspection to the inspection items for the later pictures of the same job.

## Delivery

- Apply the whole-canvas inspection and the zoomed inspection to the final-size render, confirm that no defect remains, then deliver.
- Check inspection results and numbers reported by another worker or tool again on the result image.
- Tell the user at delivery which elements were newly built outside the rigs and presets.
- When an environment limit or a stop request from the user ends the fixing early, report the location and description of the remaining defects together with the result.
