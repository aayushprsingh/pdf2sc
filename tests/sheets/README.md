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
| `block-marks-7.pdf` | the sheet |
| `block-marks-7.truth.json` | the part: its unit, and in mm its volume, box (wide, deep, high as the front view stands), middle of mass and holes, from the lower left front corner |
| `block-marks-7.labels.json` | what stands where on the sheet |

In the labels, places are points of 1/72 inch from the top left corner of the page, y down. A box is `[left, top, right, bottom]`.

| In the labels | For each |
|---|---|
| `views` | its name, from where it is seen, and the box around its outline |
| `sizes` | its words, value, kind (`length`, `diameter`, `depth`), how many it counts for, its view (the number in `views`, from 0), the box and the turn of its words, the ends of its dimension line, and what it measures: two `points` or a `circle` `[x, y, radius]` of the view |
| `others` | what is no view and no size, with its kind and box: the frame, the title block, notes, a logo, a stamp, a small symbol (`form` says which: `surface`, `balloon`, `revision`, `datum`), a picture of the part |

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

Widths of lines, arrows, letters, gaps and the title block differ from seed to seed in every style, also in `tidy`.

## Sheets on which not each shape is a view

[causes.py](causes.py) makes sheets with one trouble each ([#301](https://github.com/mkinney/pdf2sc/issues/301)), with the same three files:

```sh
python3 -I tests/sheets/causes.py --list                   # the causes, and what has to come out
python3 -I tests/sheets/causes.py detail --seed 3          # detail-3.pdf and its two files, in target/sheets
```

| Cause | Its trouble | What has to come out |
|---|---|---|
| `detail` | a slot whose sizes stand only at an enlarged view of it | the part |
| `other-scale` | a view that stands there once more, twice as large | the part |
| `table` | a ruled table beside the views | the part |
| `one-width` | all lines have one width, and the arrow heads are drawn as lines | the part |
| `broken` | a turned part that is drawn broken | the part |
| `moved` | a view a few mm out of line | the part |
| `far-off` | a view far out of line | a question |
| `a-view-more` | one view of another part | a question |
| `two-parts` | two whole parts, in one scale or in two | a question |

[test_causes.py](../../plugin/importer/ci/test_causes.py) opens four of each with SolidCraft.

## What the importer makes of them

[test_styles.py](../../plugin/importer/ci/test_styles.py) opens each part in each style once with SolidCraft, in each pull request that changes more than text, and prints a table. A sheet gives

- **right:** the part, as [judge.py](judge.py) compares it with the truth. It may stand another way, but not be the mirror image;
- **marked:** the right part, and a size that says "check this". A sheet that names no unit has to have that mark at the unit, else it counts as wrong: the unit was guessed in silence;
- **question:** no part, and the reason;
- **wrong, marked** or **wrong:** another part, with or without a size that says "check this".

What is not right today stands in [known.json](known.json) with its reason. The test is red when a sheet does worse than its row, and also when it does better: then change or take out the row in the same pull request. A row `*/lines` stands for each part in that style that has no row of its own. **A wrong part without a mark is never known:** it has no row, and the test stays red until it is repaired.

A mark counts wherever it stands. The test does not know if it is at the size that is wrong, so read the line of a **wrong, marked** sheet.

## How it is built

| File | What it does |
|---|---|
| [parts.py](parts.py) | the parts as data: bodies that are added and cut away, and the sizes that a sheet has to show |
| [solid.py](solid.py) | how a part looks from a side: which edge is seen and which is hidden follows from the bodies |
| [styles.py](styles.py) | the styles as data: `BASE` is what is usual, a style is what it changes of it. A pair is a range, a list is a choice, and the seed takes one |
| [drawn.py](drawn.py), [title.py](title.py), [paper.py](paper.py) | a view with its sizes; the frame, title block and notes; the pen and the labels |
| [letters.py](letters.py), [font.py](font.py) | letters of our own as strokes of a pen, plain or by hand; the TrueType font that is made of them |
| [asides.py](asides.py) | what is no view: logos, stamps, symbols, pictures, aslant notes |
| [causes.py](causes.py), [test_causes.py](test_causes.py) | the sheets with one trouble each, and their test |
| [test_make.py](test_make.py), [test_judge.py](test_judge.py) | check the truth against arithmetic by hand, the labels against the sheet, and the judge with wrong and mirrored parts. `SEEDS=40 python3 tests/sheets/test_make.py` tries more looks than the 6 of a pull request |

What was decided, and why: [266-made-up-sheets.md](../../docs/decisions/266-made-up-sheets.md).
