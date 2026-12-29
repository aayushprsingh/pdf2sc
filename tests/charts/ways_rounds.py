"""Ways to give rounds, angles and chamfers that need a shape of their own (#301). All shapes and values are made up. Original code, no packages."""

import math

from hand import CHAIN, THIN
from mark import dims, know, note, ray, rig, told, words
from single import drawer
from table import parts_of


def turned(p, angle, m=(0, 0)):
    t = math.radians(angle)
    x, y = p[0] - m[0], p[1] - m[1]
    return m[0] + x * math.cos(t) - y * math.sin(t), m[1] + x * math.sin(t) + y * math.cos(t)


@drawer("along")
def along(b, r, *angles, say="", over=True, tail=34):
    """A square with round corners, and at each a radius whose words stand along its line. `along 6 45 135`: the corners at these angles."""
    side = 24
    b.place(-side / 2 * b.k, -side / 2 * b.k)
    b.shape((r, 0), (side - r, 0), close=False)
    b.shape((side, r), (side, side - r), close=False)
    b.shape((side - r, side), (r, side), close=False)
    b.shape((0, side - r), (0, r), close=False)
    said = say.split(" // ")
    for i, m in enumerate(((side - r, side - r), (r, side - r), (r, r), (side - r, r))):
        b.ring(*m, 2 * r, centre=False, start=90 * i, end=90 * i + 90)
    for i, a in enumerate(angles):
        m = ((side - r, side - r), (r, side - r), (r, r), (side - r, r))[int(a % 360 // 90)]
        t, (x, y) = math.radians(a), b.on(m)
        spot = lambda q, v=0.0: (x + q * math.cos(t) - v * math.sin(t), y + q * math.sin(t) + v * math.cos(t))  # noqa: B023
        long = r * b.k
        b.s.line(*spot(long), *spot(long + tail), THIN)
        b.end(*spot(long), a + 180)
        turn = a if -90 < (a + 180) % 360 - 180 <= 90 else a - 180
        up = 7 if turn == a else -7
        know(b, i, said[i], b.write(*spot(long + tail / 2 + 7, up if over else 0), said[i], turn), circle=(*m, 2 * r), turn=turn)


@drawer("arc_across")
def arc_across(b, d, arc=120, lean=35, say=""):
    """A shape with a round that is no whole circle, and a line through its middle with one arrow."""
    b.place(-10, -26)
    r, half = d / 2, arc / 2
    ends = [(r * math.cos(math.radians(a)), r * math.sin(math.radians(a))) for a in (90 - half, 90 + half)]
    b.ring(0, 0, d, centre=False, start=round(90 - half), end=round(90 + half))
    b.cross(0, 0)
    b.shape(ends[0], (ends[0][0], -2), (ends[1][0], -2), ends[1], close=False)
    a = math.radians(90 - lean)
    (x, y), long = b.on((0, 0)), r * b.k
    on = lambda q, v=0.0: (x + q * math.cos(a) - v * math.sin(a), y + q * math.sin(a) + v * math.cos(a))
    b.s.line(*on(-12), *on(long), THIN)
    b.end(*on(long), 90 - lean)
    know(b, 0, say, b.write(*on(long * 0.45, 8), say, 90 - lean), circle=(0, 0, d), turn=90 - lean)


@drawer("by_radius")
def by_radius(b, r, angle=35, say="", inside=True):
    """A whole circle whose size is its radius: an arrow from its middle."""
    b.place(0, 0)
    b.ring(0, 0, 2 * r)
    (x, y), t = b.on((0, 0)), math.radians(angle)
    long = r * b.k
    b.s.line(x, y, x + long * math.cos(t), y + long * math.sin(t), THIN)
    b.end(x + long * math.cos(t), y + long * math.sin(t), angle)
    if inside:
        spot = x + long * 0.42 * math.cos(t) - 8 * math.sin(t), y + long * 0.42 * math.sin(t) + 8 * math.cos(t)
        know(b, 0, say, b.write(*spot, say, angle), circle=(0, 0, 2 * r), turn=angle)
    else:
        end = x + (long + 22) * math.cos(t), y + (long + 22) * math.sin(t)
        b.s.line(x + long * math.cos(t), y + long * math.sin(t), *end, THIN)
        b.s.line(*end, end[0] + 5, end[1], THIN)
        know(b, 0, say, b.write(end[0] + 8, end[1], say, at="left"), circle=(0, 0, 2 * r))


@drawer("thin_on")
def thin_on(b, r, say=""):
    """A short round, continued by a thin line, and the arrow ends on the thin piece."""
    b.place(-30, -46)
    a1, a2 = 50, 90
    on = lambda q, a: (q * math.cos(math.radians(a)), q * math.sin(math.radians(a)))
    b.ring(0, 0, 2 * r, centre=False, start=a1, end=a2)
    b.cross(0, 0)
    p, q = on(r, a1), on(r, a2)
    b.shape(p, (p[0], p[1] - 14), (q[0] - 8, p[1] - 14), (q[0] - 8, q[1]), q, close=False)
    b.ring(0, 0, 2 * r, centre=False, width=THIN, start=22, end=a1)
    tip, bend = ray(b, (0, 0), 2 * r, 32, 26)
    note(b, tip, bend, say, b.circle(0, 0, 2 * r), shoulder=5)


@drawer("inside_corner")
def inside_corner(b, r, say="", dx=-62):
    """A block with inside corners that are round, and a note in words at one of them."""
    b.place(dx, -34)
    w, h, a = 34, 18, 6
    b.shape((0, 0), (w, 0), (w, a), (24 + r, a), close=False)
    b.ring(24 + r, a + r, 2 * r, centre=False, start=180, end=270)
    b.shape((24, a + r), (24, h), (10, h), (10, a + r), close=False)
    b.ring(10 - r, a + r, 2 * r, centre=False, start=270, end=360)
    b.shape((10 - r, a), (0, a), (0, 0), close=False)
    (x, y), t = b.on((24 + r, a + r)), math.radians(225)
    tip = x + r * b.k * math.cos(t), y + r * b.k * math.sin(t)
    note(b, tip, (tip[0] + 24, tip[1] + 34), say, b.circle(24 + r, a + r, 2 * r), shoulder=5)


@drawer("steps")
def steps(b, *some, say="", far=24):
    """A shaft with steps: `steps 16 10 5`, the diameters from the left; the last one is so small that its words stand at the end of a bent line."""
    n, each = len(some), 11
    b.place(-n * each / 2 * b.k - 12, 2)
    said = say.split(" // ")
    for i, d in enumerate(some):
        b.block(i * each, -d / 2, (i + 1) * each, d / 2)
    b.axis((-2, 0), (n * each + 2, 0))
    for i, d in enumerate(some[:-1]):
        if i == 0:
            dims(b, (0, -d / 2), (0, d / 2), 22, said[0], 0, turn=0)
        else:
            x, y = b.on(((i + 0.5) * each, d / 2))
            note(b, (x, y), (x + 10, y + 34), said[i], {"points": [b.s.shown(*b.on(((i + 0.5) * each, e * d / 2))) for e in (-1, 1)]}, first=i, shoulder=4)
    d, i = some[-1], n - 1
    x = n * each
    tips, _ = rig(b, (x, -d / 2), (x, d / 2), -14, "out", "upright", tail=14)
    u, v = tips[0]
    b.s.path([(u, v - 14), (u, v - 14 - far), (u - 14, v - 14 - far)], THIN)
    know(b, i, said[i], b.write(u - 17, v - 14 - far, said[i], at="right"), points=((x, -d / 2), (x, d / 2)), tips=tips)


@drawer("cam")
def cam(b, r, wide, say=""):
    """A shape of three rounds with only one radius and one width."""
    b.place(-8, 4)
    first, second = say.split(" // ")
    points = []
    for i in range(121):  # a smooth closed curve that is a round of the radius r at its left end only
        a = 2 * math.pi * i / 120
        q = r + (wide - 2 * r) * ((1 + math.cos(a)) / 2) ** 2
        points.append((q * math.cos(a), q * math.sin(a)))
    left = min(p[0] for p in points)
    right = max(p[0] for p in points)
    if abs(right - left - wide) > 0.3:
        raise ValueError(f"the cam is {right - left:.2f} wide, not {wide}")
    b.shape(*points)
    b.ring(0, 0, 5)
    t = math.radians(150)
    (x, y), long = b.on((0, 0)), r * b.k
    tip = x + long * math.cos(t), y + long * math.sin(t)
    note(b, tip, (tip[0] - 22, tip[1] + 24), first, b.circle(0, 0, 2 * r), side=-1, shoulder=5)
    low = min(p[1] for p in points)
    dims(b, (left, low), (right, low), -24, second, 1, extend=(True, True))


# Angles and chamfers
@drawer("bevel")
def bevel(b, turn, say=""):
    """A slanted edge whose angle stands at a leader, without an arc."""
    b.place(-60, -26)
    t = math.radians(turn)
    w, h = 32, 6
    b.shape((0, 0), (w, 0), (w, h), (0, h + w * math.tan(t)))
    x, y = b.on((w * 0.45, h + w * 0.55 * math.tan(t)))
    note(b, (x, y), (x + 26, y + 32), say, {}, shoulder=5)


@drawer("edges")
def edges(b, c, say="", dx=-34):
    """A block whose three free corners are cut, each with its own words at a leader."""
    b.place(dx, -20)
    w, h = 26, 16
    b.shape((-w / 2, 0), (w / 2 - c, 0), (w / 2, c), (w / 2, h - c), (w / 2 - c, h), (c - w / 2, h), (-w / 2, h - c))
    said = say.split(" // ")
    places = ((w / 2 - c / 2, h - c / 2, 28, 24, 1), (c / 2 - w / 2, h - c / 2, 20, 44, 1), (w / 2 - c / 2, c / 2, 24, -20, 1))
    for i, text in enumerate(said):
        u, v, dx, dy, side = places[i]
        x, y = b.on((u, v))
        note(b, (x, y), (x + dx * (1 if i != 1 else 0.6), y + dy), text, {}, first=i, side=side, shoulder=4)


@drawer("only_words")
def only_words(b, say="", wide=0):
    """A block without a size at it, and its answers in the words under it. `wide`: the block has its width all the same."""
    b.place(-15 * b.k, 8)
    b.block(0, 0, 30, 11)
    rows = say.split(" // ")
    i = 0
    if wide:
        dims(b, (0, 11), (30, 11), 20, rows.pop(0), 0)
        i = 1
    for j, row in enumerate(rows):
        if row.startswith("!"):
            words(b, -96, -26 - 16 * j, row[1:], at="left")
            continue
        x1, y1, x2, y2 = b.frame
        box = b.write((x1 + x2) / 2 - 96, (y1 + y2) / 2 - 32 - 16 * j, parts_of(row), at="left")
        know(b, i, row, box)
        i += 1


@drawer("fan_of_angles")
def fan_of_angles(b, *ends, say=""):
    """Several angles about one point from one side, their arcs inside each other."""
    b.place(-8, -20)
    said = say.split(" // ")
    b.shape((0, 0), (34, 0), close=False)
    for i, a in enumerate(ends):
        b.shape((0, 0), turned((32, 0), a), close=False)
        value, _, more = told(b, i)
        if abs(value - a) > 0.1:
            raise ValueError(f"{b.case.name}: {a} is not {value}")
        b.angle((0, 0), 88 - 28 * i, 0, a, said[i], value, sides=False, slide=0, **more)


@drawer("holes_apart")
def holes_apart(b, turn, big=34, d=5, say=""):
    """Two holes on a circle, and the angle between them."""
    b.place(-10, -34)
    b.ring(0, 0, big, centre=False, width=0.35, dash=CHAIN, start=0, end=180)
    b.ring(0, 0, big * 1.35, centre=False, start=0, end=180)
    b.shape((-big * 0.675, 0), (big * 0.675, 0), close=False)
    a1 = 90 - turn / 2
    for a in (a1, a1 + turn):
        p = turned((big / 2, 0), a)
        b.ring(*p, d, centre=False)
        b.axis((0, 0), turned((big / 2 + 12, 0), a))
    value, _, more = told(b)
    b.angle((0, 0), (big / 2 + 10.5) * b.k, a1, a1 + turn, parts_of(say), value, sides=False, **more)


@drawer("true_face")
def true_face(b, long, turn, say=""):
    """A block with a slanted face, and beside it that face square to the eye, turned with it, with sizes along it."""
    first, second = say.split(" // ")
    b.place(-98, -34)
    t = math.radians(turn)
    u, v = long * math.cos(t), long * math.sin(t)
    b.shape((0, 0), (u + 4, 0), (u + 4, v + 4), (u, v + 4), (0, 4))
    b.place(4, -54)
    on = lambda p, q: turned((p, q), turn)
    b.shape(on(8, 0), on(8 + long, 0), on(8 + long, 14), on(8, 14))
    for p in (15, 8 + long - 7):
        b.ring(*on(p, 7), 4)
    dims(b, on(8, 14), on(8 + long, 14), 18, first, 0)
    dims(b, on(8 + long, 0), on(8 + long, 14), -20, second, 1)


@drawer("percent")
def percent(b, say=""):
    """A slanted face with marks at parts of its length."""
    b.place(-14 * b.k, -30)
    b.shape((0, 0), (30, 0), (30, 6), (0, 16))
    for part, text in zip((0.15, 0.85), say.split(" // ")):
        x, y = b.on((30 * part, 16 - 10 * part))
        b.s.line(x - 1.5, y - 4, x + 5, y + 14, THIN)
        b.other(x + 8, y + 23, text, "place in percent")


@drawer("groove")
def groove(b, deep, say=""):
    """A V in the edge of a plate, and one sentence about it."""
    b.place(-14 * b.k, -24)
    b.shape((0, 0), (28, 0), (28, 12), (12 + deep, 12), (12, 12 - deep), (12 - deep, 12), (0, 12))
    x, y = b.on((12 + deep / 2, 12 - deep / 2))
    note(b, (x, y), (x + 4, y + 54), say, {}, shoulder=4)
