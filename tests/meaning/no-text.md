# Ways without a row in the table

The drawing standards allow 243 ways of writing a size that had no case, or only a part of one ([#301](https://github.com/mkinney/pdf2sc/issues/301)). 157 of them have rows in `rows/std-*.txt`: there the text says it by itself. The 86 below have none, since only lines, places or views tell them. Their texts are plain sizes, and those have their rows already.

The case is the name of the small drawing in `tests/charts/STANDARDS.md` ([#301](https://github.com/mkinney/pdf2sc/issues/301)).

## Thin lines, arrows and signs drawn as lines (slice 6, places: [#313](https://github.com/mkinney/pdf2sc/issues/313))

| Way | What tells it | Case |
|---|---|---|
| Number at a leader that ends on the dimension line | a thin line from the number to the dimension line | `std-number-at-leader` |
| Helper line broken where it crosses an arrow | a gap in the extension line | `std-broken-helper-line` |
| Point fixed by two crossing helper lines | two extension lines that cross | `std-crossing-of-round-corner` |
| Leader ending in a wavy line | the end of the leader | `std-leader-wavy` |
| One leader through several layers, one row of text for each | the dots on one leader; each row by itself is a thickness with a name | `std-leader-layers` |
| Several leaders that start at one note | how many leaders start at the note | `std-leaders-from-one-note` |
| Arrow to a short stroke beside a thick pipe line | a short stroke at the arrow | `std-pipe-face` |
| Size to a moved middle, with a zigzag in its line | a zigzag in the dimension line | `std-moved-middle` |
| Two arrows where one end is a datum triangle | a triangle in place of an arrow | `std-triangle-for-arrow` |
| Datum sign on the dimension line | where the triangle stands | `std-datum-on-size-line` |
| Triangle or frame arrow straight on a middle line | where the triangle stands | `std-datum-on-middle-line` |
| Thick chain line with a datum triangle | a thick chain line beside the face | `std-datum-on-stretch` |
| All around circle on a leader | a circle at the bend of the leader | `std-frame-all-around` |
| Double circle on a leader | two circles at the bend of the leader | `std-frame-all-over` |
| Frame joined to a datum triangle by a line, no letter | a line from the frame to a triangle | `std-frame-with-triangle` |
| Two frames at one hole, arrows in two directions | the way in which the arrows point | `std-frame-two-directions` |
| Angle drawn at the arrow of a frame | an angle drawn at the arrow of a frame | `std-frame-angle-at-arrow` |
| Line under a boxed size | a line below a box | `std-box-with-line-below` |
| General tolerance struck out and changed | a line through the text | `std-general-struck-out` |
| Limited stretch beside a face, thick dash-dot line | a thick chain line beside the face | `std-stretch` |
| Hatched area in a chain outline | hatching in a chain outline | `std-patch` |
| Thick dashed line or thick dash-dot line beside a face | the kind of a thick line | `std-treated-allowed`, `std-treated-wanted` |
| Weld sign on the dashed line | on which of two lines the sign stands | `std-weld-far-side` |
| Middle line or outline used as helper line | a middle line in place of an extension line | `std-middle-line-as-helper` |
| Size inside the outline | where the dimension line stands | `std-size-inside` |
| Bare cross in steelwork | a thick cross; its text is a plain diameter | `std-steel-cross` |
| V strokes on the hole cross | strokes at a cross | `std-steel-cross-v-near`, `std-steel-cross-v-far`, `std-steel-cross-v-both` |
| Small flag at a hole cross, or a flag beside a bolt | a flag at a cross | `std-steel-cross-flag` |

## Which place a plain size belongs to (slice 7, ties: [#314](https://github.com/mkinney/pdf2sc/issues/314))

| Way | What tells it | Case |
|---|---|---|
| Running sizes in two directions from one zero | on which side of the zero the numbers stand | `std-running-two-ways` |
| Table with columns +X -X +Y -Y | the head of the column | `std-hole-table-sides` |
| Offsets along a curve | sizes at steps along a curve | `std-curve-offsets` |
| Holes on a full circle with no angles | holes on a circle and no angle | `std-circle-without-angles` |
| Chain of angles round a circle | each angle goes on from the one before | `std-angle-chain` |
| Length written on a thick line of a frame, no dimension line | the number stands on a thick line | `std-length-on-bar` |
| Number without Ø on a plain circle or half view | a circle at the line of a plain number | `std-circle-bare-number` |
| Chord | a straight dimension line at an arc | `std-chord` |
| Angle of an arc | an angle between the ends of an arc | `std-angle-of-arc` |
| Rounded corners, whole sizes to the outside | lengths up to where the faces would meet | `std-rounded-corners` |
| Two parallel chains, one skipped size | a gap in a chain of sizes | `std-skipped-size` |
| Slot with partly round ends | a radius of more than half the width | `std-slot-flat-ends` |
| Bent rod or tube by crossing points | lengths up to where middle lines cross | `std-bent-rod` |
| Sharp corner of a one-line pipe with R and an angle | a radius and an angle at a corner | `std-pipe-bend` |
| Chamfer between faces that are not square | a size along each face | `std-chamfer-skewed` |
| Taper by two Ø and a length | two diameters and a length | `std-taper-two-ends` |
| Taper by basic taper and basic Ø at a place | a box around the diameter and its place | `std-taper-basic-place` |
| Cone by one Ø, a length and the taper or the whole angle | a diameter, a length and an angle at one cone | `std-cone-whole-angle` |
| Local note without a count | which holes have a leader | `std-note-without-count` |
| No angle written where lines are square | nothing is written | `std-square-unwritten` |

## Views and lines of the part (slice 5, views: [#312](https://github.com/mkinney/pdf2sc/issues/312))

| Way | What tells it | Case |
|---|---|---|
| Broken view, unbroken dimension line | break lines in the view | `std-broken-view-shaft` |
| Thin crossed lines on a face | thin crossed lines on a face | `std-crossed-lines-shaft`, `std-crossed-lines-opening` |
| First outline before bending | a thin outline before bending | `std-blank-outline` |
| Hatched triangle or thin box beside a pipe in a 3D view | a hatched triangle in a 3D view | `std-pipe-triangle` |
| Counterbore by what is left | the size stands in the side view | `std-cbore-by-what-is-left` |
| Countersink on a curved face | the face is round | `std-csk-on-bar` |
| 3/4 thin circle round a circle | three quarters of a thin circle | `std-thread-end-view` |
| Gear drawn as a plain disc with a chain line | a circle of a chain line | `std-gear-disc` |
| Threaded hole as a crossing of middle lines only | a crossing of middle lines; its text is a plain thread | `std-thread-bare-cross` |
| Two pairs of dashed lines, or two dashed circles | dashed lines | `std-thread-hidden-side`, `std-thread-hidden-end` |
| Bolt and nut drawn together | the lines of two parts | `std-stud-in-hole` |
| Three short thin lines on a gear | three short thin lines | `std-gear-slanted-lines` |
| Two short strokes across the ends of a middle line | two short strokes at a middle line | `std-half-with-strokes-whole-size`, `std-half-with-strokes-half-size` |
| Half section | hatching on one half | `std-half-section` |
| Revolved section on the view | a thin outline in the view | `std-revolved-section` |
| Ribs, shafts, bolts not hatched in a cut | no hatching | `std-rib-not-hatched` |
| Thin parts all black | a filled line | `std-thin-part-black` |
| Hatch stopped round a number | a gap in the hatching | `std-hatch-round-a-number` |
| Thin two-dash line: next part or other position | a thin line with two dashes | `std-next-part` |
| Repeated detail drawn once or twice | a detail that is drawn once | `std-repeated-teeth` |
| Thin line that stops before the outline | a thin line that stops early | `std-soft-edge` |
| Sizes on a 3D view | a 3D view | `std-sizes-on-3d` |
| Cone over rings with a filled arrow | a sign drawn as lines | `std-mirror-view` |
| Hole turned into the cut | two views of one hole | `std-hole-turned-into-cut` |
| Cut shape beside the view, tied by a thin middle line | a thin middle line to a second shape | `std-section-beside` |
| Small cut inside a wavy or zigzag line | a wavy line | `std-local-cut` |
| Small view of one slot, tied by a middle line | a small view at a middle line | `std-slot-view` |
| Half view without strokes, lines run a little over the middle | lines that run past the middle | `std-half-lines-run-over` |
| Straight line where two round bodies meet | a straight line in place of a curve | `std-cross-bore` |
| Thin two-dash line in a cut view | a thin line with two dashes in a cut | `std-in-front-of-cut` |
| Finished part in a thin two-dash line inside a raw part | an outline in an outline | `std-finished-in-raw` |
| Slanted 3D view with short depth | a slanted view | `std-oblique-half-depth` |
| Sheet part: sizes in bent form | which of two views has the sizes | `std-bent-form` |
| Hole with no depth and no view of it | whether a side view shows the depth | `std-hole-without-depth` |
| First-angle sheet | a sign drawn as lines | `std-first-angle` |
| Third-angle sheet | a sign drawn as lines | `std-third-angle` |
| Thin line across a flat blank | a thin line across the blank | `std-bend-line` |

## How large the letters are (slice 3, texts: [#310](https://github.com/mkinney/pdf2sc/issues/310))

| Way | What tells it | Case |
|---|---|---|
| Item number in large digits, no circle | a number twice as high as the sizes | `std-tall-item-number` |
