"""Two books of the text fuzz to look at (#309, #310, #311), into target/. text-fuzz-1.pdf: texts of each kind, clean and in four damages.
text-fuzz-2.pdf: one text in each font, the same way. Below each picture stands what was read. Made up, no drawing. Original code, no packages.
Usage: python3 tests/signs/text_look.py <built page> [--jobs N]
"""

import argparse
import random

import damage
import text_fuzz
import text_judge
import text_rows
from fuzz_table import GROUPS
from sheets import HIGH, WIDE, Book
from text_judge import GRADES

OUT = text_fuzz.OUT.parent
DOWN = 6
IN_FONTS = "4X Ø.250 ±.002"  # digits, a point, Ø, X and ± in one text
EACH = 4  # texts of each kind
SAYS = dict(zip(GRADES, ("right", "right, asks", "not known", "wrong, asks", "WRONG")))


def damages(name):
    """One kind of each group (scanner, copy, paper, file), at 1/4, 1/2, 3/4 and all of the strength; other ones for each text."""
    luck, strengths = random.Random(f"{name}/book"), [0.25, 0.5, 0.75, 1.0]
    luck.shuffle(strengths)
    return [((luck.choice([kind for kind, (g, *_) in damage.KINDS.items() if g == group]), s),) for group, s in zip(GROUPS, strengths)]


def case(row, face, line="below"):
    return {**row, "face": face, "mm": 3.5, "way": "level", "line": line, "angle": 0, "name": f"{row['text']} in {face}"}


def by_kind():
    """[(label, small label, case)]: some texts of each kind, the font changes from one to the next."""
    out, faces = [], ("plain", "cad", "stencil-round", "narrow", "cad-slanted", "mono", "slanted")
    for kind in text_rows.kinds():
        some = [r for r in text_rows.every() if r["kind"] == kind]
        step = max(1, len(some) // EACH)
        for r in some[::step][:EACH]:
            face = faces[len(out) % len(faces)]
            face = "plain" if kind == "fit" and face.startswith("cad") else face
            out.append((text_rows.shown(r["text"]), f"{kind}; {face}", case(r, face, text_fuzz.text_page.LINES[len(out) % 3])))
    return out


def by_font():
    row = {**text_rows.by_text("2X Ø.250 ±.002"), "text": IN_FONTS, "facts": text_rows.facts_of("dia 0.25 x4 tol 0.002 -0.002")}
    return [(face, IN_FONTS, case(row, face)) for face in text_fuzz.FACES]


def book(title, words, reader, some):
    out = Book(title)
    jobs = [(name + small, steps, c) for name, small, c in some for steps in ((), *damages(name + small))]
    said = iter(reader.said_of(jobs))
    wide, high = (WIDE - 125) / 5, (HIGH - 48) / DOWN
    for i, (name, small, c) in enumerate(some):
        if i % DOWN == 0:
            out.page(words)
        y = HIGH - 38 - (i % DOWN + 1) * high
        out.rule(30, y, WIDE - 20, y)
        out.text(30, y + high / 2, name, 7.5, most=82)
        out.text(30, y + high / 2 - 10, small, 5.5, True, most=82)
        for j, steps in enumerate(((), *damages(name + small))):
            x, p = 116 + j * wide, text_fuzz.picture(c, name + small, steps)
            k = min((wide - 6) / p["w"], (high - 34) / p["h"])
            out.picture(p, x, y + 30, k)
            one = next(said)
            one = text_fuzz.on_its_side(one, one["apart"])
            letters, size = text_judge.of_letters(c, one), text_judge.of_size(c, one)
            out.text(x, y + 20, f"{steps[0][0]} {steps[0][1]:g}" if steps else "clean", 5.5, True)
            out.text(x, y + 12, f"letters {SAYS[letters[0]]}: {letters[1]}", 5.5, letters[0] == GRADES[0], most=wide)
            out.text(x, y + 4, f"size {SAYS[size[0]]}: {size[1]}", 5.5, size[0] == GRADES[0], most=wide)
    return out


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("page")
    ask.add_argument("--jobs", type=int, default=2)
    given = ask.parse_args()
    reader = text_fuzz.Reader(given.page, given.jobs)
    for title, words, some in (("text-fuzz-1", "each kind of text, clean and damaged (strength 0 to 1), and what was read", by_kind()),
                               ("text-fuzz-2", "one text in each font, clean and damaged, and what was read", by_font())):
        made = book(title, words, reader, some)
        (OUT / f"{title}.pdf").write_bytes(made.pdf())
        print(f"{title}.pdf: {len(made.pages)} pages, {len(some)} texts")


if __name__ == "__main__":
    main()
