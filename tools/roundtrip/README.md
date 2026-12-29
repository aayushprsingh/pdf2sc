# The round trip

STEP file → drawing (PDF) → reader → part → compared with the STEP file (#8). What came out: [docs/results.md](../../docs/results.md), the earlier rounds in [docs/results-details.md](../../docs/results-details.md), and the first trial with 100 parts in [docs/round-trip.md](../../docs/round-trip.md).

It needs Python 3 (no packages), Node, solidcraft-cli, git, and pdf.js as an ordinary npm package outside of the repository, in the release that [web/vendor.py](../../web/vendor.py) names. SolidCraft itself is never started.

```sh
npm install --ignore-scripts --prefix target/reader pdfjs-dist@6.5.438
python3 tools/roundtrip/library.py fetch target/library      # the FreeCAD library at one commit, 4.2 GB with git's own copy
python3 tools/roundtrip/sort.py target/library --out target/sorted
python3 tools/roundtrip/roundtrip.py --sorted target/sorted --root target/library --part work --out target/run \
  --reader web/page --pdfjs target/reader/node_modules/pdfjs-dist/legacy/build/pdf.min.mjs
```

`--part aside` does the same with the parts that are set aside, and prints only totals. Both programs work with five at once (`--workers`), write each finished part into a journal and go on there when they are started again. A part gets one minute for each step, so a slow or busy computer can leave out a few more. A run over all parts of the library takes about an hour.

Other sources: `roundtrip.py <STEP files or folders>` takes any file, and `own_parts.py <folder>` makes 21 made-up parts, each in two sizes. Results, also those of `sort.py` and `--sorted`, are refused inside of the repository, except below `target/`. **Never commit those of private parts:** the journals name the files. The program that chose the private parts and made their tables is not here.

A journal knows by which programs, reader and SolidCraft it was made. After a change of any of them it is refused: take a new `--out`, or for another reader or builder on the same sheets a new `--as NAME`.

Tests: `test_roundtrip.py`, `test_whole.py`, `test_smooth.py`, `test_same.py`, `test_another.py`, `test_evidence.py`, `test_small_views.py`, `test_example.py`: the example of the web page, from the first press to the measured part, and `test_precision.py`: from the text on a made-up sheet to the measured part and its tolerances. `test_follows.py` and `test_parts.py` give made-up files of the page to the plugin, and compare volume and box with school arithmetic.

## The way of a part

| Step | File | What it does |
|---|---|---|
| sort | `sort.py`, `family.py` | simple or not, with the reason; the family of each part; which parts are set aside |
| look | `shape.py` | one closed body of flat faces, cylinders and cones; how it lies on the sheet; the lines of each view |
| find | `needs.py` | the places along x, y and z and the radii that need a size |
| plan | `plan.py` | which size goes into which view, each once |
| draw | `sheet.py` | scale, paper, title block, rows of sizes, PDF |
| check | `fixed.py` | do the texts on the sheet alone fix the part? If not, it is left out |
| read | `read.mjs` | the page's own reader on the PDF, and the lines by their kind: width, and whole, dashed or a chain |
| score | `score.py` | sizes read against sizes set |
| build | `linework.py`, `places.py`, `corners.py`, `windows.py`, `left_over.py`, `closed.py`, `rebuild.py`, `explain.py` | plates, stepped blocks with holes and windows, and turned parts from the reading, or "not built" with the reason |
| look again | `looks.py` | draws the built part in the views of the sheet: a line that is left over or missing, or a size that is not there, ends with "not built" and is named |
| compare | `bodies.py` | volume, box, the place of each hole, and both bodies laid on each other |
| count | `tables.py` | for parts and for families, and the causes of what went wrong |

If the part is not the same, it is built once more from the sizes as they were set. What fails then too is the builder's fault, not the reader's.

`random_parts.py <folder> 2000` makes parts by chance, as many as wanted, each from its number alone: with equal and nearly equal sizes, symmetric and not quite, with thin walls and with holes that end in other holes. `aligned_parts.py <folder> 600` makes blocks whose steps, windows, pockets and holes all lie on one coarse grid, so that their lines fall on each other. Both are for finding another part that comes out without a word. `small_parts.py <folder>` makes 40 bars whose end view is small on the sheet, down to 1 mm on the part.

"Not compared" means that SolidCraft could not measure what only one of the two bodies has. Such a part is neither the same nor another one, and stands in a column of its own.

## The same way with the plugin

`pagefile.mjs` writes for each sheet the file that the page saves when a person has confirmed all that fits. `by_plugin.py` lets the [plugin](../../docs/plugin.md) build from it, compares the part with its STEP file as `bodies.py` does, and changes one size to see whether the part follows. `test_drawings.py` does it with the 14 [test drawings](../../tests/README.md). `test_models.py` goes the whole way with the [models of other people](../../tests/README.md#models-that-are-not-ours): each has its outcome of today and an issue in the test, and any other outcome makes it fail.

```sh
node tools/roundtrip/pagefile.mjs target/web-page <pdf.min.mjs> target/files target/run/*.pdf
python3 tools/roundtrip/by_plugin.py <package folder> target/run target/files --out target/by-plugin.jsonl
```

## Rules of the builder

The plugin has the same rules, written again in Rust (`plugin/src/build`). A rule that changes here changes there.

- What was built has to look like the drawing in every view: each line at its place and in its length, seen on seen and hidden on hidden. A middle line counts only along its own round. A turned part with a bore is looked at as the section that its sheet shows.
- Each size that was read has to be there on the built part, and a count has to fit the rounds of the view.
- Two outlines that are no plain boxes need a view of the third direction.
- A side that no view shows is "not built", unless a line of the drawing would be another one for a slanted or round side: a step, or walls of a hole or a window that reach both faces.
- A small group of lines that lines up with a view is a view. A small closed shape that lines up with none is "not built", and so is one in other kinds of lines that lines up with a view, whatever edges are inside of it, and a dashed or a middle line that goes on beyond its view without a reason.
- A window goes through only when lines of its own say so. When they could belong to something else, it is "not built".
- Every size comes from a number that was read. The scale of the paper is never used for a size.
- Nothing is left away in silence. The plugin also names a closed shape in other kinds of lines that lines up with no view, and lines beside the views that close nothing. A line, a dashed line, a round, a diameter, a length or a depth that it cannot explain ends with "not built". [Which, and why](../../docs/decisions/78-nothing-left-out.md).
- It takes the projection from the sheet, and builds nothing if the sheet does not name it.

## Free drawings with their models

Twelve drawings that nobody made for this test, each with a 3D model of the same part, from four sources that let everybody copy them (#115). [free-sheets.json](free-sheets.json) has the source, the licence with the words that say so, the sums, and the volume and the box of the model.

```sh
sh plugin/importer/package.sh target/pdf2sc-open
python3 tools/roundtrip/free_sheets.py target/pdf2sc-open target/free-sheets
```

It fetches the files once, checks them by their sums, measures each model, opens each drawing as SolidCraft does, without an answer, and prints for each: right, refused with the reason, wrong with sizes to check, or wrong without a mark. Only the last one ends with an error. Right means the volume within 0.1 %, the box within 0.05 mm, and the same holes: each as wide, as deep, at the same place and from the same side within 0.05 mm, with its counterbore or countersink, in one of the 24 ways in which the box can lie.

**What it does not see:** a difference of less than 0.1 % of the volume in what SolidCraft does not count as a round hole: a slot, a window, a pocket, a tapered hole, a rounded edge, or one of these at another place, also when the volume is the same; so also a mirrored part whose holes lie the same way in the mirror. "Wrong with sizes to check" says only that some size is marked, not that the marked one is the wrong one.

**On 2026-12-29: 0 of 12 come out right, 12 are refused, none is wrong.** Five have their numbers drawn as lines, and some do not give each size: a strip whose holes have no place, a sheet that begins with a page of pictures. So 12 of 12 is not the goal. [Why these, and which ones were not taken](../../docs/decisions/115-free-sheets.md).

## Limits

- `drawing.check` of solidcraft-cli runs on each sheet, and its findings are kept in the journal. For a STEP file it cannot say which feature has no size, because there are no features; `fixed.py` does that.
- The title block gives a weight for 2.7 g/cm³. That is only there so that the cell is filled as on a real drawing.
- Scales, papers and the distances of the rows are choices of ours, not taken from a standard.
