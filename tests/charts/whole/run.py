"""Whole parts with one thing that a drawing standard allows (#301), through the importer and SolidCraft without a window:

    python3 -I tests/charts/whole/run.py <package folder> [case ...] [--cli solidcraft-cli]     each sheet, or these
    python3 -I tests/charts/whole/run.py --make <folder>                                       only the sheets, each with its truth

The package is what plugin/importer/package.sh makes. Each sheet is judged by tests/sheets/judge.py: right, marked, asked, question (no part, and the
reason), or wrong. The meaning is judged too: a thread that is left-hand has to be called so, and one part of two has to have its name. What is not right today stands in known.json; the run
ends with 1 when a sheet comes out otherwise. Original code, no packages.
"""

import argparse
import concurrent.futures
import json
import pathlib
import re
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(ROOT / "tests/sheets"), str(ROOT / "plugin/importer/ci")]
from judge import state  # noqa: E402
from standard_parts import CASES  # noqa: E402

KNOWN = HERE / "known.json"
WORKERS = 4


def write(folder, name):
    """The PDF and its truth."""
    sheet, part, more = CASES[name][1](name)
    folder.mkdir(parents=True, exist_ok=True)
    path = folder / f"part-{name}.pdf"
    path.write_bytes(sheet.s.pdf())
    path.with_suffix(".truth.json").write_text(json.dumps({"case": name, "shows": CASES[name][0], **part.truth(), **more}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    return path


def meant(truth, words, *first):
    """What of the meaning is lost, or nothing. `first`: the name of the design, and the first line of the report."""
    if (some := truth.get("says")) and not any(one in words for one in some):
        return f"nothing says {some[0]}"
    if any(one not in text for one in truth.get("called", ()) for text in first):
        return "the name or the first line does not say which part it is"
    return next((f"a size has \"{one}\"" for one in truth.get("never", ()) if one in words), "")


def judged(host, path):
    """(its state, what came out)"""
    from test_import import HOLES, LIST, MARK, MEASURE  # noqa: PLC0415
    truth = json.loads(path.with_suffix(".truth.json").read_text(encoding="utf-8"))
    reply, (measured, holes, listed, tree, threads) = host.open(path, MEASURE, HOLES, LIST, ("component.list", {}), ("model.threads", {}))
    items, sizes = reply["loss_report"]["items"], listed["parameters"]
    marks = [p["name"] for p in sizes if p["comment"].startswith(MARK)]
    now = state(measured, holes, truth, marks, reply.get("errors"))
    rows = [i["title"] for i in items]
    if not measured["bodies"]:
        return now, next((r for r in rows if r.startswith("No part: ")), "no part")
    # What the program only repeats from the drawing is not understood, and a mark about something else does not help.
    own = re.sub(r'on the drawing "[^"]*"|from part-.*?pdf', "", " / ".join([*rows, *(p["comment"] for p in sizes)]))
    if (lost := meant(truth, own, tree["components"][0]["name"], reply["loss_report"]["summary"])) and now in ("right", "marked"):
        now = "wrong"
    left = sum(t["hand"] == "left" for t in threads["threads"])
    if left != truth.get("left", left) and now in ("right", "marked"):
        now, lost = "wrong", f"{left} threads of the design are left-hand, not {truth['left']}"
    bodies = [(round(b.get("volume_mm3") or 0, 1), [round(q - p, 2) for p, q in zip(b["bbox"]["min"], b["bbox"]["max"])]) for b in measured["bodies"]]
    rounds = [round(h["diameter"], 3) for h in holes["holes"]]
    said = [f"built {bodies}, holes {rounds}", f"right {round(truth['volume_mm3'], 1)}, {truth['box_mm']}, holes {[h['diameter'] for h in truth['holes_mm']]}"]
    return now, "; ".join([*([lost] if lost else []), *said, f"to check: {', '.join(marks) or 'nothing'}", *rows])


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("package", nargs="?", type=pathlib.Path)
    ask.add_argument("names", nargs="*")
    ask.add_argument("--cli", default="solidcraft-cli")
    ask.add_argument("--make", type=pathlib.Path)
    ask.add_argument("--write", action="store_true", help="write what comes out now into known.json")
    options = ask.parse_args()
    if options.make:
        for name in CASES:
            print(write(options.make, name))
        return 0
    names = options.names or list(CASES)
    if not options.package or not set(names) <= set(CASES):
        ask.error(f"name the package folder, and cases of: {', '.join(CASES)}")
    from test_import import Importer  # noqa: PLC0415
    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        folder = pathlib.Path(folder)

        def tried(name):
            return judged(Importer(options.cli, options.package.resolve(), folder / name), write(folder / "sheets", name))
        got = dict(zip(names, pool.map(tried, names)))
    for name, (now, why) in got.items():
        print(f"{name}: {now}\n    {why}")
    known = json.loads(KNOWN.read_text(encoding="utf-8")) if KNOWN.exists() else {}
    if options.write:
        known = {n: r for n, r in known.items() if n not in got} | {n: {"is": now, "comes out": why} for n, (now, why) in got.items() if now != "right"}
        KNOWN.write_text(json.dumps({n: known[n] for n in CASES if n in known}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
        return 0
    red = [f"{n}: was {was}, is {now}" for n, (now, _) in got.items() if now != (was := known.get(n, {}).get("is", "right"))]
    print("\n".join(red) or "each sheet comes out as known.json says")
    return 1 if red else 0


if __name__ == "__main__":
    sys.exit(main())
