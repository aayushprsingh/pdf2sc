"""Slots, springs, dovetails, and sizes that stand in tables or in running text (#301). Where a table has several part sizes, nobody has said which one is
to be made: then the right answer is that no size is taken without a question. All shapes and values are made up. Original code, no packages.
"""

import math

from hand import THIN
from mark import dims, grid, know, letters, note, rig, told, words
from ink import MM
from single import drawer
from table import parts_of


@drawer("described")
def described(b, say="", hole=False):
    """The outline of a plate without sizes, and under it a sentence with all of them. Each part of the sentence between `~` is one answer; with ! it is none."""
    b.place(-20, 6)
    b.block(-16, -8, 16, 10)
    if hole:
        b.ring(0, 1, 6, centre=False)
    x1, y1, x2, y2 = b.frame
    x, y, i = x1 + 12, (y1 + y2) / 2 - 44, 0
    for row in say.split(" // "):
        u = x
        for piece in row.split(" ~ "):
            if piece.startswith("!"):
                box = b.other(u, y, piece[1:], "note", at="left")
            else:
                box = b.write(u, y, parts_of(piece), at="left")
                know(b, i, piece, box)
                i += 1
            u = box[2] + 3
        y -= 15


@drawer("sheet_side")
def sheet_side(b, thick, long=40, at="tail", say="", side=1):
    """A thin sheet from its side, with arrows from outside; the number stands beside a tail, over it, or at a leader."""
    b.place(-long / 2 * b.k - 8, 0)
    b.block(0, 0, long, thick)
    if at == "leader":
        x, y = b.on((long * 0.35, thick))
        note(b, (x, y), (x + 14, y + 30), say, {"points": [b.s.shown(*b.on((long * 0.35, v))) for v in (0, thick)]}, shoulder=4)
        return
    x = long if side > 0 else 0
    ends = (x, 0), (x, thick)
    tips, _ = rig(b, *ends, -16 * side, "out", "upright", tail=22, whole=False)
    u, v = tips[1]
    if at == "tail":
        box = b.write(u + 4, v + 16, parts_of(say), at="left")
    else:
        box = b.write(u, v + 29, parts_of(say))
    know(b, 0, say, box, points=ends, tips=tips)


@drawer("sizes_table")
def sizes_table(b, form="plain", say=""):
    """A bolt with letters for its lengths, and a table with one row for each part size. The rows of the table are the words, `;` between the cells."""
    rows = [r.split(" ; ") for r in say.split(" // ")]
    b.k = MM
    b.place(-20 * b.k, 44)
    b.shape((0, -5), (12, -5), (12, -3), (40, -3), (40, 3), (12, 3), (12, 5), (0, 5))
    if form in ("bolt", "head"):
        for (p, q), name in ((((0, -5), (12, -5)), "A"), (((12, -5), (40, -5)), "B")):
            tips, _ = rig(b, p, q, -14, extend=(True, True), whole=False)
            m = (tips[0][0] + tips[1][0]) / 2
            for x1, x2 in ((tips[0][0], m - 6), (m + 6, tips[1][0])):
                if x2 - x1 > 1:
                    b.s.line(x1, tips[0][1], x2, tips[0][1], THIN)
            b.other(m, tips[0][1], name, "letter")
    n = len(rows[0])
    wide = [40, *[min(44, 150 / (n - 1))] * (n - 1)]
    x1, _, x2, _ = b.frame
    x, top = (x1 + x2 - sum(wide)) / 2, b.on((0, -5))[1] - (40 if form == "head" else 26)
    if form == "span":  # the last column has one value for all rows, in the middle of its height
        short = [r[:-1] for r in rows]
        grid(b, x, top, wide[:-1], short, size=7)
        low = top - 13 * len(rows)
        u = x + sum(wide[:-1])
        b.s.path([(u, top), (u + wide[-1], top), (u + wide[-1], low), (u, low)], THIN)
        b.s.line(u, top - 13, u + wide[-1], top - 13, THIN)
        with letters(b, 7):
            b.other(u + wide[-1] / 2, top - 6.5, rows[0][-1], "table")
            b.other(u + wide[-1] / 2, (top - 13 + low) / 2, rows[1][-1], "table")
        return
    if form == "head":  # a head over two columns
        b.s.path([(x + wide[0], top), (x + wide[0], top + 13), (x + sum(wide), top + 13), (x + sum(wide), top)], THIN)
        b.s.line(x + sum(wide[:3]), top, x + sum(wide[:3]), top + 13, THIN)
        with letters(b, 7):
            for i, c in enumerate("AB"):
                b.other(x + wide[0] + (2 * i + 1) * wide[1], top + 6.5, c, "table")
    grid(b, x, top, wide, rows, size=7)


@drawer("slotted")
def slotted(b, middles, wide, say=""):
    """A slot as a note at its round end, and the distance of the middles of its ends as a length."""
    b.place(0, -10)
    m, r = middles / 2, wide / 2
    b.block(-m - r - 7, -wide * 0.5 - 6, m + r + 7, wide * 0.5 + 6)
    for side in (-1, 1):
        b.shape((-m, side * r), (m, side * r), close=False)
    b.ring(m, 0, wide, centre=False, start=-90, end=90)
    b.ring(-m, 0, wide, centre=False, start=90, end=270)
    for x in (-m, m):
        b.cross(x, 0, wide, 3)
    first, second = say.split(" // ")
    (x, y), t = b.on((m, 0)), math.radians(50)
    tip = x + r * b.k * math.cos(t), y + r * b.k * math.sin(t)
    note(b, tip, (tip[0] - 30, tip[1] + 34), first, b.circle(m, 0, wide), shoulder=4, side=-1)
    dims(b, (-m, -r), (m, -r), -34, second, 1, extend=(True, True))


@drawer("curved_slot")
def curved_slot(b, r, turn, wide, say=""):
    """A slot along a round line: its radius, its angle and its width."""
    b.place(-6, -44)
    a1, a2 = 90 - turn / 2, 90 + turn / 2
    on = lambda q, a: (q * math.cos(math.radians(a)), q * math.sin(math.radians(a)))
    for q in (r - wide / 2, r + wide / 2):
        b.ring(0, 0, 2 * q, centre=False, start=round(a1), end=round(a2))
    b.ring(*on(r, a1), wide, centre=False, start=round(a1 - 180), end=round(a1))
    b.ring(*on(r, a2), wide, centre=False, start=round(a2), end=round(a2 + 180))
    b.ring(0, 0, 2 * r, centre=False, width=0.35, start=round(a1), end=round(a2))
    b.cross(0, 0)
    first, second, third = say.split(" // ")
    (x, y), t = b.on((0, 0)), math.radians(84)
    long = r * b.k
    b.s.line(x, y, x + long * math.cos(t), y + long * math.sin(t), THIN)
    b.end(x + long * math.cos(t), y + long * math.sin(t), 84)
    know(b, 0, first, b.write(x + 10, y + long * 0.4, first, at="left"), circle=(0, 0, 2 * r))
    value, _, more = told(b, 1)
    b.angle((0, 0), (r + wide / 2 + 5) * b.k, a1, a2, parts_of(second), value, sides=False, **more)
    for a in (a1, a2):
        b.s.line(*b.on(on(r - wide / 2 - 1, a)), *b.on(on(r + wide / 2 + 7, a)), THIN)
    p, q = on(r - wide / 2, a2), on(r + wide / 2, a2)
    u, v = b.on(p), b.on(q)
    side = math.radians(a2 + 90)
    away = 26
    tips = [(k[0] + away * math.cos(side), k[1] + away * math.sin(side)) for k in (u, v)]
    for k, m in zip((u, v), tips):
        b.s.line(k[0] + 14 * math.cos(side), k[1] + 14 * math.sin(side), m[0] + 5 * math.cos(side), m[1] + 5 * math.sin(side), THIN)
    b.s.line(*tips[0], *tips[1], THIN)
    b.end(*tips[1], a2)
    b.end(*tips[0], a2 + 180)
    know(b, 2, third, b.write(tips[0][0] - 9, (tips[0][1] + tips[1][1]) / 2 - 2, third, at="right"), points=(p, q), tips=tips)


@drawer("dovetail")
def dovetail(b, wide, deep, turn, say=""):
    """A dovetail groove: its width at the sharp corners, its depth and its angle."""
    b.place(0, 0)
    first, second, third = say.split(" // ")
    w, top = wide / 2, 0
    narrow = w - deep / math.tan(math.radians(turn))
    b.shape((-w - 6, 0), (-narrow, 0), (-w, -deep), (w, -deep), (narrow, 0), (w + 6, 0), (w + 6, -deep - 5), (-w - 6, -deep - 5))
    dims(b, (-w, -deep), (w, -deep), -34, first, 0)
    dims(b, (w + 6, -deep), (w + 6, top), -20, second, 1, turn=0, extend=(False, True))
    value, _, more = told(b, 2)
    b.angle((-w, -deep), 32, 0, turn, parts_of(third), value, sides=False, out=11, text="outside", **more)


@drawer("spring")
def spring(b, d, free, say="", coils=9):
    """A spring from its side with its diameter and its length, and a list of what else it is."""
    b.place(-free / 2 * b.k - 28, 26)
    r = d / 2
    points = [(free * i / (2 * coils), r if i % 2 else -r) for i in range(2 * coils + 1)]
    b.shape(*points, close=False)
    first, second, *rows = say.split(" // ")
    b.shape((0, -r), (0, r), close=False)
    b.shape((free, -r), (free, r), close=False)
    dims(b, (0, -r), (free, -r), -22, first, 0)
    dims(b, (free, -r), (free, r), -22, second, 1, turn=0)
    for i, row in enumerate(rows):
        words(b, -88, -36 - 13 * i, row, size=8, at="left")


@drawer("with_table")
def with_table(b, *wides, say=""):
    """Lengths of a stepped part, and a table beside it that says the same again: sizes in both units, or the tolerance for each number of decimals.
    The cells stand after `;;`."""
    sizes, table = say.split(" ;; ")
    said = sizes.split(" // ")
    cells = [r.split(" ; ") for r in table.split(" // ")]
    total = sum(wides)
    b.place(-96, 30)
    step = 8 / b.k
    x = 0
    points = [(0, 0)]
    for i, w in enumerate(wides):
        x += w
        points += [(x, 0)] if i == len(wides) - 1 else []
    b.block(0, 0, total, 2 * step)
    x = 0
    for i, w in enumerate(wides):
        if i:
            b.shape((x, 0), (x, 2 * step), close=False)
        dims(b, (x, 0), (x + w, 0), -20 - 18 * (i % 2), said[i], i, text="over", extend=(True, True))
        x += w
    wide = [46] * len(cells[0])
    x1, _, x2, _ = b.frame
    grid(b, (x1 + x2 - sum(wide)) / 2 + 4, b.on((0, 0))[1] - 52, wide, cells, row=11.5, size=6.5)
