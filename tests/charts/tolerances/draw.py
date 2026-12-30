"""Draws the tolerance sheets (#301, skill 4) and writes beside each what every box of it knows:

    python3 -I tests/charts/tolerances/draw.py                     # all sheets in their first look, into target/charts
    python3 -I tests/charts/tolerances/draw.py b2 --look 3         # the sheets whose name begins with b2, in another look

Paper, letters, fonts and title block are those of tests/sheets. Original code, no packages.
"""

import argparse
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))

import words  # noqa: E402  (first: it knows the way to tests/sheets and adds the small letters)
import around  # noqa: E402
import beside  # noqa: E402
import shapes  # noqa: E402
from paper import Paper, around as box_around  # noqa: E402
from styles import Luck, looks  # noqa: E402
from title import MARGIN, Title, frame  # noqa: E402

SHEETS = [*beside.SHEETS, *around.SHEETS]
SCALE = {"inch": 72.0, "mm": 72 / 25.4}
PAPERS = {"inch": (792, 612), "mm": (842, 595)}  # Letter and A4
LOOKS = 8  # so many are read once a day
# The first look is the plainest one. Each later one takes what the luck of its number gives, and these letters.
LETTERS = [("helvetica", None), ("helvetica", None), ("font", None), ("helvetica", None), ("font", 0.4), ("helvetica", None), ("font", None), ("helvetica", None)]


def look_of(sheet, number):
    look = looks("tidy", Luck(f"tolerances/{sheet.name}/{number}"))
    look["letters"], look["hand"] = LETTERS[number % len(LETTERS)]
    if number == 0:
        look |= {"arrows": "fill", "arrow": 8, "spread": 0.17, "size": 9.5, "signs": "text", "thick": 1.4, "thin": 0.5, "gap": 2, "over": 4, "upright": True}
        look["words"] = "gap" if sheet.unit == "inch" else "above"  # as ASME and as ISO sheets have it
    look["size"] = min(look["size"], 10)
    look["arrow"] = min(look["arrow"], 8)
    look["zones"], look["angle_symbol"], look["border"] = False, False, 1.0
    look["title"] = "cells" if sheet.block else "strip"
    return look


def fields(sheet):
    units = sheet.says_unit or {"inch": "INCHES", "mm": "MM"}[sheet.unit]
    return [("TITLE", sheet.title), ("DWG NO", f"T{sheet.name[:3].rstrip('-').upper()}"), ("REV", "A"), ("SCALE", "1:1"), ("MATERIAL", "STEEL"),
            ("DIMENSIONS IN", units), ("PROJECTION", "THIRD ANGLE"), ("DRAWN", "BY A SCRIPT"), ("DATE", "2026-12-28"), ("SHEET", "1 OF 1")]


def cell(s, x, y, wide, high, text):
    s.line(x, y, x + wide, y, 0.6)
    s.line(x, y + high, x + wide, y + high, 0.6)
    s.line(x, y, x, y + high, 0.6)
    s.line(x + wide, y, x + wide, y + high, 0.6)
    s.put(x + 5, y + high / 2 - 3, text, 8)


def say_the_rest(s, sheet, title):
    """The field for tolerances beside the title block, the notes and the table in the lower left corner; gives how high all of it is."""
    top = title.high
    if sheet.block:
        wide = 190
        x, low = s.width - MARGIN - title.wide - wide, MARGIN
        s.path([(x, low), (x + wide, low), (x + wide, low + title.high), (x, low + title.high)], 0.7, close=True)
        for i, words_ in enumerate(sheet.block):
            s.put(x + 8, low + title.high - 16 - 16 * i, words_, 8.5)
    low = MARGIN + title.high + 8 if title.form == "strip" else MARGIN + 10
    if sheet.notes:
        for i, words_ in enumerate(sheet.notes):
            s.put(MARGIN + 12, low + 14 * (len(sheet.notes) - 1 - i), words_, 8.5)
        top = max(top, low - MARGIN + 14 * len(sheet.notes))
    if sheet.table:
        column, row, count = 70, 16, len(sheet.table)
        for i, cells in enumerate(sheet.table):
            y, wide = low + row * (count - 1 - i), 3 * column / len(cells)
            for j, text in enumerate(cells):
                cell(s, MARGIN + 12 + j * wide, y, wide, row, text)
        top = max(top, low - MARGIN + row * count)
    return top


def draw(sheet, number=0):
    """(the PDF, what each box knows) of one sheet in one look."""
    look = look_of(sheet, number)
    s = Paper(*PAPERS[sheet.unit], look)
    k = SCALE[sheet.unit]
    frame(s, look)
    title = Title(look, fields(sheet), s.width)
    title.draw(s, s.width - MARGIN, MARGIN)
    under = MARGIN + say_the_rest(s, sheet, title) + 8  # a little air, so that no name of a part touches the frame
    columns = sheet.columns
    count = -(-len(sheet.boxes) // columns)
    wide, high = (s.width - 2 * MARGIN) / columns, (s.height - MARGIN - under) / count
    truths = []
    for i, box in enumerate(sheet.boxes):
        x, y = MARGIN + (i % columns + 0.5) * wide, under + (count - 1 - i // columns + 0.5) * high
        # The dimension lines of two neighbours never lie on one line: else a reader has to ask which one a number belongs to.
        y += (0, -7, 7)[i % columns]
        name = "ABCDEFGHIJKL"[i]
        scaled = lambda n: n if box.shape == "wedge" else n * k
        if box.shape == "chain":
            put = shapes.chain(s, x, y, wide, [(scaled(long), said) for long, said, _ in box.parts])
        else:
            long, said, _ = box.parts[0]
            put = [shapes.SHAPES[box.shape](s, x, y, wide, scaled(long), said)]
        s.put(x - (0.42 if columns > 1 else 0.27) * wide, y - 56, f"{shapes.NAMES[box.shape]} {name}", 7)
        for j, ((_, said, truth), boxes) in enumerate(zip(box.parts, put), 1):
            number_of = f"{name}{j}" if len(box.parts) > 1 else name
            truths.append({"id": number_of, "form": box.form, "says": words.flat(said), **truth, "unit": "degree" if truth["kind"] == "angle" else sheet.unit,
                           "area": s.box_down(box_around(*boxes)), **({"trap": box.trap} if box.trap else {})})
        if box.trap:
            area = box_around(*put[0])
            at = ((area[0] + area[2] - s.wide(box.trap, 8)) / 2, area[3] + 6) if box.trap_at == "over" else (x - 0.42 * wide, y - 45)
            s.put(*at, box.trap, 8)
        # The place of the box on the page, for sizes that nobody has drawn there.
        for t in truths[-len(box.parts):]:
            t["place"] = s.box_down((x - wide / 2, y - high / 2, x + wide / 2, y + high / 2))
    known = {"sheet": sheet.name, "family": sheet.family, "look": number, "letters": look["letters"], "unit": sheet.unit, "about": sheet.about, "boxes": truths}
    return s.pdf(), known


def save(some, looks_, out):
    """Writes them; gives [(path of the PDF, what it knows)]."""
    out.mkdir(parents=True, exist_ok=True)
    made = []
    for sheet in some:
        for number in looks_:
            pdf, known = draw(sheet, number)
            path = out / (sheet.name + (f"-look{number}" if number else "") + ".pdf")
            path.write_bytes(pdf)
            path.with_suffix(".truth.json").write_text(json.dumps(known, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
            made.append((path, known))
    return made


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("names", nargs="*", help="the beginnings of names; none: all sheets")
    ask.add_argument("--look", type=int, default=0)
    ask.add_argument("--out", type=pathlib.Path, default=ROOT / "target/charts")
    said = ask.parse_args()
    some = [s for s in SHEETS if not said.names or s.name.startswith(tuple(said.names))]
    for path, known in save(some, [said.look], said.out):
        print(f"{path.name}: {len(known['boxes'])} sizes")


if __name__ == "__main__":
    main()
