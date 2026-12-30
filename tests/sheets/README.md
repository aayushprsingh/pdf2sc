# Made-up test sheets that are as untidy as real ones

One command makes one sheet ([#266](https://github.com/mkinney/pdf2sc/issues/266)):

```sh
python3 -I tests/sheets/make.py --list                     # the parts and the styles
python3 -I tests/sheets/make.py block marks                # block-marks-0.pdf and its two files, in target/sheets
python3 -I tests/sheets/make.py block marks --seed 7       # the same part in another look of the same style
```

It needs Python and nothing else. The same part, style and seed give the same bytes. The sheets are not kept in the repository: whoever needs one makes it.

**All of it is made up:** parts, sizes, names, numbers and layouts. Nothing is traced, copied or resized from a drawing. Do not make real parts from these sheets.

## The three files

| File | What it holds |
|---|---|
| `block-marks-7.pdf` | the sheet; a PNG in the style `screenshot` |
| `block-marks-7.truth.json` | the part: its unit, why the importer `must_ask` if it must, and in mm its volume, box (wide, deep, high as the front view stands), middle of mass and holes, from the lower left front corner. A table for three parts and an assembly have no volume: there is no one right part. A slot and a groove are not among the holes; the judge sees them by the volume and the middle of mass |
| `block-marks-7.labels.json` | what stands where on the sheet |

In the labels, places are points of 1/72 inch from the top left corner of the page, y down. A box is `[left, top, right, bottom]`. Where the sheet is a picture, `picture` has its `matrix` `[a, b, c, d, e, f]`: the place `x, y` of the labels is the dot `a x + c y + e`, `b x + d y + f`.

| In the labels | For each |
|---|---|
| `views` | its name, from where it is seen, and the box around its outline. A `detail` also has the view that it is `of`, and how many `times` larger it is |
| `sizes` | its words, value, kind (`length`, `diameter`, `radius`, `depth`), how many it counts for, its view (the number in `views`, from 0), the box and the turn of its words, the ends of its dimension line, and what it measures: two `points` or a `circle` `[x, y, radius]` of the view. `broken`: a piece of what it measures is not on the paper. `drawn`: what it measures, where another number stands. `letter`: it stands there and no number does |
| `others` | what is no view and no size, with its kind and box: the frame, the title block, notes, a logo, a stamp, a small symbol (`form` says which: `surface`, `balloon`, `revision`, `datum`), a picture of the part, a `table` with its rows, the words below a view (`caption`), the letters of a section or a detail. The symbol of the projection has no words; `means` says which it is |

## The styles

| Style | Its trouble |
|---|---|
| `tidy` | none: what the others are compared with |
| `marks` | a logo, a stamp and small symbols beside the views |
| `pictures` | a picture of the part in lines, a shaded one, or both |
| `no-unit` | no word names the unit |
| `angle` | first or third angle, and only the symbol says which, or nothing does |
| `colour` | coloured sizes, and short notes that are not level |
| `hand` | a font that looks like lettering by hand; each seed is another person |
| `no-table` | a font whose letters the PDF does not name: a person reads the sheet, and a copy of its text is nonsense. In half of the sheets the font itself still has its table |
| `lines` | letters as strokes or as filled shapes, plain or by hand, and no text; sometimes only the title block is text |
| `strokes` | each dash of a hidden line or a centre line is a line of its own |
| `section` | one view is a section with hatching, and a line with two letters says where it is cut |
| `detail` | a small place stands beside the views again, larger, and only there with its size |
| `broken` | a piece of a long view is left out, so some sizes are longer than their lines |
| `filled` | the faces of the views have a light colour |
| `count` | "4 PLCS", "4 PLACES" or "TYP" behind a size and not "4X" before it |
| `missing` | one size is not on the sheet. **No part may come from this style and the next three without a question** |
| `contradicting` | two sizes do not agree: a row does not add up to the whole, or one length has two numbers |
| `table` | two sizes are the letters A and B, and a table has their numbers for three parts |
| `assembly` | several parts put together, with numbers in circles and a list. It has three sheets of its own: `collars`, `pins`, `capped` |
| `screenshot` | a clean picture of the screen, 110 to 200 dots per inch: a PNG and no PDF |
| `scan` | a rough scan of the same sheet: a PDF that holds only a picture, turned a little, grey or black and white, with noise and dust. The same part and seed give the same sheet as `screenshot` |
| `one-pen` | the lines of the sizes are drawn with the pen of the edges: no width tells them apart |
| `large-arrows` | arrows as long as those of a large sheet that was printed small |

Not each part can have each style: a solid pin has no section, a washer is not long enough to be broken, and one hole needs no count. The table has a `–` there.

Widths of lines, arrows, letters, gaps and the title block differ from seed to seed in every style, also in `tidy`.

## What the importer makes of them

[test_styles.py](../../plugin/importer/ci/test_styles.py) opens the sheets with SolidCraft and judges what comes.

| When | What |
|---|---|
| in each pull request that changes more than text | a small set: each part once and each style once, about 23 sheets |
| once a day, [made-up-sheets.yml](../../.github/workflows/made-up-sheets.yml) | each part in each style, with a table of part by style; and the same in five looks that no day had before, where only a wrong part without a mark fails |

After a change of the reader or the builder, start the daily run for your branch too (Actions > Made-up sheets > Run workflow), or on your computer:

```sh
sh plugin/importer/package.sh target/pdf2sc-open
python3 plugin/importer/ci/test_styles.py target/pdf2sc-open target/made-up                  # all pairs, a minute or two
python3 plugin/importer/ci/test_styles.py target/pdf2sc-open target/made-up --small
python3 plugin/importer/ci/test_styles.py target/pdf2sc-open target/made-up --more 100 5     # looks 100 to 104
```

A sheet gives

- **right:** the part, as [judge.py](judge.py) compares it with the truth. It may stand another way, but not be the mirror image;
- **marked:** the right part, and a size that says "check this". A sheet that names no unit has to have that mark at the unit, else it counts as wrong: the unit was guessed in silence;
- **question:** no part, and the reason;
- **asked:** what is right for a sheet that must not give a part in silence (`must_ask` in its truth says why): no part and the reason, or the part as it was drawn with a size that says "check this". The right part without a mark is wrong here, because it was a guess. For a table and an assembly each part is wrong;
- **wrong, marked** or **wrong:** another part, with or without a size that says "check this".

What is not right today stands in [known.json](known.json) with its reason. The test is red when a sheet does worse than its row, and also when it does better: then change its row in the same pull request, or take it out when the sheet is right now. A row `*/lines` stands for each part in that style that has no row of its own, and a row `flange/*` for each other style of that part. **A wrong part without a mark is never known:** it has no row, and the test stays red until it is repaired.

A mark counts wherever it stands. The test does not know if it is at the size that is wrong, so read the line of a **wrong, marked** sheet, and of an **asked** one that gives a part.

The page reads pictures too. [made-sheets.mjs](../../web/tests/made-sheets.mjs) gives it the same screenshots and scans and counts the sizes that it reads right and wrong against the labels. It counts no parts, because the page builds none from a picture before a person has compared each size. It fails when a wrong or invented size has no mark, or when fewer sizes are right than before.

## Add a style

A new trouble of real sheets becomes a style in the pull request that repairs it. When it was seen on a private sheet, take over **the kind of trouble, in words**, and nothing else: no part, size, name, logo or layout, and nothing traced or resized.

1. Give the trouble a name and one sentence in `STYLES` of [styles.py](styles.py), and say there what it changes of `BASE`.
2. When `BASE` has no entry for it, add one **at its end**, with the value that means "as usual". The seed is taken in this order, so an entry in the middle gives every sheet another look. Then use it where it is drawn: `drawn.py` for a view and its sizes, `cuts.py` for a view of another kind, `asides.py` for what stands beside the views, `title.py` for the title block.
3. When not each part can have it, add to `NEEDS` in [make.py](make.py) what a part needs.
4. Label what is new on the sheet, and give it a row in the tables of this page.
5. Make some sheets and look at them: a person has to be able to read them, and they should look like real ones. `python3 tests/sheets/test_make.py` finds words that lie on each other.
6. Run all pairs. What is not right goes into [known.json](known.json) with what the importer says. A wrong part without a mark gets an issue with the command that makes the sheet.

A new part goes to the **end** of its list, in [more_parts.py](more_parts.py) or a file beside it, because its place there is its seed in the test. It needs its volume and box by hand in `test_make.py`, its projection in `ANGLES` of `test_styles.py`, and only the sizes that a person needs to make it.

## How it is built

| File | What it does |
|---|---|
| [parts.py](parts.py) | the parts as data: bodies that are added and cut away, and the sizes that a sheet has to show. The bodies may not share room, because the volume of the truth adds them up: `test_make.py` looks for that along many rays |
| [more_parts.py](more_parts.py), [grooves.py](grooves.py) | six more parts; a slot with round ends and a half round groove, which are round only in part |
| [unfit.py](unfit.py) | the sheets that must not give a part: what is changed in a part for them, and the assemblies |
| [solid.py](solid.py) | how a part looks from a side: which edge is seen and which is hidden follows from the bodies |
| [styles.py](styles.py) | the styles as data: `BASE` is what is usual, a style is what it changes of it. A pair is a range, a list is a choice, and the seed takes one |
| [drawn.py](drawn.py), [title.py](title.py), [paper.py](paper.py) | a view with its sizes; the frame, title block and notes; the pen and the labels |
| [cuts.py](cuts.py) | a section, a detail, a broken view |
| [raster.py](raster.py) | paints a sheet as a picture: a screenshot or a scan |
| [letters.py](letters.py), [font.py](font.py) | letters of our own as strokes of a pen, plain or by hand; the TrueType font that is made of them |
| [asides.py](asides.py) | what is no view: logos, stamps, symbols, pictures, aslant notes |
| [test_make.py](test_make.py), [test_judge.py](test_judge.py) | check the truth against arithmetic by hand, the labels against the sheet, and the judge with wrong and mirrored parts. `SEEDS=40 python3 tests/sheets/test_make.py` tries more looks than the 2 of a pull request; the daily run has 20 |

What was decided, and why: [266-made-up-sheets.md](../../docs/decisions/266-made-up-sheets.md).
