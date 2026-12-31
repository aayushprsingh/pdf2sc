# 363: A filled face is an area, and its rim is an edge

**Status:** proposed in the pull request that adds this file. Nobody has decided it yet.

Exercise books and CAD programs fill the faces of a view with a color. The reader makes a picture grey before it looks for lines, and there a green face is as black as a line. So a dark fill became many wrong lines or a refusal, and a view with a light fill was left out as a shaded one.

**The fill is taken out while the colors are there** ([fills.rs](../../reader/src/scan/fills.rs), [flat.rs](../../reader/src/scan/flat.rs)). What comes out is the same picture on plain paper, and all rules behind it stay as they were. A picture without a wide place that is darker than its paper is never touched: one quick look at the grey picture says so.

| What the picture shows | What becomes of it |
|---|---|
| a wide area in one tone, or in tones that run smoothly, with an end that is sharp | paper |
| a line or a number on it, dark or light | stays, in its color; a light one is turned dark |
| the end of the area at the paper, with a line there | the line stays; on a dark fill a black line is told by the little room that is left between the two |
| the same without a line | **a line is drawn there**, a little heavier than most lines of the picture |
| faint ripples beside a line, from the packing of a JPEG | paper |
| areas of different tones side by side: a shaded view in perspective | nothing is taken out |
| an area that fades into the paper, or that runs off the picture | nothing is taken out |
| several slim areas, as large pale words | nothing is taken out here: a watermark ([wash.rs](../../reader/src/scan/wash.rs)) |
| black | stays: it is ink |

**What is accepted without a person's look:** that a face without a line around it ends where its color ends. A person sees the same edge. Each size from a picture is still marked "check this".

**What can go wrong.** A line on a fill that is hardly another tone than the fill, right beside a strong line, goes with the ripples. A gap in a face that is narrower than a line is taken for a light line. Views whose faces have different colors side by side, such as the parts of an assembly, are still left out as shaded.

**When too much is left** the message says what to do: cut the picture to one part, or open the PDF. When faces in color could not be taken out, it names the colors and not the number of lines.

**Cost to change.** Small: no file format.
