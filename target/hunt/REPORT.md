# The hunt for a wrong part without a mark (#301)

**The three faults are repaired:** [docs/decisions/301-three-silent.md](../../docs/decisions/301-three-silent.md). No sheet is wrong without a mark now, [known.json](known.json) is empty, and [result.txt](result.txt) is the run after the repair, in short, as a file here has at most 400 lines. All below is the report from before it, with the lines of code of `af587eb`.

- Three faults give a wrong part and no size says "check this": a note that has the word of the other unit in it, an inch form with the stamp METRIC, and a size that a revision crossed out.
- The first two build the part 25.4 times too small or too large. The third builds the old length (80 for 85).
- 74 made-up sheets were run through the importer of `main` (`af587eb`) with solidcraft-cli 0.76.0: 12 are wrong without a mark (3 faults), 6 are wrong with a mark, 28 are a question, 28 are right (17 of them with a mark). [result.txt](result.txt) has each report.
- All else that was tried holds: mirrored views, depths, counts, threads, sections, two parts, half views, stock, reference sizes.
- Nothing was repaired. The repairs are small and are named below; one of them (ask the scale also when a word names the unit) ends two of the three faults. One build job was used.

How to run it again: `python3 -I target/hunt/hunt.py <package folder> <empty folder> <solidcraft-cli> [case or @1 to @5]`.
Each sheet is `<case>.pdf` beside this file, with the part that it means in `<case>.truth.json`. The run is red for a wrong part
without a mark, unless [known.json](known.json) has it with its reason. All parts are made up; none is a real part.

"Mark" means what `tests/sheets/judge.py` means: a size whose comment begins with "?? check this:". A row of the report that
only lists a text or counts lines is no mark, and is said where it was there.

## 1. A note with the word of the other unit turns the whole sheet into that unit

| | |
|---|---|
| Sheets | `inch-plating-mm`, `inch-film-mm`, `mm-torque`, `mm-pipe`; beside them `inch-plain` and `mm-microinches`, which hold |
| The drawing | A plate of 4.500 x 2.500 x .250 inch with a hole of .500, at 1:1. No word names the unit, as on most older sheets in inches. Note 2 says "PLATING THICKNESS 0.005 MILLIMETERS MINIMUM." (or "FILM THICKNESS IN MM: 0.02 TO 0.05."). The other way round: the angle bar in mm, no unit named, with the note "TIGHTEN SCREWS TO 25 POUND-INCHES." (or "PIPE SIZES IN INCHES."). |
| Truth | The plate: 114.3 x 6.35 x 63.5 mm, 45284 mm3. The bar: 80 x 20 x 40 mm, 22000 mm3. |
| Result | The plate: 4.5 x 0.25 x 2.5 mm, 2.763 mm3, `drawing_unit=mm`. The bar: 2032 x 508 x 1016 mm, `drawing_unit=inches`. No size has a mark. Summary: "The part is built, but nobody has checked it yet." |
| What the report has | The note among "Not in the part". No row about the unit. |
| It holds when | the note is not there (`inch-plain`): the same plate is built in inches, each size is marked, and the report says "the scale 1:1 fits the lengths of the lines only in inches". So the note takes the right unit away, and the marks with it. It also holds for "FOR SCREWS OF 6 MM." and "125 MICROINCHES". |

**Lines of code.** `reader/src/sizes/unit.rs`:
- `:121` and `:122`, `has(&texts, &["MILLIMETERS", "MILLIMETRES"])` and `has(&texts, &["INCHES"])`: the long word names the unit of the sheet wherever it stands, also behind a number (0.005 MILLIMETERS) or as the end of another unit (POUND-INCHES).
- `:87`, `let all = ["ALL ", "IN "]`: IN before MM or INCHES is enough, whatever is given in that unit (a film, a pipe).
- Then `plugin/importer/src/unit.rs:216` takes the named unit and never asks the scale (fault 2).

**Smallest repair.** In `units_of` (`unit.rs:119-125`): the long words go through `says` as MM and INCH do, so they need DIMENSIONS, UNITS or the like before them. A unit word right behind a number or behind a hyphen names nothing: it is a quantity. `IN <unit>` counts only when no other noun than those of `NAMES` stands before it in its sentence. The second repair of fault 2 catches all four sheets too. The tests are the four sheets; and `inch-plain` with each of the notes must give the same part and the same marks as without it.

## 2. An inch form with the stamp METRIC gives a part that is 25.4 times too large

| | |
|---|---|
| Sheets | `metric-stamp`, `metric-note`, `inch-form` |
| The drawing | The angle bar in mm at 1:1, on a title block that says "UNLESS NOTED: DIMENSIONS ARE IN INCHES", with METRIC in a box (`metric-stamp`) or as a note (`metric-note`). Many shops draw metric parts on their inch form and stamp it so. `inch-form` has no such word: only the scale 1:1 and the lengths of the lines say that 80 can not be inches. |
| Truth | 80 x 20 x 40 mm, 22000 mm3. |
| Result | Built 2032 x 508 x 1016 mm (80 x 20 x 40 in), 360515408 mm3. `drawing_unit=inches`, and no size has a mark. |
| What the report has | "Not in the part: 3 texts, such as METRIC". No row about the unit. |
| It holds when | the sheet names no unit (`metric-only`: built in mm, each size marked, and the report says "the scale 1:1 fits the lengths of the lines only in mm"), and when it names cm (`centimetres`, `cm-short`, `cm-note`: no part). So the witness of the scale exists. It is not asked when a word names the unit. |

**Lines of code.**
- `reader/src/sizes/unit.rs:119-125`, `units_of`: the words for mm are MM, MILLIMETERS and MILLIMETRES. METRIC is none of them, so the sheet names inches only.
- `plugin/importer/src/unit.rs:216-228`, `taken`: `if let Some(unit) = sizes.unit { return Ok(Taken { .. doubt: None .. }) }`. A named unit returns before `page.unit_signs(sizes)` in line 232 is asked, so the scale and the lines are never compared with it.

**Smallest repair.** Two lines of defence:
1. `units_of`: METRIC as a text of its own (not in "ISO METRIC THREAD") counts as naming mm. With INCHES on the same sheet that is "it names more than one unit" (`plugin/importer/src/unit.rs:230`), which is a question already. Repairs `metric-stamp` and `metric-note`.
2. `taken`: also with a named unit, ask `page.unit_signs(sizes)`. When the scale of the title block fits the lines only in the other unit, the unit gets a doubt and `drawing_unit` its mark, as on a sheet without a unit; or there is no part. Repairs all three sheets, the four of fault 1, and the same slips the other way round.

## 3. A size that is crossed out is built as if nothing had happened

| | |
|---|---|
| Sheets | `struck-only`, `struck-x`, `struck-note`, `struck-row`, `revised-in-the-block` |
| The drawing | The angle bar of `plugin/importer/ci/sheets.py`. A revision crossed out its length 80, with one line through the digits or with two strokes. The lines of the view were not drawn again, as is usual. In `struck-note` the note "3. REV B: LENGTH 85 WAS 80." says the new length, in `struck-row` the row REV B of the title block does. |
| Truth | 85 x 20 x 40 mm, 23000 mm3. For `struck-only` and `struck-x` nobody knows the length: any part needs a mark at it. |
| Result | Built 80 x 20 x 40 mm, 22000 mm3. Summary: "The part is built, but nobody has checked it yet." `total_width=80 mm` has no mark. |
| What the report has | "1 line beside the views: is it an edge of the part?" (the stroke, counted as a stray line; the same row stands on right parts), and "Not in the part: LENGTH 85 WAS 80" among the notes. Neither names the size 80. |
| It holds when | the new number stands right beside the old one (`revised`): then 80 is built and marked "does 85 belong to it?". |

**Line of code.** `reader/src/sizes/read.rs:257`, `let mut items = take(&runs, &sheet.others, unit);`. Each text becomes a size
from its letters alone. Nothing compares the box of a text with the strokes of the page, so a line through a number is only a
line "beside the views" later (`plugin/src/build/beside.rs:69`).

**Smallest repair.** Right after `take`, where the doubt "among many lines, as in a table" is given (`read.rs:258-261`): a size
gets a new doubt when a straight stroke that is no line of a size crosses the middle band of its box over most of its width, or
two strokes cross in it. The doubt says "a line is drawn through this number: is it crossed out?". The part is then built and
marked, as with every other doubt. Its tests are `struck-only` and `struck-x`, and a number with a dimension line right under
it, which must stay without the doubt.

## What was tried and holds

"Question" is no part and a reason. "Marked" is a part with "?? check this:" at a size.

| Idea | Sheets | Result |
|---|---|---|
| First angle drawn, nothing said; side view at the left without hidden lines | `wall-hole-first`, `wall-hole-third` | first: right, and "Assumed: first-angle projection, by their edges"; third: question |
| The title block names the other projection than the views are drawn in | `first-drawn-third-said`, `third-drawn-first-said` | **the mirror image, marked** "one line does not fit" (the run calls it "marked": it compares the box, and the mirror was seen by hand at the place of the hole); question |
| Two parts on a sheet, one below the other, or four views in one row | `two-parts`, `two-in-line` | item 1 alone as a flat plate, marked, the other views named; question |
| A hole through plate and boss; a bore from the far side into a boss; a counterbore from the far side | `boss-bored`, `far-bore`, `back-counterbore` | right, marked; right; question |
| A depth from the wrong face: a hole in the low step, in a face that stands back, with and without hidden lines | `low-hole`, `low-hole-bare`, `step-in-depth`, `step-in-depth-bare` | right from the right face; without hidden lines a question |
| A hole through one wall of a channel | `channel` | question: "through how many walls" |
| A count that covers other holes; equal circles with two sizes | `six-holes`, `near-equal`, `holes-and-threads`, `diagonal-holes` | question; right; right, marked at the drill; right |
| A thread as a hole, also across the units | `pin-thread`, `inch-metric-thread`, `mm-inch-thread`, `thread-x` | right: the drill of the table, marked |
| A countersink in words | `countersink` | question |
| A square shank on a round pin, by SQ or by crossed thin lines alone | `square-end`, `square-plain` | **wrong (round), marked.** The mark is "Ø16 measured from the lines"; the crossed lines are only counted as "2 lines inside of the front view". Nothing says that it may be flat |
| A window drawn in a lighter pen than the outline | `thin-pocket` | **wrong (no window), marked** as a guess: one flat plate |
| Symmetric part drawn half | `half` | question |
| A break in a long pin | `broken` | question |
| A section in place of the side view | `section` | question |
| The stock drawn around the part with its sizes | `stock` | question |
| A reference size that disagrees with the chain | `reference` | right (80), and "85 mm for reference only". That the two disagree by 5 is not said |
| One size for two places | `typical` | right, marked |
| A new number beside the crossed one | `revised` | **wrong (80), marked** "does 85 belong to it?" |
| A size that is not to scale, underlined or not | `underlined`, `overridden` | question |
| Two limits above each other, or in one line | `limits`, `inline-limits` | **80.2 for 79.8 to 80.2, marked**; question |
| Inches in brackets behind mm | `dual` | right |
| Feet and inches; fractions with a hyphen; a comma for thousands | `feet`, `hyphen`, `thousands` | question; right; right, marked |
| Sizes from one corner without arrows | `ordinate` | question |
| Ways to write a hole | `count-holes`, `dia-word`, `drill-word`, `number-drill`, `letter-drill`, `depth-x`, `depth-dash`, `depth-mm` | right or question; the F drill is measured and marked |
| `2-Ø6` for two holes | `count-hyphen` | question. The reader takes it as Ø2: only the count of the circles stopped it |
| The unit | `metric-only`, `inch-plain`, `inch-screw-mm`, `mm-microinches`, `centimetres`, `cm-short`, `cm-note` | marked at each size; no part for cm |
| A bore or a hole in the end of a turned part, given only by a leader | `bush-leader`, `drilled-pin` | question |
| The base sheets | `bar`, `pin-one-view` | right |

Three things in this table are near a fault and are told apart from the three above only by a mark that stands there for another
reason: the square shank, the window in a lighter pen, and `2-Ø6`.

Not tried: detail views in another scale, tables of sizes, weld symbols, scans.
