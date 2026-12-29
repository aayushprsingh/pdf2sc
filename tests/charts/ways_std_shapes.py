"""Rounds, slots, bent stock, cones and chamfers as the drawing standards allow them (#301, STANDARDS.md). All shapes and values are made up. Original
code, no packages.
"""

import math

from hand import CHAIN, THIN
from mark import dims, know, letters, note, rig, told, zigzag
from single import drawer
from table import parts_of
from ways_std_beside import triangle


@drawer("bare_round")
def bare_round(b, d, say=""):
    """A whole circle with its diameter across as a plain number."""
    b.place(0, 8)
    b.ring(0, 0, d)
    dims(b, (-d / 2, 0), (d / 2, 0), -d / 2 * b.k - 22, say, gap=4)


@drawer("moved_middle")
def moved_middle(b, r, place, say=""):
    """A flat round whose middle stands nearer than it is: a zigzag in its radius, and a zigzag in the size to that middle."""
    first, second = say.split(" // ")
    b.place(-10, 30)
    half = 20
    low = math.sqrt(r * r - half * half)
    points = [(x, math.sqrt(r * r - x * x) - r) for x in range(-half, half + 1, 2)]
    b.shape(*points, (half, low - r - 6), (-half - 8, low - r - 6), (-half - 8, low - r), (-half, low - r))
    x, y = b.on((6, 0))
    m = x + 10, y - 74
    for u, v, p, q in ((-5, 0, 5, 0), (0, -5, 0, 5)):
        b.s.line(m[0] + u, m[1] + v, m[0] + p, m[1] + q, 0.35)
    tip = b.on((4, math.sqrt(r * r - 16) - r))
    zigzag(b, m, tip)
    b.end(*tip, 95)
    know(b, 0, first, b.write(m[0] + 8, m[1] + 30, first, at="left"), circle=(0, -r, 2 * r))
    u = b.on((-half - 8, 0))[0]
    b.s.line(u, b.on((0, low - r - 6))[1] - 3, u, m[1] - 5, THIN)
    zigzag(b, (u, m[1]), (m[0] - 5, m[1]))
    b.end(u, m[1], 180)
    know(b, 1, second, b.write((u + m[0]) / 2 - 18, m[1] - 9, second), points=((-half - 8, 0), (6 + 10 / b.k, 0)), drawn=round((m[0] - u) / b.k, 3))


@drawer("round_end")
def round_end(b, wide, say=""):
    """A bar with a whole round end, and words at it."""
    long, r = wide * 2.6, wide / 2
    b.place(-long / 2 * b.k - 20, -30)
    b.shape((long, wide), (0, wide), (0, 0), (long, 0), close=False)
    b.ring(long, r, wide, centre=False, start=-90, end=90)
    x, y = b.on((long + r * 0.71, r + r * 0.71))
    note(b, (x, y), (x + 12, y + 34), say, {}, shoulder=4, side=-1)


@drawer("arc_piece")
def arc_piece(b, r, turn, form="chord", say=""):
    """A curved bar. `chord`: the straight distance of its ends; `arc`: along the curve, with a radius in brackets; `angle`: its opening. An `arc` with a
    count has so many equal steps, with a hole at each."""
    b.place(0, -r * b.k + (18 if form == "chord" else 0))
    a1, a2 = 90 - turn / 2, 90 + turn / 2
    on = lambda q, a: (q * math.cos(math.radians(a)), q * math.sin(math.radians(a)))
    fine = lambda q: [on(q, a1 + (a2 - a1) * i / 40) for i in range(41)]
    b.shape(*fine(r), *reversed(fine(r - 6)))
    x, y = b.on((0, 0))
    if form == "chord":
        dims(b, on(r - 6, a2), on(r - 6, a1), -24, say, extend=(True, True))
        return
    if form == "angle":
        value, _, more = told(b)
        b.angle((0, 0), (r + 6) * b.k, a1, a2, parts_of(say), value, sides=False, **more)
        for a in (a1, a2):
            b.s.line(*b.on(on(r + 1, a)), *b.on(on(r + 8, a)), THIN)
        return
    value, kind, more = told(b)
    count = more["count"]
    for i in range(count + 1 if count > 1 else 0):
        b.ring(*on(r - 3, a1 + (a2 - a1) * i / count), 2.4, centre=False)
    if abs(r * math.radians(turn) - value * count) > 0.02 * value:
        raise ValueError(f"{b.case.name}: the arc is not as long as it says")
    big = (r + 7) * b.k
    room = math.degrees((b.s.long(parts_of(say)) / 2 + 4) / big)
    for a, c in ((a1, 90 - room), (90 + room, a2)):
        b.s.path([b.on(on(r + 7, a + (c - a) * i / 20)) for i in range(21)], THIN)
    for a, way in ((a1, a1 - 90), (a2, a2 + 90)):
        b.end(*b.on(on(r + 7, a)), way + (4 if way > a else -4))
        b.s.line(*b.on(on(r + 1, a)), *b.on(on(r + 9, a)), THIN)
    know(b, 0, say, b.write(x, y + big, parts_of(say)), points=(on(r, a1), on(r, a2)))


@drawer("datum_for_arrow")
def datum_for_arrow(b, d, say=""):
    """A shaft with its diameter: at one end of the size line stands a datum triangle in place of an arrow."""
    first, letter = say.split(" // ")
    b.place(-16 * b.k + 10, -8)
    b.block(0, 0, 32, d)
    b.axis((-2, d / 2), (34, d / 2))
    (x, y1), (_, y2) = b.on((0, 0)), b.on((0, d))
    x -= 26
    for y in (y1, y2):
        b.s.line(x - 5, y, x + 23, y, THIN)
    b.end(x, y2, 90)
    m = (y1 + y2) / 2
    b.s.line(x, y1, x, m - 8, THIN)
    b.s.line(x, m + 8, x, y2, THIN)
    know(b, 0, first, b.write(x, m, first), points=((0, 0), (0, d)), tips=[(x, y1), (x, y2)])
    u, v = triangle(b, x, y1, 270)
    b.s.line(u, v, u, v - 8, THIN)
    b.other(u, v - 17, ("frame", letter), "datum")


@drawer("rounded_block")
def rounded_block(b, wide, high, r, say="", **general):
    """A plate with four round corners, its whole width and height, and its radius or a note for all."""
    b.place(-wide / 2 * b.k + 10, -high / 2 * b.k + 16)
    for (x, y), (u, v) in zip(((r, 0), (wide, r), (wide - r, high), (0, high - r)), ((wide - r, 0), (wide, high - r), (r, high), (0, r))):
        b.shape((x, y), (u, v), close=False)
    for i, m in enumerate(((wide - r, high - r), (r, high - r), (r, r), (wide - r, r))):
        b.ring(*m, 2 * r, centre=False, start=90 * i, end=90 * i + 90)
    first, second, third = say.split(" // ")
    dims(b, (0, 0), (wide, 0), -20, first, 0)
    dims(b, (0, 0), (0, high), 20, second, 1, turn=0)
    if general.get("note"):
        x1, y1, x2, y2 = b.frame
        know(b, 2, third, b.write((x1 + x2) / 2 - 90, y1 + 14, third, at="left"))
        return
    (x, y), t = b.on((wide - r, high - r)), math.radians(45)
    tip = x + r * b.k * math.cos(t), y + r * b.k * math.sin(t)
    note(b, tip, (tip[0] + 8, tip[1] + 12), third, b.circle(wide - r, high - r, 2 * r), first=2, side=-1, shoulder=5)


@drawer("flat_ends")
def flat_ends(b, long, wide, r, say=""):
    """A slot whose ends are only partly round: their radius is larger than half of its width."""
    b.place(-long / 2 * b.k, -4)
    a = math.degrees(math.asin(wide / 2 / r))
    deep = r - math.sqrt(r * r - wide * wide / 4)
    right = [(long - r + r * math.cos(math.radians(t)), wide / 2 + r * math.sin(math.radians(t))) for t in (-a + 2 * a * i / 16 for i in range(17))]
    left = [(long - x, wide - y) for x, y in right]
    b.shape(*right, *left)
    b.block(-6, -7, long + 6, wide + 7)
    first, second, third = say.split(" // ")
    dims(b, (0, wide / 2), (long, wide / 2), -58, first, 0, gap=0)
    dims(b, (long - deep, 0), (long - deep, wide), -44, second, 1, turn=0)
    x, y = b.on(right[12])
    note(b, (x, y), (x - 24, y + 42), third, b.circle(long - r, wide / 2, 2 * r), first=2, side=-1, shoulder=5)


# Shafts and bars
@drawer("square_end")
def square_end(b, side, long, form="shaft", say=""):
    """Two thin crossed lines on the flat end of a shaft, or in a square opening of a plate."""
    first, *more = say.split(" // ")
    if form == "opening":
        b.place(-20 * b.k, -30)
        b.block(0, 0, 40, 24)
        x, y = 12, (24 - side) / 2
        dims(b, (x, y), (x + side, y), -y * b.k - 22, first)
        long = side
    else:
        b.place(-24 * b.k, -8)
        x, y = 48 - long, -side / 2
        b.block(0, -side / 2 - 2, x, side / 2 + 2)
        b.axis((-2, 0), (50, 0))
        dims(b, (48, -side / 2), (48, side / 2), -24, first, 0, turn=0)
        dims(b, (x, -side / 2), (48, -side / 2), -26, more[0], 1)
    b.block(x, y, x + long, y + side)
    b.shape((x, y), (x + long, y + side), close=False, width=THIN)
    b.shape((x, y + side), (x + long, y), close=False, width=THIN)


@drawer("knurled")
def knurled(b, long, d=14, say="", form="length"):
    """A shaft with a crossed pattern on a piece of it: the length of the full teeth, or rows of words."""
    b.place(-20 * b.k, -24)
    b.block(0, 0, 40, d)
    a = 6
    b.shape((a, 0), (a, d), close=False, width=0.7)
    b.shape((a + long, 0), (a + long, d), close=False, width=0.7)
    for turn in (30, 150):
        b.hatch((a, 0), (a + long, 0), (a + long, d), (a, d), step=5, turn=turn)
    if form == "length":
        dims(b, (a, 0), (a + long, 0), -24, say, text="outside", arrows="out", tail=12)
    else:
        x, y = b.on((a + long * 0.4, d))
        note(b, (x, y), (x + 8, y + 62), say, {}, shoulder=5)


@drawer("bent_rod")
def bent_rod(b, wide, high, r, say="", d=5):
    """A bent rod: its sizes go to the crossing of its straight middle lines, and it has a radius at its bend."""
    b.place(-wide / 2 * b.k, -20)
    h = d / 2
    for q in (r - h, r + h):
        b.ring(wide - r, r, 2 * q, centre=False, start=270, end=360)
    b.shape((wide - r, -h), (0, -h), (0, h), (wide - r, h), close=False)
    b.shape((wide - h, r), (wide - h, high), (wide + h, high), (wide + h, r), close=False)
    b.axis((-2, 0), (wide + 4, 0))
    b.axis((wide, -4), (wide, high + 2))
    first, second, third = say.split(" // ")
    dims(b, (0, 0), (wide, 0), -30, first, 0, gap=9)
    dims(b, (wide, 0), (wide, high), -26, second, 1, turn=0, gap=9)
    (x, y), t = b.on((wide - r, r)), math.radians(-45)
    q = (r - h) * b.k
    tip = x + q * math.cos(t), y + q * math.sin(t)
    note(b, tip, (tip[0] - 32, tip[1] + 36), third, b.circle(wide - r, r, 2 * (r - h)), first=2, side=-1, shoulder=5)


@drawer("blank")
def blank(b, wide, high, form="before", say=""):
    """An angle of sheet from its side. `before`: with the outline before bending in thin lines; `pattern`: with a flat pattern under it, only for help."""
    b.place(-(wide if form == "pattern" else wide + high) / 2 * b.k + (0 if form == "pattern" else 12), 16 if form == "pattern" else -26)
    t = 2
    b.shape((0, 0), (wide, 0), (wide, high), (wide - t, high), (wide - t, t), (0, t))
    if form == "before":
        b.shape((wide, 0), (wide + high - t, 0), (wide + high - t, t), (wide, t), close=False, width=THIN)
    rows = say.split(" // ")
    dims(b, (0, 0), (wide, 0), -22, rows[0], 0)
    dims(b, (0, 0), (wide, high), 26, rows[1], 1, way="upright", turn=0, extend=(True, True))
    if form == "pattern":
        x, y = -8, -28
        long = told(b, 2)[0]
        b.block(x, y, x + long, y + 8, width=0.8)
        b.shape((x + wide - 2, y), (x + wide - 2, y + 8), close=False, width=THIN)
        dims(b, (x, y), (x + long, y), -14, rows[2], 2)
        with letters(b, 7):
            b.other(*b.on((x + 3, y + 4)), "FLAT PATTERN", "caption", at="left")


# Cones and chamfers
@drawer("cone")
def cone(b, big, small, long, form="ends", say="", at=0):
    """A round cone. `ends`: a diameter at each end and the length; `place`: a boxed diameter at a boxed distance; `angle`: one diameter, the length and the
    whole angle; `sign`: the length and a cone sign with words."""
    b.place(-long / 2 * b.k + (8 if form == "place" else 0), 14 if form == "place" else 2)
    b.shape((0, -big / 2), (long, -small / 2), (long, small / 2), (0, big / 2))
    b.axis((-3, 0), (long + 2, 0))
    rows = say.split(" // ")
    wide = lambda x: big + (small - big) * x / long
    if form == "sign":
        dims(b, (0, -big / 2), (long, -small / 2), -24, rows[0], 0, way="level")
        x, y = b.on((long * 0.5, wide(long * 0.5) / 2))
        u, v = x + 8, y + 26
        b.s.line(x, y, u, v, THIN)
        b.end(x, y, 253)
        b.s.line(u, v, u + 6, v, THIN)
        b.s.path([(u + 8, v - 4), (u + 8, v + 4), (u + 24, v)], 0.7, close=True)
        know(b, 1, rows[1], b.write(u + 29, v, rows[1], at="left"))
        return
    if form == "place":
        d = wide(at)
        b.shape((at, -d / 2), (at, d / 2), close=False, width=THIN)
        dims(b, (at, -d / 2), (at, d / 2), at * b.k + 32, rows[0], 0, turn=0)
        dims(b, (0, -big / 2), (at, -d / 2), -24, rows[1], 1, way="level")
        dims(b, (0, -big / 2), (long, -small / 2), -46, rows[2], 2, way="level")
        return
    dims(b, (0, -big / 2), (0, big / 2), 26, rows[0], 0, turn=0)
    if form == "ends":
        dims(b, (long, -small / 2), (long, small / 2), -26, rows[1], 1, turn=0)
        dims(b, (0, -big / 2), (long, -small / 2), -24, rows[2], 2, way="level")
        return
    dims(b, (0, -big / 2), (long, -small / 2), -24, rows[1], 1, way="level")
    half = math.degrees(math.atan((big - small) / 2 / long))
    value, _, more = told(b, 2)
    if abs(2 * half - value) > 0.6:
        raise ValueError(f"{b.case.name}: the cone is drawn with {2 * half:.2f} degrees")
    apex = big / 2 / math.tan(math.radians(half))
    r = (apex - long - 9) * b.k
    for w in (-1, 1):
        b.s.line(*b.on((long + 1, w * (small / 2 - math.tan(math.radians(half))))), *b.on((long + 11, w * (small / 2 - 11 * math.tan(math.radians(half))))), THIN)
    b.angle((apex, 0), r, 180 - half, 180 + half, parts_of(rows[2]), value, sides=False, **more)


@drawer("skewed_corner")
def skewed_corner(b, cut, turn=70, say=""):
    """A corner that is no right angle, cut off by the same distance along each face."""
    b.place(-46, -30)
    t = math.radians(turn)
    p = 30 - cut, 0
    q = 30 - cut * math.cos(t), cut * math.sin(t)
    top = 30 - 22 * math.cos(t), 22 * math.sin(t)
    b.shape(p, q, top, (0, top[1]), (0, 0))
    first, second = say.split(" // ")
    dims(b, p, (30, 0), -24, first, 0, text="outside", arrows="out", tail=12)
    dims(b, (30, 0), q, -20, second, 1, text="outside", arrows="out", tail=12, turn=0)


@drawer("shaft_end")
def shaft_end(b, d, small, turn, say=""):
    """A shaft whose end is chamfered: the diameter of the small end face, and the angle to the axis."""
    b.place(-88, -2)
    long, c = 34, (d - small) / 2 / math.tan(math.radians(turn))
    b.shape((0, -d / 2), (long - c, -d / 2), (long, -small / 2), (long, small / 2), (long - c, d / 2), (0, d / 2))
    b.shape((long - c, -d / 2), (long - c, d / 2), close=False)
    b.axis((-3, 0), (long + 3, 0))
    first, second = say.split(" // ")
    dims(b, (long, -small / 2), (long, small / 2), -74, first, 0, turn=0)
    b.s.line(*b.on((long - c + 1, d / 2)), *b.on((long + 14, d / 2)), THIN)
    value, _, more = told(b, 1)
    b.angle((long - c, d / 2), 38, -turn, 0, parts_of(second), value, sides=False, arrows="out", text="outside", out=16, **more)


@drawer("patch")
def patch(b, wide, high, say=""):
    """A part of a face with thin hatching in a thick outline of long and short dashes: only there is something done."""
    b.place(-23 * b.k, -26)
    b.block(0, 0, 46, 28)
    x, y = 8, 6
    some = (x, y), (x + wide, y), (x + wide, y + high), (x, y + high)
    b.shape(*some, width=1.4, dash=CHAIN)
    b.hatch(*some)
    first, second = say.split(" // ")
    dims(b, (x, y), (x + wide, y), -38, first, 0)
    dims(b, (x + wide, y), (x + wide, y + high), -(46 - x - wide) * b.k - 18, second, 1, turn=0)


@drawer("box_and_line")
def box_and_line(b, wide, say=""):
    """An exact size in its box with a line under the box: it is not drawn to scale."""
    b.place(-wide / 2 * b.k, 4)
    b.block(0, 0, wide, 14)
    tips, _ = rig(b, (0, 0), (wide, 0), -34)
    parts = parts_of(say)
    box = b.write((tips[0][0] + tips[1][0]) / 2, tips[0][1] + 13, parts)
    b.s.line(box[0], box[1] - 2.2, box[2], box[1] - 2.2, 0.8)
    know(b, 0, say, box, points=((0, 0), (wide, 0)), tips=tips, drawn=wide)


@drawer("struck_general")
def struck_general(b, wide, say=""):
    """A title block whose general tolerance has a line through it, and the new one under it."""
    first, old, new = say.split(" // ")
    b.place(-wide / 2 * b.k, 20)
    b.block(0, 0, wide, 26 / b.k)
    dims(b, (0, 0), (wide, 0), -24, first)
    x1, y1, x2, _ = b.frame
    m, y = (x1 + x2) / 2, y1 + 12
    b.s.path([(m - 80, y), (m + 80, y), (m + 80, y + 44), (m - 80, y + 44)], 0.7, close=True)
    with letters(b, 8):
        b.other(m - 74, y + 34, "TOLERANCES", "title block", at="left")
        box = b.other(m - 10, y + 22, old, "struck out", at="left")
        b.s.line(box[0] - 2, y + 22, box[2] + 2, y + 22, 0.9)
        b.other(m - 10, y + 8, new, "title block", at="left")


@drawer("fit_of_two")
def fit_of_two(b, d, say=""):
    """A pin in a hole, and under and over one size line a value for each of the two parts."""
    b.place(-14 * b.k, 0)
    b.block(0, -d / 2 - 6, 18, d / 2 + 6)
    b.block(-8, -d / 2, 26, d / 2)
    b.axis((-10, 0), (28, 0))
    tips, _ = rig(b, (26, -d / 2), (26, d / 2), -24, way="upright")
    x, y = tips[0][0], (tips[0][1] + tips[1][1]) / 2
    for i, row in enumerate(say.split(" // ")):
        know(b, i, row, b.write(x + (-7 if i == 0 else 8), y, parts_of(row), turn=90), points=((26, -d / 2), (26, d / 2)), tips=tips, turn=90)

