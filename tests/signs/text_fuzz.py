"""Scanner fuzz for whole dimension texts (#309, #310, #311): a text of texts.txt in a font, at the size and place that it has on a sheet, goes
through the kinds of damage of fuzz.py, all from one seed number. The judge (text_judge.py) looks at the letters and at the size that comes out.
Usage: python3 tests/signs/text_fuzz.py <built page> [--write]      the fixed seeds against known-text.json, for each pull request
       ... --all [--write]             each text in each font once, against the folder known-text-all; also writes target/signs/text-all.json
       ... --new 2000 [--start N]      new seeds, on main only: each find is printed with its seed, its smallest damage and the lines that make it
                                       a fixed case in found.txt. Never red
       ... --case "48213" or "48213[fold 0.25]"      one case again, exactly; its picture goes to target/signs/text-case.png
       ... --all --part 1/4            the first of four parts of --all, so that four jobs of the CI share it
       ... --jobs 2                    how many processes
Original code, no packages.
"""

import argparse
import collections
import functools
import json
import multiprocessing
import pathlib
import random
import re
import struct
import subprocess
import sys
import tempfile
import time

import damage
import fuzz
import paint
import red
import signs
import text_judge
import text_page
import text_rows
from text_judge import GRADES, WRONG

TEXTS, FACES = text_rows.every(), text_page.FACES
PER_KIND = 2


def fixed():
    """Two texts of each kind, in other fonts and damages: always the same seeds."""
    out = []
    for kind in text_rows.kinds():
        some = [i + 1 for i, row in enumerate(TEXTS) if row["kind"] == kind]
        out += [some[0], some[len(some) // 2] + len(TEXTS)][:PER_KIND]
    return tuple(sorted(out))


FIXED = (*fixed(), *red.found("text"))  # and what new seeds found on main
ALL = range(1, len(TEXTS) * len(FACES) + 1)  # each text in each font once
KNOWN = {"fixed": signs.HERE / "known-text.json", "all": signs.HERE / "known-text-all"}  # the second is a folder: one file for each cause
SAYS = {**{grade: grade for grade in GRADES}, WRONG: "WRONG without a mark"}
OUT = signs.HERE.parents[1] / "target/signs"
CHUNK = 24  # cases for one start of the reader
SMALL_LETTERS = {"x", "h", "g", "a", "m"}  # the single strokes have capitals only: a fit h6 is not set in them


def subject(seed):
    """What stands there, in which font, how high and how it lies. Seeds that follow each other go through the texts, then through the fonts."""
    luck, at = random.Random(f"{seed}/text"), seed - 1
    row = TEXTS[at % len(TEXTS)]
    face = FACES[(at + at // len(TEXTS)) % len(FACES)]
    if row["kind"] == "fit" and SMALL_LETTERS & set(row["text"]) and face in text_page.faces.CAD:
        face = luck.choice([f for f in FACES if f not in text_page.faces.CAD])
    way = luck.choice(("level",) * 5 + ("upright",) * 3 + ("slanted",) * 2)
    line = luck.choice(text_page.LINES)
    mm, angle = luck.choice(text_page.HEIGHTS), luck.choice((-60, -45, -30, -15, 15, 30, 45, 60))
    lies = f"slanted by {angle} degrees" if way == "slanted" else way
    stands = {"below": "its line close below", "gap": "in a gap of its line", "touching": "its line touches a letter"}[line]
    return {**row, "face": face, "mm": mm, "way": way, "line": line, "angle": angle, "name": f"{text_rows.shown(row['text'])} in {face}, {mm} mm, {lies}, {stands}"}


@functools.lru_cache(maxsize=64)
def clean(face, text, mm, way, line, angle):
    return text_page.sheet(face, text, mm, way, line, angle)


def picture(c, seed, steps):
    p, dpi = clean(c["face"], c["text"], c["mm"], c["way"], c["line"], c["angle"]), c.get("dpi", text_page.DPI)
    if dpi != text_page.DPI:  # the grid of text_table.py
        p = damage.shrunk(p, dpi / text_page.DPI, dpi / text_page.DPI)
    return fuzz.damaged(p, seed, steps)


def load(c, steps):
    """As in fuzz.py: how much of what a person can stand is used up. A point and other small parts are lost first."""
    is_fine = set(c["text"]) & set(".,'\"°±-+") or text_rows.is_stacked(c["text"])
    return fuzz.load({"sign": "point" if is_fine else ""}, steps)


def on_its_side(said, apart):
    """What was read of the text that is judged: the other one on the sheet is only there for the height of its letters."""
    a, b, d = apart
    def is_ours(at):
        return a * at[0] + b * at[1] + d > 0
    ours = [r for r in said["rows"] if is_ours(r["at"])]
    left = [x[:2] for x in said["left"] if is_ours(x[2]) and x[1] != "line"]
    beside = {r["text"] for r in said["rows"] if r not in ours} | {text_page.BESIDE}
    sizes = [without(s, beside, [r["text"] for r in ours] + [x[0] for x in left]) for s in said["sizes"] if is_ours(s["at"])]
    return {**said, "rows": ours, "sizes": sizes, "left": left}


def without(size, beside, ours):
    """A size without what it says of the other text: that is no mark of a letter that was misread. A hint that also names a text of ours stays."""
    hints = [h for h in size["hints"] if not any(text_judge.is_word(t, h) for t in beside) or any(text_judge.is_word(t, h) for t in ours if t != size["text"])]
    words = size["words"] or ""
    for t in beside:
        words = re.sub(rf"(?<!\w){re.escape(t)}(?!\w)", "", words)
    return {**size, "hints": hints, "words": words.strip(" .,") if words != (size["words"] or "") else size["words"]}


def part_said(job):
    """What the reader says of [(seed, chain, case)]."""
    folder, some = job
    head, grey, sides = [], bytearray(), []
    for seed, steps, c in some:
        p = picture(c, seed, steps)
        head.append({"w": p["w"], "h": p["h"], "width": p["width"], "height": p["width"] * p["h"] / p["w"], "at": len(grey)})
        grey += p["grey"]
        sides.append(p["apart"])
    words = json.dumps(head).encode()
    with tempfile.TemporaryDirectory() as place:
        pack = pathlib.Path(place) / "pack"
        pack.write_bytes(struct.pack("<I", len(words)) + words + grey)
        done = subprocess.run(["node", signs.HERE / "by_text.mjs", folder, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        raise RuntimeError(done.stderr)
    return [{**json.loads(line), "apart": side} for line, side in zip(done.stdout.splitlines(), sides, strict=True)]


class Reader:
    def __init__(self, folder, jobs):
        self.folder, self.pool = folder, multiprocessing.Pool(jobs)

    def said_of(self, some):
        jobs = [(self.folder, some[i:i + CHUNK]) for i in range(0, len(some), CHUNK)]
        return [said for part in self.pool.imap(part_said, jobs) for said in part]

    def asked(self, some):
        """[(seed, chain, case, grade, what was read)] of [(seed, chain)]. The case has both answers: `letters`, `size`, and the `cause` of a fault."""
        some = [(seed, steps, subject(seed)) for seed, steps in some]
        return [judged(seed, steps, c, said) for (seed, steps, c), said in zip(some, self.said_of(some), strict=True)]

    def shrunk(self, wrong):
        return fuzz.shrunk(None, wrong, lambda _, some: self.asked(some), load)


def judged(seed, steps, c, raw):
    said = on_its_side(raw, raw["apart"])
    letters, size = text_judge.of_letters(c, said), text_judge.of_size(c, said)
    grade = text_judge.worst((letters[0], size[0]))
    c = {**c, "letters": letters, "size": size, "cause": text_judge.cause(c, said) if grade not in GRADES[:3] else "", "read": text_judge.rows_read(c, said), "said": raw}
    return seed, steps, c, grade, f"{letters[1]} => {size[1]}"


def places(c):
    return " and ".join(name for name in ("letters", "size") if c[name][0] == WRONG)


def known_of(reader, results):
    """{cause: {"slice", "says", "tests": {seed: [what it is, where it is WRONG, the smallest damage, read then, read with all the damage]}}}"""
    wrong, out = [r for r in results if r[3] == WRONG], {}
    least = reader.shrunk(wrong)
    then = {seed: (c, shown) for seed, _, c, _, shown in reader.asked([(r[0], least[r[0]][0]) for r in wrong])}
    for seed, _, c, _, shown in wrong:
        small, read = then[seed]
        out.setdefault(small["cause"], {})[str(seed)] = [c["name"], places(small), fuzz.title(seed, least[seed][0]), read, shown]
    return {key: {"slice": number, "says": says, "tests": out[key]} for key, (number, says) in text_judge.CAUSES.items() if key in out}


def written(known):
    """{cause: its part of the list as JSON}, one seed on each line."""
    def say(x):
        return json.dumps(x, ensure_ascii=False)
    return {key: f"{say(key)}: {{\n \"slice\": {group['slice']},\n \"says\": {say(group['says'])},\n \"tests\": {{\n" + ",\n".join(f"  {say(seed)}: {say(row)}" for seed, row in group["tests"].items()) + "}}"
            for key, group in known.items()}


def right(c, steps):
    """What is right, in words, for a red line: the letters, and what they mean (texts.txt)."""
    means = {"?": "a question, nobody can know it", "-": "no size"}.get(c["means"], c["means"])
    return f"the letters {text_rows.shown(c['text'])}, and the size: {means} ({c['answer']}){'' if load(c, steps) <= 1 else '; or not known: nobody can be sure at this damage'}"


def compared(reader, results, known, command):
    """What differs from the list, also when it got better; and does the smallest damage of each still give the same answer?"""
    had = {int(seed): row for group in known.values() for seed, row in group["tests"].items()}
    out = []
    for seed, steps, c, grade, shown in results:
        name, row = f"{fuzz.title(seed, steps)}: {c['name']}", had.get(seed)
        if grade == WRONG and not row:
            out.append(red.said("NEW FAULT", name, f"{shown}: WRONG without a mark at the {places(c)}", right(c, steps), command(seed), "not WRONG, in no list"))
        elif grade == WRONG and shown != row[4]:
            out.append(red.said("CHANGED", name, f"{shown}: WRONG without a mark at the {places(c)}", right(c, steps), command(seed), f"WRONG without a mark, read {row[4]}"))
        elif grade != WRONG and row:
            out.append(red.said("BETTER", name, f"{shown}: {SAYS[grade]}", right(c, steps), command(seed), f"WRONG without a mark, read {row[4]}; {red.BETTER}"))
    out += [f"NO SUCH TEST any more: {seed}: {row[0]}: run with --write, that takes it off the list" for seed, row in had.items() if seed not in {r[0] for r in results}]
    for seed, steps, c, grade, shown in reader.asked([fuzz.parsed(row[2]) for row in had.values()]):
        if grade != WRONG or shown != had[seed][3]:
            known_is = f"WRONG without a mark, read {had[seed][3]}{f'; {red.BETTER}' if grade != WRONG else ''}"
            out.append(red.said("CHANGED at its smallest damage", f"{fuzz.title(seed, steps)}: {c['name']}", f"{shown}: {SAYS[grade]}", right(c, steps), command(fuzz.title(seed, steps)), known_is))
    return out


def summary(results):
    lines = []
    for place in ("letters", "size"):
        n = collections.Counter(r[2][place][0] for r in results)
        lines.append(f"{place}: " + ", ".join(f"{g} {n[g]}" for g in GRADES))
    n = collections.Counter(r[2]["cause"] for r in results if r[3] == WRONG)
    return "\n".join([*lines, "WRONG without a mark at one of both: " + (", ".join(f"{key} {k}" for key, k in n.most_common()) or "none")])


def one_case(reader, words, command):
    seed, steps = fuzz.parsed(words)
    _, _, c, grade, shown = reader.asked([(seed, steps)])[0]
    p = picture(c, seed, steps)
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "text-case.png").write_bytes(paint.png(p["w"], p["h"], p["grey"]))
    why = f", cause {c['cause']}" if c["cause"] else ""
    read = f"{shown}; letters {c['letters'][0]}, size {c['size'][0]}{why}; load {load(c, steps):.2f}, picture in target/signs/text-case.png"
    print(red.said(SAYS[grade], f"{fuzz.title(seed, steps)}: {c['name']}", read, right(c, steps), command(words)))


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("page")
    ask.add_argument("--write", action="store_true")
    ask.add_argument("--all", action="store_true")
    ask.add_argument("--new", type=int)
    ask.add_argument("--start", type=int)
    ask.add_argument("--case")
    ask.add_argument("--part")
    ask.add_argument("--jobs", type=int, default=2)
    given = ask.parse_args()
    which, of = (int(n) for n in (given.part or "1/1").split("/"))
    if given.part and (not given.all or given.write or not 1 <= which <= of):
        sys.exit("--part i/n goes with --all, and not with --write")
    begin, reader = time.monotonic(), Reader(given.page, given.jobs)

    def command(case):
        return red.again("text_fuzz.py", given.page, "--case", case)
    if given.case:
        one_case(reader, given.case, command)
        return
    first = given.start or random.SystemRandom().randrange(10**6, 10**9)
    seeds = range(first, first + given.new) if given.new else [seed for seed in ALL if seed % of == which - 1] if given.all else FIXED
    results = reader.asked([(seed, fuzz.chain(seed)) for seed in seeds])
    print(f"seeds {seeds[0]} to {seeds[-1]}, in {time.monotonic() - begin:.1f} s\n{summary(results)}")
    if given.all and not given.part:
        OUT.mkdir(parents=True, exist_ok=True)
        (OUT / "text-all.json").write_text(json.dumps(results, ensure_ascii=False, default=sorted), encoding="utf-8")
    file, faults = KNOWN["all" if given.all else "fixed"], []
    if given.new:
        for key, group in known_of(reader, results).items():
            print("\n".join(fuzz.found_lines("text", key, seed, row[2], row[0], f"{row[3]} (WRONG at the {row[1]})", command) for seed, row in group["tests"].items()))
    elif given.write:
        had = {seed for group in red.read_list(file).values() for seed in group["tests"]}
        red.gate("text-all" if given.all else "text", [(str(seed), f"{shown} ({c['name']})", None) for seed, _, c, grade, shown in results if grade == WRONG and str(seed) not in had])
        red.write_list(file, written(known_of(reader, results)))
    else:
        known = {key: {**group, "tests": {seed: row for seed, row in group["tests"].items() if int(seed) in set(seeds)}} for key, group in red.read_list(file).items()}
        faults = compared(reader, results, known, command)
        print("\n".join(faults))
    print(f"in {time.monotonic() - begin:.1f} s")
    if faults:
        sys.exit(f"{len(faults)} of {len(results)} seeds are not as {file.name} says")


if __name__ == "__main__":
    main()
