#!/usr/bin/env python3
"""Sorts all STEP files of a folder for the round trip (#8): simple enough or not, with the reason, and the family of each.
Simple: one closed body, only flat faces and cylinders, at most 60 faces. Writes one line for each file into --out, goes on
where it stopped, and prints only counts. Original code.
Usage: python3 tools/roundtrip/sort.py <folder> --out DIR [--workers 5]"""

import argparse
import hashlib
import json
import pathlib
import re
import sys
from collections import Counter

from bodies import plain
from cad import CadError, Late, found, limit, run
from family import aside, family, short
from journal import WORKERS, checksum, programs, work

MOST_FACES = 60
SEEN = pathlib.Path(__file__).with_name("library.json")
REPO = pathlib.Path(__file__).resolve().parents[2]
OTHER_LICENCE = re.compile(rb"licen[cs]e|copyright|\(c\)|all rights", re.I)


def blob(data):
    """The checksum that git gives a file."""
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def files_of(folder):
    return sorted(p for p in pathlib.Path(folder).rglob("*") if p.suffix.lower() in (".step", ".stp") and p.is_file() and ".git" not in p.parts)


def refuse_repo(out):
    """Results can name files: they stay outside of the repository, or below its target/, which git leaves out."""
    out = pathlib.Path(out).resolve()
    if out.is_relative_to(REPO) and not out.is_relative_to(REPO / "target"):
        sys.exit("--out must lie outside of the repository, or in its target/")
    return out


def reason(body):
    """Why one body is not simple, or None."""
    if not body.get("closed") or not body.get("volume_mm3"):
        return "body not closed"
    kinds = {k for k, n in body["face_types"].items() if n}
    if kinds - {"plane", "cylinder", "cone"}:
        return "free, ball or ring faces (threads are among them)"
    if "cone" in kinds:
        return "cones"
    if body["faces"] > MOST_FACES:
        return f"more than {MOST_FACES} faces"
    return None


def look(file):
    """The record of one file."""
    data = pathlib.Path(file).read_bytes()
    out = {"sha": blob(data), "bytes": len(data), "licence": bool(OTHER_LICENCE.search(data)), "simple": False}
    try:
        with limit():
            bodies = run([("inspect.measure", {})], start=file)[0]["bodies"]
            out.update(bodies=len(bodies), faces=sum(b["faces"] for b in bodies), closed=sum(bool(b.get("closed") and b.get("volume_mm3")) for b in bodies))
            if len(bodies) == 1:
                body = bodies[0]
                out["why"] = reason(body)
                out["shape"] = [body["faces"], round(body["volume_mm3"] or 0, 2), round(body["area_mm2"] or 0, 2)]
                if out["why"] is None:
                    faces, edges = run([("model.faces", {"body": body["name"]}), ("model.edges", {"body": body["name"]})], start=file)
                    out.update(simple=True, family=family(faces["faces"], edges["edges"]))
            else:
                out["why"] = "more than one body" if bodies else "no solid body"
    except Late:
        out["why"] = "not opened and measured within three minutes"
    except CadError as error:
        out.update(why="SolidCraft does not open or measure it", error=plain(str(error)))
    # What is not simple gets a coarse family, so that the same kinds stay together there too.
    out.setdefault("family", short(repr((out.get("bodies"), out.get("faces"), sorted(Counter(k for b in bodies for k, n in b["face_types"].items() for _ in range(n)).items()))) if out.get("bodies") else out["sha"]))
    return out


def sort(folder, out, workers=WORKERS):
    """{path below the folder: record}; the same shape in the same size counts only once as simple."""
    folder, out = pathlib.Path(folder).resolve(), refuse_repo(out)
    jobs = {str(f.relative_to(folder)): (str(f),) for f in files_of(folder)}
    records = work(jobs, look, out / "sorted.jsonl", workers, checksum(programs("sort"), found()))
    seen = set()
    for key in sorted(records):
        r = records[key]
        if r.get("state") == "our fault":
            r.update(simple=False, why="our program stopped", family=short(key), licence=False)
        if r.get("simple") and r["licence"]:
            r.update(simple=False, why="the file itself speaks of a licence")
        elif r.get("simple") and tuple(r["shape"]) in seen:
            r.update(simple=False, why="the same shape in the same size as another file")
        if r.get("simple"):
            seen.add(tuple(r["shape"]))
    return records


def aside_of(records):
    """The parts set aside, among the simple ones. Those of library.json were measured before the rule stood, and so was
    every file with the same shape in the same size."""
    first = {p["path"] for p in json.loads(SEEN.read_text(encoding="utf-8"))["parts"]}
    shapes = {tuple(records[k]["shape"]) for k in first if records.get(k, {}).get("shape")}
    seen = first | {k for k, r in records.items() if r.get("shape") and tuple(r["shape"]) in shapes}
    return aside({k: r for k, r in records.items() if r["simple"]}, seen)


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("folder", type=pathlib.Path)
    ask.add_argument("--out", type=pathlib.Path, required=True)
    ask.add_argument("--workers", type=int, default=WORKERS)
    args = ask.parse_args()
    print(found())
    records = sort(args.folder, args.out, args.workers)
    simple = [r for r in records.values() if r["simple"]]
    away = aside_of(records)
    print(f"{len(records)} files; {len(simple)} simple in {len({r['family'] for r in simple})} families")
    for what, says in (("size", "known shapes in other sizes"), ("shape", "shapes of their own")):
        mine = [k for k, v in away.items() if v == what]
        print(f"set aside, {says}: {len(mine)} parts in {len({records[k]['family'] for k in mine})} families")
    for why, n in Counter(r["why"] for r in records.values() if not r["simple"]).most_common():
        print(f"{n:6} {why}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
