"""The untidy made-up sheets (#266) through the importer: each part in each style, once.
python3 test_styles.py <package folder> <empty folder> [solidcraft-cli]

Each sheet gives the right part, the right one with something to check, a question (no part, and the reason), or a wrong part. What is
not right today stands in tests/sheets/known.json with its reason. The test fails when a sheet does worse than the list says,
and also when it does better, so that the list stays true. A wrong part without a mark always fails. Original code."""

import collections
import concurrent.futures
import json
import os
import pathlib
import queue
import re
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(ROOT / "tests/sheets")]
from judge import against, state, table  # noqa: E402
from make import PARTS, STYLES, Luck, fits, looks, sheet_name, write  # noqa: E402
from test_import import HOLES, LIST, MARK, MEASURE, Importer  # noqa: E402

WORKERS = 4
KNOWN = ROOT / "tests/sheets/known.json"
# Which projection each part has in the style "angle", and whether the symbol for it is there: all four are in the test.
ANGLES = {"washer": ("third", True), "bushing": ("first", True), "pin": ("third", False), "plate": ("first", False), "bracket": ("first", True),
          "block": ("third", True), "shaft": ("first", True), "flange": ("first", False), "slotted": ("third", True), "step": ("first", True),
          "clamp": ("third", False), "cover": ("first", False)}


def seed_of(part, style):
    """Another look for each part; in the style "angle" the first seed that has what is asked for above."""
    if style != "angle":
        return list(PARTS).index(part)
    for seed in range(100):
        look = looks(style, Luck(sheet_name(part, style, seed)))
        if (look["angle"], look["angle_symbol"]) == ANGLES[part]:
            return seed
    raise ValueError(f"{part}: no seed under 100 has {ANGLES[part]}")


def one(host, path, names_unit):
    """(its state, what the report says first)"""
    if path.suffix not in host.opens:
        return "question", f"SolidCraft opens no {path.suffix} with the importer"
    truth = json.loads(path.with_suffix(".truth.json").read_text(encoding="utf-8"))
    try:
        reply, (measured, holes, listed) = host.open(path, MEASURE, HOLES, LIST)
    except AssertionError as why:
        # A file that is not opened at all has its reason in one sentence. Everything else that goes wrong is a fault.
        refused = re.search(r"pdf2sc does not support [^:]*: ([^\\\"]+)", str(why))
        if not refused:
            raise
        return "question", f"Not opened: {refused[1]}"
    report = reply["loss_report"]
    marks = [p["name"] for p in listed["parameters"] if p["comment"].startswith(MARK)]
    now = state(measured, holes, truth, marks, reply.get("errors"), names_unit)
    if now == "question" or not measured["bodies"]:
        rows = [i["title"] for i in report["items"] if i["title"].startswith("No part: ")]
        assert rows, (path.name, "no part and no reason", report)
        return now, rows[0]
    bodies = [(round(b.get("volume_mm3") or 0, 3), b["bbox"]) for b in measured["bodies"]]
    asks = [i["title"] for i in report["items"] if i["code"] in ("check", "unit")]
    said = f"To check: {', '.join(marks) or 'nothing'}." + (f" It asks: {' | '.join(asks)}" if asks else "")
    right = f"{truth['volume_mm3']:.3f}, {truth['box_mm']}" if "volume_mm3" in truth else "none"
    must = f" It must ask: {truth['must_ask']}." if "must_ask" in truth else ""
    return now, said if now in ("right", "marked") else f"{said}{must} Built: {bodies}, right: {right}"


def ready(cli, package, scratch):
    """An importer that knows which files it opens, from its own plugin.json."""
    host = Importer(cli, pathlib.Path(package).resolve(), scratch)
    said = json.loads((pathlib.Path(package) / "plugin.json").read_text(encoding="utf-8"))
    host.opens = {f".{end}" for entry in said["runtime"]["entries"] for end in entry.get("extensions", ())}
    return host


def main(package, scratch, cli="solidcraft-cli"):
    start, scratch = time.monotonic(), pathlib.Path(scratch).resolve()
    paths = {f"{part}/{style}": write(scratch / "sheets", part, style, seed_of(part, style)) for style in STYLES for part in PARTS if fits(part, style)}
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(cli, package, scratch / f"host-{i}"))

    def tried(name, path):
        part, style = name.split("/")
        host = hosts.get()
        try:
            return one(host, path, looks(style, Luck(sheet_name(part, style, seed_of(part, style))))["names_unit"])
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = dict(zip(paths, pool.map(tried, paths, paths.values())))
    for name, (now, why) in results.items():
        print(f"{name} ({paths[name].name}): {now}. {why}")
    rows, count = table(results, PARTS, STYLES)
    print(f"\n{rows}\n\n{count}, in {time.monotonic() - start:.0f} s", flush=True)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as out:
            out.write(f"### Made-up sheets: part by style\n\n{rows}\n\n{count}\n")
    known = json.loads(KNOWN.read_text(encoding="utf-8"), object_pairs_hook=once)
    missing = [name for name, said in known.items() if not said.get("why")]
    wrong = against(known, results) + [f"{name}: the list gives no reason" for name in missing]
    sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/make.py <part> <style> --seed <seed>"]) if wrong else 0)


def once(pairs):
    """A name that stands twice in the list would hide one of its rows."""
    twice = [name for name, n in collections.Counter(k for k, _ in pairs).items() if n > 1]
    assert not twice, f"known.json has these twice: {twice}"
    return dict(pairs)


if __name__ == "__main__":
    main(*sys.argv[1:])
