# Slice 10: features

**Its question:** which holes, steps, slots, grooves and rings does the body get, and where? ([#317](https://github.com/mkinney/pdf2sc/issues/317), [decision](../../docs/decisions/317-features-slice.md))

It gets what slices 1 to 9 hand on (`Sheet` in `src/lib.rs`: the lines of the page, the views, the readings, the spans, the ties, what is settled, the body) and hands on `Features`: each feature as a claim with its doubts, the patterns, and the rest. The rest names each line that nothing explains, each size that nothing used and each view that could not be read. It reads no file and never fails. Nobody uses the crate yet.

## How it is tried

```
cargo test                                     # here: three made-up sheets, whole and damaged; the notes at a hole
python3 sheets/test_judge.py                   # the judge, the damage, and that the keys of the tests are those of today
```

The score of slices 10 and 10b together is in [`../10b-depth/sheets/score.py`](../10b-depth/sheets/score.py).

## Folders

| | |
|---|---|
| `src/` | the slice |
| `examples/` | the slice alone on the keys of sheets, one answer a line, for the score; `key/` reads a key into the seam types |
| `tests/` | the tests in Rust; `keys/` holds the true answers of the slices before for three made-up sheets of `tests/sheets` (our own, written by `score.py --one PART tidy 0 --key`) |
| `sheets/` | the judge in Python, which shares no code with the slice: `trace.py` (the true page of a made-up sheet), `key.py` (the true answers of slices 1 to 9), `judge.py` (is what came out the part of the truth?), `damage.py` (one fault on purpose) |
| `changes/` | one file for each change |

## What the true input is

A made-up sheet is drawn by `tests/sheets/make.py`, which knows the part. While it draws, `trace.py` takes down each line and round with its pen; the end of a size line is no line of the part, and dashes that are each a line of their own are the one line that they are, because the slices before would hand it on so. `key.py` makes the labels of the sheet into views, readings, spans and ties, and the box of the truth into the body. A length of the body that no size of the sheet says is open and has a doubt, as slice 9 would say it.

## What it cannot do

See the [decision](../../docs/decisions/317-features-slice.md). In short: slanted edges, chamfers, corner rounds and pockets that are not round are not read; their lines are left over and named, and the answer is marked. A detail is not used, and says so. A view that is broken leaves the features open.
