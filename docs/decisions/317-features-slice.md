# 317: Features and their depth are found by what explains the lines

**Status: proposed** on the branch that adds this file. Nothing here is decided by the owner but what has a link.

Slices 10 ([#317](https://github.com/mkinney/pdf2sc/issues/317)) and 10b ([#318](https://github.com/mkinney/pdf2sc/issues/318)) of [the split](301-slices.md), each a crate of its own with new files only: `slices/10-features/` and `slices/10b-depth/`. Nobody uses them yet.

## The idea

**A feature is a flat shape in one view, pushed through the body along the line of sight of that view.** A circle is a round hole, two half circles with two lines are a slot, a piece that the outline lacks of its box is a step, an arc that ends on the outline is a round groove. On a turned part a step of the outline is a ring that is turned off.

Such a feature says what the other views must show: a box, as wide as the shape and as long as the feature is deep. So one rule serves three ends:

1. **Depth.** The lines of another view that lie on the sides of that box say how far the feature goes: walls with a line across are a floor, walls from face to face go through.
2. **Explaining.** Each line of each view that lies on the body, on the shape or on the box of a feature is explained. The lines that nothing explains are named, one by one, and the answer carries a doubt for them. A feature that the slice cannot read (a slanted edge, a corner round, a hole that only dashed lines show) is therefore never dropped in silence: its lines are left over.
3. **Checking.** A view that shows the walls of other features and none for this one speaks against it: a doubt.

**Numbers place, lines witness.** Each place is a coordinate along one edge of the body. Places that are drawn on one line are one coordinate. The two faces of the body are known; a size between two coordinates carries the value on, and is halved only across the middle of a shape's own two sides (a diameter seen from the side, the width of a slot), never across a middle that merely lies between. A size whose number fits level and upright serves one of the two, so that no size is used twice. A coordinate that a number reaches is exact, and the line must agree with it, or it is a doubt. A coordinate that no number reaches is taken from the drawing and marked: no silent guess. A size with a value that nothing used, or that came without a tie, is named.

**Depth has two witnesses, kept apart:** words (THRU, a depth sign, DEEP, a depth behind a thread, a note for all holes) and a view. Both agree, or one speaks alone: taken. They differ: open, a question. Neither: through and marked, as rule 28 of `docs/standards/RULES.md` (branch `issue-301-rules`) says for a sheet whose year is not known, and as the rule of [#188](https://github.com/mkinney/pdf2sc/issues/188) says for a guess. A blind depth that only lines give is marked. A depth takes over the doubts of what it was reckoned from: its feature, its mouths, and the steps and rings that took material away on its line. `DO NOT BREAK THRU` is read before THRU (rule 79). Several depths in one note all start at the top face (rule 183).

**Counts.** `4X` at one circle holds for the circles that are drawn alike and have no size of their own. The number must be the number of shapes, else each of them has a doubt. Holes on one circle around a middle, or in rows, are one pattern. Counterbore, countersink, spotface and thread keep each number of their note, and what is not understood in a note is a doubt, not nothing.

## Why it is right

- One general rule with witnesses, in place of a rule for each kind of hole: today `plugin/src/build/` has about forty files for this, and three kinds of part fail with every answer given (#317).
- What is not understood stays visible. The measure is the made-up sheets with the true answer of all slices before: wrong without a mark must be 0, also when the input is damaged on purpose.
- It needs no order of the views. A frame is laid through the views from the projection and their places; a part that stands another way is the same part.

## What was dropped

- **A search over sets of features** with a score for each set: the shapes of a view are few, and each either has its witnesses or has a doubt. A search would need a weight for each kind of evidence, which is a percent by another name.
- **Drawing the part again with hidden lines** to compare line by line: that is slice 11. Here a line is explained when it lies where a feature can have an edge, seen or hidden.
- **Reading a place from the drawing without a mark** when it "looks exact" (the middle, a round number): the middle is taken only where a drawn middle line or the axis of a turned part says it.
- **A depth from the usual length of a thread or a drill:** nothing on the sheet says it.

## What it cannot do

- Slanted edges, chamfers, corner rounds, tapers, windows with corners and pockets that are not round are not read: their lines are left over and the answer is marked.
- A hole that no view shows as a circle (only its dashed walls) is left over in the same way.
- A view that is no straight view (a detail, an auxiliary view) is not used, and the answer says so: `sheet::View` does not say of which view it is a detail. A view in line that cannot be laid on the body (a broken view) leaves the features open: the rest names it, and no part may be made without a question.
- `sheet::Span` does not say along which way a size measures. The slice takes the way in which the number is as long as its line; a size that fits two ways or none is a doubt. `sheet::Reading` has no place for a counterbore, a countersink or a left-hand thread, so the slice reads these signs from the text of the reading. Both belong into the seam, in a pull request of its own.
- `sheet::Depth` says how deep, not from which face. The depth slice adds where it begins and ends, as its own type, until the seam has it.
- It chooses no part on a sheet with several, and it reads no table of places.

**Cost to change.** Small: two crates that nobody uses. The type `Features` becomes a seam when slice 11 reads it; from then on its change is a decision.
