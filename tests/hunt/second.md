# The second hunt for a wrong part without a mark (#301)

- Two faults give a wrong part and nothing at the part says "check this": a drawing of more than one sheet, of which only the first is read, and a flat pattern that says FOLD or ROLL, which is built as a flat plate.
- The first builds the part without what sheet 2 shows (two holes in the rear face). The second builds the blank, not the bracket.
- 64 made-up sheets were run through the importer of `main` (`af587eb`) with solidcraft-cli 0.76.0: 6 are wrong without a mark (2 faults), 5 are wrong with a mark, 34 are a question, 19 are right (16 of them with a mark).
- All else holds: turned parts with flats, keyways, cross holes, half sections, knurls, grooves, tapers and threads; hole callouts with two numbers; fractions with a level bar; a plan in first angle; ISO habits; hole patterns, hole tables and families; a gauge.
- Nothing was repaired. One build job was used. The runner of the first hunt did not read the name of the part, where `CHECK: ` is a mark too: this one does.

How to run it again, and what is left of it today: [README.md](README.md). What stands below is how it was when it was found, with the lines of
code of that day.

"Mark" means a size whose comment begins with "?? check this:", or `CHECK: ` before the name of the part. A row of the report that
only lists a text is no mark, and is said where it was there.

## 1. Only the first sheet of a drawing is read, and the part has no mark

| | |
|---|---|
| Sheets | `two-sheets-hidden`, `two-sheets-hidden-said`, `one-of-two`; beside them `two-sheets` and `two-sheets-said`, which are marked for another reason |
| The drawing | A plate of 100 x 60 x 12 with a hole of 10 through it, front view and side view with hidden lines, in mm at 1:1. The file has a second page: "PLATE, VIEW FROM THE REAR", SHEET 2 OF 2, with two holes of 8, 5 deep, in the rear face, and their places. In `-said` the title block of page 1 says SHEET 1 OF 2 too. `one-of-two` is one page alone whose title block says SHEET 1 OF 2, as when each sheet is its own file. |
| Truth | 100 x 12 x 60 mm, 70554.867 mm3: the plate, the hole of 10 and the two holes of 8 x 5. For `one-of-two` nobody knows what sheet 2 adds: any part needs a mark. |
| Result | Built 100 x 12 x 60 mm, 71057.522 mm3: the plate with the hole of 10 only. No size has a mark, and the name of the part has no `CHECK: `. |
| What the report has | For the file of two pages the summary begins with "This is page 1 of 2." and goes on: "The part is built, but nobody has checked it yet." Nothing says that the other page can change the part. The rows have "Not in the part: "SHEET 1 OF 2" and 1 other text". For `one-of-two` that row is all. |
| It holds when | page 1 has no hidden lines (`two-sheets`, `two-sheets-said`): then the plate is a guess, and its thickness is marked. That mark is about the thickness, not about the page. |

**Lines of code.**
- `plugin/importer/src/lib.rs:202`, `let (page, turn) = drawing.read_upright(0)?;`: page 1 is the drawing, whatever the file has.
- `plugin/importer/src/report.rs:79-83`: the number of pages becomes the first words of the summary and nothing else.
- `plugin/importer/src/guesses.rs:172-176`, `let is_sure = ...`: what makes the name `CHECK: ` knows guesses, texts that ask for a shape, sizes that were asked and what was assumed. It does not know of other pages, and no text SHEET 1 OF 2 reaches it.

**Smallest repair.** In `title` (`guesses.rs:170`): a file with more than one page is not sure, so the name gets `CHECK: `; and a row with
"Look here" says "Only page 1 of 2 was read: what the other pages show is not in the part." The same for one page whose title block says
SHEET n OF m with m above 1 (the reader has the text already, as a note of the title block). Tests: the three sheets, and a file of one
page that says SHEET 1 OF 1, which must stay without the mark.

## 2. A flat pattern that says FOLD or ROLL is built as a flat plate, without a mark

| | |
|---|---|
| Sheets | `fold-line`, `fold-up`, `roll-rad`; beside them `bent-with-a-hole` and `bent-thin-line`, which are marked |
| The drawing | "BRACKET, FLAT PATTERN": the blank of a bracket, 76 x 40 x 2 with a hole of 6, and its edge view with the hidden lines of the hole. A thin chain line crosses the blank on its middle, and the text at it says "FOLD LINE", "FOLD UP 90" or "ROLL TO 150 RAD". Sheet metal shops draw the blank for the laser so, and the words say what the finished part is. |
| Truth | The part is bent or rolled: a flat plate is the blank, not the part, and needs a mark. |
| Result | Built 76 x 2 x 40 mm, 6023.451 mm3, a flat plate. No size has a mark, and the name of the part has no `CHECK: `. Summary: "The part is built, but nobody has checked it yet." |
| What the report has | "Not in the part: 2 texts, such as "FOLD LINE"". It does not say that one can be about the shape. The line itself has no row. |
| It holds when | the text says BEND ("BEND UP 90° R2 ON THIS LINE", `bent-with-a-hole`, `bent-thin-line`): the same plate, the row says "1 can be about its shape", and the name is `CHECK: `. A bend line with a size to it is a question (`flat-pattern`, `flat-pattern-edge`); without a hole the plate is a guess with its thickness marked (`bent-on-the-middle`). |

**Line of code.** `reader/src/sizes/speaks.rs:22`, the pattern `CUTS`: BEND, BENDS, BENDING and BENT ask for a shape. FOLD, ROLL and FORM
do not, and neither do the words that name the sheet itself, FLAT PATTERN, DEVELOPED, DEVELOPMENT and BLANK. A degree sign or the
word RADIUS would do it (`LARGE`, line 24), but "FOLD UP 90" and "150 RAD" have neither. So `asks_for_shape` (line 36) is false,
`guesses.lacks` stays false (`plugin/importer/src/tried.rs:97`), and the name stays clean (`plugin/importer/src/guesses.rs:174`).

**Smallest repair.** In `CUTS`: `FOLD(?:S|ED|ING)?`, `ROLL(?:ED|ING)?`, `FORM(?:ED|ING)?`, `FLAT ?-?PATTERNS?`, `DEVELOP(?:ED|MENT)` and, in `LARGE`,
`RAD\b` beside RADIUS. Then the part is built as today, the row says that the text can be about its shape, and the name is `CHECK: `.
Tests: the three sheets; "FORMED IN ONE PIECE" is the trap to look at, as "THROUGH-HARD" was for THROUGH.

## Near a fault

Three results are told apart from a fault only by a mark that stands there for another reason.

- **A spacer cut from tube, drawn as a plain box** (`tube-no-bore`, `tube-no-bore-erw`): one view, 40 x 50, and only the material says "TUBE 40 OD X 3 WALL" or "ERW TUBE 40 X 3". A solid bar is built, 62832 mm3 for 17436. The name is `CHECK: ` only because the sheet has no dashed line ("Assumed: nothing is hidden"); the text of the tube is in "Not in the part" and is not seen as one about the shape. With "TUBE Ø40 X 3 WALL" (`tube-no-bore-sign`) the sign Ø makes it one. When the bore is drawn dashed, it is a question (`tube-of-stock`, `tube`).
- **A line inside a view in another width** is a row ("1 line inside of the front view: is it an edge of the part?") and no mark. On these sheets it was the leader of the hole, so the part was right. The first hunt saw the same with a window in a lighter pen.
- **The file of two pages without hidden lines** (`two-sheets`): wrong, and marked only at the thickness.

## What was tried and holds

"Question" is no part and a reason. "Marked" is a part with a mark.

| Idea | Sheets | Result |
|---|---|---|
| A flat for a set screw in profile, above or below the middle line, with and without the view of the end | `flat-top`, `flat-bottom`, `flat-top-end` | question: the part drawn again lacks a line, or a size does not fit |
| A keyway in profile, its width in a note; a keyway on the far side, dashed about the middle line | `keyway-profile`, `far-keyway` | question |
| A hole across a shaft, hidden in both views, its size at the lines or at a leader | `cross-hole`, `cross-hole-leader` | question: "a turned part with a hole off its middle" |
| A half section, the cut half below or above | `half-section-low`, `half-section-up` | question: the size of the bore has one arrow |
| Knurling drawn as crossed thin lines over a dashed bore | `knurled` | question |
| A flange in one cut view with its bolt holes in the cut | `flange-section` | question: the walls of the holes have no diameter |
| A tube in one view, the bore dashed, its size at the lines, in the material or nowhere | `tube`, `tube-of-stock`, `tube-of-stock-note`, `tube-dashed-only` | question |
| A groove; its sizes only in a detail at 5:1; a groove as the relief of a thread M30x2 | `groove`, `groove-detail`, `thread-relief` | right, marked in the name (nothing hidden is assumed); question; right, marked the same |
| A taper 1:10 with one diameter | `taper` | right, the small end measured and marked |
| Bores from both ends, views of both ends | `both-ends` | question |
| A thread in a bore, its lines drawn at 12 or at the drill | `tapped-bush-nominal`, `tapped-bush-drill` | right: the drill of the table, marked |
| Holes in the face of a flange, 8 deep or through, on a pitch circle | `flange-blind`, `flange-blind-hidden`, `flange-through` | question: the pitch circle of 60 is no round of the part |
| Drill and ream, core and bore: two numbers at one hole, in one line or two | `ream-drill-first`, `ream-drill-first-bare`, `ream-two-lines`, `ream-last`, `core-bore` | question: "a word beside a hole is not understood", or "one round has two sizes" |
| A fit behind the number; a fine thread M8x1 | `fit-class`, `m8x1` | right, marked |
| A counterbore that the note puts on the far side | `far-side-note` | question |
| Fractions with a level bar, 4 1/32 and 2 1/64 | `stacked-fractions`, `stacked-fractions-decimal-thick` | right |
| A plan in place of the side view: third angle, first angle and no word, first angle said | `third-plan`, `first-plan`, `first-plan-said` | right, each with the hole 6 from the front; the first two marked in the name |
| ISO: a comma, fits, ±0,2 | `iso-comma`, `iso-classes` | right, marked in the name; right, marked at the fits |
| A thread outside drawn by ISO, with thin lines for the root | `iso-thread` | question |
| A chain of holes written 5x20 (=100) | `pitch-chain` | question |
| Holes on a pitch circle, equally spaced; one place left out | `bolt-circle`, `bolt-circle-one-out` | question: the words beside the hole |
| A table of holes with X and Y | `hole-table` | right: every hole measured from the lines, each marked |
| A family of parts: letters for sizes; numbers and a table for the others | `family-letters`, `family-numbers` | question; right (the -1), marked |
| A flat pattern with a size to its bend line; bent on its middle; BEND in the text | `flat-pattern`, `flat-pattern-edge`, `bent-on-the-middle`, `bent-with-a-hole`, `bent-thin-line` | question; a guess, marked; marked in the name |
| A thickness written as 14 GA | `gauge` | question: 14 does not fit its line |

Not tried: castings with finish marks, quarter sections, slots, weld symbols, scans.
