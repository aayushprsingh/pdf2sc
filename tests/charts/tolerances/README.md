# Tolerances: sheets for one skill

Skill 4 of [#301](https://github.com/mkinney/pdf2sc/issues/301): does the importer read a tolerance rightly, and does it ask when it does not? 34 sheets, one family of tolerances on each, 318 sizes. Each sheet can be drawn in 8 looks (letters, arrows, signs as text or as strokes).

```sh
python3 tests/charts/tolerances/run.py                # each sheet in its first look
python3 tests/charts/tolerances/run.py --all          # in 8 looks
python3 tests/charts/tolerances/run.py j1/J --show    # one size: what is on the sheet, what the reader says
python3 -I tests/charts/tolerances/draw.py            # only draw them, as PDF, into target/charts
python3 tests/charts/tolerances/test_score.py         # tests of the judge, without cargo
```

It needs Python and cargo, no packages. The PDFs are made each time and never committed.

## What the score says

| word | meaning |
|---|---|
| right | value, both limits, unit, count and the place that the tolerance comes from are right, and nothing asks |
| marked | the same, and the size asks for a look |
| asked | not right, but the size or the general note asks |
| missed | no size came out; the text is at most listed as a note |
| taken for another | a number was taken for another size or for its tolerance, and nothing asks |
| wrong, no mark | another value, other limits or none, and nothing asks: the worst |

The last two are listed one by one under the table.

## known.json

What is not right today, each with its reason. The run is red when a size gets worse, and also when it gets better: then its row goes, in the pull request that repairs it. `boxes` has the first look, `looks` only what differs in another one. After a repair, `run.py --all --write-known` writes the file anew and keeps the reasons; a new row has none until a person writes it, and stays red until then.

## Files

| file | what it does |
|---|---|
| `beside.py`, `around.py` | the sheets: tolerances at the size, and those of notes, words, threads, units and traps |
| `truths.py` | what a size knows: value, limits, unit, where the tolerance comes from |
| `shapes.py`, `words.py`, `draw.py` | the parts, the blocks of words, the whole sheet; paper, letters and title block are those of `tests/sheets` |
| `probe/` | a small Rust program: the importer's reader and the plugin's rules for limits, answers as JSON |
| `score.py`, `run.py` | the judge, which shares no code with the reader, and the runner |

## Sources

- The sheets are our own, drawn by the scripts; none is traced from a drawing.
- ISO 2768-m: ISO 2768-1:1989, table 1, as in [decision 56](../../../docs/decisions/56-general-tolerance.md).
- One limit alone: 0 for the other one, [decision 141](../../../docs/decisions/141-one-sided-tolerances.md).
- Ø20 H7 is +0.021 / 0, as in `web/tests/kept.mjs`. The drawing itself says it where the judge asks for it.
- **No source at hand:** the limits of other fits (ISO 286), of DIN 7168 and of the classes of threads. There the sheet knows only the name, and a reader is right when it names it.

## For the CI

Nothing runs by itself yet. The two steps, for the owner to place:

```yaml
- run: python3 tests/charts/tolerances/test_score.py && python3 tests/charts/tolerances/run.py   # with each pull request
- run: python3 tests/charts/tolerances/run.py --all                                              # once a day
```
