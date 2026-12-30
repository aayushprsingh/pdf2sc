# 301: Enlarged details and broken views

**Status:** proposed in the pull request that adds this file.

A small place of a view is often drawn once more beside it, larger and in a circle, with the sizes that have no room in the view. A long part is often drawn broken: a piece is left out, and a break line stands at each end. The builder took the detail for a view of the part and the two pieces for two views, and then no view lined up.

**The rule for a detail** ([enlarged.rs](../../plugin/src/build/enlarged.rs)). There are two thin circles that do not meet. All outlines and hidden lines in the larger one are those in the smaller one, as many times larger as the circle is, and the lines of the view go on beyond the smaller circle. Then the sizes at the larger one go back to the place that it shows, and its lines go. No word is needed for that, and `DETAIL A` or `SCALE 2:1` is not believed when the lines say otherwise. It stays a question when

- two places look the same, or an edge is only in one of the circles;
- it is not clear for one size whether it belongs to the detail, or a length there ends at no line of it;
- a round is in the circle.

**The rule for a broken view** ([broken.rs](../../plugin/src/build/broken.rs)). Two pieces stand at most 30 points apart, both are open on the sides that face each other, their lines end there at the same heights, and a thin line runs across each of these ends. The piece that is left out is as long as the sizes across the break say, in the scale of at least two other sizes. All that lies beyond the break moves away by that. It stays a question when no size runs across the break, when two of them say different things, or when another view goes on beside the break.

**What the person sees.** One row for each, which names the view. The sizes of the part are the numbers of the drawing: neither rule makes or changes one. Since [#312](https://github.com/mkinney/pdf2sc/issues/312) the name of the design begins with `CHECK: ` all the same, as for the other things that are taken about the whole sheet: [301-some-views](301-some-views.md) has a second rule for both, which counts as a guess, and where two rules are for the same thing the one that marks more holds. Proposed with that pull request, not decided by the owner. The finished part is compared with all lines as before, for a broken view with the piece put in.

**When the person chose the views,** nothing of this is done: the choice wins.

**What can go wrong.** Something that is drawn only in the piece that was left out is not known, as for every reader of such a drawing.

**Dropped.** A detail without a circle on the view, or with rounds in it; a view broken along both ways at one place; a page that is turned.

**Cost to change.** Small: two files, no file format.
