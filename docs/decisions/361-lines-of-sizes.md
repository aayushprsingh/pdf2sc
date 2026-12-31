# 361: Lines of sizes are no edges, also when no number is known

**Status:** proposed in the pull request that adds this file. Nobody has decided it yet.

A picture in thin lines of one width came in with its dimension lines, extension lines and leaders as real lines of the sketch, because most of their numbers were not read. The rule of [#109](109-one-width.md) asks for sizes, and the one of [#312](312-one-pen.md) was used only for the second look at a PDF. A person sees at once that a line with an arrow at its end is no edge, in color or in black.

**The form comes first** ([size_lines.rs](../../reader/src/size_lines.rs)). The rule of #312 is asked for every sheet, and for pictures too. New in it: a line or an arc with a loose end at a text is a leader or a dimension line, an arc with an arrow head is one of an angle, and each line is an edge, of a size, or doubtful. The pen of the edges is the widest one that has the arrow heads near its lines: a frame and the sign in a title block can have a wider one.

**The color is one more witness** ([line_colors.rs](../../reader/src/line_colors.rs)). Each line of a picture gets its color from the picture ([tint.rs](../../reader/src/scan/tint.rs), [colored.rs](../../reader/src/scan/colored.rs)). It is heard only when it is plain: nearly all lines that the form is sure of have one color, and nearly all that close an outline have another.

| The form says | The color says | The line is |
|---|---|---|
| of a size | of a size, or nothing | of a size |
| of a size | an edge | doubtful |
| edge, with a loose end | of a size | of a size |
| edge that closes something | of a size | doubtful |
| edge | a third color, on a picture: a stamp | doubtful |

A picture gives an edge and its extension line as one line when no gap shows between them. Such a line is cut at the last corner of the outline ([runs_on.rs](../../reader/src/runs_on.rs)): the edge stays, and the end behind it, where the arrow points, is of the size. Short loose lines in a row are the dashes of a middle line that nobody put together, and are doubtful ([in_rows.rs](../../reader/src/in_rows.rs)). Both are asked for the sketches only.

**What happens to them** ([size_lines.rs](../../plugin/src/size_lines.rs) of the plugin). In the sketches of a drawing without a part, a line of a size is left out, and a doubtful one goes in for construction. The report counts both. "Original drawing" keeps them all. A view that only a doubtful line closes stays a view.

**Parts from a picture.** The rule for a sheet in one width whose sizes have a color ([#188](../../reader/src/by_color.rs), [#277](https://github.com/mkinney/pdf2sc/pull/277)) knew colors only from a PDF. It hears those of a picture now, as strictly as before. The digits are read from the grey picture as before.

**What can go wrong.** An edge with a loose end that an arrow points at is left out. The row in the report says how many lines went and where they are.

**Not covered.** A picture is not read a second time as a PDF is (#312): tried on the made-up pictures in color, it gave no part more, and each picture without a part took longer.

**Cost to change.** Small: no file format.
