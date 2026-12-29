# How slices 6 to 8 are measured alone

The crate in this folder gets the **true answer of the slices before it**: the lines and small shapes of the page, the numbers with what they say, and the views. It comes from the made-up sheets, whose maker knows all of it. So a fault that is counted here is a fault of this slice and of no other ([#314](https://github.com/mkinney/pdf2sc/issues/314), [decision](../../../docs/decisions/314-ties-slice.md)).

| File | What it does |
|---|---|
| `true_input.py` | Listens to the pen of the maker while it draws a sheet, and writes the page, the numbers and the views as the text that `examples/ties.rs` reads. |
| `judge.py` | Compares each tie with the labels of the sheet. Shares no code with the crate. |
| `damage.py` | Puts one fault into the true input: one wrong number, one missing number, one view too many. |
| `score.py` | Makes the sheets, runs the tool, prints the table. Ends with 1 when one tie is wrong without a mark. |
| `before.py` | The same count for the reader of `main`, told the true texts and views, where that can be measured. |
| `known/` | What is known to fail, one file for each sheet, as `scripts/gather.py known` reads it. |

The makers are on branches that are not merged yet (`tests/sheets` on `issue-266-steps`, `tests/charts` on `issue-301-standard-cases`), so the score is no step of the CI. With a checkout of each beside this one:

```
cargo build --release --manifest-path slices/07-ties/Cargo.toml --example ties
python3 -I slices/07-ties/sheets/score.py --maker <steps>/tests/sheets --seeds 3
python3 -I slices/07-ties/sheets/score.py --maker <steps>/tests/sheets --seeds 3 --damage wrong
python3 -I slices/07-ties/sheets/score.py --maker <steps>/tests/sheets --charts <cases>/tests/charts
```

## What the words mean

- **right**: the size is at its own dimension line or round, and the slice is sure.
- **right, marked**: at the right place, with a doubt.
- **asked**: no place is given, and a doubt says so.
- **wrong, marked**: at another place, with a doubt.
- **WRONG**: at another place and sure, or no place and no word about it. This must be 0.

A depth, a thread and the angle of a countersink are no sizes in the plane. They are right when they go with their hole. The row "without depths" leaves the depths out, because the reader of `main` gives them no line.

## The result

609 sheets (29 parts, 7 styles each, 3 seeds), 4902 sizes without the depths. The numbers of the tool at commit `9d731ed6`.

| | right | right, marked | asked | wrong, marked | WRONG | of |
|---|---|---|---|---|---|---|
| before: the reader of `main`, with the true texts and views | 4328 | 400 | 168 | 6 | 0 | 4902 |
| after: this crate | 4703 | 197 | 0 | 2 | 0 | 4902 |
| one number made wrong (× 4/3 or × 3/4) | 4102 | 771 | 0 | 29 | 0 | 4902 |
| one number taken away | 4116 | 176 | 0 | 1 | 0 | 4293 |
| one view too many | 4717 | 183 | 0 | 2 | 0 | 4902 |

- The number that was made wrong is counted as WRONG when the slice is sure of it, at whichever place: 0 of 609.
- The place of the number that was taken away is handed on as a place without a number on 609 of 609 sheets.
- The scale of each view: 1419 right, 30 asked (the detail views, which have their own scale and one number), 0 wrong. With a wrong number: 1411 right, 36 asked, 2 wrong and marked.
- The slowest sheet takes 0.06 s. The test with 150 numbers takes 0.1 s without optimisation.

The charts of dimensions (64 large sheets, 1014 sizes, each box a view of its own with one or a few sizes):

| | right | right, marked | asked | wrong, marked | WRONG | of |
|---|---|---|---|---|---|---|
| after: this crate | 775 | 68 | 159 | 12 | 0 | 1014 |
| one number made wrong | 718 | 124 | 159 | 12 | 0 | 1013 |
| one number taken away | 719 | 66 | 156 | 11 | 0 | 952 |
| one view too many | 775 | 68 | 159 | 12 | 0 | 1014 |

There is no "before" for the charts: their boxes are not views in line, and the reader of `main` was not asked.

## What is known to fail

- **A number that is lost at a place which this slice does not see is lost in silence.** On the charts the place of the number that was taken away is reported on 53 of 61 sheets. Of the other 8, four had no place with their number either (an angle, a table, a size from a zero), and four are leaders that end at no round: the slice does not get the words that are no sizes, so a leader without a number is like a leader to a note. Who connects the slice can close this with the texts of slice 3.
- 159 sizes of the charts get no place and are asked: angles, chamfers, half arrows, sizes from a zero, letters of a table, an arc length.
- 12 sizes of the charts and 2 of the sheets are at another place, with a mark. `known/` has the two sheets. Most of the 12 are rounds that are drawn with their middle only, or more than once.
- A detail view, a broken view and a view that is not to scale give right places with a mark: nothing there is as long as its number.
