# Common drawing guidelines

This document is a guideline that applies to every picture, whatever the style and subject of the skill. The skill body and the other reference documents cover the usage and the defect remedies that are specific to this skill's engine. This document covers the criteria that every picture shares for extending the range, review, revision, discretion and delivery. Read it before planning. Apply it at every render. Designing a scene with the defect types in mind reduces the defects of the first render.

## Extending the range

The tools, presets and examples in the skill are a starting point for the people, still lifes, objects and landscapes that are requested often. Draw a request outside that range by extending the methods the skill already has.

- A request outside the range includes a subject, pose, outfit, object or staging that is not on the lists.
- Build each needed element anew with the same method as the closest element in the reference documents and the code.
- A new element follows the coordinate conventions, drawing order, shading method and style handling of the existing elements. An element built with the same method sits well beside the existing elements in one picture.
- When the skill body or a reference document has an extension procedure, follow that procedure.
- The engine does not guarantee the proportions and joins of a new element. Apply every review item below to a new element on enlarged views.
- For a request that leaves the skill's style, such as photographic detail, follow the guidance in the skill body.

## Review

### Criteria

- A defect is an awkwardness that a painter working in this skill's style cannot explain as intended.
- The standard for form is the proportion, exaggeration and omission that this skill's style sets. A deformation the style intends is normal.
- A form explained by occlusion, the picture edge, the pose or the viewpoint is also normal. Occlusion means that the element covering the part is visible in the picture.
- Review by opening the rendered image itself. Check the counts and proportions that the engine guarantees again on the image. Occlusion, overlap and newly built elements change the result that shows on screen.
- The review items and defect examples below are representative cases. Treat an awkwardness that is not on the list as a defect under the same criteria.
- Enlarge a part that is hard to judge and check it again. When it is still hard to judge on the enlarged view, treat it as a defect and fix it.

### Procedure

1. (Whole view) Put the whole image on one screen and check the composition, the staging, the large outlines and the number of limbs.
2. (Enlarged views) Enlarge the defect-prone parts one at a time and check the review items.
3. (Recheck) After fixing a defect and rendering again, check the fixed part, the parts around it and the whole view again. A change to one coordinate moves the other parts joined to it.
4. (Final check) Apply steps 1 and 2 again to the image rendered at final size. Thin lines, small gaps and stair steps that the draft size hides show at final size.

The defect-prone parts are listed below. The list gives examples, so add parts to suit the picture.

- (Face) eyes, mouth, jawline, hair edges
- (Hands and feet) fingers, toes, wrists, ankles
- (Joints) neck, shoulders, elbows, hips, knees
- (Clothes) neckline, sleeve ends, hems, straps, shoes
- (Contact areas) a gripping hand, a hand resting on the body, body parts that touch each other, the seat under a seated figure, the ground under the feet
- (Close or overlapping elements) person and person, person and object, object and object
- (Precise objects) objects whose part joins show, such as wheels, glasses frames and chair legs
- (New elements) elements newly built by extending the range

Enlarge in the following way.

- Use the zoom tool the skill provides. When there is no tool, crop the area with an image library and enlarge it.
- Enlarge each part separately. Set the area so that the part nearly fills the enlarged view. Several parts in one view lower the magnification, and small defects stop showing.
- Count fingers and toes one by one for each hand and foot on the enlarged view.
- Defects are frequent in a pose with large movement, a pose where limbs overlap or touch the body, contact between several people, and a composition that draws a person small. Enlarge more parts for such a picture.

### Review items

The items fall into three scopes: one element, between elements and the whole picture. Every item applies to people, clothes, objects and backgrounds alike.

| Scope | Item | Pass condition | Defect examples |
|---|---|---|---|
| One element | Count | Each visible hand and foot has five fingers or toes. The numbers of limbs and parts match the subject | A hand with four or six fingers, a leg drawn on one side only, a missing wheel spoke |
| One element | Proportion and direction | Length, thickness and size match the proportions of the style. Left-right and front-back directions match the pose | A thumb as long as a finger, an overly long arm, a big toe on the wrong side, a joint bent the wrong way |
| One element | Outline | The outline runs as a smooth curve that suits the style. The volume of the part shows | A bump, a horizontal ledge, a sharp wedge, stair steps, stick-like limbs |
| One element | Surface | Each surface of a part is tidy within the shading steps of the style | Stray lines on skin, a tone step, blotchy shadow, ink dots, a ragged edge |
| Between elements | Continuity | Parts that continue read as one form without breaks or seams | A broken limb, a detached thumb, a strap that stops midway, a seam like a doll joint |
| Between elements | Separation | Parts that touch or overlap are told apart by an outline, a fold line, an overlap shadow or a gap | Two legs merged into one mass, clumped fingers, clasped hands that lose their form, a body and garment with no boundary, a lost crease between body parts that touch |
| Between elements | Overlap | The front-to-back order matches the placement. The front element covers the back element without gaps | A body breaking through a garment, a garment spilling outside the body outline, an unnatural overlap of close elements, lines of a back figure showing over a front figure |
| Between elements | Contact | An element that touches another is drawn wrapping or resting along its surface. A contact shadow lies where they touch | A collar that does not wrap the neck, a shoe out of line with the foot, a strap reaching into empty air, a gripping hand out of line with the object, a hand floating in front of the body, a foot floating above the floor |
| Whole picture | Viewpoint | Every element is drawn with the angle, foreshortening and size of one viewpoint. Only the sides visible from that viewpoint are drawn | An object at an angle that differs from the composition, a garment drawn in its front shape on a body turned sideways, a garment showing a side that the view hides, a figure size that does not match its distance |
| Whole picture | Light | Shading and shadows follow one light source. A cast shadow starts at its object | A shadow on the lit side, a shadow detached from its object, a missing contact shadow |
| Whole picture | Composition | The subject reads at a glance. Margins and crops match the intent | A prop cut off by the picture edge, an action too small to read, a figure touching the edge |
| Whole picture | Staging | Pose, expression and gaze suit the scene. Every condition the user gave is reflected | A stiff symmetric stance, figures all facing front with no relation to each other, a body type or prop that was not reflected |

## Revision

A picture drawn in code gives the same result from the same input. Each fix carries into the next render as it is. Repeat fixes and renders until every defect is resolved.

- Settle the large direction, such as composition, pose and light, first at the planning and underdrawing stages. Resolve a defect found after that while keeping the direction.
- Fix a defect at the stage where its cause arises. The cause stages include coordinates, drawing order, masks, shading and style handling. Finishing passes do not resolve a form defect.
- Narrow each fix to the defective part. Keep the normal parts as they are.
- Keep the traits the user asked for throughout revision. When a requested trait has a defect, refine its form while keeping the size and degree of the trait.
- Keep the image from before a fix and compare it with the image after the fix. When the result gets worse, return to the state before the fix.
- Check for a defect found on one part on the other parts that share its cause. Check for it on the other pictures of the same job as well.

When the same defect does not shrink over repeated fixes, respond in the order below.

1. (Change the method) Change the method that builds that form. Examples are splitting it into pieces, merging masks, computing the coordinates directly and writing a new element.
2. (Adjust the composition and staging) When the defect still does not shrink after the method changes, adjust the composition and staging. Examples are changing the hand position, the pose, the viewpoint or the framed range.

- Adjusting the composition and staging gives up part of the original intent, so use it as the last measure.
- Keep the adjustment to the smallest range that resolves the defect. Keep the conditions the user gave.
- When the composition or staging was adjusted, say what was adjusted at delivery.

## Discretion

The rules and recommended values of the skill are a starting point for a good-looking picture.

- When a result that departs from a rule looks better than the result that follows it, choose the better-looking result.
- Discretion covers the rules and recommended values for form, proportion, palette, shading, composition and staging.
- The conditions the user gave take priority over discretion.
- Leave a choice that departs from a rule in the scene code or the spec. The same input must reproduce the same picture.

## Delivery

- Deliver the output after confirming on the whole view and the enlarged views of the final-size image that every defect is resolved.
- For a job that makes several pictures, apply the same review to every picture.
- When part of the job is handed to another worker, hand this document over with it. The worker who handed the job over reviews the returned pictures again under the same criteria.
