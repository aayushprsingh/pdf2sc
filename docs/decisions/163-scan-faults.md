# 163: What real scans have and clean drawings have not

**Status:** proposed in the pull request that adds this file; it holds when that is merged. It goes on from [163-pictures-in-rust.md](163-pictures-in-rust.md).

**Why:** ten faults of the reader of pictures were found on real scans, and listed in [a comment on #275](https://github.com/mkinney/pdf2sc/pull/275#issuecomment-8199898430). Those scans are not public. Each fault that is repaired here has a made-up sheet that shows it, and a test that fails without the repair (`reader/tests/scan_faults.rs`).

## What is accepted

- **Each height of letters is read by itself**, up to four of them. The sizes are measured by the height that most plain numbers have, not by the small print, also when that has ten times as many letters. Lines and arrows are measured by the most common height as long as the sizes are less than 1.6 times as high: a sheet with small arrow heads lost them otherwise.
- **A crowded sheet gives up a height before it is refused.** Each height takes time, and the plugin has 30 seconds. The height with the most letters goes first, never the most common one, so that no sheet is refused that was read with one height.
- **A first look has a limit.** It says how much larger the picture is to be made, and its pieces count to the same time. A sheet with more than 2000 pieces of ink goes without it. When the enlarged picture is then too full, the sheet is read as it came.
- **One mark of a foot does not put a scan in feet.** A speck beside a number looks like it, and the sheet lost all its sizes for that. On a picture a third of the numbers have to have the mark. A PDF is read as before.
- **A word that is not wholly read behind a whole hole size leaves the size, with a doubt:** 2X Ø7 T?U gives Ø7, and asks.
- **A number beside ink that nobody read asks.** A digit or a tolerance can be lost there.
- **A small fraction with a slanted bar is cut along its bar.** Its digits touch the bar or stand over it, and no upright cut parts them. The bar is the stroke with ink from the foot to the head; what stands left above it and right below it is read alone. Only what stands on a rule is taken: an odd number over 2, 4, 8, 16, 32 or 64. Each one that is read so asks.
- **A worn decimal point is read with a doubt, or it is asked about.** A small spot that no letter explains, at the foot of a row between two digits or before two of them, is a point that asks. When such a spot is in no text at all, the number beside it asks: `2500` can be `.2500`.
- **A decimal point is judged by the height of its letters**, not by a number of pixels. Where two digits have room for a point between them, the size asks: "A decimal point can be lost in this number. Look on the drawing whether one stands between its digits or before them."
- **What is as large as a letter and was not read is named in the report with its place:** beside "62.5", or at the top left. Holes, arrows and marks of two strokes are left out. It is one row, "A size may be missing".
- **Slashes count as arrows** where two lines meet squarely. Dots are found as before (`scan/dots.rs`). A filled head may be up to twice as wide as long, when it touches a line.
- **A line that ends without any arrow counts only with a doubt of its own.** A number has to stand over its middle or in it, and the lines at both ends have to go a little past it. The edge of a part with a number beside it can look the same, so such a size always asks: "Its line has no arrows at its ends."
- **Specks are taken out first** when many of them stand all over the sheet. What stands at the foot of a letter stays, because it can be a decimal point. On such a sheet every point asks.
- **A picture that is still too full is refused with what to do:** scan it again from a clean sheet, or cut out the views of one part with their sizes.
- **A large picture is made only so much smaller that it has 12.5 million pixels.** Before, it was halved: an A3 sheet at 300 dpi was read at 150, now at 254.

## What was counted

29 made-up sheets: the 20 of `tests/drawings` and nine that have the faults. Each is painted at 100, 150, 200 and 300 dpi in seven looks: clean, noise, tilted by 0.6 degrees, blurred, gray, thin lines, and black and white with specks. That is 812 pictures with 7056 sizes. Right means the kind, the value, the tolerance and the count. "Not marked" is a wrong size with no doubt but "it was read from a picture".

`cargo run --release --package pdf2sc-reader --features picture --example worn` counts it again.

| | Right | Wrong and marked | Wrong and not marked | Missed | Pictures refused |
|---|---|---|---|---|---|
| `main` before | 4644 | 283 | 7 | 2412 | 0 |
| With this | 5817 | 213 | 3 | 1239 | 0 |

By resolution, before and after: 1032 and 1291 right at 100 dpi, 1192 and 1466 at 150, 1244 and 1532 at 200, 1176 and 1528 at 300. More of the right ones have a doubt of their own now, 2548 instead of 1871: each at a line without arrows, and each with a point among specks.

The 3 that count as not marked are one sheet at 100 dpi in three looks. It has the size 8 twice, and a 90 was read as a third 8. That one asks twice. The count gives the marked readings to the true sizes first, so the 8 that is left over is a right one without a mark. The 7 before were counted in the same way; 3 of them are these.

## What this does not say

- **The nine sheets were made for these faults**, by who wrote the repairs. It says that the faults are repaired, not how well a real scan is read. On eight real scans of old films, which are not public, 16 sizes are right instead of 10 and all eight are read instead of seven. That is still little: most sizes there are not read, or ask. No wrong one was without a mark, before and after.
- **Two sizes of those scans were right before and are not any more.** Both numbers are still read and named, but their dimension lines are among the short pieces that a crowded sheet leaves out.
- **A full scan can take longer.** The slowest of the eight took 30 seconds in SolidCraft from the start of the program to the end, and 22 before. On a slow computer it can come to the limit of the plugin.
- **Stronger noise is still refused as a photo.** The noise here spreads by 5 of 255 steps of gray. With 9 the reader did not find the paper.
- **Still weak:** letters that are 7 pixels high or lower (100 dpi), blurred ones, small fractions with a slash, two units at one line, and tolerances that stand apart from their number.
- **Not repaired from the list:** a round part without a diameter sign that is given as a plain length (4), parts of dates near a table that are given as sizes (6), and sizes in the box around a shaded picture or a watermark (9).
- **More doubts.** That comment says that many right numbers ask already. The repairs that keep wrong ones from being silent add to that.

## Dropped

- A second way to find dots at the ends of lines: `main` had one already.
- To take small points out as dust and ask nowhere: 95.6 became 956 with no doubt.
- To count a line without arrows as a plain size: the edge of a part looks the same.
- To allow more pixels for large sheets: the numbers of the pieces and the ink need about seven bytes for each pixel, and 128 MB would not hold them.
