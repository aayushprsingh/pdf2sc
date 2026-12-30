"""Reads the sheets of pairs.py with the importer's own reader (Rust) and writes the score (#301, skill 3): of inch AND mm, which one counts?

python3 tests/charts/units/both/score.py             all sheets
python3 tests/charts/units/both/score.py --list      also each sheet that is not right or marked, with the error in mm
python3 tests/charts/units/both/score.py --rule      the same for the proposal in rule.py, from the true words of the sheet
python3 tests/charts/units/both/score.py --only "a-inch-a [b]"    one sheet, with all that the reader says
python3 tests/charts/units/both/score.py --write "<why>"    writes known.json new; the reason is for the rows that it does not have yet

What is not right or marked today stands in known.json. The run fails when a sheet does worse than that, and also when it does better.
Original code, no packages."""

import argparse
import collections
import json
import pathlib
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
from pairs import OUT, write  # noqa: E402
from rule import decide  # noqa: E402
from run import ROOT, ask, probe, written  # noqa: E402

KINDS = {"a": "one sign alone", "b": "two that agree", "c": "against each other", "d": "two numbers that do not agree", "e": "both tolerances", "f": "other forms"}
STATES = {
    "right": "the main unit, without a mark",
    "marked": "the main unit, or a size that does not add up, with a mark",
    "asked": "no unit is taken",
    "second, marked": "the converted numbers, with a mark",
    "second": "the converted numbers, and nothing says so",
    "guessed": "nobody can know it, and nothing says so",
    "disagree, unmarked": "two numbers or tolerances that do not agree, and nothing says so",
}
FINE = ("right", "marked")
KNOWN = HERE / "known.json"


def value(words):
    """4 1/2, .250 and 114.30"""
    parts = [p.split("/") for p in words.split()]
    return sum(float(p[0]) / (float(p[1]) if len(p) > 1 else 1) for p in parts)


def in_mm(words, unit):
    return value(words) * (25.4 if unit == "inch" else 1)


def error(one):
    """How far the converted numbers are from the part, in mm: the worst size, without the one that does not add up."""
    other = "mm" if one["main"] == "inch" else "inch"
    return max((abs(in_mm(s["other"], other) - s["mm"]) for name, s in one["sizes"].items() if s["other"] and name != one["slip"]), default=0.0)


def state(one, unit, look, slip_marked):
    """`unit`: the one that is taken, or none; `look`: the whole sheet asks for a look; `slip_marked`: so does the size that does not add up."""
    if not unit:
        return "asked"
    if one["slip"]:
        return "marked" if slip_marked else "disagree, unmarked"
    if unit != one["main"]:
        return "second, marked" if look else "second"
    if look:
        return "marked"
    return "right" if one["want"] == "take" else "guessed"


def is_marked(one, sizes):
    """Is one of the two numbers of the size that does not add up shown with a doubt? THRU at a hole is no such doubt."""
    slip = one["sizes"][one["slip"]]
    has = lambda s: any(w and w in " ".join([s["text"], *s["words"]]) for w in (slip["main"], slip["other"]))
    return any(has(s) and (s["doubts"] or s["value"] is None) for s in sizes)


def wrong_numbers(one, unit, sizes):
    """Sizes without any doubt whose number is none of the sheet in this unit."""
    said = [in_mm(w, u) for s in one["sizes"].values() for w, u in ((s["main"], one["main"]), (s["other"], "mm" if one["main"] == "inch" else "inch")) if w]
    return [s["text"] for s in sizes if s["value"] is not None and not s["doubts"] and min(abs(s["value"] * (25.4 if unit == "inch" else 1) - n) for n in said) > 0.001]


def wrong_limits(one, sizes):
    """Sizes without any doubt whose tolerance is not that of the main unit."""
    out = []
    for s in one["sizes"].values():
        for got in sizes:
            if s["tolerance"] and got["value"] is not None and abs(got["value"] - value(s["main"])) < 1e-6 and not got["doubts"]:
                if not got["tolerance"] or abs(got["tolerance"][0] - s["tolerance"]) > 1e-9:
                    out.append(got["text"])
    return out


def sizes_program():
    """The example program `sizes` of the reader, built when something in it changed."""
    target = ROOT / "target/unit-probe"
    subprocess.run(["cargo", "build", "--quiet", "--locked", "-j2", "--manifest-path", ROOT / "reader/Cargo.toml", "--example", "sizes", "--target-dir", target], check=True)
    return target / "debug/examples/sizes"


def by_reader(truth, program=None, sizes=None):
    """name -> (state, unit, what else is wrong). `program`, `sizes`: the probe and the example program, when they are built already."""
    program, sizes = program or probe(), sizes or sizes_program()
    paths = [OUT / t["file"] for t in truth.values()]
    out = {}
    for (name, one), units, whole in zip(truth.items(), ask(program, paths), ask(sizes, paths)):
        sizes, unit = whole.get("sizes", []), units["unit"] if units["state"] != "asked" else None
        # `both`: one row of the report says that one of two units was taken.
        look = units["state"] == "marked" or units.get("both", False)
        now = state(one, unit, look, bool(one["slip"]) and is_marked(one, sizes))
        more = [f"wrong number, unmarked: {t}" for t in wrong_numbers(one, unit, sizes)] if unit else []
        more += [f"tolerance of {t} not taken, unmarked" for t in wrong_limits(one, sizes)] if unit == one["main"] else []
        out[name] = now, unit, more
    return out


def by_rule(truth, reader):
    """The same for the proposal. Where no size has two numbers it has nothing to say, and the reader stays as it is."""
    out = {}
    for name, one in truth.items():
        said = decide({n: s["words"] for n, s in one["sizes"].items()}, one["notes"], one["rows"])
        if said.unit is None:
            out[name] = reader[name]
        else:
            out[name] = state(one, said.unit, said.look, one["slip"] in said.marked), said.unit, [f"by {said.step}", *(f"against: {a}" for a in said.against), *(f"marked too: {m}" for m in said.marked if m != one["slip"])]
    return out


def table(results):
    count = {kind: collections.Counter(r[0] for name, r in results.items() if name[0] == kind) for kind in KINDS}
    count["all"] = sum(count.values(), collections.Counter())
    rows = ["| Kind | Sheets | " + " | ".join(STATES) + " |", "|---" * (len(STATES) + 2) + "|"]
    return "\n".join(rows + [f"| {KINDS.get(kind, 'all')} | {some.total()} | " + " | ".join(str(some[s]) for s in STATES) + " |" for kind, some in count.items()])


def differs(results):
    known = json.loads(KNOWN.read_text(encoding="utf-8"))
    listed = {name: row["state"] for row in known for name in row["sheets"]}
    out = [f"{name}: known.json has it, and there is no such sheet" for name in listed if name not in results]
    for name, (now, *_) in results.items():
        was = listed.get(name, "right or marked")
        if now != was and not (now in FINE and name not in listed):
            out.append(f"{name}: {now}, and known.json says {was}")
    return out


def main():
    said = argparse.ArgumentParser(description="The score of inch and mm at one size.")
    said.add_argument("--list", action="store_true", help="each sheet that is not right or marked")
    said.add_argument("--rule", action="store_true", help="the proposal of rule.py beside the reader")
    said.add_argument("--only", help="one sheet by its name, with all that the reader says")
    said.add_argument("--write", nargs="?", const="", metavar="WHY", help="write known.json new, with this reason for what is new")
    said.add_argument("--probe", type=pathlib.Path, help="the probe of the units, when it is built already")
    said.add_argument("--sizes", type=pathlib.Path, help="the example program `sizes` of reader/, when it is built already")
    said = said.parse_args()
    truth = write(OUT, [said.only] if said.only else None)
    if not truth:
        sys.exit(f"no such sheet: {said.only}")
    reader = by_reader(truth, said.probe, said.sizes)
    if said.only:
        whole = ask(said.sizes or sizes_program(), [OUT / truth[said.only]["file"]])[0]
        for s in whole.get("sizes", []):
            print(s["text"], "=", s["value"], *[d[1] for d in s["doubts"]], *s["told"])
        print(f"{said.only}: {reader[said.only]}. {truth[said.only]['why']}\nThe rule: {by_rule(truth, reader)[said.only]}\n{OUT / truth[said.only]['file']}")
        return
    for title, results in (("The reader", reader), *([("The proposed rule", by_rule(truth, reader))] if said.rule else [])):
        print(f"\n{title}\n\n{table(results)}")
        if said.list:
            for name, (now, unit, more) in results.items():
                if now not in FINE or any("unmarked" in m for m in more):
                    print(f"{name}: {now}. Main: {truth[name]['main']}, taken: {unit or 'none'}" + (f", up to {error(truth[name]):.3f} mm off" if now.startswith("second") else "") + "".join(f"; {m}" for m in more))
    if said.write is not None:
        return written(KNOWN, {name: now for name, (now, *_) in reader.items()}, FINE, said.write)
    if wrong := differs(reader):
        sys.exit("\n".join(["", *wrong]))


if __name__ == "__main__":
    main()
