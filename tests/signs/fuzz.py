"""Scanner fuzz (#311): a sign or a number goes through 1 to 4 kinds of damage (damage.py), all from one seed number, and the letter reader of scans
says what it is. right, "not known", or WRONG: another sign, letter or number without a mark, which is a fault at every strength.
Usage: python3 tests/signs/fuzz.py <built page> [--write]      the fixed seeds against known-fuzz.json, for each pull request
       ... --new 5000 [--start N]      new seeds, on main only: each find is printed with its seed, its smallest damage and the line that makes
                                       it a fixed case in found.txt. Never red: a find is no change of the commit that it ran on
       ... --case "48213" or "48213[fold 0.25, jpeg 0.5]"      one case again, exactly; its picture goes to target/signs/case.png
Original code, no packages.
"""

import argparse
import collections
import functools
import json
import multiprocessing
import random
import re
import sys
import time

import damage
import every_cases
import every_judge
import every_page
import finish
import paint
import red
import signs
from answers import NONE, RIGHT, UNREADABLE, UNSURE, WRONG

KNOWN = signs.HERE / "known-fuzz.json"
FIXED = (*range(1, 601), *red.found("fuzz"))  # and what new seeds found on main
NUMBERS = (".250", "1.375", "12,5", "0.125", "3.2", "40", "10.5", ".06", "125", "1.250", "7,5", "2.75")
FINE = UNREADABLE["small"] | {"point", "circled-U"}  # signs with small parts: a person loses them at two thirds of the damage
WHY = {
    "point-lost": "The decimal point or comma disappears and nobody is told: the size is 10, 100 or 1000 times too large.",
    "number-changed": "A number becomes another one without a mark.",
    "sign-lost": "The sign that makes another thing of the number disappears, or becomes something that is no letter, without a mark.",
    "as-character": "The sign becomes a letter or a digit without a mark.",
    "as-other-sign": "The sign, or a letter, becomes another one without a mark.",
}


@functools.cache
def choices():
    """[(sign, part, text, sizes)]: what can be tried of each sign in a picture."""
    out = {}
    for c in every_cases.every():
        if c["door"] == "picture" and c["part"] in ("alone", "beside", "usual") and c["sign"] and c["by"] == "lines":
            out.setdefault(c["sign"], []).append((c["part"], c["text"], c["sizes"]))
    return out


def subject(seed):
    """What is drawn, by which hand: a case as every_cases.py has them."""
    luck = random.Random(f"{seed}/what")
    way, trouble = luck.choice(every_cases.HANDS)
    by = luck.choice(("lines", "hand", "font"))
    more = {"way": way, "trouble": trouble} if by == "hand" else {}
    if luck.random() < 0.3:
        text = luck.choice(NUMBERS)
        c = every_cases.case("picture", "number", "", by, f"{text} {'by hand' if by == 'hand' else 'as clean lines'}", text=text, sizes=(text,), **more)
        return {**c, "by": "hand" if by == "hand" else "lines", "name": f"the number {text}{' by hand' if by == 'hand' else ''}"}
    name = luck.choice(list(choices()))
    part, text, sizes = luck.choice(choices()[name])
    words = "by hand" if by == "hand" else "as clean lines"
    if by == "font":
        words, by, more = ("as clean lines", "lines", {}) if name in every_cases.WITH_NUMBER else every_cases.in_font(name)
    return every_cases.case("picture", part, name, by, f"{words}, {'alone' if part == 'alone' else 'beside 40' if part == 'beside' else 'in ' + text}", text=text, sizes=sizes, near=part == "beside", **more)


def chain(seed):
    luck = random.Random(f"{seed}/damage")
    return tuple((kind, luck.randint(1, 20) / 20) for kind in luck.sample(list(damage.KINDS), luck.choice((1, 1, 2, 2, 3, 4))))


def title(seed, steps):
    return f"{seed}[{', '.join(f'{kind} {s:g}' for kind, s in steps)}]"


def parsed(words):
    """(seed, chain) of a name; a seed alone has its own chain."""
    seed, _, rest = words.strip().partition("[")
    if not rest and "[" not in words:
        return int(seed), chain(int(seed))
    return int(seed), tuple((kind.strip(), float(s)) for kind, s in (part.strip().rsplit(" ", 1) for part in rest.rstrip("]").split(",") if part.strip()))


def load(c, steps):
    """How much of what a person can stand is used up; above 1 nobody can be sure any more. The limit of each kind was set by eye."""
    return sum(s / damage.KINDS[kind][2] for kind, s in steps) * (1.5 if c["sign"] in FINE else 1)


def clean(c):
    if c["part"] == "number":  # drawn as the 40 of a sheet without a sign
        return every_page.picture({**c, "part": "usual", "sign": "", "text": f"{c['text']}@"})
    return every_page.picture(c)


def damaged(p, seed, steps):
    for kind, s in steps:
        p = damage.KINDS[kind][1](p, s, random.Random(f"{seed}/{kind}"))
    return p


def picture(c, seed, steps):
    return damaged(clean(c), seed, steps)


def judged(c, said, is_readable=True):
    """(right, unsure or wrong; what was read). Not known is right when nobody can read it, and no fault when the damage is strong."""
    if c["part"] == "number":
        rows = [r for r in said["rows"] if r["text"]]
        shown = every_judge.normal(every_judge.answers.text_of(said).replace(" ", every_judge.SPACE))
        if not rows:
            grade = NONE
        elif any(r["doubts"] or r["notes"] for r in rows) or every_judge.UNKNOWN in shown:
            grade = UNSURE
        else:
            grade = RIGHT if shown.replace(",", ".").replace(every_judge.SPACE, "") == c["text"].replace(",", ".") else WRONG
        shown = shown or "nothing"
    else:
        grade, shown, _ = every_judge.of_picture(c, said)
        if grade == RIGHT and c["part"] == "alone" and signs.rows()[c["sign"]]["family"] == "letter in a circle or a frame":
            grade = with_its_letters(c, shown)
    if grade in (UNSURE, NONE):
        grade = UNSURE if is_readable else RIGHT
    return grade, shown.replace(" (marked)", "")


def with_its_letters(c, shown):
    """answers.py asks only whether a sign that is no size stays none. Here (LS) has to be LS: S is another sign, and nothing is not known."""
    got, own = ("".join(ch for ch in every_judge.normal(text) if ch.isalnum()) for text in ("" if shown in ("nothing", "a stroke") else shown, every_judge.inside(c)))
    if any(0x2460 <= ord(ch) < 0x2500 for ch in shown):
        return RIGHT  # Ⓜ itself, which answers.py has compared
    return UNSURE if not got else RIGHT if every_judge.answers.same(got, own, False) else WRONG


def wanted(c):
    """The text that stands in the picture."""
    return c["text"] if c["part"] == "number" else every_page.cell_of(c["text"]).replace("@", every_judge.itself(c)) if c["part"] == "usual" else (c["sizes"] or ("",))[0]


def right(c, steps):
    """What is right, in words, for a red line."""
    is_sure = load(c, steps) <= 1
    return f"{wanted(c) or every_judge.itself(c) or 'no letter and no digit'}, without a mark{'' if is_sure else ', or not known: nobody can be sure at this damage'}"


def cause(c, shown):
    want = wanted(c)
    digits, had = re.sub(r"\D", "", shown), re.sub(r"\D", "", want)
    has_point = any(ch in want for ch in ".,") or c["sign"] in ("point", "comma")
    if has_point and not re.search(r"[.,]", shown) and digits and (digits == had or c["part"] == "number"):
        return "point-lost"
    if c["part"] == "number" or (had and had != digits and len(digits) <= len(had)):
        return "number-changed"
    more = every_judge.characters(every_judge.normal(shown)) - every_judge.characters(every_judge.normal(want) + every_judge.inside(c))
    if more:
        return "as-character" if every_judge.is_misread(c, "x") else "as-other-sign"
    return "sign-lost" if c["part"] != "alone" and digits == had else "as-other-sign"


def part_said(job):
    folder, some = job
    return finish.by_page(folder, [picture(c, seed, steps) for seed, steps, c in some])


def said_of(folder, some):
    """What the reader says of [(seed, chain, case)], in the same order."""
    size = max(40, -(-len(some) // (8 * finish.JOBS)))
    jobs = [(folder, some[i:i + size]) for i in range(0, len(some), size)]
    if len(jobs) < 2:
        return [said for job in jobs for said in part_said(job)]
    with multiprocessing.Pool(finish.JOBS) as pool:
        return [said for part in pool.imap(part_said, jobs) for said in part]


def asked(folder, some):
    """[(seed, chain, case, grade, what was read)] of [(seed, chain)], in the same order."""
    some = [(seed, steps, subject(seed)) for seed, steps in some]
    return [(seed, steps, c, *judged(c, said, load(c, steps) <= 1)) for (seed, steps, c), said in zip(some, said_of(folder, some), strict=True)]


def smaller(steps):
    """The next smaller damages: one kind less, or one of them half as strong or a little weaker."""
    out = [steps[:i] + steps[i + 1:] for i in range(len(steps))]
    for i, (kind, s) in enumerate(steps):
        out += [(*steps[:i], (kind, t), *steps[i + 1:]) for t in {round(round(s * 10) / 20, 2), round(s - 0.05, 2)} if 0 < t < s]
    return out


def shrunk(folder, wrong, asked=asked, load=load):
    """{seed: (the smallest chain found that still gives a WRONG answer, what is read then)}. A sign that is WRONG when clean needs no damage.
    `asked`, `load`: for whole texts text_fuzz.py has its own."""
    now = {seed: (steps, shown) for seed, steps, _, _, shown in wrong}
    open_ = set(now)
    for seed, _, _, grade, shown in asked(folder, [(seed, ()) for seed in now]):
        if grade == WRONG:
            now[seed] = ((), shown)
            open_.discard(seed)
    while open_:
        better = {}
        for seed, steps, c, grade, shown in asked(folder, [(seed, less) for seed in sorted(open_) for less in smaller(now[seed][0]) if less]):
            if grade == WRONG and (seed not in better or load(c, steps) < load(c, better[seed][0])):
                better[seed] = (steps, shown)
        now.update(better)
        open_ = set(better)
    return now


def table(results):
    rows = collections.defaultdict(collections.Counter)
    for seed, steps, c, grade, _ in results:
        for key in (*(f"with {kind}" for kind, _ in steps), "a person can read it" if load(c, steps) <= 1 else "nobody can be sure", "numbers" if c["part"] == "number" else "signs"):
            rows[key][grade] += 1
    out = ["| damage | cases | right | not known | WRONG |", "|---|---|---|---|---|"]
    return "\n".join(out + [f"| {key} | {sum(n.values())} | {n[RIGHT]} | {n[UNSURE]} | {n[WRONG]} |" for key, n in sorted(rows.items())])


def known_of(folder, results):
    """{cause: {"says", "tests": {seed: [what it is, the smallest damage, read then, read with all the damage]}}}"""
    wrong, out = [r for r in results if r[3] == WRONG], {}
    least = shrunk(folder, wrong)
    for seed, _, c, _, shown in wrong:
        steps, then = least[seed]
        out.setdefault(cause(c, then), {})[str(seed)] = [c["name"], title(seed, steps), then, shown]
    return {key: {"says": WHY[key], "tests": out[key]} for key in WHY if key in out}


def written(known):
    def say(x):
        return json.dumps(x, ensure_ascii=False)
    parts = (f"{say(key)}: {{\n \"says\": {say(group['says'])},\n \"tests\": {{\n" + ",\n".join(f"  {say(seed)}: {say(row)}" for seed, row in group["tests"].items()) + "}}" for key, group in known.items())
    return "{\n" + ",\n".join(parts) + "\n}\n"


def compared(folder, results, known, command):
    """What differs from the list, also when it got better; and does the smallest damage of each still give the same answer?"""
    had = {int(seed): row for group in known.values() for seed, row in group["tests"].items()}
    out = []
    for seed, steps, c, grade, shown in results:
        name, row = f"{title(seed, steps)}: {c['name']}", had.get(seed)
        if grade == WRONG and not row:
            out.append(red.said("NEW FAULT", name, f"{shown}: WRONG without a mark", right(c, steps), command(seed), "right or not known, in no list"))
        elif grade == WRONG and shown != row[3]:
            out.append(red.said("CHANGED", name, f"{shown}: WRONG without a mark", right(c, steps), command(seed), f"WRONG without a mark, read {row[3]}"))
        elif grade != WRONG and row:
            out.append(red.said("BETTER", name, f"{shown}: {SAYS[grade]}", right(c, steps), command(seed), f"WRONG without a mark, read {row[3]}; {red.BETTER}"))
    out += [f"NO SUCH TEST any more: {seed}: {row[0]}: run with --write, that takes it off the list" for seed, row in had.items() if seed not in {r[0] for r in results}]
    for (seed, steps, c, grade, shown) in asked(folder, [parsed(row[1]) for row in had.values()]):
        if grade != WRONG or shown != had[seed][2]:
            known_is = f"WRONG without a mark, read {had[seed][2]}{f'; {red.BETTER}' if grade != WRONG else ''}"
            out.append(red.said("CHANGED at its smallest damage", f"{title(seed, steps)}: {c['name']}", f"{shown}: {SAYS[grade]}", right(c, steps), command(title(seed, steps)), known_is))
    return out


SAYS = {RIGHT: "right", UNSURE: "not known", NONE: "not read", WRONG: "WRONG without a mark"}


def found_lines(of, cause_is, seed, least, name, read, command):
    """A find of new seeds: what it is, and the two lines by hand that make it a fixed case."""
    return (f"FOUND, {cause_is}: {least}: {name}: read {read}\n    again: {command(least)}\n    to keep it, add to tests/signs/{red.FOUND.name}:        {of} | {seed} | <the commit of main that found it>\n"
            f"    and to tests/signs/{red.BY_HAND.name}: {of} | {seed} | <the cause>\n    then run with --write")


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("page")
    ask.add_argument("--write", action="store_true")
    ask.add_argument("--new", type=int)
    ask.add_argument("--start", type=int)
    ask.add_argument("--case")
    given = ask.parse_args()
    begin = time.monotonic()

    def command(case):
        return red.again("fuzz.py", given.page, "--case", case)
    if given.case:
        seed, steps = parsed(given.case)
        c = subject(seed)
        p = picture(c, seed, steps)
        out = signs.HERE.parents[1] / "target/signs"
        out.mkdir(parents=True, exist_ok=True)
        (out / "case.png").write_bytes(paint.png(p["w"], p["h"], p["grey"]))
        grade, shown = asked(given.page, [(seed, steps)])[0][3:]
        print(red.said(SAYS[grade], f"{title(seed, steps)}: {c['name']}", f"{shown}; load {load(c, steps):.2f}, picture in target/signs/case.png", right(c, steps), command(given.case)))
        return
    first = given.start or random.SystemRandom().randrange(10**6, 10**9)
    seeds = range(first, first + given.new) if given.new else FIXED
    results = asked(given.page, [(seed, chain(seed)) for seed in seeds])
    print(table(results))
    count = collections.Counter(r[3] for r in results)
    print(f"seeds {seeds[0]} to {seeds[-1]}: right={count[RIGHT]} not_known={count[UNSURE]} wrong={count[WRONG]}, in {time.monotonic() - begin:.1f} s")
    if given.new or given.write:
        known = known_of(given.page, results)
        print("\n".join(f"{key}: {len(group['tests'])}" for key, group in known.items()))
    if given.new:
        print("\n".join(found_lines("fuzz", key, seed, row[1], row[0], row[2], command) for key, group in known.items() for seed, row in group["tests"].items()))
    elif given.write:
        had = {seed for group in json.loads(KNOWN.read_text(encoding="utf-8")).values() for seed in group["tests"]}
        red.gate("fuzz", [(str(seed), f"{shown} ({c['name']})", None) for seed, _, c, grade, shown in results if grade == WRONG and str(seed) not in had])
        KNOWN.write_text(written(known), encoding="utf-8")
    else:
        faults = compared(given.page, results, json.loads(KNOWN.read_text(encoding="utf-8")), command)
        print("\n".join(faults))
        if faults:
            sys.exit(f"{len(faults)} of {len(results)} seeds are not as {KNOWN.name} says")
    print(f"in {time.monotonic() - begin:.1f} s")


if __name__ == "__main__":
    main()
