"""The score of the outline slice alone (#301, slice 9): what kind of part is it, and how large outside? The importer gets the true
texts, views and ties of each made-up sheet, and its outer body (plugin/src/build/body.rs) is compared with the box of the truth.

python3 -I tests/outline/score.py [--seeds 3] [--given 3] [--out target/outline] [--tool target/release/examples/steps]

It needs the sheets and the step-by-step importer of the branch issue-266-steps (tests/sheets/steps_run.py, and `"body"` in what
plugin/importer/examples/steps prints: tests/outline/README.md says how). It shares no code with what it judges. No SolidCraft.
Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import sys

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tests/sheets"))
from make import PARTS, STYLES  # noqa: E402
from steps_run import asked, sheets  # noqa: E402

NO_TRUTH = ("table", "assembly")  # the truth of these has no box: there is no one right part
PICTURES = ("screenshot", "scan")  # the importer does not open these
NEAR = 0.01  # mm: two lengths that are one
STATES = ("right", "marked", "asked", "wrong, marked", "wrong", "sure without a truth", "no views")
WORKERS = 5


def state(body, truth):
    """What the body of one sheet is worth. `body`: what the importer says, None when it found no views."""
    if body is None or "refused" in body:
        return "no views"
    if body["state"] == "asked" or body["mm"] is None:
        return "asked"
    if "box_mm" not in truth:
        return "sure without a truth" if body["state"] == "sure" else "asked"
    same = all(abs(a - b) < NEAR for a, b in zip(sorted(body["mm"]), sorted(truth["box_mm"])))
    if body["state"] == "sure":
        return "right" if same else "wrong"
    return "marked" if same else "wrong, marked"


def table(rows):
    wide = [max(len(str(r[i])) for r in rows) for i in range(len(rows[0]))]
    return "\n".join("  ".join(str(c).ljust(w) for c, w in zip(r, wide)).rstrip() for r in rows)


def main():
    ask = argparse.ArgumentParser(description="The outer body of each made-up sheet against its truth.")
    ask.add_argument("--seeds", type=int, default=3)
    ask.add_argument("--given", type=int, default=3, help="0 nothing, 1 the true texts, 2 the views too, 3 the ties too")
    ask.add_argument("--out", default=str(ROOT / "target/outline"))
    ask.add_argument("--tool", default=str(ROOT / "target/release/examples/steps"))
    said = ask.parse_args()
    out = pathlib.Path(said.out).resolve()
    jobs = [(f"{part}-{style}-{seed}", part, style, seed, None, None)
            for style in STYLES if style not in PICTURES for part in PARTS for seed in range(said.seeds)]
    made = sheets(out / "sheets", jobs, WORKERS)
    got = asked(said.tool, [{"sheet": m["sheet"], "labels": m["labels"], "given": said.given, "design": None} for m in made], WORKERS)
    rows = []
    for m, g in zip(made, got):
        truth = json.loads(pathlib.Path(m["sheet"]).with_suffix(".truth.json").read_text(encoding="utf-8"))
        body = g.get("body")
        part = "part" in g
        # What the builder makes today, to see how often the body would speak against it.
        built = sorted(b - a for a, b in zip(*g["part"]["box"])) if part else None
        rows.append({**{k: m[k] for k in ("name", "part", "style", "seed")}, "state": state(body, truth), "body": body,
                     "builds": part, "built": built, "truth": truth.get("box_mm"), "why": g.get("no_part", {}).get("rule", g.get("refused", ""))})
    (out / f"given-{said.given}.json").write_text(json.dumps(rows), encoding="utf-8")
    count = collections.Counter(r["state"] for r in rows)
    print(f"the outer body of {len(rows)} sheets, told {('nothing', 'texts', 'views', 'ties')[said.given]}:")
    print(table([(s, count[s]) for s in STATES]))
    # Where the builder gives no part today, and the outer size is known all the same.
    alone = collections.Counter(r["state"] for r in rows if not r["builds"])
    print(f"\nof {sum(alone.values())} sheets without a part:", ", ".join(f"{s} {alone[s]}" for s in STATES if alone[s]))
    # The body as a second witness of the part that the builder makes: where both are there, do their boxes agree?
    both = [r for r in rows if r["built"] and r["body"] and r["body"].get("mm")]
    differ = [r for r in both if any(abs(a - b) > NEAR for a, b in zip(sorted(r["body"]["mm"]), r["built"]))]
    print(f"\nthe part of the builder and the body: {len(both)} sheets have both, {len(differ)} differ")
    for r in differ:
        print(f"  {r['name']}: built {r['built']}, body {sorted(r['body']['mm'])} ({r['body']['state']}), truth {r['truth']}")
    by_style = collections.defaultdict(collections.Counter)
    for r in rows:
        by_style[r["style"]][r["state"]] += 1
    print()
    print(table([("style", *STATES), *((style, *(c[s] for s in STATES)) for style, c in by_style.items())]))
    for r in rows:
        if r["state"] in ("wrong", "wrong, marked", "sure without a truth"):
            says = "; ".join(r["body"]["says"])
            print(f"\n{r['state']}: {r['name']}: {r['body']['kind']} {r['body']['mm']} {says}")
    sys.exit(1 if count["wrong"] else 0)


if __name__ == "__main__":
    main()
