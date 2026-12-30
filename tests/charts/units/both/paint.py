"""Draws one sheet whose sizes stand there in inch and mm (#301, skill 3): the plate of ../draw.py, with two or three rows at a size, and a
table of conversions beside it. Paper, letters, views and title blocks are those of tests/sheets. Original code, no packages.
"""

import pathlib
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
from draw import PAPERS, SCALES, SMALLER, THREAD, UNDER, UnitPaper, block, plate, sleeve  # noqa: E402, F401
from drawn import View  # noqa: E402
from make import moved, placed  # noqa: E402
from paper import DIA, PM, around, pen  # noqa: E402, F401
from styles import Luck, looks  # noqa: E402
from title import MARGIN, Title, frame, notes  # noqa: E402

ROW, CELL = 12, 52  # of the table


class RowPaper(UnitPaper):
    """A paper with any number of rows at a size. `4X Ø` and THRU stand at the first row that is not in brackets."""

    def rows(self, words):
        if UNDER not in words:
            return [words]
        found = re.search(" THRU.*", words)
        words, tail = (words[:found.start()], found[0]) if found else (words, "")
        head = re.match(f"(?:\\d+X )?{DIA}?", words)[0]
        out = words[len(head):].split(UNDER)
        host = next((i for i, r in enumerate(out) if r[0] not in "[("), 0)
        sign = DIA if DIA in head else ""
        return [head + r + tail if i == host else r if r[0] in f"[({PM}R" else sign + r for i, r in enumerate(out)]

    def wide(self, words, size=None):
        return max(super(RowPaper, self).wide(r, size) for r in self.rows(words))

    def put(self, x, y, words, size=None, turn=0):
        size, long, boxes = size or self.size, self.wide(words, size), []
        for i, row in enumerate(self.rows(words)):
            right, down = (long - self.wide(row, size)) / 2, 1.5 * size * i
            at = (x + right, y - down) if not turn else (x + down, y + right)
            boxes.append(super().put(*at, row, size, turn))
        return around(*boxes)


def table(s, rows, x, low):
    """A table in a box, from its lower left corner."""
    wide, high = CELL * len(rows[0]), ROW * len(rows)
    for i in range(len(rows) + 1):
        s.line(x, low + i * ROW, x + wide, low + i * ROW, 0.7)
    for j in range(len(rows[0]) + 1):
        s.line(x + j * CELL, low, x + j * CELL, low + high, 0.7)
    for i, row in enumerate(rows):
        for j, words in enumerate(row):
            s.put(x + j * CELL + 5, low + high - (i + 1) * ROW + 3, words, 8)


def attempt(part, look, one, paper, times):
    k = times * (pen.MM if part.unit == "mm" else pen.INCH)
    luck, scratch, s = Luck(f"{one.name}/sheet"), RowPaper(*paper, look), RowPaper(*paper, look)
    asked = {n: [o for o in part.sizes if o.view == v] for n, v in (("front", "front"), ("right", "side"))}
    views = {n: View(scratch, part, n, asked[n], k) for n in asked}
    reach = {}
    for n, v in views.items():
        v.draw()
        reach[n] = scratch.reach
    at = placed(list(views), reach, look["space"], "third")
    whole = around(*(moved(reach[n], *at[n]) for n in views))
    title = Title(look, block(part, one.rows, luck, None), s.width)
    lines = max(12 * (len(one.notes) + 1) + 6 if one.notes else 0, ROW * len(one.table) + 6 if one.table else 0)
    strip = title.high if title.form == "strip" else 0
    low = MARGIN + (strip + lines if strip else max(title.high, lines)) + 10
    room = s.width - 2 * MARGIN - 16 - (whole[2] - whole[0]), s.height - MARGIN - 8 - low - (whole[3] - whole[1])
    if min(room) < 0:
        return None
    x, y = MARGIN + 8 + room[0] / 2 - whole[0], low + room[1] / 2 - whole[1]
    frame(s, look)
    title.draw(s, s.width - MARGIN, MARGIN)
    if one.notes:
        notes(s, one.notes, MARGIN + 10, MARGIN + 8 + strip)
    if one.table:
        table(s, one.table, MARGIN + (250 if one.notes else 10), MARGIN + 8 + strip)
    for n, v in views.items():
        v.s, v.x, v.y = s, at[n][0] + x, at[n][1] + y
        v.draw()
    s.printed = SMALLER  # then the lines have no usual scale, which would be one more sign of the unit
    return s


def draw(one):
    """The sheet for one row of pairs.py."""
    look = {**looks("no-unit", Luck(one.name)), "signs": "text", "letters": "helvetica", "upright": False}  # two long texts side by side would run together
    most = max(w.count(UNDER) for w in one.words.values())
    if most:  # the first row stands above an unbroken line, the others under it
        look.update(words="above", step=max(look["step"], 30 + 14 * most), first=22 + 14 * most)
    if one.close:  # the rows of dimensions stand so near that two numbers look like one size
        look.update(words="above", step=1.7 * look["size"], arrows="slash")
    part, _ = {"plate": plate, "sleeve": sleeve}[one.shape](one.unit, one.values, lambda name, value: one.words[name])
    for paper in PAPERS[one.unit][1 if one.close else 0:]:  # the smaller of the two needs room for its number
        for times, _ in SCALES[one.unit]:
            if s := attempt(part, look, one, paper, times):
                return s
    raise ValueError(f"{one.name}: no paper has room for it")
