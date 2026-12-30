"""Sheets to look at (#311), into target/signs. fuzz-1.pdf and fuzz-2.pdf: each number and each sign clean and in 8 kinds of damage, with what the
reader said below it. --kinds: fuzz-kinds.png, some signs in each kind of damage at four strengths, by which the limits of what a person can read were
set. Original code, no packages.
Usage: python3 tests/signs/fuzz_look.py <built page>      python3 tests/signs/fuzz_look.py --kinds [signs, parted by commas]
"""

import random
import sys

import damage
import every_cases
import every_page
import fuzz
import fuzz_table
import paint
from answers import RIGHT, UNSURE
from sheets import HIGH, WIDE, Book

OUT = fuzz_table.OUT
DOWN = 8
# What Helvetica does not have, in words.
IN_WORDS = {"⌒": "[arc]", "⌳": "[slope]", "⌲": "[taper]", "⍆": "[from]", "⍅": "[to]", "·": " "}


def damages(name):
    """Eight of the kinds, two of each group, at 1/4, 1/2, 3/4 and all of the strength; other ones for each sign."""
    luck, out = random.Random(f"{name}/book"), []
    for group in fuzz_table.GROUPS:
        out += luck.sample([kind for kind, (g, *_) in damage.KINDS.items() if g == group], 2)
    strengths = 2 * list(fuzz_table.STRENGTHS)
    luck.shuffle(strengths)
    return [((kind, s),) for kind, s in zip(out, strengths)]


def book(title, folder, some):
    out = Book(title)
    jobs = [(name, steps, c) for name, c in some for steps in ((), *damages(name))]
    said = iter(fuzz.said_of(folder, jobs))
    wide, high = (WIDE - 125) / 9, (HIGH - 48) / DOWN
    for i, (name, c) in enumerate(some):
        if i % DOWN == 0:
            out.page("clean, then in 8 damages (strength 0 to 1), and what the reader said")
        y = HIGH - 38 - (i % DOWN + 1) * high
        out.rule(30, y, WIDE - 20, y)
        out.text(30, y + high / 2, name, 7.5, most=82)
        for j, steps in enumerate(((), *damages(name))):
            x, p = 112 + j * wide, fuzz.picture(c, name, steps)
            k = min((wide - 6) / p["w"], (high - 26) / p["h"], 24 / p["cap"])
            out.picture(p, x, y + 20 + (high - 26 - p["h"] * k) / 2, k)
            grade, shown = fuzz.judged(c, next(said))
            for a, b in IN_WORDS.items():
                shown = shown.replace(a, b)
            words = "" if grade == RIGHT else "not known: " if grade == UNSURE else "WRONG: "
            out.text(x, y + 11, words + shown, 6, grade == RIGHT, most=wide + 8)
            out.text(x, y + 4, f"{steps[0][0]} {steps[0][1]:g}" if steps else "clean", 5.5, True)
    return out


def kinds(names, wide=1500):
    """One row for each kind: each sign at each strength, as large as it was scanned."""
    rows = []
    for kind, (_, act, _) in damage.KINDS.items():
        parts = []
        for name in names:
            c = every_cases.case("picture", "beside", name, "lines", "to look at", near=True, sizes=(every_cases.BECOMES.get(name, "40"),))
            clean = every_page.picture(c)
            for s in fuzz_table.STRENGTHS:
                p = act(clean, s, random.Random(f"{name}/{kind}/{s}"))
                k = max(1, round(clean["cap"] / p["cap"]))  # fewer dots are shown larger
                if k > 1:
                    p = {**p, "w": p["w"] * k, "h": p["h"] * k, "grey": b"".join(bytes(v for v in p["grey"][y * p["w"]:(y + 1) * p["w"]] for _ in range(k)) * k for y in range(p["h"]))}
                parts.append(p)
        rows.append(parts)
    high = max(p["h"] for r in rows for p in r) + 4
    grey = bytearray()
    for parts in rows:
        for y in range(high):
            line = b"".join((p["grey"][y * p["w"]:(y + 1) * p["w"]] if y < p["h"] else b"\xff" * p["w"]) + b"\xb0" * 3 for p in parts)
            grey += line[:wide].ljust(wide, b"\xff")
    return paint.png(wide, len(grey) // wide, bytes(grey))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    if sys.argv[1:2] == ["--kinds"]:
        names = sys.argv[2].split(",") if len(sys.argv) > 2 else ["diameter", "circled-M", "depth"]
        (OUT / "fuzz-kinds.png").write_bytes(kinds(names))
        return
    every = list(fuzz_table.cases().items())
    half = -(-len(every) // (2 * DOWN)) * DOWN
    for title, some in (("fuzz-1", every[:half]), ("fuzz-2", every[half:])):
        made = book(title, sys.argv[1], some)
        (OUT / f"{title}.pdf").write_bytes(made.pdf())
        print(f"{title}.pdf: {len(made.pages)} pages, {some[0][0]} to {some[-1][0]}")


if __name__ == "__main__":
    main()
