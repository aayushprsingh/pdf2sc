## #78 - Nothing of the drawing is left out in silence

**Proposed** in the pull request that adds this file.

**Why.** A three-cornered bar of 80 × 2 × 2 mm was built as a square one, with twice its volume and every size read right. Its end view was smaller than 20 points, and the builder took everything of that size for a mark of the sheet. Without the end view, it took the end for a square.

**What is used, named or a question.** The plugin and the test builder ask the same questions, except where it is said. Only the plugin names what it left out: the test builder has no person who would read it.

| On the drawing | What happens |
|---|---|
| A small group of lines that lines up with a view | It is a view |
| A small closed shape that lines up with none | A question |
| A small group with loose ends, such as an arrow or a letter; lines that enclose nothing | Counted and named |
| A shape as wide as the page that is not the frame | A question |
| A closed shape in other kinds of lines, in line with a view and outside of all, also with edges inside of it, and when the lines of a size touch it | A question |
| A closed shape in other kinds of lines, in line with no view, such as a table or the sign of the projection | Counted and named, with the place of the largest one |
| The frame of the sheet in another kind of line, with what stands on it, such as a title block, when it is the only such shape. It runs along all four edges of the page, around every view and every mark of a size | Named as the frame in a sentence of its own, which says that a view hanging on it would be missing. In line with a view it is a question, as above |
| Lines in other kinds beside the views that close nothing and belong to no size, such as a view whose outline has a gap | Counted and named, with the place of the largest group |
| More lines close to each other than the plugin can look through | A question (plugin only) |
| The same, when it hangs on the frame of the sheet | A question (plugin only, the test builder knows no frame) |
| A dashed line that goes on beyond its view | A question |
| A middle line that goes on beyond its view, where no round is | A question. The plugin passes over and names [the two axes of a sheet](201-drawn-holes.md); the test builder still asks |
| A length that no other size ties to the part | A question |
| An edge that is drawn and would not be in the part, because its two ends or two places of the outline fall together: a slightly slanted side, a small step, a small chamfer, also a hidden one of a turned part | A question (plugin only) |
| A hole that would get the place of another hole, or of an edge, that is drawn beside its middle and not at it | A question (plugin only) |
| A depth that no hole and no bore has; a diameter off the middle of a turned part; `THRU` on a turned part without a bore from end to end | A question |
| `THRU` beside something that is no diameter; the depth of a size for reference, and the words beside it ([#90](90-what-follows.md)) | Named |

**What a closed shape is.** Each line with a loose end is taken away, again and again. What is left closes a shape. An end is not loose when it lies anywhere on another line, because a program may draw the side of a base and the edge behind a rib as one line. So the lines of a size go, and an edge that ends inside of a view hides nothing. Then each stretch that only joins two shapes is taken away as well: the dimension line between two arrows that are drawn as closed triangles is no shape as wide as its view. The lines of a size that begin at the corners of a view close a larger shape together with it. So the builder also looks at what is closed within the height or the width of each view alone: the lines of the size leave that strip, and the view stays. What goes around a view is the frame of the sheet and is not looked at in this way: two of its marks can stand in line with a view by chance. The first form of this rule wanted every end to meet another end: one edge from a corner to the middle of a side was enough to lose the whole view.

**A depth on a turned part** is right when the bore ends so far from the end where it is open. The part goes by the lengths, and the panel says that the depth changes nothing.

**A side that no view shows is a question.** Two views with straight sides are the same for a square bar, a three-cornered one and one with a round side. The third side is known only when a line of the drawing would be another one for such a part:
- a step, a slanted side or a round in one of the views, which has its edge in the other,
- the walls of a hole or a window that reach both faces.

A blind hole says nothing about the face behind it. The part is looked at piece by piece along the side that is not shown, so a hole in one step of a block says nothing about the other steps.

**An edge that is too small.** The plugin takes ends within 0.6 points as one corner, and places within 0.5 points as one place, because lines do not always meet exactly. A side that is slanted by less than that came out straight, and the part fuller than it is drawn: 1.33 times the volume for a small bar. Now the ends of an edge, the corners of an outline or a window, and the edges of a turned part are not taken as one without a question when they are drawn 0.15 points apart or more. The same counts for a hidden edge of a turned part that goes from one line to another one, and from 0.25 points on for the middle of a hole beside another one or beside an edge of the same view. That is 0.05 mm on the paper, less than a line is wide; the files of our own test sheets are off by up to 0.12 points from rounding. Two arcs that lie on one circle are not two places: a file that rounds its places draws their middles apart ([#188](https://github.com/mkinney/pdf2sc/issues/188)). Two steps of a turned part that go by one diameter are built when a mark says that one is drawn in another width; without that mark they are a question. A straight side that a file draws in short pieces is one side: where two pieces go on straight and nothing else meets them is no corner. None of 189 made-up parts of the round trip changed.

**What it costs.** A plain plate in two views is refused now, although most people would take it for a plate. That is the price: the same two views fit a wedge. The numbers are in [results.md](../results.md#what-the-questions-cost).

**Known gaps.**
- **A slant of less than 0.15 points on the paper is still built straight.** On a shaft drawn at 1:1 that is 0.05 mm. The largest difference found is 0.8 % of the volume, on a shaft drawn at 0.6 points for a mm. Nobody can see such a slant on the sheet.
- **A hidden line of a turned part** whose end or whose place is up to 0.6 points beside another edge is taken to be at that edge: dashed lines end in gaps, and a file can round its places. So a hidden floor 0.3 points behind a shoulder gets the place of the shoulder, and a small hidden chamfer whose lines do not meet is left out in silence.
- **Middles of holes that are 0.15 to 0.25 points apart** are taken as level. The middle follows from the places on the round, and is less exact than the end of a line.
- **Small hidden edges of a plate or a block**, and **places in two different views** that are up to 0.5 points apart, are still taken as one: a hole in the front view and one in the view from the right, for example.
- **A question has no answer in the page or the plugin yet.** Until then, the part needs a drawing with the view that is missing, or is drawn by hand with the parameters.
- **One question too many is known:** a block with two blind holes from opposite sides. One of them is a dashed circle, and that is not counted as a wall.
- Small marks with loose ends are counted in the panel. It does not say where they are.
- **A view in another width that lines up with nothing is named, and the part is built.** Tables and symbols look the same, so a question would stop nearly every sheet with a title block.
- **A view in another width whose outline has a gap is named, and the part is built.** From its lines alone it cannot be told from a leader or a symbol. Our own example sheets have six and seven such lines, for example in the sign of the projection.
- **A side of such a view that is one line with an extension line goes away with it** when that line ends loosely behind the dimension line. The rest of the view is then lines that close nothing: they are named, and the part is built.
- Leaders and edges that differ only in the width of the line are told apart as before: counted and said ([#7](7-build.md)).

**Dropped.**
- A smaller limit in place of 20 points. A view can be as small as an arrow; what tells them apart is the place and the closed outline.
- To build the square and warn. A warning is read once, the part is used for years.

**Cost to change.** None for others: the file format is the same.
