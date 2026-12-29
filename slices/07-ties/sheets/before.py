"""What the reader of today does with the same true input (#314): the ties of `main`, when it is told the true texts and the true views.

    cargo build --release --package pdf2sc-importer --example steps        on the branch issue-266-steps, which has the tool
    python3 -I slices/07-ties/sheets/before.py --maker <tests/sheets of that branch> --tool <its target/release/examples/steps>

The sheets are the same as in score.py: the same parts, styles and seeds give the same bytes. The states are the same five. A depth is
left out, as tests/sheets/steps_score.py leaves it out: the reader of today keeps it as a note at its hole. A size that it does not
read, or ties to nothing, counts as asked. Uses the maker's own steps_run.py and steps_score.py; shares no code with the crate.
Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import judge  # noqa: E402

PICTURES = ("screenshot", "scan")
GIVEN = 2  # the true texts and the true views


def states(labels, got, score):
    """For each size of the labels its state, or None for a depth."""
    read = got.get("read") or {"sizes": [], "notes": []}
    names, _ = score.texts(labels, read)
    out = []
    for true, name in zip(labels["sizes"], names):
        if true["kind"] == "depth":
            out.append(None)
            continue
        size = read["sizes"][name["read"]] if name["read"] is not None else None
        if size is None or not size["points"]:
            out.append("asked")
            continue
        marked = bool(size["doubts"]) or size["fits"] is False
        if score.is_tied(true, size, labels["views"][true["view"]]["box"]):
            out.append("right, marked" if marked else "right")
        else:
            out.append("wrong, marked" if marked else "WRONG")
    return out


def main():
    ask = argparse.ArgumentParser(description="The ties of the reader of today, told the true texts and views.")
    ask.add_argument("--maker", required=True, help="tests/sheets of the branch issue-266-steps")
    ask.add_argument("--tool", required=True, help="target/release/examples/steps of that branch")
    ask.add_argument("--seeds", type=int, default=3)
    ask.add_argument("--out", default=str(ROOT / "target/ties"))
    said = ask.parse_args()
    sys.path.insert(0, str(pathlib.Path(said.maker).resolve()))
    import make  # noqa: PLC0415
    import steps_run  # noqa: PLC0415
    import steps_score  # noqa: PLC0415
    out = pathlib.Path(said.out).resolve() / "before"
    jobs = [(f"{part}-{style}-{seed}", part, style, seed, None, None) for style in make.STYLES if style not in PICTURES for part in make.PARTS for seed in range(said.seeds)]
    made = [m for m in steps_run.sheets(out, jobs, 4) if m["sheet"].endswith(".pdf")]
    answers = steps_run.asked(said.tool, [{"sheet": m["sheet"], "labels": m["labels"], "given": GIVEN, "design": None} for m in made], 4)
    by_style, per_sheet = collections.defaultdict(collections.Counter), {}
    for m, got in zip(made, answers):
        labels = json.loads(pathlib.Path(m["labels"]).read_text(encoding="utf-8"))
        per_sheet[m["name"]] = states(labels, got, steps_score)
        by_style[m["style"]].update(s for s in per_sheet[m["name"]] if s)
    rows = [("style", *judge.STATES, "of")]
    total = collections.Counter()
    for style, count in by_style.items():
        rows.append((style, *(count[s] for s in judge.STATES), sum(count.values())))
        total.update(count)
    rows.append(("all", *(total[s] for s in judge.STATES), sum(total.values())))
    print(judge.table(rows))
    print(f"\n{len(made)} sheets, each told its true texts and views; depths are left out")
    (out.parent / "before.json").write_text(json.dumps(per_sheet), encoding="utf-8")


if __name__ == "__main__":
    main()
