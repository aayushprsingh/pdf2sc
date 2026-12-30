"""Reads the unit sheets with the importer's own reader (Rust) and writes the score (#301, skill 3): inch or mm, when the sheet does not say it.

python3 tests/charts/units/run.py            all sheets, for once a day
python3 tests/charts/units/run.py --small    the small part, for each pull request
python3 tests/charts/units/run.py --only "c-mm-only 1-4-20 and .XXX"    one sheet, with all that the reader says
python3 tests/charts/units/run.py --write "<why>"    writes known.json new; the reason is for the rows that it does not have yet

right: the unit is taken, and it is the true one; marked: the same with "check this"; asked: no unit is taken; wrong: the other one, and
"wrong, unmarked" when nothing says "check this". What is not right or marked today stands in known.json with its reason. The run fails when
a sheet does worse than the list says, and also when it does better, so that the list stays true. Original code, no packages."""

import argparse
import collections
import json
import os
import pathlib
import subprocess
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
from sheets import OUT, every, write  # noqa: E402

KINDS = {"a": "one sign alone", "b": "two signs that agree", "c": "signs against each other", "d": "both units at the sizes", "e": "old habits"}
STATES = ("right", "marked", "asked", "wrong", "wrong, unmarked")
KNOWN = HERE / "known.json"


def probe():
    """The reader as a program, built when something in it changed. Not optimized: that takes longer than all sheets."""
    target = ROOT / "target/unit-probe"
    subprocess.run(["cargo", "build", "--quiet", "--locked", "-j2", "--manifest-path", HERE / "probe/Cargo.toml", "--target-dir", target], check=True)
    return target / "debug/pdf2sc-unit-probe"


def ask(program, paths, *how):
    lines = subprocess.run([program, *how, *paths], check=True, capture_output=True, text=True).stdout.splitlines()
    assert len(lines) == len(paths), "one line for each sheet"
    return [json.loads(line) for line in lines]


def fits(got, truth):
    """Are the sizes in the unit that was taken those of the part? Each of them, to the half of a last place in thousandths of an inch or
    twentieths of a mm."""
    mm = 25.4 if got["unit"] == "inch" else 1
    values = [s["value"] * mm for s in got["sizes"] if s["value"] is not None]
    return len(values) >= 3 and all(min(abs(v - t) for t in truth["sizes_mm"]) <= 0.06 for v in values)


def state(got, truth):
    if got["state"] == "asked":
        return "asked"
    # A sheet with both units is right in each of them, as long as its numbers are of that unit.
    is_right = fits(got, truth) if truth["both"] else got["unit"] == truth["unit"]
    if got["state"] == "marked":
        return "marked" if is_right else "wrong"
    return "right" if is_right else "wrong, unmarked"


def small(names):
    """All kinds, a few of each: each sign alone, all that go wrong today, and each fifth of the others."""
    known = {name for name, (said, _) in listed().items() if said.startswith("wrong")}
    return [n for i, n in enumerate(names) if n in known or n.startswith("a-") or i % 5 == 0]


def listed():
    """name -> (state, reason). The list has one row for each reason, with its sheets."""
    out = {}
    for row in json.loads(KNOWN.read_text(encoding="utf-8")):
        assert row["why"] and row["state"] in ("asked", "wrong"), "a row needs its reason, and an unmarked wrong unit is never accepted"
        for name in row["sheets"]:
            assert name not in out, f"known.json has this twice: {name}"
            out[name] = row["state"], row["why"]
    return out


def against(known, results, names):
    """What differs from the list."""
    out = [f"{name}: known.json has it, and there is no such sheet" for name in known if name not in names]
    for name, now in results.items():
        was = known.get(name, ("right or marked", ""))[0]
        if now in ("right", "marked"):
            if name in known:
                out.append(f"{name}: {now}, better than known.json says ({was}). Take it off the list")
        elif now != was:
            out.append(f"{name}: {now}, and known.json says {was}")
    return out


def written(path, results, fine, why):
    """Writes the list new: a sheet whose state is as it was keeps its reason, one that is fine now goes, and each other gets `why`."""
    now, rows = {name: state for name, state in results.items() if state not in fine}, []
    for row in json.loads(path.read_text(encoding="utf-8")):
        if kept := [name for name in row["sheets"] if now.get(name) == row["state"]]:
            rows.append({**row, "sheets": kept})
            for name in kept:
                del now[name]
    for state in dict.fromkeys(now.values()):
        assert why, f"new in the list, and no reason: {[name for name in now if now[name] == state]}"
        rows.append({"state": state, "why": why, "sheets": [name for name in now if now[name] == state]})
    path.write_text("[\n" + ",\n".join(json.dumps(row, ensure_ascii=False) for row in rows) + "\n]\n", encoding="utf-8")


def table(results):
    count = {kind: collections.Counter(now for name, now in results.items() if name[0] == kind) for kind in KINDS}
    count["all"] = sum(count.values(), collections.Counter())
    rows = ["| Kind | Sheets | " + " | ".join(STATES) + " |", "|---" * (len(STATES) + 2) + "|"]
    for kind, some in count.items():
        rows.append(f"| {KINDS.get(kind, 'all')} | {some.total()} | " + " | ".join(str(some[s]) for s in STATES) + " |")
    return "\n".join(rows)


def main():
    said = argparse.ArgumentParser(description="The score of inch or mm.")
    said.add_argument("--small", action="store_true", help="the small part, for each pull request")
    said.add_argument("--only", help="one sheet by its name, with all that the reader says")
    said.add_argument("--write", nargs="?", const="", metavar="WHY", help="write known.json new, with this reason for what is new")
    said.add_argument("--probe", type=pathlib.Path, help="a program that is built already")
    said = said.parse_args()
    program = said.probe or probe()
    start, names = time.monotonic(), list(every())
    if said.only and said.only not in names:
        sys.exit(f"no such sheet: {said.only}")
    chosen = [said.only] if said.only else small(names) if said.small else names
    truth = write(OUT, chosen)
    got = dict(zip(truth, ask(program, [OUT / t["file"] for t in truth.values()])))
    results = {name: state(got[name], truth[name]) for name in truth}
    known = listed()
    for name, now in results.items():
        signs = "; ".join(f"for {'inches' if u == 'inch' else u}: {', '.join(got[name].get(u, []))}" for u in ("mm", "inch") if got[name].get(u))
        if said.only or now.startswith("wrong"):
            print(f"{name}: {now}. True: {truth[name]['unit']}, taken: {got[name].get('unit') or 'none'}. The reader sees {signs or 'no sign'}")
    if said.only:
        print(f"Sizes: {[s['text'] for s in got[said.only].get('sizes', [])]}\nNot read as a size: {got[said.only].get('left')}\n{OUT / truth[said.only]['file']}")
    rows = table(results)
    print(f"\n{rows}\n\nin {time.monotonic() - start:.1f} s", flush=True)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as out:
            out.write(f"### Inch or mm, when the sheet does not say it\n\n{rows}\n")
    if said.write is not None:
        assert not said.small and "wrong, unmarked" not in results.values(), "all sheets, and none wrong without a mark"
        return written(KNOWN, results, ("right", "marked"), said.write)
    if wrong := against(known, results, names):
        sys.exit("\n".join(["", *wrong, "", 'To see one: python3 tests/charts/units/run.py --only "<name>"']))


if __name__ == "__main__":
    main()
