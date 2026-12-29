# What a text on a drawing means

A table of texts, each with what it must mean ([#301](https://github.com/mkinney/pdf2sc/issues/301)). No drawing, font or PDF is needed. Run it: `cargo test -p pdf2sc-reader --test meaning -- --nocapture`.

## Add a row

1. Open the file in `rows/` that fits: `sizes`, `holes`, `threads`, `tolerances`, `counts`, `general` (the whole sheet), `units`, `slips` (letters that a scan mixes up) or `none` (no size).
2. Write one line: `text | unit | what | means | answer | why`, for example `Ø.250 THRU | inch | size | dia .25 through | taken | a hole through the part`.
3. **unit** of the sheet: `inch`, `mm` or `?` (not known).
4. **what**: `size thread tolerance general count angle reference basic scale unit none`.
5. **means**: `-` nothing, `?` nobody can know, else the words in the table below. Two things in one text: ` + ` between them.
6. **answer**: `taken` (a machinist reads it and does not ask), `marked` (the value is clear, but something needs a look, such as TYP), `asked` (a machinist would ask), `ignored` (no size).
7. **why**: the reason or the source. Write what is right by a standard, a handbook or shop use, before you run the test. Never what the reader says today.
8. More than one text: `.500 // below TYP`. The places are `below`, `above`, `behind` (same row) and `over`, `under` (small, one above the other, behind the first text).
9. Run the test. When your row is red and the row is right, the reader has a fault: repair it, or put the line that the test prints into a group in `known/`.
10. No text of a customer's drawing, and no name of a person.

| In "means" | Is |
|---|---|
| `len .5`, `dia .5`, `rad .5`, `ang 45` | a length, a diameter, a radius, an angle; `any 5` when the kind is not known |
| `or 1250` | the other value that it can have |
| `x4`, `through`, `deep .75`, `at 82` | how often, through the part, its depth, the angle of a countersink |
| `cbore`, `csk`, `ref`, `basic` | a counterbore, a countersink, for reference, a basic size |
| `tol .005 -.005` | upper and lower limit, as what is added to the size |
| `mm`, `inch` | the unit that the text itself names |
| `thread 1/4-20`, `chamfer .06 45` | a thread, a chamfer |
| `places3 .005 -.005`, also `decimals`, `fractions`, `angles`, `all` | a general tolerance, and for which sizes |
| `standard ISO2768-m`, `unit mm`, `scale 1:2` | what is said for the whole sheet |

## The other files

- `forms.txt`, `forms-more.txt`: forms such as `{n}X Ø{d}`. The maker puts values into them, with the same seed each time, and at most 20 rows for each form and unit. Its answers come from the values that it put in, never from the reader. How a form is written stands at the top of the file.
- `known/`: what fails today, grouped by fault, each with `why:` and `repair:`. A new fault is red. A repaired one is red too, until its text is taken off the list. `1-unmarked.txt` is the worst: wrong, and nothing says so.
- `unmarked`: wrong or incomplete without a mark. `marked`: a mark that it does not need, or wrong with a mark. `asked`: a question that it does not need, or no value. `lost`: only listed as a note.
- A number among words that the reader does not know is used only when a line of the drawing carries it, and then with a mark. The test counts it as `marked`, or as `asked` when it has no value. In a row that is `ignored` it does not count as a fault.
- The mark that no line carries the size does not count: here nothing is drawn. The mark "two times, or 2 by" at `2X .500` comes for the same reason, but it counts: it stands in `4-needless.txt`, and the check behind it stays.
- In a row that wants `asked`, each mark or question is right, also one at another value: what stands in "means" is not compared there.

## Sources

Rows without one of these names are plain shop use.

| Name | Is |
|---|---|
| wiki-abbr | [Engineering drawing abbreviations and symbols](https://en.wikipedia.org/wiki/Engineering_drawing_abbreviations_and_symbols) |
| wiki-drill | [Drill bit sizes](https://en.wikipedia.org/wiki/Drill_bit_sizes) |
| wiki-uts | [Unified Thread Standard](https://en.wikipedia.org/wiki/Unified_Thread_Standard) |
| wiki-iso-thread | [ISO metric screw thread](https://en.wikipedia.org/wiki/ISO_metric_screw_thread) |
| wiki-tol | [Engineering tolerance](https://en.wikipedia.org/wiki/Engineering_tolerance) |
| wiki-rough | [Surface roughness](https://en.wikipedia.org/wiki/Surface_roughness) |
| wiki-rockwell | [Rockwell hardness test](https://en.wikipedia.org/wiki/Rockwell_hardness_test) |
| decision 56, 141 | [general tolerance](../../docs/decisions/56-general-tolerance.md), [one-sided tolerances](../../docs/decisions/141-one-sided-tolerances.md) |
