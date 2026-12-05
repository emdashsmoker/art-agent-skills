# Drawing Quality Guide

These are the judgment and review standards that apply to every picture drawn with this skill. Read this file before planning and refer to it again while reviewing and revising. If its content is still in the same conversation, do not read it again. The review items and defect fix tables in the skill files cover the skill's own parts and values. This file covers how to find and resolve defects that those lists do not name.

## Extending the scope

The skill files and examples are starting points for everyday people, still lifes, objects and landscapes. When a request asks for a subject, outfit, pose or prop that the files do not cover, extend the forms from the existing material and draw it.

- Pick the rig, part or example closest to the request, then add or reshape forms.
- For a new form, first work out the structure of the real subject (number of parts, how they connect, proportions), then break it down into the skill's basic shapes.
- Give a new form the same coordinate unit, light and style treatment as the existing parts so that it belongs in the same picture.
- The limitations section of the skill files records what the base rigs provide. Extend requests that fall under that section in the same way. Tell the user about the expected limits before the work starts.

## The painter's judgment

The skill's rules and values are defaults for reaching a good picture. The final standard is the eye of the person who looks at the finished picture.

- Treat an area that looks awkward to a painter's eye as a defect, even when no review item names it.
- When a result that departs from a drawing rule (proportion values, techniques, processing order) looks more natural and more finished than the result that follows the rule, adopt it.
    + Base the choice on fit with the user's request, consistency of the style and how convincing the forms are.
    + Write the rule you departed from and the reason in the review record.
- Conditions the user specified take precedence over this judgment.

## Review method

Judge from the rendered image. Confirm code, run logs, automatic check results and reports from other workers against the image.

### Review order

1. On the full picture reduced to the size it will be used at, check the impression, composition, silhouette and the number of limbs.
2. Zoom into each area where defects are common, one at a time.
3. Check large areas such as the torso, waist, pelvis, thighs and chest on the full picture by following their contours. A contour that breaks, melts into clothing, background or another body part, or twists against the pose is a defect.
4. After each fix, check the full picture and the zoomed views again, because fixing one area often breaks another.
5. If drafts were reviewed at a small size, repeat the same checks on the final-size render. Thin lines and small defects that were invisible at the small size show at the final size.

### Zoomed review

Defects in small areas rarely show on the full picture.

- Make zoomed images with the skill's zoom tool or with image-cropping code. Set the region so that the area nearly fills the zoomed view, and view it at original resolution or larger. Putting several areas in one view lowers the magnification, so small defects look small again.
- Zoom into the face, hands, feet, neck and collar, shoulders and armpits, elbows and knees, the contour from the waist to the thighs, body parts that touch or overlap, straps and hems, shoes, objects held in the hands, and the surfaces where the body meets furniture or the floor. Also zoom into any area that looked awkward on the full picture.
- Count fingers and toes in the zoomed view, one hand or foot at a time. On hands that touch the floor, body, clothing or hair, finger boundaries blend into the contact surface and defects are easy to miss.
- When proportions or body shape have numeric targets, measure widths and lengths on the image with code.

### Review record

Record the review in one line per image. Write the zoomed areas, the finger and toe counts for each hand and foot, and each defect found with its location. Give the grounds for items without defects as well. This record decides what to fix and when to deliver.

- Example: `cafe-01: zoomed (face, left hand, right hand holding the cup, both feet), fingers left 5 and right 4 (thumb missing), collar breaks in front of the neck, chair leg and calf overlap in reverse order, shadow directions agree`

## Defect classes

A defect is a form that differs from what was requested or from the skill's style and that no visible cause explains. Visible causes are occlusion by an object in front, the picture edge, viewpoint and pose, and omission or exaggeration that the style intends. Unintended darkness or blur does not count as a cause of occlusion. When the call is unclear, treat the form as a defect.

Judge the human body against the deformed proportions of the skill's style. Exaggeration that the deformation allows counts as a normal form. A grotesque form that even the deformation cannot explain is a defect.

Code drawing assembles forms from coordinates and parts. This method often produces breaks and misalignment at joins and overlaps between nearby elements. Fusion, where two forms melt into one, and wrong body part counts also occur. Dynamic poses produce more of these defects.

The classes below are divided by the scope the defect sits in. Each item states the state to reach, and the parentheses give examples of frequent defects. Judge defects that are not listed by the same definition.

### Single form

| Target | Check |
|---|---|
| Body part count | Each hand and foot has 5 fingers or toes. There are 2 arms, 2 legs and 2 eyes (a hand with 4 or 6 fingers, toes clumped too tightly to count) |
| Body connection | The neck, torso, limbs, hands and feet continue without breaks (an arm cut off midway, a misaligned wrist) |
| Body separation | Body parts that touch are separated by a contour line or a shadow gap (two legs merged into one, joined hands turned into one lump) |
| Joint form | The contour at each joint bends smoothly along the flow of muscle and bone (a ball-shaped elbow, a thigh that looks plugged in like a cylinder) |
| Direction | Palms, fingers, toes, knees and elbows face directions that fit the pose (a fist turned the wrong way round, a knee bent backward) |
| Rotation | Rotation of the neck, waist and limbs stays within the style's deformation (a neck turned too far over the shoulder, a twisted waist) |
| Proportion | Lengths and thicknesses of the head, torso and limbs fit the style's proportions (stick-like limbs, hands too large for the body) |
| Contour | Body contours run as smooth curves (bumps, dents and horizontal steps in a contour) |
| Face | The features face the same way as the head and stay balanced left to right (a face stuck beside the back of the head, eyes at different heights) |
| Impression | The face and build read as the intended gender and age (a woman's face or back view that reads as male, an adult man who looks like a boy) |
| Hair | Hair covers the skull along its shape and splits into locks (helmet-like hair, hair ends cut straight across) |
| Garment form | Clothing wraps and folds along the body's curves and gravity, and its edges are smooth (clothing puffed up like a balloon, a flat piece of cloth that ignores the body's curves, jagged edges) |
| Object structure | The number of parts and their connections match the real structure, and the object reads as what it is meant to be (tangled bicycle spokes, a prop mistaken for another object) |

### Relations between elements

| Target | Check |
|---|---|
| Wearing | Collars and necklines wrap the neck like a ring. Shoes hold the feet, and sleeves and trouser hems wrap the limbs (a collar detached from the neck, a shoe that has slipped off the foot) |
| Clothing and body layers | Clothing lies on the outer layer of the body contour, and the boundary between clothing and body shows (a body poking through clothing, clothing floating off the body, clothing melted into the body with no boundary) |
| Straps and bands | A strap runs along the body surface from one anchor point to another. Where it passes behind the body, it disappears behind the contour (a strap reaching into the air or breaking midway, a strap drawn in the wrong place) |
| Viewpoint and worn items | Clothing and worn items show only the faces that are actually visible from the camera angle, with occlusion taken into account (a piece of clothing pasted on in its front shape regardless of the viewpoint) |
| Grip | Fingers wrap the object, and the object sits between the palm and the fingers (fingers that ignore the object, a hand floating in front of it) |
| Contact | Feet touch the floor, hips touch the seat and a leaning body touches the wall. Contact shadows sit where they touch (floating feet, a body detached from its shadow) |
| Overlap order | Two nearby elements overlap in the intended front-to-back order and stop at each other's surfaces (limbs passing through furniture or bodies, an element spilling past its boundary) |
| Relative size | Props and furniture are sized to the figure's proportions (oversized boots, a chair height that does not fit the leg length) |
| Light and shadow | Every element takes light from the same direction. Shade is a darker tone of the same material color, and cast shadows stay attached to their objects (a highlight on the side away from the light, a far limb painted gray, a shadow separated from its object) |
| Perspective | Objects, furniture and clothing are drawn with the same viewpoint tilt as the scene camera (a tabletop pasted on at a frontal angle) |

### Frame composition

| Target | Check |
|---|---|
| Pose | The weight-bearing leg and the body's balance read clearly, and the movement looks natural (a stiff symmetric stance, arms stretched out level, an acrobatic twist) |
| Interaction | Figures face their partner, the object they work on or what they look at (two figures standing side by side facing only the front) |
| Staging | The requested action and mood read even on the reduced picture (a figure drawn so small that its action does not show) |
| Framing | The subject sits at a sufficient size with margin around it. The picture edge passes between joints (a figure filling the whole frame, a frame cut at the wrist or ankle) |
| Focus | The strongest value contrast and detail gather at the focal point (strong contrast scattered over the background) |
| Series | When several pictures are drawn, each has its own composition, pose and placement (figures and lettering repeated in the same position) |
| Request fit | Every figure trait, body shape, outfit, color and prop the user specified appears |

### Render surface

| Target | Check |
|---|---|
| Leftover marks | Only intended lines and shading remain on the surface (stray lines, ink dots, bruise-like blotches, color bands cutting across the body) |
| Edges | Contours are smooth and their colors meet the background naturally (stair-stepping, a white rim outside the contour) |
| Opacity | Elements in front fully cover the elements behind (back contour lines showing through a limb in front) |
| Seams | Parts that continue as one form are painted with the same shading and no boundary (gaps and seam lines between parts, highlights broken at joints) |

### Hard expressions

In the expressions below, several defects pile up in one area. Settle the conditions that make the expression work at the planning stage and zoom in more often. Revision can take longer here than elsewhere, so allow enough time.

| Expression | Conditions |
|---|---|
| Cigarette | The cigarette sits between the index and middle fingers or between the lips. The ember is at its tip, and smoke starts at the ember and spreads. The angles of the wrist, fingers and cigarette continue the pose |
| Joined hands | Interlaced hands cross their fingers alternately. Clasped and stacked hands each show their own thumb |
| Legs together | Two touching legs each show their own knee and foot, with a contour line or shadow gap between them. Crossed legs keep the upper leg over the lower one from the knee to the toes |
| Dynamic poses | In running, jumping and twisting, the direction of the weight agrees with how the joints bend. Settle the front-to-back order of overlapping limbs first |
| Precision objects | Check the number and connections of parts of a bicycle, instrument or machine against the real structure before drawing it. When a figure handles one, the hands and feet touch controls such as handlebars, pedals or keys |

## Revision

Code drawing reproduces the same picture from the same code, so the location of a defect can be found and fixed directly. Set the initial direction carefully, then keep fixing defects until they are resolved, however many rounds it takes.

- Settle the initial direction, such as composition, pose, style and body shape, at the rough or draft stage. Once the direction is settled, focus revisions on resolving defects.
- Fix a defect in the code or settings of the stage where it arose. Paint applied directly on the rendered image does not reproduce and leaves patch marks.
- Narrow each fix to the area that has the defect.
- Keep the image and code from before each fix under another name. If a fix makes things worse, return to the kept state.
- Keep the settings the user confirmed (body shape, face, hairstyle, outfit, colors) throughout revision. Repeated revisions tend to accumulate drift, such as a body that slowly gets thinner or a face whose impression changes.
- Render iterations at a small size or draft quality, and render at the final size after the defects are resolved.
- If the same defect remains, change the fixing method and try again. Adjusting values, splitting a part, changing the drawing order and building the form another way are examples.

### Adjusting the staging

If fixes by several methods bring little improvement, or fixing one area keeps breaking another, adjust the composition and staging. Adjustment changes part of the request's intent, so apply it conservatively after trying the fixing methods thoroughly.

1. Adjust the camera angle, distance and crop.
2. Adjust the placement of the hands, limbs and props.
3. Replace the pose with another pose that carries the same intent.

- Move to each step only when the step before it does not resolve the defect.
- If a composition or pose the user specified has to change, confirm with the user before adjusting it.
- Tell the user what was adjusted and why when delivering.

### When to deliver

- Deliver after the review record confirms that every defect is resolved.
- For any defect that remains after adjusting the staging, report its location, the fixes tried and why it remains.
