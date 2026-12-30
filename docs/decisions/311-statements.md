# 311: What one text says by itself, and when it asks

**Status:** accepted, as recorded in [pull request #332](https://github.com/mkinney/pdf2sc/pull/332#issuecomment-8211159080). Its open point (below) stays as it is for now.

[Slice 4](https://github.com/mkinney/pdf2sc/issues/311) reads one text and says what it means. It does not choose the unit of the sheet and looks at no line. This file says what the library takes without a person's look now, and what it asks that it did not ask before. The measure is the table of 6087 texts in [tests/meaning](../../tests/meaning/README.md).

| | before | now |
|---|---|---|
| right | 4188 (69 %) | 5323 (87 %) |
| a mark that is not needed | 1254 | 366 |
| a question that is not needed | 486 | 299 |
| only listed as a note | 76 | 76 |
| wrong, and nothing says so | 83 | 23 |

The 23 are all left-hand threads (`1/4-20 UNC LH`). [#331](https://github.com/mkinney/pdf2sc/pull/331) marks them. With it and its own rows the table has 6184 texts: 5473 right (89 %), and none is wrong without a mark.

The 64 test PDFs give the same 524 sizes with the same values, 378 of them sure, before and now. Two sizes of one sheet have a new doubt.

## 1. What asks now

These texts were read as something else, or in part, and nothing said so.

| Text | Now |
|---|---|
| `12/05/2026`, `05-12-26` | a date, and no size |
| `.500 ±5`, `40 ±40`: a tolerance as large as its size, or without its point | asks |
| `(40 ±0.1)`: a tolerance on a size that is only for reference | asks |
| `11/2`: it can be 1 1/2 with a lost blank | asks |
| `(12)`, `1.0503` alone | asks: a count or a size, a steel or a size. `1045` alone is still taken as a size |
| `0.6 rad` | asks: radians or a radius |
| `M12 x 45`: no thread has this pitch | asks. What asks is a pitch larger than the coarse one, or than a quarter of the diameter where the table has none. The coarse pitches are those that the builder has (`plugin/src/build/thread_table.rs`) |
| `m6` in small letters | asks: a fit or a thread |
| a chamfer `BOTH ENDS`, or one without its angle or its length | says what is left open |
| `↧12 MIN`, and words behind an inch thread | says it |
| `ISO 2768` without its class | asks for the class |
| `6X 20° (=120°)` | six equal steps. When the sum is another one, it asks |

## 2. What is no size

A finish, a hardness, a heat treatment, a coat, a torque and a weight are kinds of their own. The report shows them as what they are ("finish Ra 3.2"). They are no size when a line of the drawing carries them, and give no mark to the size beside them. Before, 113 of these texts became a size with a mark at a line; now 3 do.

## 3. What does not ask any more

| Text | Taken as | Why it is clear |
|---|---|---|
| `.375 DRILL`, `REAM .250 THRU`, `6.6 DRILL` on a sheet in mm | a diameter | a drill, a reamer and a boring tool make round holes. **A whole number on a sheet that is not in mm still asks:** `7 DRILL` can be the number of a drill, or how many |
| `DIAMETER`, `O.D.`, `RADIUS`, `THROUGH`, `DEGREES`, `TWO HOLES`, `4 PL` | as DIA, R, THRU, °, 2 HOLES, 4 PLCS | other words for the same thing. No number changes |
| `C'BORE .500`, `CSK 82° X .500` | as `⌴`, `⌵` | the same; the angle of a countersink stands in its name |
| `Ø.250 DEEP .75`, `M6 X 12 DEEP` | a hole or a thread, and its depth | the word stands at the number of the depth |
| `.125 THK`, `2.50 LG`, `4.50 OVERALL` at a line | a length with its name | the name says what the length is. Without a line it stays a note |
| `R.5 TYP 6 PLCS`, `3XR5` | the size with its count | the count was read, and the mark said that it was not |

`2X .500` alone still asks: two times, or 2 by .500.

## Left as it is

**A tolerance, a count or REF as a text of its own, right behind its size.** `±.005` in the same row, in letters as large, at most a letter and a half behind `.500`, and no other size near: there is one way to join them, and 26 rows of the table call the mark needless. It was tried in the library and in the page. It makes 26 rows right, and one of the 524 sizes sure (`130 ±0.1` of `13-apart`).

It is **not** in this change. The page has a rule that such a size is never confirmed together with others (`web/tests/kept.mjs`, `web/tests/looks.mjs`), and [decision 141](141-one-sided-tolerances.md) proposes the same for a single limit. To drop it changes what is accepted without a person's look. [Decided](https://github.com/mkinney/pdf2sc/pull/332#issuecomment-8211159080): it keeps its mark for now.

## What was dropped

- **To drop the mark of each text near a size that is a known note.** Only the kinds of part 2 have that. Two rows of one callout, a material and an edge note beside a size still ask.
- **To take over these rules into the page's JavaScript.** The page asks more than the library, which is the safe side. [#167](https://github.com/mkinney/pdf2sc/issues/167) moves the page to the library. Only two rules went into both: the count without a blank, and TYP with a count.
