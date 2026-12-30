# 109: A sheet with one width of line for everything

**Status:** proposed in the pull request that adds this file, for [#109](https://github.com/mkinney/pdf2sc/issues/109).

**Why.** Some programs write every line in one width, often 0. The builder finds the edges by their width, so on such a sheet the lines of the sizes were edges too: the views did not line up, and the reason did not say what was wrong.

| What | Taken when | Else |
|---|---|---|
| **The width says nothing** | all whole lines of a page have the same one, and one of them belongs to a marked length and closes no shape | nothing changes: a sheet without its size lines and the outline from a picture are read as before |
| **An edge** | a piece of it closes a shape, as [#78](78-nothing-left-out.md) finds one: each line with a loose end is taken away, again and again | it is a line in another width, as the thin ones of other sheets are |
| **The round line of a marked angle** runs from edge to edge and would close a shape | its middle is the corner of the angle, and it goes through the marks: it is no edge | |
| **A small closed shape** of 20 points or less, such as the sign of the projection | it is in line with a larger shape: then it is a view | it is counted and named |
| **A dashed line** in the same width | always thinner than the edges | |

After that the sheet is one with two widths, and all other rules stay as they are: a closed shape in line with a view is a question, and a line inside of a view that belongs to no size is named, with the sentence that this is not the whole part if it is an edge. Because the width does not say that a line is no edge, two things are stricter here than on other sheets:

- **A mark at an edge explains no line that only ends there, or that goes on behind it in line with the length.** An extension line leads from an edge to a mark that is away from it. A person can also mark a length at the corners themselves, and then a line that begins there can be the edge of a step.
- **A line inside of a view may end up to 10 points beyond it.** It is named too, as an edge that was drawn a little too long.

**When the views are still not clear,** or a line in them is an edge that nothing explains, the reason says first that all lines of the sheet are equally wide. It says so too when each line of a size closes a shape with others.

**More than 1500 lines or 375 arcs,** or so many close to each other that they are a pattern, are not looked through for the lines of the sizes: a file can have many, and the look compares them with each other. The limit comes first, and the report says that nobody looked, beside a question and beside a part.

**When the color says it** ([#188](https://github.com/mkinney/pdf2sc/issues/188), [accepted by the owner](https://github.com/mkinney/pdf2sc/pull/277#issuecomment-8194393474) with a row under "Assumed" when the color takes away a line that could be an edge). Some programs draw every line in one width and the sizes in a color of their own. A PDF that is opened in SolidCraft is looked at for that first:

| What | Taken when | Else |
|---|---|---|
| **The color of the sizes** | all whole lines have one width; three or more lengths stand at lines of this color, and at most a quarter as many at lines of another one | the rules above |
| **The color of the edges is another one** | three or more marks of these lengths are in line with an edge in another color that is not pale, across the length; at most a quarter as many with one in the color of the sizes. An edge is here a whole line that meets others of its color at both ends and does not end at a mark: middle lines and extension lines do not count | the rules above: the other color is that of a frame, a logo or middle lines, and the part has the color of its sizes |
| **A line in that color, a dashed line, and one paler than 200 of 255** in red, green and blue | then it is thinner than the edges, as on a sheet with two widths | |

The rows above are then not needed: a line of a size that closes a shape is no edge either. A real edge in the color of the sizes is not lost without a word: each view with lines inside that only their color makes no edges gets a row under "Assumed", such as "1 line in the front view is no edge by color". The two stricter rules above say which lines belong to a size and are not counted, with one more: **a line that ends at edges of its view on both sides is counted also when it lies as an extension line or a leader does,** unless it is the dimension line between the two marks of its own size, or through the middle of its own round. What is left is under "What can go wrong". Middle lines that are drawn whole in a third color stay as wide as the edges, and that ends in a question. The file that the web page saves has no colors, so there the rules above stay.

**A frame with gaps, or with a corner cut out for its title block,** on every sheet, also one with two widths, has lines on all four sides within 3 % of the edge of the page, on each side at least 30 % of its length, and all marks of the sizes inside. A view that is so large has its sizes outside.

**What can go wrong.**
- An edge with a gap at its end closes nothing. It is named as a line inside of its view, unless it lies just as a line of a marked size does: between the two marks of a length, behind one of them that is at no edge, along a side of an angle, or from a round toward its middle. Then nobody can tell the two apart, and it is not named. Without a gap such an edge closes a shape and stays one; where the color decides, it has its row, but not between the two marks of a size. An outline with a gap is no outline, and there is no part.
- An edge that goes on for more than 10 points beyond its view is taken for a line of a size, and is not named.
- A circle can be a mark, such as the one around a detail. On other sheets [one without a size is never measured](201-assumed.md) when it is drawn in another width. Here no circle has that sign, so it is a question like every other round without a size, and the reason says that all lines are equally wide. After a yes it is a hole that is marked "check this:".
- Extension lines that begin at the corners of a view and end exactly at the dimension line close a shape with it. The view is too large then, and there is no part, with the reason above.
- The hatching of a section runs from edge to edge, so its lines are edges too. There is no part, with the reason above.
- An edge that is itself the round line of a marked angle is not found. Its outline is open then, and there is no part.
- An arrow that is drawn as a closed triangle at the edge of a view belongs to the view.

**Dropped.** To take only the lines at the marks of the sizes away: a size can be marked at the edge itself, and the leader of a note has no mark.
