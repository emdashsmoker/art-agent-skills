# Defect review

These are the standards for finding and fixing defects in a rendered picture. Read this file before the first review. The review checklist of the skill covers the symptoms and fixes that come up often in this skill. This file covers the judgment standards and review methods that apply to every picture. Apply both together.

## Judgment standards

- A defect is an awkward form that no visible cause in the picture explains. Visible causes are occlusion, the picture edge, the viewpoint and pose, and the simplification and exaggeration the style intends.
- Judge a figure's form against the proportions and stylized deformation that this skill's style sets.
- The checklists give examples of frequent defects. Review the whole picture the way a painter looks over a finished work. Judge awkwardness outside the lists as a defect too.
- Zoom in again on an area that is hard to judge. If it still looks awkward after zooming, judge it a defect.
- The values, proportions, colors, placements and steps the skill sets are defaults for reaching a good picture. When an adjusted result looks better than the result drawn with the defaults, adopt the adjusted result.
- Keep every element the user specified as specified.

## Defect types

Code drawing builds a picture by layering parts whose coordinates are computed one by one. When the coordinates disagree, breaks, gaps, overlaps, floating parts and parts passing through each other appear. Check defects by the types below.

### Form

Check that each element has the form its style calls for.

- A figure has 2 arms, 2 legs, 5 fingers on each hand, 5 toes on each foot and 2 eyes.
- Limbs and torso continue without breaks wherever nothing covers them.
- Joints bend in the direction the pose calls for.
- The eyes, nose and mouth follow the positions, spacing and left-right balance that the style sets.
- Objects keep the part count and connections of their real structure. On a bicycle, the frame joins the two wheels and the chain joins the pedals to the rear wheel.

### Contact

Check the relations between elements that touch or sit close together.

- Clothing wraps the body. A collar circles the neck, and sleeves and hems end along the girth of the limbs.
- The body stays inside the clothing, and the clothing rests on the body surface.
- Touching elements keep a boundary of line or shading between them. Clothing and body, interlaced fingers, clasped hands and legs held together are examples.
- A gripping hand wraps its fingers around the object. The position and direction of the object match the hand shape.
- Two elements close together overlap in the intended front-to-back order and stay within their own outlines.
- An element on a floor or support touches it at its contact points. The contact shadow sits at the contact points.

### Viewpoint

Check that every element follows the same camera and light.

- Object angles, vanishing directions and top-surface tilt match the scene camera.
- Draw only the parts of clothing and objects that are visible in the viewpoint, pose and crop. Leave out the hidden parts, and end the visible parts naturally at the occlusion boundary.
- Clothing or an object pasted with its front shape regardless of the viewpoint is a defect. Front buttons and pockets showing on the back of a turned body are examples.
- Every shadow falls on the side away from the light.
- Element sizes match their distance from the camera.

### Picture

Check that the whole picture delivers the request.

- Subject size, margins and crop positions balance within the frame.
- Pose, gaze, expression and the distance between figures convey the requested situation and emotion.
- Every subject, prop, style and color the user specified appears.
- Lines and areas are clean, free of broken lines, floating pieces, seam lines and unintended smudges.

## Zoomed review

Look at the full picture first, then zoom in on each defect-prone area one at a time. Defects in small areas and touching areas rarely show in the full picture.

- Defect-prone areas are the face, hands and feet, joints, boundaries between clothing and body (collar, sleeves, waist, hems, straps), contact points between hands and objects, places where two elements touch, and seams between object parts.
- Make a separate zoom image for each area. Frame the area so that it nearly fills the zoom image. Putting several areas in one frame lowers the magnification, and small defects look small again.
- Set the frame from the coordinates of the area in the scene code or rig. When the coordinates are hard to get, estimate the frame from the full picture.
- Use the zoom tool of the skill if it has one. Otherwise crop and enlarge the area with an image library.
- Count limbs in the full picture. Count fingers and toes on the zoom images, one hand or foot at a time.
- On a hand that touches the body, clothing or an object, the finger boundaries blend into the contact surface, so defects are easy to miss. Zoom such a hand with the contact surface inside the frame.
- Trace the outline of large areas such as the torso, waist and thighs in the full picture. A place where the outline breaks, blends into clothing, background or another body part, or twists against the pose is a defect.
- When the preview and the final render differ in size, zoom the same areas on the final render as well. Defects that the small size hides show at the large size.

## Revision loop

Code drawing makes the same picture from the same code. Every fix carries over intact to the next render.

- Before the first render, set the direction of composition, viewpoint and staging with care.
- Once the direction is set, keep revising until every defect is resolved.
- Fix a defect at its cause: the coordinates, anchor points, drawing order or part construction. Computing clothing coordinates from the body outline and the coordinates of a gripping hand from the anchor point of the object keeps the same defect from returning.
- When repeated fixes to the same defect keep bringing only small improvements, adjust the composition, viewpoint, pose or crop. Try the smallest change that keeps the intent of the request first.
- Report the location of any defect that remains after the adjustment in the delivery.

## Review record

Record the review of the render to deliver in one line. Write the zoomed areas, the finger and toe counts for each hand and foot, and the result for each defect type. If the record has no zoom item, redo the zoomed review first. Deliver once every type is recorded as clear.

- Example: `final.png: zoomed (face, left hand, right hand holding the cup, collar), fingers (left 5, right 3 plus 2 behind the cup), form clear, contact clear (collar circles the neck, fingers wrap the cup), viewpoint clear (buttons only on the front of the turned body), picture clear`
- Leave out the finger item for a picture with only objects.
