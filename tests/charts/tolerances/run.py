"""Reads each tolerance sheet with the importer's own reader and writes the score (#301, skill 4):

    python3 tests/charts/tolerances/run.py                 # each sheet in its first look: for a pull request
    python3 tests/charts/tolerances/run.py --all           # each sheet in 8 looks: once a day
    python3 tests/charts/tolerances/run.py b2/H --show     # one box, with all that the reader says about it

known.json has what is not right today, with its reason. The run is red when a box is worse than its row, and also when it is better: then
the row goes, in the pull request that repairs it. It needs Python and cargo. Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import draw  # noqa: E402
import score  # noqa: E402

ROOT = HERE.parents[2]
KNOWN = HERE / "known.json"
FAMILIES = {"a": "equal, ±", "b": "unequal, + and -", "c": "two limits", "d": "fits", "e": "the general note", "f": "angles", "g": "MAX, MIN, REF, BASIC", "h": "classes of threads",
            "i": "two units", "j": "on each kind of size", "k": "traps"}


def build(target):
    """The probe: the importer's reader and the plugin's rules. Two jobs, so that it leaves room on a computer that others use too."""
    ask = ["cargo", "build", "--locked", "--quiet", "--release", "-j", "2", "--manifest-path", str(HERE / "probe/Cargo.toml"), "--target-dir", str(target)]
    subprocess.run(ask, check=True)
    return target / "release/tolerance-probe"


def read(probe, paths):
    done = subprocess.run([str(probe), *map(str, paths)], stdout=subprocess.PIPE, text=True, encoding="utf-8")
    if done.returncode:
        raise SystemExit("the probe has stopped, and said why above")
    return [json.loads(line) for line in done.stdout.splitlines()]


def short(sheet):
    """b2-unequal-stacked is b2."""
    return sheet.split("-")[0]


def measure(probe, sheets, looks, out):
    """{(look, "b2/H"): (box, state, what the reader says, doubts, sheet)}"""
    made = draw.save(sheets, looks, out)
    found = read(probe, [path for path, _ in made])
    if len(found) != len(made):
        raise SystemExit("the probe did not answer for each sheet")
    return {(known["look"], f"{short(known['sheet'])}/{box['id']}"): (box, state, text, doubts, known)
            for (_, known), got in zip(made, found) for box, state, text, doubts in score.sheet(known, got)}


def table(rows, name):
    """Lines of a table: how many boxes of each kind are in which state."""
    lines = [f"| {name} | sizes | right | marked | asked | missed | taken for another | wrong, no mark |", "|---|---|---|---|---|---|---|---|"]
    whole = collections.Counter()
    for title, states in rows:
        count = collections.Counter(states)
        whole += count
        lines.append(f"| {title} | {len(states)} | " + " | ".join(str(count[s] or "") for s in score.STATES) + " |")
    n = max(1, sum(whole.values()))
    lines.append(f"| **all** | **{n}** | " + " | ".join(f"**{whole[s]}** ({100 * whole[s] / n:.0f} %)" for s in score.STATES) + " |")
    return lines


def by_family(got):
    states = collections.defaultdict(list)
    for box, state, _, _, known in got.values():
        states[known["family"]].append(state)
    return [(f"({f}) {FAMILIES[f]}", states[f]) for f in sorted(states)]


def expected(known, look, name):
    """The row of a box in this look: its own one, else that for all looks, else it is right."""
    own = known["looks"].get(str(look), {}).get(name)
    return own or (known["boxes"].get(name, ["right", ""]))


def differences(got, known):
    """[(worse or better, line)] against known.json."""
    out = []
    for (look, name), (box, state, text, _, _) in got.items():
        was = expected(known, look, name)[0]
        if state != was:
            worse = score.STATES.index(state) > score.STATES.index(was)
            at = f"{name} (look {look})" if look else name
            out.append(("worse" if worse else "better", f"{at} \"{box['says']}\": was {was}, is {state}: {text}"))
    return out


def new_rows(got, known):
    """known.json as it is today. A row keeps its reason; a new one has none, and `problems` says so."""
    states = {k: v[1] for k, v in got.items()}
    reason = lambda look, name, state: next((r[1] for r in (known["looks"].get(str(look), {}).get(name), known["boxes"].get(name)) if r and r[0] == state), known["boxes"].get(name, ["", ""])[1])
    boxes = {name: [state, reason(0, name, state)] for (look, name), state in states.items() if look == 0 and state != "right"}
    looks = {}
    for (look, name), state in states.items():
        if look and state != boxes.get(name, ["right"])[0]:
            looks.setdefault(str(look), {})[name] = [state, reason(look, name, state) if state != "right" else ""]
    return {"reasons": known["reasons"], "boxes": boxes, "looks": looks}


def write_known(known):
    """One row in one line, so that two repairs seldom touch the same one."""
    rows = lambda some, room: ",\n".join(f"{room}{json.dumps(k)}: {json.dumps(v, ensure_ascii=False)}" for k, v in some.items())
    looks = ",\n".join(f"  {json.dumps(n)}: {{\n{rows(some, '   ')}\n  }}" for n, some in known["looks"].items())
    KNOWN.write_text(f'{{\n "reasons": {{\n{rows(known["reasons"], "  ")}\n }},\n "boxes": {{\n{rows(known["boxes"], "  ")}\n }},\n "looks": {{\n{looks}\n }}\n}}\n', encoding="utf-8")


def problems(known):
    """Each row needs a reason that is written down."""
    rows = [*known["boxes"].items(), *(r for some in known["looks"].values() for r in some.items())]
    return [f"known.json: {name} is {state} and has no reason" for name, (state, why) in rows if state != "right" and why not in known["reasons"]]


def show(got):
    for (look, name), (box, state, text, doubts, known) in got.items():
        truth = {k: box.get(k) for k in ("value", "lower", "upper", "unit", "source", "count")}
        print(f"\n{name} in look {look}, {known['sheet']}: \"{box['says']}\" ({box['form']})\n  on the sheet: {truth}\n  the reader:   {text}\n  so it is:     {state}")
        for d in doubts:
            print(f"  it asks:      {d}")


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("names", nargs="*", help="a sheet (b2) or a box (b2/H); none: all")
    ask.add_argument("--all", action="store_true", help=f"in {draw.LOOKS} looks")
    ask.add_argument("--show", action="store_true", help="all about each box that was asked for")
    ask.add_argument("--probe", type=pathlib.Path, help="a probe that is built already")
    ask.add_argument("--out", type=pathlib.Path, default=ROOT / "target/charts", help="where the sheets and score.json go")
    ask.add_argument("--write-known", action="store_true", help="write today's state into known.json; needs --all")
    said = ask.parse_args()
    if said.write_known and (not said.all or said.names):
        ask.error("--write-known needs --all and no names")
    probe = said.probe or build(ROOT / "target/charts-probe")
    wanted = {n.split("/")[0] for n in said.names}
    sheets = [s for s in draw.SHEETS if not wanted or short(s.name) in wanted]
    got = measure(probe, sheets, range(draw.LOOKS) if said.all else [0], said.out)
    if any("/" in n for n in said.names):
        got = {k: v for k, v in got.items() if k[1] in said.names or k[1].split("/")[0] in said.names}
    if not got:
        ask.error("no such box")
    if said.show:
        show(got)
        return 0
    known = json.loads(KNOWN.read_text(encoding="utf-8")) if KNOWN.exists() else {"reasons": {}, "boxes": {}, "looks": {}}
    if said.write_known:
        known = new_rows(got, known)
        write_known(known)
    print("\n".join(table(by_family(got), "kind")))
    silent = [(look, name, box, text) for (look, name), (box, state, text, _, _) in got.items() if state in score.SILENT]
    print(f"\nNot right, and nothing asks: {len(silent)}")
    for look, name, box, text in silent:
        why = known["reasons"].get(expected(known, look, name)[1], "NEW")
        print(f"  {name}{f' (look {look})' if look else ''} \"{box['says']}\": {text}. {why}")
    rows = [{"look": look, "box": name, "says": box["says"], "form": box["form"], "state": state, "reader": text, "asks": doubts} for (look, name), (box, state, text, doubts, _) in got.items()]
    (said.out / "score.json").write_text(json.dumps(rows, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    red = [f"{way}: {line}" for way, line in differences(got, known)] + problems(known)
    print("\n" + ("\n".join(red) + "\nChange known.json: a row for what is worse only with an issue, no row for what is right now." if red else "As known.json says: nothing is worse, nothing is better."))
    return 1 if red else 0


if __name__ == "__main__":
    sys.exit(main())
