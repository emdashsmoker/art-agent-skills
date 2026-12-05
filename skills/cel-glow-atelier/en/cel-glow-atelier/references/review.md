# Review Guide

This guide covers checking a render with a painter's eye and fixing its defects. Apply it together with the review section of SKILL.md. Read it before the review starts. Fixes for symptoms specific to this skill are in SKILL.md and the other reference files.

## Defect criteria

- Judge the human body against the proportions and stylized deformation that this skill's style sets.
    + Deformation exaggerates length, thickness and curves, and leaves out detail.
    + Deformation keeps the number of body parts, the order in which the parts connect, and the direction in which each joint bends.
- A defect is a shape, staging or composition that differs from what the style intends and that nothing visible in the picture explains.
    + Visible explanations are occlusion, the picture edge, the pose and angle, and the omission and exaggeration that the style intends.
    + Treat a doubtful shape as a defect.
- The check items below are examples.
    + A shape, staging or composition that a viewer would find awkward is a defect even when the list does not name it.
- When a result that departs from a drawing rule looks better than the result that follows the rule, choose the result that departs.
    + Drawing rules are the rules on shape, proportion, value ranges, color, shading, composition and process written in SKILL.md and the reference files.
    + Check the chosen result against the same check items.
- The render image is the basis of every judgment.
    + Confirm code run results, automatic checks and reports from other workers by opening the image.

## Check items

The examples in parentheses are defects.

### Body

- (Count) Does each hand have 5 fingers and each foot 5 toes, with 2 arms, 2 legs and 2 eyes? A hidden part needs an occluding object visible in the picture.
- (Connection) Does the body continue without breaks, segmentation or fusion?
    + (Breaks) Are the limbs, fingers, body outline and far-side limbs drawn all the way? (an arm ending in midair, a gap at a joint, a missing far leg)
    + (Segmentation) Does the connected body read as one mass? (doll or robot seams such as ring lines at joints, ball-shaped shading, steps at the wrist and ankle, limbs that look plugged into the torso)
    + (Fusion) Do two masses that touch or overlap stay apart through a boundary line, shadow, gap or fold? (two legs merged into one, clumped fingers, a hand merged with the shin)
- (Direction) Do the palm, back of the hand, fingers, thumb and toes face the right way, and do the knees, elbows, wrists, neck and waist bend and turn within the range of a human body? (a reversed fist, a knee bent backward, a thumb on the wrong side, a neck turned far past the shoulder)
- (Proportion) Do the sizes of the head, neck, hands and feet and the length of the limbs match this skill's proportions and the requested build? (a long cylinder neck, stick-like limbs, hands too large for the body)
- (Outline) Do large parts such as the torso, waist, hips, thighs and chest continue in smooth curves? (balloon-like masses, bumps and dents in the outline, stair-stepped outlines)
- (Face) Do the eye heights and sizes, the order and center line of the features, and the direction of the face and skull agree? (eyes at different heights, a far eye outside the cheek outline, a face stuck to the side of the back of the head)

### Objects

This covers clothing, worn items, props, furniture and machines.

- (Wrap) Do clothing and worn items wrap the body? (a collar that floats off or fails to cover the neck, a shoe that leaves the foot, a hat floating above the skull)
- (Layer order) Does clothing lie outside the skin wherever it covers the body? (body parts breaking through clothing, clothing melting into the skin, clothing floating off the body)
- (Straps) Does each strap or band run from a fabric edge or anchor point along the body surface to another anchor point or behind the body? (a strap cut midway, a strap reaching into the air, a strap crossing an odd spot, a neck strap bent at a right angle)
- (Visible pieces) Are clothing and props drawn with only the pieces visible from that viewpoint? (clothing spread flat to show pieces that the viewpoint should hide)
- (Grip) Do the fingers wrap the held object? (fingers acting apart from the object, an object hanging off the hand, a thin prop floating between the fingers or at the lips, smoke starting away from the ember)
- (Structure) Do the parts of an object connect? (a wheel detached from the frame, tangled spokes, chair legs that do not reach the floor)
- (Identity) Does each object read as the intended thing? (a prop mistaken for another object, a shoe sole flattened into a plate)

### Staging

- (Contact) Do feet, hips, hands and leaning bodies touch the surfaces they rest on, with contact shadows? (feet floating above the floor, hips hovering over the seat, a hand floating in front of the belly, a hand vanishing behind the body)
- (Penetration) Do two nearby elements meet at their boundary in the right front-to-back order? (a leg through a bed or box, a prop cutting across the skin, an element overflowing its boundary)
- (Pose) Does the pose fit the balance of weight and the purpose of the scene? (an unintended symmetric upright stance, arms stretched out level, an acrobatic pose, figures not facing their task or each other)

### Picture

- (Perspective) Do all elements follow one camera's horizon, vanishing points and size by distance? (objects drawn at an angle that does not match the composition, sizes that do not match distance)
- (Composition) Do the subject size, margins and edge crops match the intended shot? (a figure cut at a joint, a figure filling the whole frame, a prop leaving the frame)
- (Light) Do shading and shadows follow one light direction? (shadows detached from their objects, highlights broken at the joints, shadows from another light direction)
- (Surface) Does the surface carry only the lines and shading that were intended? (stray lines, dots, stains, white rims outside outlines, light patches that ignore the form, gray or purple bands on skin, limbs showing the outline behind them)
- (Request) Are the subject, build, outfit, props, mood and style features that the user specified all present? In a series, each figure's face, hair and build should stay consistent from picture to picture.

## Zoomed review

After checking the full picture, enlarge each defect-prone part one at a time and check it again. Defects in parts drawn small do not show in the full picture.

- Crop the enlargements from the final-resolution render.
- Use this skill's zoom tool first. When this skill has no zoom tool, use image cropping code.
- Enlarge each part separately. Set the region so that the part nearly fills the enlargement. A region holding several parts has a low magnification, so small defects such as fingers look small again.
- Count fingers and toes in the enlargement, one hand or foot at a time. On a hand touching the body, clothing or an object, the finger boundaries blend into the contact surface and defects are easy to miss.
- Check large parts such as the torso, waist, hips, thighs and chest by following their outlines in the full picture.
- When build and proportion matter, measure widths and lengths from the image or scene coordinates with code.

The table below lists the parts to enlarge. Poses with large movement and scenes where several figures touch have more defects, so enlarge every listed part that appears.

| Target | Parts |
|---|---|
| Face | Eyes, mouth, the boundary of the bangs and forehead, the face outline |
| Hands and feet | Each hand, each foot, interlaced or clasped hands, legs held together or crossed |
| Joins | Neck and shoulders, shoulders and arms, hips and thighs, elbows, wrists, knees, ankles |
| Clothing edges | Collars, cuffs, hems, waistlines, straps, shoes |
| Contacts | Gripping hands, seats, leaning surfaces, parts where figures touch |
| Props | Thin props held between the fingers or in the mouth (cigarettes, pens and the like), smoke and embers, wheels and machine parts |
| New elements | Elements built outside the rigs, presets and examples |

## Fix strategy

Code drawing lets you find the cause of a defect in the code and fix it there. Set the first direction with care. Fix each defect at its cause until it is gone.

- At the planning stage, choose the composition, pose and staging that best carry the request. Keep that direction and fix only the defects.
- Fix a defect by changing its cause in the scene code or spec and rendering again. A result fixed in code can be made again from the same code.
- Fix position defects by computing coordinates from rig landmarks, joint targets and projection functions. Coordinates set by eye cause contact, penetration and perspective defects.
- Fix one defect at a time. Changing several values together makes the cause hard to trace.
- Narrow each fix to the part with the defect. A wide fix breaks parts that were fine.
- Keep the render from before each fix and compare it with the render after. When another part got worse, go back to the earlier state and try a different fix.
- Set no cap on the number of fix rounds. Iterate with fast preview renders. At the end, repeat the zoomed review on the final-resolution render, because thin lines and small defects appear anew at the final size.

Change the strategy conservatively.

- Change the strategy when repeated fixes to the same defect stop improving it, or when local fixes keep breaking other parts.
- Apply the change that alters the original intent least first. The order is replacing how that part is built, adjusting pose details, adjusting the camera and crop, and staging an occlusion that suits the scene.
- Keep the subject, pose and composition that the user specified. When a defect can be fixed only by changing a specified element, ask the user for direction. When asking, show the best result and where the remaining defects are.
- Report what changed and why at delivery.

When working on several pictures, carry the defects found in earlier pictures into the planning of later ones as target states, so that the same defect does not repeat in another picture.

## Review record

- Record the review of each render in one line. Note the enlarged parts, the counts for each hand and foot, the defects found and the fixes.
- Example: `cafe-03: zoom (face, left hand, right hand, hand holding cup, collar), fingers 5 and 5, toes hidden by shoes, defects (right thumb broken in front of the cup, collar floating off the neck), fixes (thumb wrapped behind the cup handle, collar radius set larger than the neck)`
- Deliver when the record of the latest render shows no remaining defects.
- When the work ends because of execution environment limits or because the user stops it, deliver the best result together with the locations of the remaining defects.
