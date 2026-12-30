# The old way, the new way and both, side by side

How the join of the new slices is measured ([docs/decisions/301-join.md](../../docs/decisions/301-join.md), [#301](https://github.com/mkinney/pdf2sc/issues/301)). It needs Python and the Rust tool, and no package.

```sh
cargo build --release -p pdf2sc-importer --example join
python3 -I tests/join/score.py sheets --maker tests/sheets                      # each made-up part in each style
python3 -I tests/join/score.py sheets --maker tests/sheets --first 1 --seeds 3  # the same in three other looks
python3 -I tests/join/score.py pdfs $(git ls-files '*.pdf') --names             # the drawings of the repository
python3 -I tests/join/score.py pdfs <a folder> --private <a file outside of the repository>
```

| File | What it does |
|---|---|
| [score.py](score.py) | makes the sheets, runs the tool, judges and counts |
| [in_solidcraft.py](in_solidcraft.py) | the same three ways through `solidcraft-cli`, with the packaged importer and its limits: whether a part comes, and how long the slowest import takes |
| [../../plugin/importer/examples/join.rs](../../plugin/importer/examples/join.rs) | one line of JSON for each page: what each way gives, where the new way stopped, and where lines through the part run inside of it |

## What the tables say

**Made-up sheets** have a truth: the bodies that the maker drew. A part is *right* when lines along each edge of its box run inside of it where they run inside of the true part, however the part stands; a mirror image is another part. *Marked* is a part that says CHECK or whose unit is marked. *Asked* is no part and a reason. **A wrong part without a mark by `both` ends the run with 1.**

**Drawings without a truth** are counted: the pages that give any part, those that get the outer size from slice 9, and for each page the slice at which the new way stopped, with its reason, numbers taken out. Each part of the old way has to be the same solid in `both`.

**Drawings that are not in the repository** are counted in the same way, and only the counts are written down. `--private` writes one line for each page into a file that only its owner can read. That file, a name, a size or a picture of such a drawing never goes into the repository, an issue or a commit ([AGENTS.md](../../AGENTS.md)). A folder with the name `engines` is never opened.

The judge shares no code with the importer: it gets numbers from the tool and asks `tests/sheets/solid.py` the same question.
