"""Which number belongs to which place, scored on the made-up sheets (#301): python3 -I tests/ties/score.py <program ties> [--seeds 2]
[--list] [--least N]. The labels of tests/sheets have the true points of each size. Three answers are counted: the reader's, the
witness's alone, and both together. For each size: right; right but marked; marked wrong; WRONG WITHOUT A MARK; no place.
The judge shares no code with what it judges. Original code, no packages."""

import argparse
import collections
import concurrent.futures
import json
import math
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tests/sheets"))
sys.dont_write_bytecode = True
import make  # noqa: E402

NEAR = 1.5  # points: the tip of an arrow and the place that the label names
ANSWERS = ("reader", "witness", "both")
STATES = ("right", "right, marked", "marked wrong", "WRONG, NO MARK", "no place")


def on_round(points, x, y, r):
    return len(points) == 3 and all(abs(math.dist(p, (x, y)) - r) < NEAR for p in points)


def is_right(label, points):
    """Does the tie name the two places, or the round, that the size measures?"""
    if label["line"]:
        a, b = label["line"]
        ends = len(points) == 2 and any(math.dist(p, a) < NEAR and math.dist(q, b) < NEAR for p, q in (points, points[::-1]))
        middle = [(u + v) / 2 for u, v in zip(a, b)]
        return ends or (label["kind"] == "diameter" and on_round(points, *middle, math.dist(a, b) / 2))
    x, y, r = label["measures"]["circle"]
    if label["kind"] == "depth":  # it belongs to the hole: any round around its middle, or the tip of the leader there
        far = [math.dist(p, (x, y)) for p in points]
        return bool(far) and max(far) - min(far) < NEAR and max(far) < r + NEAR
    return on_round(points, x, y, r)


def way(label):
    """How the sheet shows it, by the labels alone."""
    if not label["line"]:
        return "leader"
    a, b = label["line"]
    k = 0 if abs(b[0] - a[0]) > abs(b[1] - a[1]) else 1
    middle = (label["box"][k] + label["box"][k + 2]) / 2
    return "between the arrows" if min(a[k], b[k]) < middle < max(a[k], b[k]) else "beside a narrow place"


def place(one):
    if "at" in one:
        return one["at"]
    return [sum(p[i] for p in one["box"]) / 4 for i in (0, 1)]


def state(label, one):
    if one is None or not one.get("points"):
        return "no place"
    if is_right(label, one["points"]):
        return "right, marked" if one["marked"] else "right"
    return "marked wrong" if one["marked"] else "WRONG, NO MARK"


def find(label, all_, places):
    """The number that stands where the label says, with the value of the label."""
    box = label["box"]
    inside = [n for n, (x, y) in enumerate(places) if box[0] - 3 < x < box[2] + 3 and box[1] - 3 < y < box[3] + 3]
    # A callout can be one text for the reader: its row holds the hole and its depth.
    row = [n for n, (_, y) in enumerate(places) if box[1] - 3 < y < box[3] + 3]
    says = lambda n: any(abs(v - label["value"]) < 1e-6 for v in values(all_[n])) and (all_[n]["kind"] == "depth") == (label["kind"] == "depth")
    best = [n for n in inside if says(n)] or [n for n in row if says(n) and near_row(all_[n], label)]
    return best[0] if best else None


def near_row(one, label):
    corners = one.get("box")
    return corners is None or min(p[0] for p in corners) - 3 < label["box"][2] and max(p[0] for p in corners) + 3 > label["box"][0]


def values(one):
    v = one["values"]
    return v if isinstance(v, list) else [v] if v is not None else []


def score(labels, got):
    """For each label its way, and its state in each answer."""
    out = []
    shown = {
        "reader": (got["reader"], [place(o) for o in got["reader"]]),
        "witness": (got["witness"], [place(o) for o in got["witness"]]),
        "both": (got["both"], [place(o) for o in got["witness"]]),
    }
    for label in labels["sizes"]:
        found = {}
        for name, (all_, places) in shown.items():
            boxed = [{**o, "box": w["box"]} for o, w in zip(all_, got["witness"])] if name == "both" else all_
            n = find(label, boxed, places)
            found[name] = state(label, all_[n] if n is not None else None)
        out.append((way(label), label["text"], found))
    return out


def table(title, rows):
    print(f"\n{title}\n\n| | {' | '.join(STATES)} |\n|---|{'---|' * len(STATES)}")
    for name, count in rows:
        print(f"| {name} | " + " | ".join(str(count[s]) for s in STATES) + " |")


def main():
    ask = argparse.ArgumentParser(description=__doc__)
    ask.add_argument("program", type=pathlib.Path)
    ask.add_argument("--seeds", type=int, default=2)
    ask.add_argument("--list", action="store_true", help="name each size that is not right")
    ask.add_argument("--least", type=int, help="end with an error when both together have fewer right ones, or a wrong one without a mark that the reader has not")
    args = ask.parse_args()
    jobs = [(p, s, n) for p in make.PARTS for s in make.STYLES for n in range(args.seeds)]
    with tempfile.TemporaryDirectory(prefix="ties-") as folder, concurrent.futures.ThreadPoolExecutor(4) as pool:
        paths = list(pool.map(lambda job: make.write(folder, *job), jobs))
        run = subprocess.run([str(args.program), *map(str, paths)], capture_output=True, text=True, check=True)
        pages = [json.loads(line) for line in run.stdout.splitlines()]
        labels = [json.loads(p.with_suffix(".labels.json").read_text(encoding="utf-8")) for p in paths]
    count, by_way = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter)
    for path, its, got in zip(paths, labels, pages, strict=True):
        if "refused" in got:
            print(f"{path.stem}: {got['refused']}")
            got = {"reader": [], "witness": [], "both": []}
        for shown, text, found in score(its, got):
            for name, what in found.items():
                count[name][what] += 1
                by_way[shown, name][what] += 1
            if args.list and any(w not in ("right", "right, marked") for w in found.values()):
                print(f"{path.stem}: {text} ({shown}): " + ", ".join(f"{n} {w}" for n, w in found.items()))
    total = sum(count["reader"].values())
    table(f"{len(paths)} made-up sheets, {total} sizes", [(n, count[n]) for n in ANSWERS])
    table("By the way in which the size is shown", [(f"{w}, {n}", by_way[w, n]) for w in sorted({k[0] for k in by_way}) for n in ANSWERS])
    if args.least is not None:
        good = count["both"]["right"] + count["both"]["right, marked"]
        silent = {n: count[n]["WRONG, NO MARK"] for n in ("reader", "both")}
        if good < args.least or silent["both"] > silent["reader"]:
            sys.exit(f"not good enough: {good} right of at least {args.least}; wrong without a mark {silent}")


if __name__ == "__main__":
    main()
