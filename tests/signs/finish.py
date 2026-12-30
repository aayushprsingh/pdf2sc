"""Asks both readers one tiny sheet at a time (#311) and holds the answers against a list of what is known. Started by itself: the surface sign,
its text and its look-alikes, known-finish.json. every_sign.py uses the same run for all signs, with a kit of its own.
Usage: python3 tests/signs/finish.py <built page> <example program "sizes" of reader/> [--write] [--show <words of a name>] [--case <name>]
--write: writes what is known anew, by its cause; red.py says what it does not take. --case: one case alone. Original code, no packages.
"""

import argparse
import collections
import importlib
import json
import multiprocessing
import pathlib
import struct
import subprocess
import sys
import tempfile
import time
import types

import by_shape
import finish_cases
import finish_judge
import red
from finish_known import WHY, why

HERE = pathlib.Path(__file__).resolve().parent
KNOWN = HERE / "known-finish.json"
JOBS = 2


def by_page(folder, pictures):
    """What the letter reader of the page says to pictures (by_page.mjs). A picture can name another door of it, or say that it is a cell."""
    asked, grey = [], bytearray()
    for p in pictures:
        asked.append({"ask": p.get("ask", "letters"), "w": p["w"], "h": p["h"], "cap": p["cap"], "at": len(grey), "framed": p.get("framed", False)})
        grey += p["grey"]
    head = json.dumps(asked).encode()
    with tempfile.TemporaryDirectory() as place:
        pack = pathlib.Path(place) / "pack"
        pack.write_bytes(struct.pack("<I", len(head)) + head + grey)
        done = subprocess.run(["node", HERE / "by_page.mjs", folder, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr)
    return [json.loads(line) for line in done.stdout.splitlines()]


def part_asked(job):
    """[(case, grade, what was read, letters that nobody wrote)]. `pages`: the name of the module that makes the sheets; only a name can be sent
    to another process."""
    folder, program, some, pages, judges = job
    pages = importlib.import_module(pages)
    pdfs, pictures = ([c for c in some if c["door"] == door] for door in ("pdf", "picture"))
    said = {c["name"]: s for those, answers in ((pdfs, by_shape.read(program, [pages.pdf(c) for c in pdfs])), (pictures, by_page(folder, [pages.picture(c) for c in pictures])))
            for c, s in zip(those, answers, strict=True)}
    return [(c, *judges[c["door"]](c, said[c["name"]])) for c in some]


def asked(folder, program, every, pages="finish_page", judges=finish_judge.JUDGES):
    if len(every) < 400:
        return part_asked((folder, program, every, pages, judges))
    with multiprocessing.Pool(JOBS) as pool:
        got = {r[0]["name"]: r for some in pool.imap(part_asked, [(folder, program, every[i::4 * JOBS], pages, judges) for i in range(4 * JOBS)]) for r in some}
    return [got[c["name"]] for c in every]


def row_of(c):
    what = "no sign" if not c["sign"] else "surface sign with a text" if c["part"] == "text" else finish_cases.SIGNS[c["sign"]] + (" beside 40" if c["near"] else " alone")
    return f"{c['door']}: {what}"


def table(results, row=row_of, misread=finish_judge.is_misread):
    rows = collections.defaultdict(collections.Counter)
    for c, grade, _, extra in results:
        key = row(c)
        rows[key][grade] += 1
        rows[key]["sign"] += misread(c, extra)
    out = ["| sheets | tests | right | marked | not read | WRONG | sign read as a letter or digit |", "|---|---|---|---|---|---|---|"]
    for key, n in sorted(rows.items()):
        out.append(f"| {key} | {sum(n[g] for g in finish_judge.GRADES)} | " + " | ".join(str(n[g]) for g in (*finish_judge.GRADES, "sign")) + " |")
    return "\n".join(out)


def causes(c, grade, shown, extra, find=why):
    try:
        return find(c, grade, shown, extra)
    except ValueError as fault:
        print(fault, file=sys.stderr)
        return ["no cause yet"]


def known_of(results, whys=WHY, find=why):
    """The faults of today by their cause: {cause: {"says", "tests": {name: [grade, what was read]}}}"""
    out = {}
    for c, grade, shown, extra in results:
        if grade != "right":
            for cause in causes(c, grade, shown, extra, find):
                out.setdefault(cause, {})[c["name"]] = [grade, shown]
    return {cause: {"says": whys.get(cause, "Look at it, and name a cause for it."), "tests": out[cause]} for cause in (*whys, "no cause yet") if cause in out}


def written(now):
    """{cause: its part of the list as JSON}, one test on each line."""
    def say(x):
        return json.dumps(x, ensure_ascii=False)
    out = {}
    for cause, group in now.items():
        tests = ",\n".join("  " + say(name) + ": " + say(is_now) for name, is_now in group["tests"].items())
        out[cause] = say(cause) + ": {\n \"says\": " + say(group["says"]) + ",\n \"tests\": {\n" + tests + "}}"
    return out


def by_name(known):
    """{name: (what it is now, its causes)}"""
    out = {}
    for cause, group in known.items():
        for name, is_now in group["tests"].items():
            out.setdefault(name, (is_now, []))[1].append(cause)
    return out


def compared(now, known, results, kit, command):
    """What differs from the list, also when it got better: each case with what was read, what is right and the command that runs it alone."""
    now, known, of = by_name(now), by_name(known), {c["name"]: (c, shown) for c, _, shown, _ in results}
    out = []
    for name, is_now in now.items():
        before = known.get(name)
        if before == is_now:
            continue
        (grade, read), causes_now = is_now
        kind, was = "NEW FAULT", "right, in no list"
        if before:
            is_better = finish_judge.ORDER.index(grade) < finish_judge.ORDER.index(before[0][0])
            kind, was = ("BETTER" if is_better else "CHANGED"), f"{SAYS[before[0][0]]}, read {before[0][1]} ({' '.join(before[1])})" + (f"; {red.BETTER}" if is_better else "")
        out.append(red.said(kind, name, f"{read}: {SAYS[grade]} ({' '.join(causes_now)})", kit.right(of[name][0]), command(name), was))
    for name, (was, causes_then) in known.items():
        if name in of and name not in now:
            out.append(red.said("BETTER", name, f"{of[name][1]}: right", kit.right(of[name][0]), command(name), f"{SAYS[was[0]]}, read {was[1]} ({' '.join(causes_then)}); {red.BETTER}"))
        elif name not in of:
            out.append(f"NO SUCH TEST any more: {name}: run with --write, that takes it off the list")
    return out


SAYS = {"right": "right", "unsure": "marked, or a question", "none": "not read", "wrong": "WRONG without a mark"}
KIT = types.SimpleNamespace(every=finish_cases.every, pages="finish_page", judges=finish_judge.JUDGES, row=row_of, misread=finish_judge.is_misread, whys=WHY, why=why, results=None,
                            name="finish", script="finish.py", more=(), right=finish_judge.right, read=lambda _: red.read_list(KNOWN), write=lambda now: red.write_list(KNOWN, written(now)))


def one_case(given, kit, command):
    """One case alone, with all that came out."""
    one = [c for c in kit.every() if c["name"] == given.case]
    if not one:
        sys.exit(f"no case is called {given.case}; --show <words of a name> lists the names")
    c, grade, shown, extra = asked(given.page, given.sizes, one, kit.pages, kit.judges)[0]
    why_so = "" if grade == "right" else f" ({' '.join(causes(c, grade, shown, extra, kit.why))})"
    print(red.said(SAYS[grade].upper() if grade == "right" else SAYS[grade], c["name"], f"{shown}{f' [added {extra}]' if extra else ''}{why_so}", kit.right(c), command(c["name"])))


def main(kit=KIT):
    ask = argparse.ArgumentParser()
    ask.add_argument("page")
    ask.add_argument("sizes")
    ask.add_argument("--write", action="store_true")
    ask.add_argument("--show")
    ask.add_argument("--case")
    given = ask.parse_args()
    start = time.monotonic()

    def command(name):
        return red.again(kit.script, given.page, given.sizes, "--case", name)
    if given.case:
        return one_case(given, kit, command)
    results = asked(given.page, given.sizes, kit.every(), kit.pages, kit.judges)
    if given.show is not None:
        print("\n".join(f"{grade}: {c['name']}: {shown}{f' [added {extra}]' if extra else ''}" for c, grade, shown, extra in results if given.show in c["name"]))
        return
    print(table(results, kit.row, kit.misread))
    misread = [r for r in results if kit.misread(r[0], r[3])]
    right = sum(r[1] == "right" for r in results)
    digits = [r for r in misread if any(ch.isdigit() for ch in r[3])]
    silent = [r for r in misread if r[1] == "wrong"]
    print(f"\na sign read as a letter or a digit: {len(misread)}, of them {len(silent)} without a mark, {len(digits)} with a digit{', the first 20' if len(digits) > 20 else ''}:")
    print("\n".join(f"  {c['name']}: {shown}" for c, _, shown, _ in digits[:20]))
    print(f"tests={len(results)} right={right} sign_read_as_character={len(misread)}, in {time.monotonic() - start:.1f} s")
    now, names = known_of(results, kit.whys, kit.why), {c["name"] for c, *_ in results}
    if kit.results:
        kit.results.parent.mkdir(parents=True, exist_ok=True)
        kit.results.write_text(json.dumps([[c, *rest] for c, *rest in results], ensure_ascii=False), encoding="utf-8")
    known = kit.read(names)
    if given.write:
        was = by_name(known)
        new = [(c["name"], shown, None) for c, grade, shown, _ in results if grade == "wrong" and was.get(c["name"], (("",), []))[0][0] != "wrong"]
        red.gate(kit.name, new, now.get("no cause yet", {}).get("tests", ()))
        kit.write(now)
        return
    print("known, by cause: " + ", ".join(f"{cause} {len(group['tests'])}" for cause, group in now.items()))
    faults = compared(now, known, results, kit, command)
    print("\n".join(faults))
    if faults:
        sys.exit(f"{len(faults)} of {len(results)} tests are not as the list says")


if __name__ == "__main__":
    main()
