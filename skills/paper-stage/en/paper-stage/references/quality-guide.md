# Quality Guide

This guide applies to every picture made with this skill, whatever the style or subject. The out-of-scope subjects section applies at the planning stage. The other sections apply at the checking and revision stages. The check items in SKILL.md and the reference files cover defects that often appear in this skill's style and engine. This guide covers defects that can appear in any picture. Checking applies both lists together.

## Out-of-Scope Subjects

The engine, examples and reference files cover forms that are often requested for figures, still lifes, objects and landscapes. Subjects, poses, outfits, objects and styles that they do not cover are drawn by extending the existing functions.

- Start from the example, part or fix closest to the request.
- Work out the real structure of a new form first (joint positions and bending directions, joins between parts, points that carry weight), then draw it from the large masses down.
- Build a new form with the same drawing method as the existing parts (shape combination, proportion unit, shading, line, drawing order). A form built the same way reads in the same style as the existing pictures.
- Check forms drawn by extension against the check items below as well.
- When the nature of the style or engine is likely to make an element hard to express, tell the user and carry on with the work.

## Judgment Criteria

- (Style standard) Compare proportions and forms with the deformation standard of this skill's style. Simplification and exaggeration that the style intends (large eyes, simplified hands, elongated legs and so on) belong to the style's standard. A defect is a form whose standard differs from part to part within one picture or that the style does not explain.
- (Painter's eye) The lists in SKILL.md, the reference files and this guide are examples of common defects. A form, staging or color that looks awkward to a painter's eye is recorded as a defect even when no list names it.
- (Choose what looks better) When a result that departs from a drawing rule (proportion values, allowed ranges, fixes, process order, numeric thresholds in check items) looks more natural and better than the result that follows the rule, adopt the better-looking result. Drawing rules are a means of reaching a good picture. When adopting such a result, record the two results compared and the reason for the choice in the check record.
- (Unclear cases) A form whose status as a defect is unclear is recorded as a defect.

## Check Items

Check from large units to small units. Fixing a large unit also changes the forms of the small units.

| Area | Target state | Defect examples |
|---|---|---|
| Composition | Subject at the planned size and position, gaze gathered on one focal point, balanced margins and left-right weight | Forms awkwardly cut at a joint or fingertip, outlines that touch another form or the frame edge at a single point and blur front and back, focus scattered over two or more points |
| Staging | Requested scene and emotion that read clearly, poses that show the center of gravity and direction of movement, gaze and expression that fit the situation, every user-specified condition reflected | Poses that look weightless and floating, gaze that misses its target, expressions that do not fit the situation, a missing specified prop or color, light that creates an unintended mood |
| Space | Perspective consistent across the scene, sizes that match distance, shadows consistent with the light source, forms touching their support or contact target | Different vanishing points, sizes that do not match distance, feet floating above or sunk into the floor, hips floating above the seat, held hands or held objects that do not touch, reversed overlap order, an arm passing through the body, shadows that disagree with the light |
| Body | Part counts that match the standard, an unbroken connection from head to fingertips and toes, touching parts that stay distinguishable, joint and hand directions that fit the pose | Four or six fingers, limbs cut off midway, hands floating off the body, gaps or bands at joints, closed legs melted into one, clumped fingers, two people's bodies with no boundary, elbows or knees bent the wrong way, hands whose thumb position shows left and right swapped, eyes of different heights or sizes, a nose and mouth off the face's center line |
| Clothing | Clothes and folds that follow the body's form and pose, a visible boundary between clothes and body, cut lines and straps that run unbroken and end in place | Clothes melted into the body, skin poking through the clothes, folds that disagree with gravity or the direction of pull, broken straps or sleeves, pockets or buttons visible on the back, glasses or hats misplaced on the head and face |
| Objects | Parts joined according to the real structure, correct part and object counts, circles and symmetry kept true to perspective | A bicycle with misaligned parts (frame, wheels, chain, pedals), a chair or table with the wrong number of legs, a roof floating without columns, wheels or bowls distorted against perspective, an object count that differs from the request |
| Finish | Lines and surfaces that join cleanly, style texture that supports the form | Seam lines, open gaps, stair-stepping, lines floating in the air, unintended smudges, faces or hands smeared by texture, lines or empty bands at the frame edge |

### Body Counts

- The standard counts are five fingers on each hand, five toes on each foot, two arms, two legs and two eyes. For animals, the real count of the species is the standard.
- Count only the parts that are visible. When an object in front (clothing, shoes, a prop, another body part) is visible, record the count as hidden.
- Figures in the distance whose fingers are not drawn one by one even under zoom are not counted.
- Fingers and toes that are joined or clumped so that they cannot be counted one by one are recorded as a defect.

## Zoomed Check

- After looking at the whole picture, zoom in on the parts where defects are common one at a time and check them again. Defects on parts drawn small do not show well in the whole picture.
- The zoom targets are faces, hands, feet, two legs that touch, the boundary between clothes and body, parts where people touch each other, joins between the parts of objects, and small props.
- Set a separate region for each part so that the part almost fills the zoomed view. Putting several parts in one view lowers the magnification, and small defects still look small.
- When the skill has a zoom tool, use it. Otherwise, crop the region from the rendered image, enlarge it two to four times into a file, and open that file.
- Count limbs in the whole picture. Count fingers and toes in the zoomed view, hand by hand and foot by foot. On a hand that touches the body, clothing or an object, the finger boundaries blend into the contact surface, and defects are easy to miss.
- For large parts such as the torso, waist and thighs, follow the outline in the whole picture and look for breaks, melting and twisting.
- When the check used a preview or a reduced render, check the final render again in the same way. Thin lines and small defects sometimes appear only at the final size.
- Record the check result for each picture as the zoomed parts, the count for each hand and foot, and the defects found with their positions. A picture without a zoom record has not finished checking.

## Revision Loop

- Design the initial direction, such as the composition, staging and style, thoroughly at the planning stage.
- Once the direction is set, repeat revisions until every defect is resolved, however many rounds it takes. A picture drawn in code improves as much as its causes are fixed.
- Fix a defect at the stage where its cause arose (form, color, shading, line, finish). Look for the fix first in the fix tables of SKILL.md and the reference files. For a defect that no fix table covers, trace the cause directly.
- After a revision, look again at the revised part and at the parts that passed the previous check. A fix on one part sometimes changes the forms around it.
- When repeated fixes to the same defect keep bringing little improvement, adjust the composition and staging conservatively. Make the adjustments in the order below, which changes the original intent less first.
    1. Change the angle or pose of the defective part slightly.
    2. Arrange a prop, hair or another form so that it covers the defective part naturally.
    3. Change the crop or camera distance.
    4. Change the composition.
- Adjust elements that the user did not specify first. For a defect that can be resolved only by changing the subject, style, character features or composition that the user specified, present its position and the options to the user.
- Apply the same checking and revision loop to the adjusted picture.

## Delivery Condition

- Deliver the output once every defect found in checking is resolved.
- Just before delivery, check all the check items again on the whole picture and the zoomed views of the final render.
- The contents of the delivery follow the delivery section of SKILL.md.
