# 201: A hole beside the axis of a turned part

**Status:** proposed in the pull request that adds this file.

A turned part was one with circles about one middle and nothing else in the view of its end. A flange with one hole beside the axis was therefore no turned part, and as a plate it has no place for its steps.

**The rule** ([axis_holes.rs](../../plugin/src/build/axis_holes.rs)). First the part is tried as before. Only when that gives none, whole circles that lie beside the middle of the end view and within its outside are left out, the part is turned, and each of them is cut along the axis. The hole is cut only when

- its own diameter stands at it, for this one hole, and says `THRU`. A depth, a thread, a counterbore or a count is a question;
- a size gives its place from the axis, both ways. One way needs none when the hole is drawn at the height of the axis, within 0.2 points of the paper. Two sizes that say it differently are a question;
- no edge that runs along the part, or aslant, lies as far from the axis as the hole does, and it meets no other hole. There the hole would change an edge, and nothing on the drawing was asked about that;
- it is clear through how many walls it goes. Between two flanges, or across a hollow, its line leaves the material and enters it again, and `THRU` can mean one flange or both. Then both walls of the hole have to be drawn in each of them, as hidden lines in the view from the side. Else it is a question, as on a plate or a block.

The hole then goes through the whole length, because `THRU` says so.

**A diameter that the side view shows and no text gives** can be measured by [the rule for what is missing](201-assumed.md), after the person's yes. It is measured from the edge above the axis to the one below, and marked "check this:". The view from the side has no circle that proves its scale up and down, so the diameters that the drawing gives are compared with their edges there: all sizes of the view have to agree, and one of these diameters has to prove that way. Lengths alone do not.

**What can go wrong.** A hole that is meant to be a little above the axis, by less than 0.2 points of the paper, is put at its height. The finished part is compared with all lines of the drawing as before, so a larger difference is found.

**Dropped.** To measure the place of the hole: most sheets have no size that proves the scale of the end view. It stays a question. Holes on a circle about the axis, with a count: [another rule](301-bolt-circle.md).

**Cost to change.** Small: one file, no file format.
