# Common drawing guide

This guide sets out the drawing and review rules shared by every picture drawn in code. Engines, parameters and defect remedies differ by skill, so they live in each skill's own documents. This guide covers what to check in the finished picture regardless of the engine. Read it before planning starts and apply it again at review.

## Requests outside the bundled range

The skill bundles guidelines and code for drawing everyday people, still lifes, objects and landscapes. The bundled range is the starting point of the drawing. Subjects, poses, outfits, props and scenes that are not bundled are built anew by adapting what is bundled.

- Start from the closest bundled example and apply the principles of the reference documents (coordinate system, drawing order, shading computation, style finish) as they are
- Fit the proportions and connections of the large masses of a new element first, then add details. Details bring out the form only when the masses are right
- Build poses, outfits and props that the limitations section lists as unsupported in the same way
- Tell the user which elements will be built anew and the expected level of rendering when the work starts
- Keep the code of new elements in the scene script or spec so that the same input gives the same picture. Skills with their own engine extension procedure follow that procedure
- Apply the review criteria below to new elements at the same level

## Definition of a defect

A defect is a form that differs from the form the skill defines or from what the user requested and that no visible cause on the canvas explains.

- Visible causes are an object covering the part, the canvas edge, the camera angle and pose, and the simplification and exaggeration that the style intends
- Judge the human body against each skill's own deformed proportions and forms. Simplification and exaggeration explained by the deformation are normal forms
- A form that reads as grotesque even allowing for the deformation is a defect. A fist with the back of the hand and the palm swapped, a neck turned past the shoulder, and a knee bent backward are examples
- Treat a form that may or may not be a defect as a defect. Treat a small defect that only shows when enlarged as a defect too

## Review criteria

The criteria run from the form of each element (body, worn items, objects) to the relations between elements and then to the whole canvas. The examples under each item are typical cases, and defects missing from the list are found by the definition of a defect. The skill's own review items apply on top of these criteria.

### Body

- (Count) Each hand has five fingers and each foot five toes. Arms, legs and eyes match their standard counts too. Any part that cannot be seen is explained by an object covering it or by the canvas edge
- (Connection) The body runs without a break from the head to the fingertips and toe tips. Each joint joins the parts on either side with one contour and one shading region. Limbs broken partway, a hand vanishing behind the body, and balls, rings or seam lines that look like doll or figure joints are examples of defects
- (Separation) Body parts that touch stay distinct through contours, shadow gaps and front-to-back overlap. Legs held together that merge into one, an arm melted into the torso, and interlaced fingers that lose their shape are examples of defects
- (Direction) Palms, fingers, toes, knees and elbows point the way the pose requires. Thumbs and big toes sit on the side that matches the left or right hand or foot. Turns of the neck, waist and limbs stay within a natural range for the deformation
- (Proportion) The proportions of head, torso and limbs match the skill's standard and the requested build. Large volumes continue as curved surfaces that grow out of the body. Volumes that look like separately attached balls or balloons are examples of defects
- (Face) The features face the same way as the head and stay within the skill's facial proportions

### Worn items

- (Wrapping) Clothes, shoes and accessories wrap the body along its curved surface. A collar circling the neck like a ring, a shoe holding the foot, and a sleeve holding the arm are examples. Layered clothes wrap the body from the innermost garment to the outermost. Skin poking out through clothes, clothes floating off the body or melted into it, and a shoe that has slipped off the foot are examples of defects
- (Straps) A strap runs without a break along the body's curved surface from the edge of the fabric to its anchor point. A strap that passes behind the body disappears behind the contour where it passes. Straps and fabric edges are even in width and smooth
- (Viewpoint) Draw only the faces of worn items that are actually visible from the current camera angle and pose, in correct perspective. Faces hidden by the body and faces turned away stay off the canvas

### Objects

- (Structure) The parts of an object connect as in the real structure. The wheels and pedals of a bicycle, spectacle frames, and furniture legs are examples
- (Angle) Objects sit at angles and sizes that match the scene's camera viewpoint and vanishing points. The top faces of objects in one scene share the same viewpoint tilt
- (Identity) Each object reads as the intended thing. Add the defining parts of the intended object (handle, rim, printed face, etc.) to a form that could be mistaken for something else

### Relations between elements

- (Grip) Fingers wrap around the held object. The object sits between the palm and the fingers. A hand and an object floating apart, or an object drawn over the fingers that wrap it, are examples of defects
- (Contact) Points that should touch do touch. A hand resting on the body, a body sitting on a seat, and a body leaning on a wall stay against the surface they meet. Feet, furniture legs and the bases of objects meet the floor together with a contact shadow
- (Proximity) Two elements placed close together read either as touching or as clearly apart. Elements that pierce each other and elements whose borders overlap and spill over are examples of defects
- (Between figures) Several figures rest on the same ground plane. Their bodies and gazes turn toward each other or toward the task at hand. Held hands and linked arms actually meet

### Whole canvas

- (Light) All shading and shadows follow the same light direction. Highlights and shadows continue across joints. Shadow colors stay within the color family of their material
- (Surface) Only lines and colors explained by form and light remain on the surface. Stray lines, dots, stains, color bands, halos outside the contour, and stair-stepped contours are examples of defects
- (Staging) The pose conveys the intended action and feeling even at thumbnail size. Like a leg carrying the weight or shoulder and hip lines tilting in opposite directions, the pose has weight and rhythm
- (Composition) The size, position, margins and background contrast of the subject match the composition plan. Any crop at the canvas edge reads as an intended crop that avoids the joints
- (Request fidelity) Every subject, feature, color, prop and figure count the user requested appears on the canvas. Each picture in a series has its own composition and layout

## Expressions prone to defects

The expressions below often produce defects. At planning, look first at the setups that the rig and examples support and decide how to build these expressions in advance. At review, enlarge and check them one at a time.

- (Hands and feet) The count and direction of fingers and toes, the connection at wrists and ankles, and hands touching the floor or the body
- (Gathered body parts) Interlaced fingers, pressed palms, legs held together, crossed legs, and arms held against the body
- (Edges of worn items) Collars and necklines, cuffs, straps, and shoes at the ankle
- (Held objects) Cups, phones, books, umbrellas, and hands and feet on the handlebars and pedals of a bicycle
- (Cigarettes) The filter end rests on the lips or between two fingers, and the ember sits at the other end. The cigarette stays straight where it passes the fingers. Smoke starts at the ember and drifts in one direction
- (Dynamic poses) Running, twisting, sitting, lying down, and two figures holding hands or hugging bring more defects in joint direction and front-to-back overlap

## Zoomed review

Small defects do not show well on the whole canvas. After looking at the whole canvas, enlarge the parts prone to defects and look again.

- Enlarge faces, hands, feet, joints, edges of worn items, held objects, and points where elements meet
- Set each zoom region so that one part nearly fills the enlarged view. Putting several parts in one region lowers the magnification, and small defects look small again
- Compute regions from the joint and landmark coordinates that the rig and scene provide. Use the zoom tool the skill provides, and where there is none, crop and enlarge the image
- Count limbs on the whole canvas, and count fingers and toes hand by hand and foot by foot in the enlarged views
- Follow the contours of large parts such as the torso, hips and thighs on the whole canvas and look for breaks, melting and twists
- Measure proportions and widths in code from masks or landmark coordinates. Prefer values measured on the render to values written in notes or reports
- After a picture passes at preview size, render it at final size and enlarge the same parts again. Thin lines and small forms show at final size
- Record the review of each picture on one line. Write the enlarged parts, the observed state, and the grounds for items without defects
    + Example: `cafe-01: zoomed (face, left hand, right hand holding the cup, collar, shoes), fingers (left 5, right 4 plus 1 behind the cup), collar circles the neck, index finger hooked through the cup handle, 1 defect (left shoe toe shorter than the toes)`

## The painter's eye

Review means looking at the whole picture with a painter's eye. The review criteria and the skill's own items are its starting point.

- Treat any visually awkward area as a defect even when it is not on the list
- The skill's rules and defaults are means to a good picture. When a result that departs from a rule looks better than the result that follows it, choose the better-looking one
- A result that departs from a rule still reflects the whole request and has no defects. Note the rule departed from and the reason in a comment in the scene code or in the delivery notes

## Revision practice

Drawing in code lets the same picture be rendered again after its coordinates and parameters change. Set the initial direction with care, then fix defects persistently.

- (Initial direction) At planning, choose the composition, camera and pose to match the intent of the request and what the rig supports. Decide in advance how to build the expressions prone to defects
- (Target state) Write the requested features and the settled design (build, face, hairstyle, outfit, colors) in the planning document as the target state. After every revision, compare the result with the target state to catch drift that builds up over revisions
- (Source stage) Fix a defect in the code or spec of the stage where it arises (form, base color, shading, line, finish) and render again. Painting pixels over the finished image leaves seams
- (Revision scope) Limit each revision to the defective region. After the revision, check the surrounding parts and the items that already passed again
- (Persistence) Keep revising until every defect is resolved
- (Method change) When the same method fails repeatedly, change how the form is built. Splitting a form into several pieces, rebuilding it with another primitive, and reaching the same form through another parameter path are examples
- (Composition change) When improvement stalls after several methods, or local fixes keep breaking other parts, consider adjusting the composition and staging. Start with small changes such as hand placement, crop and camera angle, and keep the requested subject, mood and style
- (Keep earlier results) Before a large revision, save the previous render and code under another name. When a revision regresses, return to the saved result

## Delivery conditions

- Deliver when the final-size render passes both these review criteria and the skill's own items
- For any defect that remains after trying up to a composition change, report its location and the methods tried together with the result
