# Common drawing guidelines

These guidelines apply to every code drawing skill. They set the standards for extending coverage, reviewing, revising and delivering. The style rules, tool usage and content restrictions in SKILL.md and the other references stay in force.

- When a request falls outside the coverage, read the Extending coverage section at the planning stage.
- Read the remaining sections before reviewing the first render. Reading them after a defect is found means the review ran without the check items.

## Terms

| Term | Meaning |
|---|---|
| Coverage | The subjects, poses, outfits and scenes that the rigs, presets and examples of the skill support directly |
| Style standard | The proportions, omissions and exaggerations set by the documents and examples of the skill |
| Defect | A shape that differs from the style standard or the request and has no cause visible in the picture |

- Judge a shape against the style standard. The structure of real bodies and objects is reference material for the shapes the style standard leaves open.
- A cause visible in the picture is occlusion (the object covering the part is visible), the picture edge, the pose and angle, or an omission or exaggeration the style intends.

## Extending coverage

A skill holds the general ways to draw figures, still lifes, objects and landscapes. It cannot hold every subject, so draw a request outside the coverage by extending the existing material.

- (Starting point) Find the rig, preset or example closest to the request and start from it.
- (Construction) Draw the shapes the starting point lacks with the basic shapes and low-level tools of the skill. When the skill has a document on extension, follow that procedure.
- (Structure) For a new subject, settle the large masses and how the parts connect first. For a bicycle, settle how the two wheels, the triangular frame, the handlebar, the saddle, the pedals and the chain connect, then draw the details.
- (Unity) Apply the same light, palette, line and style finish of the scene to the newly drawn shapes.
- (Notice) The limits section and the lists of unsupported items describe the scope of the built-in functions. Carry out a request outside those lists in the order above, and tell the user the expected limits as the work proceeds.
- (Review) Shapes drawn by extension have more defects than a verified rig, so include them in the enlarged review.

## Review procedure

Review by opening the rendered image. Open the image even when code, run logs or reports from other workers are available.

1. (Full view) On the picture reduced to the size of use, check the subject, the composition, the silhouette and the number of limbs.
2. (Enlarged review) Enlarge the defect-prone parts one at a time at the original resolution and check them.
3. (Record) For each defect found, record the location and the target state. Example: "right hand on the railing, four fingers wrapped around the railing".
4. (Revision) Fix the defect by the Revision strategy section, then check again from step 1.

For work with several pictures, carry the target states recorded for one picture into the planning of the next.

### Enlarged review

Defects in small parts do not show on a reduced picture. Enlarge and check the parts below even when the full view shows no defect.

- (Figure) The face, the hands, the feet, the joints (shoulder, elbow, wrist, the junction of pelvis and thigh, knee, ankle), and body parts that touch or overlap
- (Worn items) The neckline and collar, the sleeve ends, the hem, the straps and their anchor points, the boundary between shoe and ankle
- (Contact points) A hand and the object it holds, the body and furniture, the feet and the ground
- (Objects) The joints between parts (wheel and axle, handle and body), thin props (cigarette, pen, glasses frame, cord), smoke and flame
- (Extension) The shapes drawn by extension

Enlarge as follows.

- Make the enlarged image with the enlarging tool of the skill. In a skill without one, crop the image and enlarge it.
- Set the area so that one part nearly fills the enlarged view. Several parts in one area lower the magnification.
- Count fingers and toes one by one for each hand and foot on the enlarged view.
- When a shape is hard to judge, raise the magnification and check again. Treat it as a defect when it still looks wrong.
- Repeat the enlarged review after rendering at the final size. Defects in thin lines and small shapes do not show at preview resolution.

## Defect check items

The check items are grouped by where a defect shows: within one form, between forms, or across the whole picture. Code drawing assembles shapes drawn from coordinates, so breaks, excessive segmentation and floating pieces are the most frequent defects. For a picture with figures and clothing, check the Connection, Separation, Wearing and Contact items first.

| Scope | Item | Target state | Frequent defects |
|---|---|---|---|
| One form | Count | The number of body parts and components matches the style standard (5 fingers on a hand, 5 toes on a foot, 2 arms, 2 legs). For a hidden part, the object that hides it is visible in the picture | A hand with 4 or 6 fingers, fingers or toes fused into one lump and impossible to count, a missing far-side limb, a missing component of an object |
| One form | Proportion | The length, thickness and contour of each part fit the style standard and the requested body type. Convex and concave stretches of the contour join smoothly | A thumb, arm or neck of the wrong length, limbs like sticks or cylinders, masses like balloons or boxes, bumps, notches and steps in the contour, a mitten-like hand |
| One form | Connection | Adjacent parts of one body continue as one contour and one area of shading | A limb that is cut off or shows a gap, a limb that looks plugged into the torso, doll-joint seams and ball-shaped joints, shading that breaks at a joint, a hand floating without an arm |
| One form | Direction | The palm and back of the hand, the position of the thumb, the toes, and left and right agree with the direction of the limb. A joint bends in a direction and range a person can move. The facial features agree with the direction of the head | A fist or palm turned the opposite way, big toes swapped left and right, an elbow or knee bent backward, a neck or waist turned apart from the shoulders, a face that disagrees with the direction of the head |
| Between forms | Separation | Parts and objects that touch or overlap each read on their own through an overlap contour, a contact shadow and front-to-back order | Two legs fused into one, the collapsed shape of interlocked or joined hands, a lost boundary between adjacent body parts, a boundary where skin and clothing melt together, a rear contour showing through a limb in front |
| Between forms | Wearing | Clothes, shoes and worn items wrap the curved surface of the body and end inside the body contour. A strap runs along the body surface from the edge of the fabric to its anchor point. Only the faces visible from the current viewpoint and pose are drawn | A collar detached from the neck or reading as a flat band, a shoe off the foot, the body poking through clothing, clothing floating off the body, fabric sticking out past the body contour, a strap that runs into the air or breaks midway, a garment showing faces that the current viewpoint would hide |
| Between forms | Contact | Gripping fingers wrap the object, and the object sits inside the hand. A resting hand, seated hips and a planted foot touch the contact surface, and the contact shadow starts at that surface | A prop floating apart from the hand, a cigarette off the lips or out of the gap between the fingers, a hand floating in front of the body or vanished behind it, a foot floating above the ground or sunk into it, a shadow detached from its object |
| Between forms | Space | Figures and objects share one viewpoint, perspective and scale. Separate objects do not pass through each other and occlude in front-to-back order | An object drawn at an angle that differs from the composition, furniture out of scale with the body, a limb passing through furniture or the ground, a prop passing through the body, unnatural overlap and overflow between elements placed close together |
| Whole picture | Request | The subject, body type, face, hairstyle, outfit, props and mood the user specified all appear and survive the revisions | Body traits weakened over repeated revisions, a changed hairstyle or facial impression, a gender impression that reads differently from the intent, a missing prop |
| Whole picture | Composition | The subject sits at a fitting size with fitting margins. The height and distance of the camera show the action. The picture edge passes clear of the joints | A figure filling the picture with no margin, a figure too small for the action to read, a camera height that hides the action, a limb cropped at a joint, the same composition repeated across several pictures |
| Whole picture | Staging | The pose fits the situation and shows which side carries the weight. Figures face their work and each other. A prop reads as the object it is | A stiff, symmetric upright stance, both arms stretched out level, an acrobatic twist the request did not ask for, figures lined up facing straight ahead, a prop mistaken for another object, smoke or flame whose shape does not read |
| Whole picture | Surface | The light direction agrees across every form and shadow. Shading follows the curved surface of the form. Only intended lines and areas remain on the surface | Blotches and bands unrelated to the form, stray lines and dots, a bright fringe outside the contour, a shadow tone outside the skin tone family, stair-stepped edges, a hand or face lost in darkness |

- The defect column holds examples. Check any area that looks wrong but is off the list against the target state of the same item.
- In a skill whose style omits finger counts or joint detail, the count and shape of the style standard are the target state. The omission in a small, distant figure is also part of the style standard.
- Dynamic poses, contact between several figures, a hand holding a prop, and objects with many thin parts such as a bicycle produce defects under several items at once. So does a scene that combines a cigarette in the mouth, a cigarette between the fingers, smoke and an ember. Mark such elements at the planning stage and enlarge more areas.
- For a request with numeric targets, such as a body type, measure widths and lengths on the rendered image with code and check them.

## Latitude in drawing decisions

The rules of a skill are a means to a good-looking picture. Review with the eyes of a person seeing the picture for the first time.

- Treat an awkward area as a defect even when no check item or rule of the skill covers it.
- Compare the result that follows a rule with the result that departs from it, and choose the departing result when it looks better.
- The latitude covers the rules that shape the picture, such as proportion figures, recommended values and the recommended standards for composition and palette.
- Elements the user specified take priority over this latitude.
- Report a choice that departs from a rule in one line at delivery.

## Revision strategy

In code drawing the same code reproduces the same picture, so the effect of each revision accumulates. Settle the composition, pose and light carefully at the planning stage, and revise a defect until it is solved, whatever the number of rounds.

- (Stage of origin) Solve a defect by fixing the scene code or settings and rendering again. Editing the pixels of the finished image means the same code no longer reproduces the picture.
- (Extent) Narrow the revision to the defective part. Keep the parts without defects as they are.
- (Regression check) Keep the render from before the revision and compare it with the new render on the full view. Check whether a new defect has appeared elsewhere and whether a requested element has weakened.
- (Render time) Do the intermediate checks with low-resolution previews and enlargements of the defective part to save render time.

When the same defect remains, change the means in the order below.

| Order | Means | Entry condition |
|---|---|---|
| 1 | Adjust values and coordinates | A defect is found |
| 2 | Change the construction (splitting or merging pieces, the drawing order, another rig function or tool, direct construction) | The defect on the enlarged view does not shrink even after the direction of the value and coordinate adjustment changes |
| 3 | Adjust the composition and staging (camera distance and height, pose, hand position, prop placement) | The defect does not shrink even after the construction changes, or the revision of one part keeps causing defects in another |

- Stay with the means of the current order while the enlarged views before and after a revision show improvement.
- Adjust the composition and staging by the smallest amount that removes the defect. Keep the elements the user specified and tell the user what changed.
- After adjusting the composition or staging, run the review procedure again from step 1.

## Delivery standard

- Deliver the output after the full view and the enlarged review of the final-size render confirm that no defect remains.
- When limits of the execution environment or a stop request from the user force delivery with a defect remaining, report the location of the remaining defect and the revisions tried.
- When the coverage was extended or the composition or staging was adjusted, report what changed in one line.
