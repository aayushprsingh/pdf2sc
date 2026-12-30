# 301: Which shapes on a sheet are the views of the part

**Status:** proposed in the pull request that adds this file. Nobody has decided it yet.

The builder took every shape on the sheet as a view of one part, except a slanted picture and a small mark. A detail, a table, a view in another scale or a shaft that is drawn broken made the views "not line up", and there was no part.

**The rule** ([readings.rs](../../plugin/src/build/readings.rs), [some_views.rs](../../plugin/importer/src/some_views.rs)). First the sheet is read as before. Only when that gives no part, or only a flat plate although the views do not line up, other ways to read it are tried, three at most. A way is one front view with the nearest shape in line with it on each side, in one scale. Each way goes through all rules of the builder and through the look at the finished part.

**A shape may be left out only for a reason**

| What it is | Why it may be left out | When it stops the way |
|---|---|---|
| No size stands at it, as at a table, or only one that may belong to another shape too: the row says which of the two | It says nothing about the part that is sure | It is as wide or as high as a view and stands out of line: then it can be a view that was moved |
| An enlarged view, such as a detail | Its sizes agree about a scale of their own. Made as small as the view, seven tenths of its lines lie on that view: there its sizes go, and each asks to be checked | The sizes that moved would change which lines are edges |
| Another view in its own scale | The same, without a place for its sizes: they are left out with it, and named | It lines up with another shape that was left out, in the same scale: that is a second part |
| A view in line with one that is taken | Never. When its sizes say another scale, one of them is wrong, or was read wrong | Always |
| Anything else with a size that can belong to nothing else | Never | Always |

**A part that is drawn broken** ([zigzag.rs](../../plugin/src/build/zigzag.rs)). [301-enlarged-and-broken](301-enlarged-and-broken.md) comes first, with its own signs: two pieces close to each other with a thin line across each open end, and a detail in two circles. What it does not take is tried here. Two equal lines with a slanted piece, one behind the other, at which two or more edges end and go on. Every length across them has to say the same about how much is left out, in the scale of the other sizes. Then the sheet is pulled apart by that much and the edges are joined. Without such a length, or with two that disagree, it stays a question. So it does when an edge of something else crosses the break.

**What the person sees**

- One part: it is built, and counts as one guess in [one drop, one part](188-asked-in-solidcraft.md#one-drop-one-part). The name of the design begins with `CHECK: `, and a row under "Assumed" says which shapes were left out and why, or that the part was put together.
- Two ways that make two parts: a question with the size of both.
- None: the question as before, and now with the view that fits in no way, by its place on the sheet. When only one way is left, the question is what that way lacks.
- With "Stop and tell me" none of this is tried.

**Two parts on a sheet stay a question,** as [102](102-one-part-of-a-sheet.md) has it: nobody but the person chooses between two parts. This is stricter than before in one place. A sheet with two parts could become one flat plate, marked as a guess, when one of them could be a plate. Now a view that has sizes of its own and lines up with nothing stops that.

**One width of line** ([one_width.rs](../../plugin/src/build/one_width.rs), [heads.rs](../../plugin/src/build/heads.rs)). An arrow head that is drawn as lines closes a small shape at the edge it points at, and made the view wider than it is. It is taken out when its own line goes on behind it. A frame or a title block in a width of its own no longer hides that all else has one width.

**What can go wrong.** A second part with one view only, in another scale, is left out as an enlarged view: the row names it. A break whose size is read wrong makes a part of a wrong length: the size is marked, and the name begins with `CHECK: `.

**Not covered.** Views whose outline is only inside of a picture: they have no lines. A break that is drawn as a curve. A section or an auxiliary view that stands in line and in scale is still taken for a view.

**Dropped.** To take the way with the most sizes without looking at the others: two ways can make two parts. To look for the scale in the words `SCALE 2:1`: the sizes say it, and the words can be missing or wrong.

Tests: [some_views_tests.rs](../../plugin/importer/src/some_views_tests.rs) has one for each cause, and [causes.py](../../tests/sheets/causes.py) makes a sheet for each, which [test_causes.py](../../plugin/importer/ci/test_causes.py) opens with SolidCraft.

**Cost to change.** Small: no file format, and the ways stand in one file.
