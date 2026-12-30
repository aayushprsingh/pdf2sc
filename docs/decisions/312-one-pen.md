# 312: Edges and the lines of sizes that are drawn with one pen

**Status:** proposed in the pull request that adds this file. Nobody has decided it yet.

Some sheets draw everything with one pen: the dimension lines, the extension lines and the leaders are as wide as the edges, and have their color. The views took these lines in, became wider than they are, and stood in line with nothing: no part, on every made-up sheet of the style [`one-pen`](../../tests/sheets/README.md), and on the real pages that the join of the slices counts in [#312](https://github.com/mkinney/pdf2sc/issues/312).

**The rule** ([one_pen.rs](../../reader/src/one_pen.rs), [one_pen_heads.rs](../../reader/src/one_pen_heads.rs)). It looks at the lines and the filled shapes alone. No size is read for it.

| What is looked at | What it says |
|---|---|
| An arrow head: a filled shape with three corners, two short lines that meet at a tip, or a slash across the place where two lines cross or where a line meets a round | It counts only with its line: one that runs into its back, or two that cross under the slash. Fewer than two heads on a sheet say nothing |
| The line behind a head, or between two heads that point at each other from outside, or through two slashes | A dimension line or a leader |
| A line that a head points at, with an end at nothing | An extension line: it ends shortly before its edge. An edge closes an outline, and neither of its ends is loose |
| A line that hangs on a line of a size, with its other end at nothing | The shoulder of a leader, or an extension line |
| A line that went | The end of the next one is loose now: the same again, until nothing changes |
| A few lines, each along more than half of the page | The frame: it is no pen of the part, whatever its width |
| Dashed lines of the pen | Thinner than the edges, as on other sheets |

What is taken gets half of the width, as a sheet with two pens draws it, so that every rule after this one holds as it is. A sheet that tells its sizes apart by a thinner pen has nothing to take, and is left alone.

**When it is used** ([one_pen.rs](../../plugin/importer/src/one_pen.rs) of the importer). First the sheet is read as before, with all rules that were there ([one_width.rs](../../plugin/src/build/one_width.rs), [301-some-views](301-some-views.md)). Only when that gives no part is it read once more with the rule above. So no part that was built before is lost or changed.

**What the person sees.** A part from the second way is a guess, by [one drop, one part](188-asked-in-solidcraft.md#one-drop-one-part): the name of the design begins with `CHECK: `, and the first row under "Assumed" says "the lines that end with an arrow are no edges of the part", with how many lines were taken. With "Stop and tell me", and when only the sizes are looked at, the second way is not tried.

**What can go wrong.** An edge with a loose end that an arrow points at is taken for an extension line, and the part lacks a step or a rib there. No rule after this one takes that line for an edge any more, so the mark at the name and its row are what tell the person. On the made-up sheets no part came out wrong so; they cannot show that none ever will. A line of a size that closes a shape with edges at both of its ends stays an edge: then the views are too wide as before, and there is no part.

**Not covered.** The number in or beside a line is not looked at: this slice takes no size. A table and a title block keep their lines; the rules for what stands beside the views deal with them as before. A sign that is drawn as lines, such as that of a counterbore, stays with the edges until the reader takes it as a sign.

**Dropped.** To use the rule on every sheet, before the first way: it changes parts that are right today. To take every line with one loose end: the open end of a broken view, and an edge that the file draws in two pieces with a gap, have one too.

Tests: [one_pen.rs](../../reader/tests/one_pen.rs) of the reader, [one_pen_tests.rs](../../plugin/importer/src/one_pen_tests.rs), and the sheets of the style `one-pen`, which [test_styles.py](../../plugin/importer/ci/test_styles.py) opens with SolidCraft.

**Cost to change.** Small: no file format, two files of the reader and one call.
