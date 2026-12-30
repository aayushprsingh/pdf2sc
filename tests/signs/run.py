"""Reads each sign of the list, one picture or one group of strokes at a time, and holds the answers against a list of what is known (#301, #311).
Usage: python3 tests/signs/run.py <built page> <example program "sizes" of reader/> [--large | --share] [--write] [--only <sign>] [--case <name>] [--jobs 2]
Without --large: the small set, held case by case against known.json. --large: all, held by the counts of each sign at each door against known-large.json.
--share: one of four of all, always the same ones, against known-share.json, for each pull request. --case: one case alone.
--write: writes the list anew, and the tables into target/signs; red.py says what it does not take. Original code, no packages.
"""

import argparse
import collections
import json
import multiprocessing
import pathlib
import struct
import subprocess
import sys
import tempfile
import time
import zlib

import answers
import by_shape
import cases
import red
import signs
import tables

HERE = pathlib.Path(__file__).resolve().parent
CHUNK = 1500
SHARE = 4  # one of so many cases of the large set runs with each pull request
SHOWN = 6  # cases that a red row of counts names
SAYS = {"right": "right", "unsure": "marked, or a question", "none": "not read", "wrong": "WRONG without a mark"}


def by_page(folder, chunk):
    """Asks the page's reader (by_page.mjs) about pictures and strokes."""
    asked, bytes_of, at = [], [], 0
    for c in chunk:
        if c["door"] == "strokes":
            asked.append({"ask": "strokes", "strokes": [points for _, points in cases.strokes(c)]})
            continue
        p = cases.picture(c)
        asked.append({"ask": "symbol" if c["door"] == "symbol" else "letters", "w": p["w"], "h": p["h"], "cap": p["cap"], "at": at, "framed": c["sign"].startswith("circled-")})
        bytes_of.append(p["grey"])
        at += len(p["grey"])
    head = json.dumps(asked).encode()
    with tempfile.TemporaryDirectory() as place:
        pack = pathlib.Path(place) / "pack"
        pack.write_bytes(b"".join([struct.pack("<I", len(head)), head, *bytes_of]))
        done = subprocess.run(["node", HERE / "by_page.mjs", folder, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr)
    return [json.loads(line) for line in done.stdout.splitlines()]


def work(job):
    """One chunk of cases: [(case, grade, taken for)]."""
    folder, program, chunk = job
    if chunk[0]["door"] in ("beside", "filled"):
        said = by_shape.read(program, [cases.page(c) for c in chunk])
    else:
        said = by_page(folder, chunk)
    if len(said) != len(chunk):
        raise RuntimeError(f"{len(chunk)} cases, {len(said)} answers")
    return [(c, *answers.JUDGES[c["door"]](c, s)) for c, s in zip(chunk, said)]


def jobs_of(all_cases, folder, program, size):
    """Chunks of one kind each; like doors together."""
    kinds = collections.defaultdict(list)
    for c in all_cases:
        kinds[c["door"] in ("beside", "filled")].append(c)
    # Every n-th one, so that the chunks take equally long.
    for some in kinds.values():
        n = -(-len(some) // size)
        yield from ((folder, program, some[i::n]) for i in range(n))


def counted(results):
    """{door/sign: [right, unsure, none, wrong]}"""
    out = {}
    for c, grade, _ in results:
        out.setdefault(f"{c['door']}/{c['sign']}", [0] * 4)[answers.GRADES.index(grade)] += 1
    return dict(sorted(out.items()))


def not_right(results):
    """{door/sign: {case: grade}} of the cases that are not right: the small set is held case by case."""
    out = {}
    for c, grade, _ in results:
        if grade != answers.RIGHT:
            out.setdefault(f"{c['door']}/{c['sign']}", {})[cases.title(c)] = grade
    return out


def block(kind, c, grade, taken, command, known=""):
    return red.said(kind, cases.title(c), f"{taken}: {SAYS[grade]}", answers.right(c), command(cases.title(c)), known)


def by_case(results, known, command):
    """The small set against its list, case by case: also a case that got better is told."""
    out, seen = [], set()
    for c, grade, taken in results:
        key, title = f"{c['door']}/{c['sign']}", cases.title(c)
        seen.add(title)
        was = known.get(key, {}).get("cases", {}).get(title, answers.RIGHT)
        if was != grade:
            is_better = answers.GRADES.index(grade) < answers.GRADES.index(was)
            kind = "BETTER" if is_better else "NEW FAULT" if was == answers.RIGHT else "CHANGED"
            out.append(block(kind, c, grade, taken, command, f"{SAYS[was]}{f'; {red.BETTER}' if is_better else ''}"))
    gone = [title for row in known.values() for title in row.get("cases", {}) if title not in seen]
    return out + [f"NO SUCH TEST any more: {title}: run with --write, that takes it off the list" for title in gone]


def by_count(results, now, known, command):
    """A large set against its list, which has counts for each sign at each door: the cases of a row that differs are named, the WRONG ones first."""
    out = []
    for key, n in now.items():
        want = known.get(key, {"is": [sum(n), 0, 0, 0]})["is"]
        if n == want:
            continue
        is_better = n[3] <= want[3] and n[0] >= want[0]
        out.append(f"{'BETTER' if is_better else 'WORSE'}: {key}: right, marked, not read, WRONG are {n}, the list has {want}{f'; {red.BETTER}' if is_better else ''}")
        some = sorted((r for r in results if f"{r[0]['door']}/{r[0]['sign']}" == key and r[1] != answers.RIGHT), key=lambda r: -answers.GRADES.index(r[1]))
        out += [block("one of them", c, grade, taken, command) for c, grade, taken in some[:SHOWN]]
        out += [f"    and {len(some) - SHOWN} more that are not right: --only {key.split('/', 1)[1]} lists them"] * (len(some) > SHOWN)
    return out + [f"NO SUCH TEST any more: {key}: run with --write, that takes it off the list" for key in known if key not in now]


def new_wrong(results, now, known, is_small):
    """What --write may not take alone (red.py): a case, or a row of counts, with more WRONG answers than the list has."""
    if is_small:
        return [(cases.title(c), taken, None) for c, grade, taken in results
                if grade == answers.WRONG and known.get(f"{c['door']}/{c['sign']}", {}).get("cases", {}).get(cases.title(c)) != answers.WRONG]
    return [(key, f"{n[3]} WRONG answers, the list has {known.get(key, {'is': [0] * 4})['is'][3]}", n[3]) for key, n in now.items() if n[3] > known.get(key, {"is": [0] * 4})["is"][3]]


def in_share(c):
    return zlib.crc32(cases.title(c).encode()) % SHARE == 0


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("page")
    ask.add_argument("sizes")
    ask.add_argument("--large", action="store_true")
    ask.add_argument("--share", action="store_true")
    ask.add_argument("--write", action="store_true")
    ask.add_argument("--only")
    ask.add_argument("--case")
    ask.add_argument("--jobs", type=int, default=2)
    given = ask.parse_args()
    start = time.monotonic()
    is_large = given.large or given.share
    chosen = [c for c in (cases.large() if is_large or given.case else cases.small()) if given.only in (None, c["sign"]) and given.case in (None, cases.title(c))]
    chosen = [c for c in chosen if in_share(c)] if given.share and not given.case else chosen
    if not chosen:
        sys.exit("no such case: --only <sign> lists the cases of a sign with their names")
    size = CHUNK if is_large else -(-len(chosen) // (2 * given.jobs))
    jobs = list(jobs_of(chosen, given.page, given.sizes, max(1, size)))
    results = []
    with multiprocessing.Pool(given.jobs) as pool:
        for i, some in enumerate(pool.imap_unordered(work, jobs), 1):
            results += some
            if is_large and not given.case:
                print(f"{i} of {len(jobs)} parts, {time.monotonic() - start:.0f} s", file=sys.stderr, flush=True)
    order = {cases.title(c): i for i, c in enumerate(chosen)}
    results.sort(key=lambda r: order[cases.title(r[0])])

    def command(title):
        return red.again("run.py", given.page, given.sizes, "--case", title)
    if given.case:
        print("\n".join(block(SAYS[grade], c, grade, taken, command) for c, grade, taken in results))
        return
    now, file = counted(results), HERE / ("known-share.json" if given.share else "known-large.json" if given.large else "known.json")
    print(tables.short(results))
    print(f"{len(results)} cases in {time.monotonic() - start:.0f} s")
    if given.only:
        print("\n".join(f"{grade}: {cases.title(c)}: {taken}" for c, grade, taken in results))
        return
    known = json.loads(file.read_text(encoding="utf-8"))["known"] if file.exists() else {}
    if given.write and given.share:
        sys.exit("--write needs --large: it writes the list of the share too")
    if given.write:
        red.gate("large" if given.large else "small", new_wrong(results, now, known, not given.large))
        file.write_text(tables.known(now, None if given.large else not_right(results)), encoding="utf-8")
        if given.large:
            signs.write_read(tables.read_today(results))
            (HERE / "known-share.json").write_text(tables.known(counted([r for r in results if in_share(r[0])])), encoding="utf-8")
        out = HERE.parents[1] / "target/signs"
        out.mkdir(parents=True, exist_ok=True)
        (out / ("large.md" if given.large else "small.md")).write_text(tables.long(results), encoding="utf-8")
        rows = [[cases.title(c), c, grade, taken] for c, grade, taken in results]
        (out / ("large.json" if given.large else "small.json")).write_text(json.dumps(rows, ensure_ascii=False), encoding="utf-8")
        return
    faults = by_count(results, now, known, command) if is_large else by_case(results, known, command)
    print("\n".join(faults))
    if faults:
        sys.exit(f"{len(chosen)} cases, and not all are as {file.name} says")


if __name__ == "__main__":
    main()
