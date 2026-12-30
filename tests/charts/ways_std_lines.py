"""Lengths, chains and tables of places as the drawing standards allow them (#301, STANDARDS.md). All shapes and values are made up. Original code,
no packages.
"""

import math

from hand import CHAIN, THIN
from mark import dims, grid, know, letters, note, ray, told, words
from single import drawer
from table import parts_of


@drawer("gapped")
def gapped(b, first, second, start=14, say=""):
    """The extension line of the outer size is broken where it crosses the arrow of the inner one: `gapped 30 28 say=30 // 28`."""
    whole = start + second
    b.place(-whole / 2 * b.k, 8)
    b.shape((0, 0), (first, 0), (first, 4), (whole, 4), (whole, 12), (start, 12), (start, 15), (0, 15))
    inner, outer = say.split(" // ")
    dims(b, (0, 0), (first, 0), -20, inner, 0, slide=-20)
    x, y = b.on((start, 0))
    for y1, y2 in ((-3, -15), (-25, -47)):
        b.s.line(x, y + y1, x, y + y2, THIN)
    dims(b, (start, 0), (whole, 4), -42, outer, 1, way="level", extend=(False, True))


@drawer("thick_lines")
def thick_lines(b, *places, form="pipe", side=0, say=""):
    """A pipe or a frame of bars as thick lines. `pipe 50 30`: along x and then up; `form=wall`: from a wall to a short stroke beside the pipe;
    `form=frame`: a triangle of bars, their lengths written along them without a dimension line; `form=bend`: a sharp corner that means a bend."""
    s, width = b.s, 2.6
    rows = say.split(" // ")
    if form == "wall":
        (wide,) = places
        b.place(-wide / 2 * b.k, -34)
        b.shape((0, 0), (0, 30), close=False)
        b.hatch((-3, 0), (0, 0), (0, 30), (-3, 30))
        b.shape((wide + 1.6, 0), (wide + 1.6, 30), close=False, width=width)
        x, y = b.on((wide, 15))
        s.line(x, y - 6, x, y + 6, 0.8)
        dims(b, (0, 15), (wide, 15), 0.001, rows[0], extend=(False, False))
        return
    if form == "frame":
        a, h = places
        b.place(-a / 2 * b.k, -34)
        corners = (0, 0), (a, 0), (a / 2, h)
        for p, q in zip(corners, corners[1:] + corners[:1]):
            b.shape(p, q, close=False, width=width)
        x, y = b.on((a / 2, 0))
        know(b, 0, rows[0], b.write(x, y - 9, rows[0]), points=((0, 0), (a, 0)))
        return
    a, h = places
    b.place(-a / 2 * b.k, -30)
    if form == "bend":
        t = math.radians(h)
        end = a + 26 * math.cos(t), 26 * math.sin(t)
        b.shape((0, 0), (a, 0), end, close=False, width=width)
        b.s.line(*b.on((a + 2, 0)), *b.on((a + 24, 0)), THIN)
        x, y = b.on((a, 0))
        note(b, (x, y), (x - 24, y + 40), rows[0], {}, side=-1, shoulder=5)
        value, _, more = told(b, 1)
        b.angle((a, 0), 50, 0, h, parts_of(rows[1]), value, sides=False, **more)
        return
    b.shape((0, 0), (a, 0), (a, h), close=False, width=width)
    dims(b, (0, 0), (a, 0), -24, rows[0], 0)
    dims(b, (a, 0), (a, h), -24, rows[1], 1, turn=0)
    if len(rows) > 2:
        x, y = b.on((a * 0.4, 0))
        note(b, (x, y), (x + 6, y + 44), rows[2], shoulder=5, side=-1, first=2)


@drawer("pipe_3d")
def pipe_3d(b, long, high, say=""):
    """A pipe in a pictorial view that runs along no axis: a thin hatched triangle shows its two parts."""
    b.place(-56, -34)
    corners = (0, 0), (long, 0), (long, high)
    b.shape((-16, 0), (0, 0), (long, high), (long + 8, high), close=False, width=2.6)
    b.shape(*corners, width=THIN)
    b.hatch(*corners, step=5)
    first, second = say.split(" // ")
    dims(b, (0, 0), (long, 0), -20, first, 0)
    dims(b, (long, 0), (long, high), -18, second, 1, turn=0)


# Places in tables
@drawer("xy_table")
def xy_table(b, say="", corner=(4, 4)):
    """Holes with letters and a table of their places: `HOLE ; X ; Y ; SIZE // B1 ; 6 ; 8 ; Ø5`. The head says which column is what: +X, -X, +Y and
    -Y are the sides of a zero in the middle. Each number of a place and each size is an answer, row by row."""
    head, *rows = [r.split(" ; ") for r in say.split(" // ")]
    signed = "+X" in head
    b.place(-98 if not signed else -62, -10 if not signed else 8)
    wide, high = 34, 26
    low = (0, 0) if not signed else (-wide / 2, -high / 2)
    b.block(*low, low[0] + wide, low[1] + high)
    if signed:
        b.axis((-wide / 2 - 2, 0), (wide / 2 + 2, 0))
        b.axis((0, -high / 2 - 2), (0, high / 2 + 2))
    x, y = b.on(low)
    with letters(b, 7):
        b.other(x - 8, y + 34, "Y", "axis") if not signed else None
        b.other(x + 40, y - 9, "X", "axis") if not signed else None
    boxes = grid(b, b.frame[0] + 116, b.on((0, low[1] + high))[1] + 8, [96 / len(head)] * len(head), [head, *[[""] * len(head) for _ in rows]], row=14, size=7 if len(head) < 5 else 6)
    i = 0
    for row, line in zip(rows, boxes[1:]):
        place = {"X": 0.0, "Y": 0.0}
        for name, cell in zip(head, row):
            if name[-1] in place and cell != "-":
                place[name[-1]] += float(cell.replace(",", ".")) * (-1 if name[0] == "-" else 1)
        p = place["X"], place["Y"]
        d = next(float(c.strip("Ø ").split()[0]) for n, c in zip(head, row) if c.startswith("Ø"))
        b.ring(*p, d, centre=False)
        u, v = b.on(p)
        for name, cell, (x1, y1, x2, y2) in zip(head, row, line):
            at = (x1 + x2) / 2, (y1 + y2) / 2
            with letters(b, 7):
                if name[-1] in place and cell != "-":
                    points = ((0, 0), (p[0], 0)) if name[-1] == "X" else ((0, 0), (0, p[1]))
                    know(b, i, cell, b.write(*at, cell), points=points)
                elif cell.startswith("Ø"):
                    know(b, i, cell, b.write(*at, cell), circle=(*p, d))
                else:
                    b.other(*at, cell, "table")
                    i -= 1
                i += 1
        with letters(b, 7):
            b.other(u + d / 2 * b.k + 6, v + d / 2 * b.k, row[0], "hole letter")


def curve(x, high=13, wide=48):
    """A smooth free outline: how high it is at x."""
    return high * (0.45 + 0.55 * math.sin(math.pi * (0.12 + 0.75 * x / wide)))


@drawer("free_curve")
def free_curve(b, step=8, form="table", say=""):
    """An outline that no circle has. `table`: stations with a table of heights; `offsets`: an upright size at each step; `grid`: thin squares over it."""
    n = 6
    wide = n * step
    b.place(-wide / 2 * b.k, 8 if form == "table" else -22)
    points = [(wide * i / 48, curve(wide * i / 48)) for i in range(49)]
    b.shape((0, 0), (wide, 0), *reversed(points))
    rows = say.split(" // ")
    if form == "offsets":
        for i, row in enumerate(rows):
            x = (i + 1) * step
            dims(b, (x, 0), (x, curve(x)), 0.001, row, i, extend=(False, False), turn=0)
        return
    if form == "grid":
        for i in range(-1, n + 2):
            b.shape((i * step, -step), (i * step, 2 * step + 4), close=False, width=0.3)
        for j in range(-1, 3):
            b.shape((-step - 2, j * step), (wide + step + 2, j * step), close=False, width=0.3)
        words(b, 0, -62, rows[0])
        return
    for i in range(1, n):
        x = i * step
        b.shape((x, -3), (x, curve(x)), close=False, width=THIN)
        with letters(b, 7):
            b.other(b.on((x, 0))[0], b.on((0, -5))[1], str(i), "station")
    x, y = b.on((0, -8))
    cells = [r.split(" ; ") for r in rows]
    grid(b, x - 14, y - 6, [28, *[26] * (len(cells[0]) - 1)], cells, row=14, size=7.5)


@drawer("equal_steps")
def equal_steps(b, count, step, say=""):
    """Equal steps with one text over all of them, and one step in brackets."""
    whole = count * step
    b.place(-whole / 2 * b.k, 2)
    b.block(-4, 0, whole + 4, 13)
    for i in range(count + 1):
        b.ring(i * step, 6.5, 3.4, centre=False)
    first, second = say.split(" // ")
    value, _, more = told(b)
    dims(b, (0, 0), (step, 0), -22, second, 1)
    b.dim((0, 0), (whole, 0), -44, parts_of(first), value, text="over", spread=whole, **more)
    b.s.labels["sizes"].append(b.s.labels["sizes"].pop(-2))  # the text over all is the first answer


@drawer("skipped")
def skipped(b, *places, say=""):
    """A chain with one piece that has no size, and the whole: the open piece takes the error."""
    last = places[-1]
    b.place(-last / 2 * b.k, 4)
    b.block(0, 0, last, 13)
    for u in places[1:-1]:
        b.shape((u, 0), (u, 13), close=False)
    first, second, whole = say.split(" // ")
    dims(b, (0, 0), (places[1], 0), -22, first, 0)
    dims(b, (places[-2], 0), (last, 0), -22, second, 1)
    dims(b, (0, 0), (last, 0), -46, whole, 2)


@drawer("centres")
def centres(b, wide, d=7, say=""):
    """Two holes, and the distance of their middles."""
    b.place(-wide / 2 * b.k, 0)
    b.block(-8, -8, wide + 8, 8)
    for x in (0, wide):
        b.ring(x, 0, d)
    dims(b, (0, -d / 2), (wide, -d / 2), -44, say)


# Holes on a circle
@drawer("hole_circle")
def hole_circle(b, big, d=4, count=6, angles=(), form="note", say=""):
    """Holes on a dash-dot circle. `note`: the holes in one note, and the circle in it or in a second one; `chain`: an angle from each
    hole to the next; `polar`: a radius, an angle and the hole; `count`: one angle that stands for equal ones."""
    b.place({"note": -30, "count": -16}.get(form, 0), -4 if form != "polar" else -30)
    s, rows = b.s, say.split(" // ")
    turn = [360 / count * i for i in range(count)]
    if form == "chain":
        turn = [sum(angles[:i]) for i in range(len(angles))]
    if form == "count":
        turn = [35 + angles[0] * i for i in range(count + 1)]
    if form == "polar":
        turn = [angles[0]]
    on = lambda q, a: (q * math.cos(math.radians(a)), q * math.sin(math.radians(a)))
    if form == "polar":
        b.block(-6, -6, big / 2 + 8, big / 2 + 4)
        b.axis((0, 0), (big / 2 + 12, 0))
        b.axis((0, 0), on(big / 2 + 8, turn[0]))
    else:
        b.ring(0, 0, big + 2.6 * d)
        b.ring(0, 0, big, centre=False, width=0.35, dash=CHAIN)
    for a in turn:
        b.ring(*on(big / 2, a), d, centre=False)
        if form in ("chain", "count"):
            b.axis((0, 0), on(big / 2 + d * (0.8 if form == "chain" else 2.5), a))
    if form == "polar":
        x, y = b.on((0, 0))
        t, long = math.radians(turn[0]), big / 2 * b.k
        side = lambda q, v: (x + q * math.cos(t) - v * math.sin(t), y + q * math.sin(t) + v * math.cos(t))
        know(b, 0, rows[0], b.write(*side(long * 0.62, 7), rows[0], turn[0]), points=((0, 0), on(big / 2, turn[0])), turn=turn[0])
        value, _, more = told(b, 1)
        b.angle((0, 0), long + 15, 0, turn[0], parts_of(rows[1]), value, sides=False, **more)
        p = on(big / 2, turn[0])
        note(b, *ray(b, p, d, 100, 34), rows[2], b.circle(*p, d), first=2, side=-1, shoulder=4)
    elif form in ("chain", "count"):
        for i, row in enumerate(rows):
            value, _, more = told(b, i)
            if form == "count":
                b.angle((0, 0), (big / 2 + d) * b.k + 14, turn[0], turn[0] + value, parts_of(row), value, sides=False, text="outside", out=30, **more)
                continue
            b.angle((0, 0), big / 2 * b.k * 0.62, turn[i], turn[i] + value, parts_of(row), value, sides=False, **more)
    else:
        p = on(big / 2, turn[1])
        note(b, *ray(b, p, d, 48, 40), rows[0], [b.circle(*p, d), b.circle(0, 0, big)], shoulder=4)
        if len(rows) > 1:
            note(b, *ray(b, (0, 0), big, -42, 42), rows[1], b.circle(0, 0, big), first=1, shoulder=4)
