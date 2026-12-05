# Common drawing guide

This guide applies to every picture drawn with this skill. It covers drawing elements the skill does not build in, reviewing and fixing renders, and the conditions for delivery. Read it before the first render, because a draft drawn with the review criteria in mind has fewer defects. Use the skill's own review items and defect tables together with this guide.

## Before drawing

- (Elements beyond the built-in range) Draw any element missing from the skill's built-in parts, rigs, presets and examples as a new construction
    + Find the closest existing part or example and follow its coordinate system, construction order, layer order, and shading and line treatment
    + When the skill documents an extension procedure, follow that procedure
    + Refine the new element until it passes the same review items as the built-in elements
- (Defect-prone expressions) Decide the construction method and layer order before the first render for defect-prone expressions such as clasped hands, hands holding objects, touching limbs, layered clothing with straps and dynamic poses
- (Initial direction) Decide the composition and staging carefully before the first render, because they stay in place through the fixing stage

## Review

Open each render and look at it directly. Apply the skill's own review items together with the items in this section.

### Criteria

- (Reference form) The reference form follows the skill's proportion rules, the style's exaggeration and omission, and the body type and staging the user asked for
    + A form that follows the style's exaggeration and omission is the reference form even when its proportions differ from a real body
    + Body part counts and the bending direction of joints follow a real body
- (Shape anomaly) Treat a shape as a defect when it differs from the reference form and no visible cause explains it
    + Visible causes are occlusion (an object covering the part is visible), the frame edge, viewpoint and pose, and omission or exaggeration intended by the style
    + When the call is unclear, treat the shape as a defect
- (Defects beyond the list) The review items and the cases in parentheses are examples, so look for any other awkward area with a painter's eye and judge it by the same criteria
- (Painter's discretion) The skill's expression rules (proportion, placement, shading, color, setting ranges and so on) are means to a good picture
    + When a result that departs from a rule looks better and has no new defect, adopt that result
    + Render both results at the same size and compare them side by side before choosing

### Review items

- (Frame)
    + Does the picture show every subject, body type, outfit, prop and staging the user asked for?
    + Do the subject's silhouette and action read in a reduced view?
    + Does the pose carry its weight naturally (a weight-bearing leg, shoulders and hips tilted in opposite directions and so on)?
    + Do the figures' bodies and gazes turn toward the object of their action or toward each other?
    + Do objects, furniture and buildings share one viewpoint and set of vanishing points?
- (Form)
    + Do body part counts match the standard counts (five fingers on each human hand, five toes on each foot, two arms, two legs, four legs on a four-legged animal and so on)?
    + Do the proportions between parts match the reference form (head to body, upper arm to forearm, neck length, thumb to the other fingers, hand and foot size and so on)?
    + Do the joints bend in natural directions and ranges (elbows, knees, wrists, ankles and so on)?
    + Are the limbs and body connected without breaks inside the frame (defects such as an arm that vanishes midway with nothing covering it, or a hand detached from the body)?
    + Do connected parts read as one form without seams (defects such as doll-joint seam lines, bands at the wrists and ankles, cylinder segments, bumps, wedges and stair steps)?
    + Do object parts connect as their structure requires (the wheels, frame and pedals of a bicycle, the legs and seat of a chair, the frame of glasses and so on)?
- (Worn items)
    + Do collars, sleeves, waistbands, shoes and hats wrap the body part they belong to (a collar circling the neck like a ring, a shoe holding the foot and so on)?
    + Do clothes sit outside the body and follow the curves of the figure (defects such as a body poking through clothes, clothes floating outside the outline, or clothes melting into the body with no boundary)?
    + Does each strap start at a fabric edge or anchor point and follow the body's curves to another anchor point or around the back?
    + Does each garment show only the parts that the viewpoint and occlusion leave visible (straps and edges that turn around a curve and disappear, parts hidden by the body or other clothes and so on)?
- (Contact)
    + Does a held object read as wrapped by the fingers (including the size, direction and front-to-back order of the hand and the object)?
    + Does each part that should touch something actually touch it (a hand resting on the waist or thigh, hips on a seat, feet on the floor with a contact shadow, an arm on a partner's shoulder and so on)?
    + Are touching or gathered parts separated by outlines, gaps or fold shadows (legs held together, interlaced fingers, an arm against the body, two figures standing in overlap and so on)?
    + Do two touching or nearby elements overlap in the correct front-to-back order (defects such as an elbow through the body, hair covering the face, or screen content spilling past its frame)?
- (Surface)
    + Do shadows and highlights follow one light direction (including cast shadows that start at the object)?
    + Does each surface of one material read as that material (defects such as a shade tone that looks like another material, muddy blotches, or stray lines and tone steps between parts)?
    + Do lines and edges run smoothly (defects such as stair-stepping, ragged edges and lines floating in the air)?
    + Does the frame hold only the intended elements (defects such as construction lines, leftover dots, gaps between shapes and color bleeding past a mask)?
    + Does the subject separate from the background in value and saturation?

### Zoomed review

- (Zoom targets) Defects in small parts do not show in the full view, so after reviewing the full view, zoom into each defect-prone part and check it again
    + Zoom targets are the face, hands, feet, joints, necklines, sleeves, hems, straps, shoes, touching or gathered parts and hands holding objects
    + Add more zoom targets for dynamic poses and scenes with much contact
- (Zoom area) Set a separate zoom area for each part so that the part almost fills the zoomed view
    + Putting several parts in one area lowers the magnification, and small defects look as small as in the full view
    + When the skill has a zoom tool, use it
    + When it has none, crop and enlarge the render with an image library
- (Role of each view) Use the zoomed view and the full view for different checks
    + Count fingers and toes in the zoomed view, one hand or foot at a time
    + Check large parts such as the torso, waist, hips and thighs by following their outlines in the full view
- (Final size) Repeat the same zoomed review on the final-size render to find defects that did not show in the small draft

### Review record

- Record the zoomed files and the result for each category in one line per render
- Record the observed basis for categories without defects as well
- Record body part counts as the number counted for each part
- Leave out categories that do not apply
- Treat a record without a zoom entry as an unfinished review and start with zooming
- Example: `cafe-02: zoom (cafe-02_face.png, cafe-02_hand_l.png, cafe-02_hand_r.png, cafe-02_collar.png), frame pass (three-quarter view, gaze on the cup), form defect (right hand 4 fingers), worn items pass (collar circles the neck), contact defect (cup handle and fingers do not meet), surface pass (all shadows to the lower right)`

## Fixing

- For each defect, find the stage that causes it (composition, form and coordinates, layer order, shading, finish) with the skill's stage outputs and defect tables, and change the settings or code of that stage
- Limit each fix to the settings and code of the defective part
- Keep the pre-fix result under another name and compare before and after, so that a fix that makes things worse can be undone
- A fix in one part can create a new defect in another, so review the full view and the zoomed parts again after every fix
- Run repeat renders at the skill's draft quality or a small size
- Repeat the fixes until every defect is gone

### Staging adjustment

- Adjust the staging when the same defect remains after fixes at different causal stages, or when each fix creates a defect in another part
- Try adjustments in the order below, starting from small changes that keep the requested subject and intent
    + Position of hands, feet and props
    + Pose
    + Placement that hides the defective part naturally (hair, a prop, another body part, the frame edge)
    + Camera angle and crop

## Delivery

- Deliver when the final-size render passes every review item
- At delivery, tell the user about elements drawn as extensions, expressions adopted outside the rules and staging that was adjusted
- When a defect remains after staging adjustment, present the result with the fewest defects together with the defect locations and the methods tried, and ask about the next direction
