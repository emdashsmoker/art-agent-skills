# Common Drawing Guide

This guide applies to every picture, whatever the subject and style. It covers extending the skill for requests outside its built-in range, judging defects, reviewing, revising and delivering. Read it before planning and refer to it again during review. Apply the skill's own review items and defect fixes together with the criteria in this guide.

## Requests outside the built-in range

The modules, presets and examples in the skill cover the people, still lifes, objects and landscapes drawn most often. Draw a subject, outfit, pose, prop or place that they do not include by extending the engine on the basis of the skill's principles and reference files.

- Take the proportions, part connections and drawing order from a built-in subject with a similar structure. For example, base an animal on the joint connections of the figure rig and a machine on the part assembly of the objects.
- Give the new subject the same coordinate system, light and style treatment as the other subjects in the picture. Shared settings let the new subject blend into the scene.
- Extend the same way for subjects that the limitations or scope sections mark as unsupported. That mark describes the range of the built-in modules.
- When the extension starts, tell the user what will be extended and the expected limits, then continue the work.

## Defect criteria

A defect is a state that differs from the request or from the look of the skill's style and that nothing visible in the frame explains.

- Judge the form of people and animals against the proportions and deformation that the skill's style defines. Omissions and exaggerations that the style intends count as correct form.
- Visible causes are occlusion (an object visibly covering the front of the part), the frame edge, and the pose and camera angle.
- Judge shape problems outside the lists below by the same criteria. When a judgment is unclear, treat it as a defect.

## Review items

Check the four categories below in order on the full frame. Items in parentheses are examples.

- (Content) Are the requested subjects, counts, attributes (hairstyle, color, outfit, props) and staging all in the picture?
- (Form) Is each subject complete in form?
    + Does the body count match the standard count (5 fingers on each hand, 5 toes on each foot, 2 arms, 2 legs, 4 legs on a four-legged animal)?
    + Are the eyes, nose and mouth all there, with a position, spacing and left-right balance that match the style's criteria?
    + Do the body, limbs, outlines and hair continue without breaks?
    + Do parts that touch or sit next to each other (joined hands, interlaced fingers, legs held together, the border between the torso and the limbs) stay distinct in form and border?
    + Do the shoulders, elbows, hips, knees, wrists and ankles join in a smooth flow of flesh and muscle (a segmented joint like that of a figure or robot is a defect)?
    + Do the bending directions of the joints and the limb lengths fit the pose?
    + Are the parts of objects (wheels and frame, chain, chair legs, glasses frames) connected as their structure requires?
- (Relation) Do subjects that touch or sit close fit together?
    + Do clothing and worn items wrap the body (a collar around the neck, sleeves around the arms, shoes holding the feet, a hat on the head)?
    + Does the body stay inside the clothing, and does the clothing lie along the body surface?
    + Do straps, bands, hems and accessories follow the curves of the body and stay attached where they hang from?
    + Do the fingers of a gripping hand wrap the object, with the object sitting in the hand?
    + Do feet, hips, furniture legs and object bases touch the floor or seat, with their shadows attached at the contact?
    + Do two subjects placed close together overlap in their front-to-back order and stay within their own areas?
- (Frame) Does the whole picture read as one viewpoint and composition?
    + Do the angle and size of every subject fit the height, angle and distance of one camera (vanishing points, tilt of top surfaces, flatness of ellipses, shrinking of distant subjects)?
    + Are clothing and worn items drawn with the extent and shape that the camera angle and pose actually show?
    + Do shadows and highlights follow one light direction?
    + Does the crop fall clear of joints and faces, with room around the subject?
    + Does the requested staging (gaze, expression, pose, mood) read at first sight?
    + Does the subject still read as a silhouette when reduced to the delivery size?

## Zoomed review

After checking the full frame, enlarge the defect-prone parts one at a time and check them again. Defects of parts drawn small rarely show in the full frame.

- Enlarge the face, hands, feet, joints, clothing edges (neckline, cuffs, hems, straps, shoes), contact points (gripping hands, seats, floor) and the seams of precise objects.
- Enlarge each part separately, with a region that the part nearly fills. A region that holds several parts has a low zoom, so small defects look as small as in the full frame.
- Use the skill's zoom tool first. Without one, crop and enlarge the region with image-processing code.
- Count fingers and toes one by one on the enlarged view, for each hand and foot. For a hand touching the body, clothing or an object, follow the border between the fingers and the surface while counting.
- Follow the outline of large parts such as the torso, waist and thighs in the full frame, and look for broken outlines, borders melting into clothing or the background, and twists that the pose does not explain.
- Record the review result briefly as the parts checked and the state observed. Record fingers and toes as the number counted for each hand and foot.

## Painter's judgment

The review items and the skill's rules are starting points for finding defects. Find and fix awkward areas outside the lists with a painter's eye as well.

- When a result that departs from the skill's drawing rules (proportion values, recommended values, style rules) looks better than the result that follows them, adopt the better-looking result.
- Judge what looks better by how convincing the forms are, the balance of the frame, and how well the requested impression comes across.
- This judgment applies to drawing rules. Content rules such as the protection of minors stay as they are.

## Revision and delivery

Revise defects until they are resolved, keeping the direction set during planning. Code drawing makes the same picture from the same input, so a fix to the cause carries straight into the result. Change the drawing strategy conservatively.

- Settle the direction of composition, pose, viewpoint and outfit with enough care during planning. A sound first direction keeps later revisions focused on defects.
- When you find a defect, locate its cause in the code (coordinates, drawing order, masks, rig parameters), fix it and render again.
- When repeated fixes to the same defect bring little improvement, adjust the composition and staging. Start with the smallest change that avoids the cause of the defect (pose, camera angle, crop, prop placement). Keep the requested subject and staging.
- Apply the same review and revision to the adjusted picture.
- Deliver the result after the review confirms that all defects are resolved.
