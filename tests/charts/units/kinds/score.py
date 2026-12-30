"""Reads the sheets of cases.py with the importer's own reader (Rust) and writes the score (#301): inch, mm, both or mixed?

python3 tests/charts/units/kinds/score.py            all sheets: what was said, and what it is
python3 tests/charts/units/kinds/score.py --list     also each sheet that is not right, and why
python3 tests/charts/units/kinds/score.py --only "mixed-a bearing seat without a unit"    one sheet, with all that the reader says
python3 tests/charts/units/kinds/score.py --reader <folder>    the reader of another copy of the repository, for a table of before

A wrong unit is a size whose value is not its true length on the part, in mm. One without a mark at it is never accepted, and one with a
mark is counted too. The run fails when something is worse than known.json says, or better. Original code, no packages."""

import argparse
import collections
import json
import pathlib
import re
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
from cases import OUT, write  # noqa: E402
from run import ROOT, ask  # noqa: E402

KINDS = ("inch", "mm", "both", "mixed")
SAID = (*KINDS, "asked")
KNOWN = HERE / "known.json"
# The doubts that say something about the unit of a size.
ABOUT_UNIT = {"TakenIn", "WhichUnit", "LooksLike", "Fraction", "OtherUnit", "DoesNotFit"}


def program(root):
    target = root / "target/unit-probe"
    subprocess.run(["cargo", "build", "--quiet", "--locked", "-j4", "--manifest-path", root / "reader/Cargo.toml", "--example", "sizes", "--target-dir", target], check=True)
    return target / "debug/examples/sizes"


def plain(text):
    """The letters that the reader keeps of a size: no sign of a round, no blanks, small letters."""
    return re.sub(r"[\u00d8 ]|\u00b1.*", "", text.lower())


def said(got):
    """A reader from before this test says no kind: then it is what follows from its unit."""
    if "kind" in got:
        return got["kind"] or "asked"
    if not got.get("unit"):
        return "asked"
    pairs = [s for s in got["sizes"] if any("Beside it stands the same size in" in t or "same size in" in t for t in s["told"])]
    return "both" if 2 * len(pairs) >= len(got["sizes"]) and pairs else got["unit"]


def judge(one, got):
    """What is wrong: [(the size, what, is it marked)]"""
    k = {"inch": 25.4, "mm": 1}.get(got.get("unit"))
    out = []
    if k is None:
        return out
    true = [s["mm"] for s in one["sizes"].values()]
    codes = lambda s: {d[0] for d in s["doubts"]}
    near = lambda a, b: abs(a - b) <= max(0.06, 0.004 * b)
    for s in got["sizes"]:
        if s["value"] is None or s["kind"] == "angle":
            continue
        # The size with the same words, or any size of the part.
        same = [t["mm"] for t in one["sizes"].values() if plain(t["words"]) == plain(s["text"])]
        if not any(near(s["value"] * k, t) for t in same or true):
            out.append((s["text"], "wrong unit", bool(codes(s))))
    for name in one["marks"]:
        words = plain(one["sizes"][name]["words"])
        for s in got["sizes"]:
            if plain(s["text"]) == words and not codes(s) & ABOUT_UNIT:
                out.append((s["text"], "needs a mark", False))
    if one["ask"]:
        for s in got["sizes"]:
            if s["value"] is not None and not codes(s) & ABOUT_UNIT:
                out.append((s["text"], "nobody can know it", False))
    return out


def lost(got):
    """Sizes without a value."""
    return [s["text"] for s in got.get("sizes", []) if s["value"] is None]


def table(truth, answers):
    count = collections.Counter((one["kind"], said(answers[name])) for name, one in truth.items())
    rows = ["| It is | Sheets | " + " | ".join(f"said {s}" for s in SAID) + " |", "|---" * (len(SAID) + 2) + "|"]
    for kind in KINDS:
        rows.append(f"| **{kind}** | {sum(count[kind, s] for s in SAID)} | " + " | ".join(str(count[kind, s]) for s in SAID) + " |")
    return "\n".join(rows)


def main():
    arg = argparse.ArgumentParser(description="The score of the four kinds of sheets.")
    arg.add_argument("--list", action="store_true", help="each sheet that is not right")
    arg.add_argument("--only", help="one sheet by its name")
    arg.add_argument("--reader", type=pathlib.Path, help="another copy of the repository")
    arg = arg.parse_args()
    truth = write(OUT, [arg.only] if arg.only else None)
    if not truth:
        sys.exit(f"no such sheet: {arg.only}")
    answers = dict(zip(truth, ask(program((arg.reader or ROOT).resolve()), [OUT / t["file"] for t in truth.values()])))
    if arg.only:
        got = answers[arg.only]
        for s in got.get("sizes", []):
            print(s["text"], "=", s["value"], s["fits"], *s["doubts"], *s["told"])
        print(got.get("refused"), "unit", got.get("unit"), "kind", said(got), got.get("others"), judge(truth[arg.only], got), OUT / truth[arg.only]["file"])
        return
    right = {n: said(answers[n]) == one["kind"] or (one["ask"] and said(answers[n]) == "asked") for n, one in truth.items()}
    faults = {n: judge(one, answers[n]) for n, one in truth.items()}
    silent = [(n, *f) for n, all_ in faults.items() for f in all_ if not f[2]]
    marked = [(n, *f) for n, all_ in faults.items() for f in all_ if f[2]]
    gone = sum(len(lost(got)) for got in answers.values())
    print(f"{table(truth, answers)}\n\nkinds right {sum(right.values())} of {len(right)}; sizes in a wrong unit without a mark {len(silent)}, with a mark {len(marked)}; sizes without a value {gone}")
    if arg.list:
        for name in truth:
            if not right[name] or faults[name] or lost(answers[name]):
                print(f"{name}: said {said(answers[name])}; {faults[name]}; no value: {lost(answers[name])}")
    if arg.reader:
        return
    known = {name: row["said"] for row in json.loads(KNOWN.read_text(encoding="utf-8")) for name in row["sheets"]}
    out = [f"{f[0]}: {f[1]}: {f[2]}, and no mark says so" for f in silent]
    for name, ok in right.items():
        if ok and name in known:
            out.append(f"{name}: right now. Take it off known.json")
        elif not ok and known.get(name) != said(answers[name]):
            out.append(f"{name}: said {said(answers[name])}, and known.json says {known.get(name, truth[name]['kind'])}")
    out += [f"{name}: known.json has it, and there is no such sheet" for name in known if name not in truth]
    if out:
        sys.exit("\n".join(["", *out]))


if __name__ == "__main__":
    main()
