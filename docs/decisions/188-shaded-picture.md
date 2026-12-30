# 188: A shaded picture of the part is no view

**Status:** decided in [the owner's comment of 2026-12-29](https://github.com/mkinney/pdf2sc/pull/285#issuecomment-8194393968): a shaded picture of the part may be left out, and a row in the report is enough when no size has a mark on it.

Many sheets show the part once more in a corner, shaded and seen aslant. CAD programs write the shading as a picture and draw the edges over it as lines. These lines were taken for a view that lines up with no other one, and there was no part.

When a PDF is opened in SolidCraft, the edges over such a picture are left out before the views are looked for ([on_picture.rs](../../reader/src/on_picture.rs)). The report says so in a row of its own, with a part and without: "The edges over a shaded picture of the part (1)".

| All of this has to hold | Why |
|---|---|
| The picture is more than 40 points wide and high, and covers less than 35 % of the page | a smaller one is a logo, a larger one is a scan |
| Edges that meet at their ends are one piece, and 90 % of the length of a piece lies on the picture | the edges stick out a little; a view beside it does not count |
| The piece lies inside of no other piece but the frame | it can be a window in a view with something shaded behind it |
| More than 40 % of the straight edges run neither level nor upright | a shaded ordinary view has nearly all of them level or upright |
| A piece that itself runs level and upright goes only when it lies between the slanted edges, inside a string around them | a part seen aslant leaves the corners of its picture empty, and a small view can stand there; it stays, with what is inside of it |
| No size has a mark at these edges, not even one: in their area, or at a line that leads from the mark to within 10 points of it, as an extension line does. The ends of a dimension line without a number and the other rounds that a size counts are marks too | a view with a size is a view of the part, and most sizes stand beside their view; to leave it out would be a guess |

Lines that are thinner than the edges stay, because they can belong to a size that only runs across. The lines of the sheet that are drawn beside the part lack the edges that were left out too; the picture of the sheet still shows them.

**What can go wrong.** A shaded view without any size, of a part with mostly slanted edges, is left out, also when it stands on a corner of the picture. The row in the report says that something was. A size without lines that lead to its view, or with lines that are all broken on the way, does not protect it. The mark of another size that only happens to be there keeps the edges of a picture, and they are taken for a view as before. When the picture has edges in two widths, the thin ones stay and can still form a closed shape, and then there can be no part. A picture that shows the part straight from the front is not known as such, and its edges stay a view, as before.

**Dropped.** To judge each line by itself: a few edges always stick out, and what is left of the picture is then a view again.

**Cost to change.** Small: seven numbers with a name, in one file. The file that the web page saves has no pictures, so there nothing changes.
