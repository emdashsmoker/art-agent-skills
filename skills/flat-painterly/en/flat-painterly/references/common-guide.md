# Common Painting Guide

This guide applies to every skill that paints pictures with code. It sets the standards for extending a skill beyond its range, judging defects, reviewing renders and revising them. Read it before starting work. Deciding at the planning stage how to handle fragile parts reduces rework. The proportions and rendering methods of a style follow the skill's own standards in SKILL.md and the other references. Apply the skill's own review items and fixes together with the standards in this guide.

## Subjects beyond the skill's range

The rigs, presets and examples of a skill cover the people, still lifes, objects and landscapes painted most often. Paint subjects, outfits, poses and props that are not listed by extending the skill. The parts and examples of a skill are the starting point for drafting new subjects.

- Start from the closest existing parts, examples and drafting methods in the references.
- First work out the real structure of the new subject (the number of joints and parts, how the parts connect, the materials). Then apply the simplification and exaggeration of the skill's style.
- Draw new parts with the same coordinate units, light, line and coloring rules as the existing parts. This keeps the style consistent across the picture.
- Review new parts with the defect categories in this guide. The skill's own review list has no items for the new subject.
- Extend the skill without asking first. Report the extended range and the remaining limits when delivering the result.

## Judgment standard

A defect is a shape or placement that the simplification and exaggeration intended by the skill's style do not explain.

- Judge body proportions and joint ranges by the stylization the skill's style defines. For parts the skill does not define, use the real structure as the standard.
- A shape that reads as grotesque is a defect even within the latitude of stylization. Examples are a joint bent the wrong way, a neck or waist twisted behind the torso, and a fist attached backwards at the wrist.
- Treat a shape explained by a visible cause as normal. Visible causes are occlusion, the frame edge, the viewpoint and perspective.
- Proportions are judged against the proportions in the skill's references and against the other parts in the same picture. Measure proportions that numbers can settle directly on the render, because estimates and values reported during the work can differ from the actual render.
- Review lists are examples of frequent defects. Treat any part that a first-time viewer would find awkward as a defect, even when no list names it. Treat a part with an unclear judgment as a defect as well.
- When a result that departs from a drawing rule (proportion values, recipes, defaults, placement formulas) looks more natural and better than the result that follows it, choose the better-looking result. Drawing rules are a means to a good picture. Record the reason for the choice in the work log.
- Keep the user's request and the skill's content rules as they are, whatever the judgment on drawing rules. Fix defects while keeping the requested subject, outfit, level of exposure and staging.

## Defect categories

Code painting completes a picture by assembling parts placed by coordinates. Coordinate errors therefore often show up as breaks, misalignment, penetration and excessive segmentation between parts. When two touching parts share the same color and shading, the boundary disappears and they read as one. The items below are examples. Judge defects that are not listed by the closest category.

### Elements

- (Body count) Each hand and each foot has five fingers or toes, and there are two arms and two legs. An object in front explains any hidden part.
- (Proportion) The sizes of the head, torso, limbs, hands and feet fit the style's standard. When the picture holds several people, their sizes also suit one another.
- (Joints) Elbows, knees, wrists, the neck and the waist bend and twist within their range of motion.
- (Direction) Palms, fingers and toes point the way the limb direction and the pose call for.
- (Continuity) Limbs, the neck and the pelvis continue from the torso in one outline and one shading. Joints connect smoothly without doll seams.
- (Separation) Touching legs, fingers and joined hands are told apart one by one by outlines and shadows.
- (Object structure) Parts that connect to each other, such as wheels and frame or handle and body, join as in the real structure.

### Relations

- (Wearing) Collars wrap the neck and shoes hold the feet. Clothes wrap the body along its curves.
- (Layer order) Clothes are drawn outside the body. An element in front covers the element behind it opaquely, outline included.
- (Straps) Straps and bands run along the body's curves from one anchor point to another.
- (Grip) Fingers wrap the held object, and the object sits between the fingers and in the palm.
- (Contact) Feet touch the floor and hips touch the seat. Contact shadows sit where they touch.
- (Proximity) Two elements placed close together keep their own outlines and meet at the boundary.
- (Viewpoint) Objects and clothes are drawn at the angle of the picture's viewpoint. Clothes show only the parts actually visible from that viewpoint.
- (Space) Vanishing points, size by distance, light direction and shadow direction agree across all elements.

### Picture

- (Staging) The pose explains the body's weight and balance, and the action and emotion read clearly. The relations among people and the objects they handle read from gaze and body direction.
- (Request) Every subject, outfit, prop and staging the user requested appears in the picture.
- (Composition) The subject's size and position fit the frame, with margins above the head and to the sides. Crops that cut at a joint are used only when intended.
- (Focus) The strongest contrast and the most careful detail sit at the point where the eye gathers.
- (Consistency) In work with several pictures, the settled build, face, hairstyle and outfit stay the same in every picture. Unless the user sets them, composition and placement differ from picture to picture.

### Surface

- (Render traces) Surfaces and outlines are clean, without stray lines, stains, dots, stair-stepping or bright rims outside the outline.
- (Color) Shadows and reflected light are painted with colors from the palette.

## Fragile subjects

Subjects with many small parts or with parts that touch each other often get defects. Dynamic poses add more defects because joints overlap and twist. Decide how to handle the subjects below at the planning stage, and zoom in on each one during review.

- Hands and feet, especially the count of fingers and toes and the direction of the palms
- Poses where body parts touch, such as joined hands, interlaced fingers, crossed arms, legs held together and crossed legs
- Hands holding objects and the contact surfaces of sitting or leaning poses
- Edges where clothes wrap the body, such as collars, cuffs, shoes and straps
- Objects with thin connected parts, such as bicycles, chairs and instruments

A smoking scene gathers these subjects in one picture. The cigarette sits between the lips or between the fingers, with a thickness and length that suit the mouth and fingers. The ember is at the tip of the cigarette, and the smoke starts at the ember and spreads. The pose continues naturally from the hand holding the cigarette through the elbow to the shoulder.

## Review procedure

- Open the render directly and check the whole picture, then zoom in on the defect-prone parts one at a time. Small defects do not show in the whole picture.
- Zoom in on faces, hands, feet, joints, the boundaries between clothes and body, contact areas, overlap areas and fragile subjects.
- Set each zoom region so that the part nearly fills the zoomed view. Putting several parts in one view lowers the magnification and lets small defects slip by.
- Use the skill's zoom tool when it has one. Otherwise crop and enlarge the region with image processing code.
- Count fingers and toes one by one in the zoomed view of each hand and foot. On a hand that touches the body, clothes or an object, the finger boundaries blend into the contact surface, so defects are easy to miss.
- After judging a preview or a downscaled image, check the final-size render the same way again. Thin lines and small boundaries sometimes show only at the final size.
- Record the review result for each image. Write down the zoomed parts, the counted fingers and toes for each hand and foot, the observed state and the fix. The record keeps zooms from being skipped and grounds later fixes.
- In an environment that cannot view images, tell the user so and deliver the skill's numeric check results with the picture.

## Revision loop

- Settle the core staging and composition of the request at the planning stage. With the direction set first, later revisions can focus on fixing defects.
- Keep revising until every defect is fixed. Code painting can fix the intended shape directly in the scene code.
- Fix a defect by changing the scene code or settings at the stage where its cause arose, then render again. Paint applied over a render leaves edge marks and cannot be reproduced.
- When looking for a cause, change one value at a time. Changing several values together hides which change worked.
- After a local fix, check the whole picture and the parts that already passed again. A fix to one part sometimes breaks another.
- Keep the render and scene code from before each fix. When a fix makes the picture worse, return to the kept state.
- When the same defect does not shrink over repeated fixes, or each fix breaks another part, adjust the approach in the order below. Stop at the step that solves the defect.
    1. (Drafting method) Change the way the part is drawn. Examples are splitting one curve into several pieces and extending the rig or the parts.
    2. (Fine adjustment) Adjust the pose, camera angle and crop slightly while keeping the core staging of the request.
    3. (Composition change) Change the composition and staging, and report the changes with the result. Hiding a defect behind another object belongs to this step.
- In work with several pictures, record the defects found as target states and apply them when planning the next picture.

## Delivery

- Deliver the result after confirming that every defect found in review has been fixed.
- Report any defect that remains after a composition change, with its location and cause, together with the result.
