# 163: What real scans have and clean drawings have not

**Status:** proposed in the pull request that adds this file; it holds when that is merged. It goes on from [163-pictures-in-rust.md](163-pictures-in-rust.md).

**Why:** ten faults of the reader of pictures were found on real scans, and listed in [a comment on #275](https://github.com/mkinney/pdf2sc/pull/275#issuecomment-8199898430). Those scans are not public. Each fault that is repaired here has a made-up sheet that shows it, and a test that fails without the repair (`reader/tests/scan_faults.rs`).

## What is accepted

- **Each height of letters is read by itself**, up to four of them. The sizes are measured by the height that most plain numbers have, not by the small print, also when that has ten times as many letters.
- **A number beside ink that nobody read asks.** A digit or a tolerance can be lost there.
- **A decimal point is judged by the height of its letters**, not by a number of pixels. Where two digits have room for a point between them, the size asks: "Look whether there is a decimal point between them."
- **What is as large as a letter and was not read is named in the report with its place:** beside "62.5", or at the top left. Holes, arrows and marks of two strokes are left out. It is one row, "A size may be missing".
- **Slashes and dots count as arrows** where two lines meet squarely. A filled head may be up to twice as wide as long, when it touches a line.
- **A line that ends without any arrow counts only with a doubt of its own.** A number has to stand over its middle or in it, and the lines at both ends have to go a little past it. The edge of a part with a number beside it can look the same, so such a size always asks: "Its line has no arrows at its ends."
- **Specks are taken out first** when many of them stand all over the sheet. What stands at the foot of a letter stays, because it can be a decimal point. On such a sheet every point asks.
- **A picture that is still too full is refused with what to do:** scan it again from a clean sheet, or cut out the views of one part with their sizes.
- **A large picture is made only so much smaller that it has 12.5 million pixels.** Before, it was halved: an A3 sheet at 300 dpi was read at 150, now at 254.

## What was counted

29 made-up sheets: the 20 of `tests/drawings` and nine that have the faults. Each is painted at 100, 150, 200 and 300 dpi in seven looks: clean, noise, tilted by 0.6 degrees, blurred, gray, thin lines, and black and white with specks. That is 812 pictures with 7056 sizes. Right means the kind, the value, the tolerance and the count. "Not marked" is a wrong size with no doubt but "it was read from a picture".

`cargo run --release --package pdf2sc-reader --features picture --example worn` counts it again.

| After | Right | Wrong and marked | Wrong and not marked | Missed | Pictures refused |
|---|---|---|---|---|---|
| Before | 4175 | 240 | 7 | 2881 | 4 |
| Heights of letters | 4551 | 202 | 5 | 2505 | 3 |
| Decimal points | 4564 | 198 | 3 | 2492 | 3 |
| Ink that was not read | 4564 | 201 | 0 | 2492 | 3 |
| Pieces by their number | 4564 | 201 | 0 | 2492 | 3 |
| Bars of small fractions | 4584 | 196 | 0 | 2472 | 3 |
| Ends of lines | 5428 | 206 | 0 | 1628 | 3 |
| Specks | 5664 | 212 | 0 | 1392 | 0 |
| Large sheets | 5729 | 213 | 0 | 1327 | 0 |
| Two sheets that give a part | 5728 | 213 | 0 | 1328 | 0 |

By resolution, before and after: 1263 instead of 898 at 100 dpi, 1430 instead of 1082 at 150, 1507 instead of 1106 at 200, 1528 instead of 1089 at 300. 15 sizes that were right before are not any more, and 1568 are new. More of the right ones have a doubt of their own now, 2052 instead of 1334: each at a line without arrows, and each with a point among specks.

The largest of these pictures took at most 93 MB and 1.9 seconds as a program of its own, 89 MB and 1.3 seconds before. SolidCraft gives a plugin 128 MB and 30 seconds. Inside SolidCraft it was not measured.

## What this does not say

- **The nine sheets were made for these faults**, by who wrote the repairs. The rise is large because three of them have ends of lines that were not read at all before. It says that the faults are repaired, not how well a real scan is read. That has to be counted on real scans.
- **Stronger noise is still refused as a photo.** The noise here spreads by 5 of 255 steps of gray. With 9 the reader did not find the paper.
- **Still weak:** letters that are 7 pixels high or lower (100 dpi), blurred ones, small fractions with a slash, two units at one line, and tolerances that stand apart from their number.
- **Not repaired from the list:** a round part without a diameter sign that is given as a plain length (4), parts of dates near a table that are given as sizes (6), and sizes in the box around a shaded picture or a watermark (9).
- **More doubts.** That comment says that many right numbers ask already. The repairs that keep wrong ones from being silent add to that.

## Dropped

- To take small points out as dust and ask nowhere: 95.6 became 956 with no doubt.
- To count a line without arrows as a plain size: the edge of a part looks the same.
- To allow more pixels for large sheets: the numbers of the pieces and the ink need about seven bytes for each pixel, and 128 MB would not hold them.
