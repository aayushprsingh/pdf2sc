#!/usr/bin/env python3
"""The round trip of #8: STEP file -> drawing (PDF) -> reader -> part -> compared with the STEP file. The reader and the
builder see only the PDF. Original code; what each step does and from what stands in its own module.
Usage: python3 tools/roundtrip/roundtrip.py <STEP files or folders>... --out DIR --page <built page>
       python3 tools/roundtrip/roundtrip.py --sorted DIR --root <folder> --part work|aside ... (DIR: what sort.py wrote)
Drawings and readings stand in journals below --out: a run that was stopped goes on, and a new reader (--as NAME) does not
draw again. Prints the tables."""

import argparse
import copy
import hashlib
import json
import math
import pathlib
import subprocess
import sys

from bodies import compare, plain
from cad import CadError, Late, found, left, limit, run
from fixed import check, fixes
from journal import WORKERS, checksum, programs, work
from linework import NotBuilt
from looks import look_again
from needs import Needs
from plan import Plan
from rebuild import build
from score import score
from shape import LeftOut, load
from sheet import draw
from sort import aside_of, refuse_repo, sort
from tables import tables

LATE = "not finished within three minutes"


def read(pdf, page):
    try:
        done = subprocess.run(["nice", "node", str(pathlib.Path(__file__).with_name("read.mjs")), str(page), str(pdf)], capture_output=True, text=True, timeout=left())
    except subprocess.TimeoutExpired as late:
        raise Late(LATE) from late
    if done.returncode:
        raise RuntimeError(done.stderr[-300:])
    return json.loads(done.stdout)


def ideal(got, sheet):
    """The same page as a reader without a fault would give it. What fails with this is not the reader's doing."""
    sizes = []
    for s in sheet["sizes"]:
        if s["kind"] == "length":
            points = s["tips"]
        else:
            if s.get("circles"):
                x, y, r = s["circles"][0]
            else:
                a, b = s["tips"]
                x, y, r = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2, math.dist(a, b) / 2
            points = [[x + r * math.cos(t), y + r * math.sin(t)] for t in (0.3, 2.4, 4.5)]
        sizes.append({"kind": s["kind"], "about": None, "text": s["text"], "value": s["value"], "count": s["count"], "words": s["words"], "tolerance": None, "points": points, "at": s["at"]})
        if s["depth"]:
            sizes.append({"kind": "note", "about": "depth", "text": f"x {s['depth']} DEEP", "value": None, "points": [s["at"]], "at": s["at"]})
    return {**got, "read": {**got["read"], "state": "read", "sizes": sizes}}


def built(got, step, drawn):
    """What becomes of the part when it is built from this reading."""
    try:
        with limit():
            kind, commands, body = build(copy.deepcopy(got))
            look_again(copy.deepcopy(got), kind, commands)
            out = compare(step, drawn["frame"], commands, body, drawn["sheet"]["slip"])
    except NotBuilt as why:
        return {"state": "not built", "why": str(why)}
    except Late:
        return {"state": "failed", "why": LATE}
    except (CadError, StopIteration) as why:
        return {"state": "failed", "why": plain(str(why))}
    return {"state": {True: "same", False: "differs", None: "not compared"}[out["same"]], "kind": kind, **out}


def name_of(step, body=None):
    """A part's name in the results is a number, so that a table never names a part."""
    return hashlib.sha256(str(step).encode()).hexdigest()[:12] + ("" if body is None else f"-{body + 1}")


def alone(step, body, folder):
    """One body of a file with several, as a file of its own."""
    if body is None:
        return step
    out = folder / f"{name_of(step, body)}.step"
    if not out.exists():
        names = [b["name"] for b in run([("inspect.measure", {})], start=step)[0]["bodies"]]
        if len(set(names)) < len(names):
            raise LeftOut("bodies that share a name")
        folder.mkdir(parents=True, exist_ok=True)
        run([("file.export_step", {"path": str(out), "bodies": [names[body]]})], start=step)
    return out


def draw_one(step, body, out, strict):
    """The sheet of one part, or why there is none."""
    number = name_of(step, body)
    record = {"number": number}
    try:
        with limit():
            step = alone(step, body, out / "bodies")
            shape, spin = load(step, strict)
            needs = Needs(shape)
            plan = Plan(needs, spin)
            record["faces"] = len(shape.faces)
            sheet = draw(plan, f"Part {number}", out / f"{number}.sc", out / f"{number}.pdf")
            if strict:
                check(needs, sheet)
            gaps = [] if strict else fixes(needs, sheet)
    except LeftOut as why:
        return {**record, "state": "left out", "why": str(why)}
    except Late:
        return {**record, "state": "left out", "why": LATE}
    except CadError as why:
        return {**record, "state": "left out", "why": f"SolidCraft: {plain(str(why))}"}
    finally:
        for old in out.glob(f"{number}.sc*"):  # the design is large, and can be made again
            old.unlink()
    return {**record, "state": "drawn", "step": str(step), "sheet": sheet, "frame": shape.frame, "hidden": sum(s["hidden"] for s in sheet["sizes"]), "gaps": gaps}


def read_one(drawn, out, page):
    """What the reader makes of a sheet, and what is built from that."""
    try:
        with limit():
            got = read(out / f"{drawn['number']}.pdf", page)
    except Late:
        return {"read": None, "why": LATE}
    if got.get("error"):
        return {"read": None, "why": got["error"]}
    record = {"read": score(drawn["sheet"]["sizes"], got["read"])}
    if drawn["gaps"]:
        return record
    record["built"] = built(got, drawn["step"], drawn)
    if record["built"]["state"] != "same":
        record["ideal"] = built(ideal(got, drawn["sheet"]), drawn["step"], drawn)
    return record


def round_trip(jobs, out, page, strict=True, label="read", workers=WORKERS):
    """jobs: {key: (file, body or None)}. Returns the records of all parts, drawn and read."""
    out.mkdir(parents=True, exist_ok=True)
    # What draws has a sum of its own, so that a new builder or reader can take the same sheets.
    drew = checksum([*programs("sheet", "needs"), __file__], found(), str(strict))
    reader = [pathlib.Path(page) / name for name in ("read-pdf.js", "reader.bin")]
    seen_by = checksum([*programs("roundtrip"), pathlib.Path(__file__).with_name("read.mjs"), *reader], drew)
    drawn = work({k: (step, body, out, strict) for k, (step, body) in jobs.items()}, draw_one, out / "drawn.jsonl", workers, drew)
    ready = {k: r for k, r in drawn.items() if r["state"] == "drawn"}
    seen = work({k: (r, out, page) for k, r in ready.items()}, read_one, out / f"{label}.jsonl", workers, seen_by)
    done = {k: {**r, **seen.get(k, {})} for k, r in drawn.items()}
    late = [r["number"] for r in done.values() if any(
        stage.get("why") == LATE for stage in (r, r.get("built", {}), r.get("ideal", {})))]
    if late:
        raise Late(f"parts {', '.join(late)}: {LATE}; rerun these parts on an idle runner")
    return done


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("parts", nargs="*", type=pathlib.Path)
    ask.add_argument("--sorted", type=pathlib.Path, help="the folder that sort.py wrote for --root")
    ask.add_argument("--root", type=pathlib.Path)
    ask.add_argument("--part", choices=("work", "aside"), default="work")
    ask.add_argument("--out", type=pathlib.Path, required=True)
    ask.add_argument("--page", type=pathlib.Path, required=True, help="the built page (web/build.sh)")
    ask.add_argument("--as", dest="label", default="read", help="a name for this reader: its readings get a journal of their own")
    ask.add_argument("--workers", type=int, default=WORKERS)
    args = ask.parse_args()
    out = refuse_repo(args.out)
    # A missing program would leave out every part and still look like a result.
    print(found())
    if not (args.page / "reader.bin").is_file():
        sys.exit(f"no built page: {args.page}")
    jobs, families = {}, None
    if args.sorted:
        root = args.root.resolve()
        every = sort(root, args.sorted, args.workers)
        away = aside_of(every)
        mine = {k: r for k, r in every.items() if r["simple"] and (k in away) == (args.part == "aside")}
        jobs = {k: (str(root / k), None) for k in mine}
        families = {k: r["family"] for k, r in mine.items()}
    for p in args.parts:
        files = [p.resolve()] if p.is_file() else sorted(f.resolve() for f in p.iterdir() if f.suffix.lower() in (".step", ".stp"))
        jobs.update({str(f): (str(f), None) for f in files})
    try:
        done = round_trip(jobs, out, args.page, label=args.label, workers=args.workers)
    except Late as why:
        sys.exit(str(why))
    print(tables(done, families, causes_too=args.part != "aside"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
