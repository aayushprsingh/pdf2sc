# Slice 10b: depth

**Its question:** how deep is each hole, step and slot? ([#318](https://github.com/mkinney/pdf2sc/issues/318), [decision](../../docs/decisions/317-features-slice.md))

It gets the `Sheet` and the `Features` of [slice 10](../10-features/README.md) and hands on `Depths`: for each feature a claim of `Reach`, which is `sheet::Depth` (how deep, and which witness said so) with where the feature begins and ends along its axis. Nobody uses the crate yet.

Depth has two witnesses, and they are kept apart: the words at the feature, and what another view shows of it.

| The words | A view | Then |
|---|---|---|
| say it | shows the same | taken |
| say it | is silent | taken |
| are silent | shows it with a number at its end | taken |
| are silent | shows it by lines only | taken from the drawing, marked |
| say it | shows something else | open: a question |
| are silent | is silent | through, marked (rule 28 of `docs/standards/RULES.md` on branch `issue-301-rules`) |

A counterbore or a spotface without a depth, a countersink without an angle and a hole that ends in the part with no number are open. A depth is no surer than what it was reckoned from: it takes over the doubts of its feature, of its mouths, and of the steps and rings that took material away on its line.

## How it is tried

```
cargo test                                     # the witnesses, each case of the table above
cargo build --release --example depth          # then, from the root of the repository:
python3 -I slices/10b-depth/sheets/score.py            # each made-up part in each style, with the true input
python3 -I slices/10b-depth/sheets/score.py --damage   # the same with one size wrong, one gone, one view too many
```

The score ends with 1 when a sheet is wrong without a mark, when a doubt of the input is in neither answer, or when a sheet comes out otherwise than `sheets/known.json` says. `--sheets` names the folder of another `make.py`, say that of a branch with more parts and styles.

A part that is still right after a damage needs no mark: the damage did not reach it (a size of the body, which slice 9 has said already).
