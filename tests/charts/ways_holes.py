"""Ways to give holes and threads that need a shape of their own (#301): several equal holes, long and curved leaders, drawn threads, tables and
words that say what a hole is. All shapes and values are made up. Original code, no packages.
"""

import math

from hand import CHAIN, DASH, THIN
from mark import clear, dims, grid, its_rounds, know, letters, note, ray, rig, words
from ink import MM
from single import drawer
from table import parts_of

RED, BLUE = (0.8, 0.1, 0.1), (0.1, 0.2, 0.8)


def row_of(b, count, d, across, step, dash=0, inner=0):
    """Equal holes in rows on a plate; gives their places, and half of the plate's height."""
    down = math.ceil(count / across)
    w, h = across * step, down * step
    b.block(-w / 2, -h / 2, w / 2, h / 2)
    places = [((i % across + 0.5) * step - w / 2, h / 2 - (i // across + 0.5) * step) for i in range(count)]
    for p in places:
        b.ring(*p, d)
        if inner:
            b.ring(*p, inner, centre=False)
        if dash:
            b.ring(*p, dash, centre=False, dash=DASH, width=0.7)
    return places, h / 2


@drawer("many")
def many(b, count, d, across=0, step=0, angle=60, out=24, dx=-30, dy=-26, dash=0, inner=0, say="", shoulder=5, **how):
    """Equal holes with one note, at the last hole of the upper row."""
    across, step = across or count, step or (0.45 if b.k > 10 else 11)
    b.place(dx, dy)
    places, _ = row_of(b, count, d, across, step, dash, inner)
    p = places[across - 1]
    note(b, *ray(b, p, d, angle, clear(b, say, step / 2 * b.k, d, angle, out)), say, its_rounds(b, *p, d, inner, dash), shoulder=shoulder, **how)


@drawer("each")
def each(b, *rounds, step=0, dx=0, dy=-26, say=""):
    """Holes of several diameters side by side, each with its own note over it: `each 5 6 8 say=5 DIA ;; 6 DIA`, one after the other."""
    step = step or (0.95 if b.k > 10 else 24)
    n = len(rounds)
    b.place(dx, dy)
    b.block(-n * step / 2, -step * 0.35, n * step / 2, step * 0.35)
    for i, (d, said) in enumerate(zip(rounds, say.split(" // "))):
        x = (i + 0.5) * step - n * step / 2
        b.ring(x, 0, d)
        tip, bend = ray(b, (x, 0), d, 75, step * 0.35 * b.k + 14 + 17 * (n - 1 - i) - d / 2 * b.k)
        note(b, tip, (bend[0], bend[1]), said, b.circle(x, 0, d), first=i, shoulder=4)


@drawer("far_leader")
def far_leader(b, d, say=""):
    """The leader crosses two size lines and an edge before it reaches its hole. The sizes that it crosses are the last two answers."""
    b.place(-70, -26)
    b.block(-8, -8, 44, 12)
    b.ring(0, 0, d)
    first, *others = say.split(" // ")
    high = b.on((0, 12))[1]
    tip, bend = ray(b, (0, 0), d, 36, 118)
    note(b, tip, (bend[0], high + 60), first, b.circle(0, 0, d), shoulder=4)
    dims(b, (-8, 12), (18, 12), 16, others[0], 1, slide=-14)
    b.shape((18, 12), (18, -8), close=False)
    dims(b, (-8, 12), (44, 12), 38, others[1], 2, slide=-42)


@drawer("curvy")
def curvy(b, d, say=""):
    """The leader is a free line like an S."""
    b.place(-46, -26)
    b.block(-12, -9, 14, 9)
    b.ring(0, 0, d)
    (x, y), r = b.on((0, 0)), d / 2 * b.k
    tip, end = (x + r * 0.8, y + r * 0.6), (x + 62, y + 58)
    a, c = (tip[0] + 44, tip[1] + 4), (end[0] - 44, end[1] - 4)
    points = [tuple((1 - t) ** 3 * p + 3 * (1 - t) ** 2 * t * q + 3 * (1 - t) * t * t * u + t ** 3 * v for p, q, u, v in zip(tip, a, c, end)) for t in (i / 20 for i in range(21))]
    b.s.path(points, THIN)
    b.end(*tip, math.degrees(math.atan2(tip[1] - points[1][1], tip[0] - points[1][0])))
    know(b, 0, say, b.write(end[0] + 4, end[1], parts_of(say), at="left"), circle=(0, 0, d))


@drawer("fan")
def fan(b, say="", at="corners", d=0, size=1):
    """One note with several leaders: to three corners, or to holes."""
    w, h, c = 24, 16, size
    b.place(-34 - w / 2 * b.k, -28)
    if at == "corners":
        b.shape((c, 0), (w, 0), (w, h - c), (w - c, h), (c, h), (0, h - c), (0, c))
        ends = [(c / 2, h - c / 2), (w - c / 2, h - c / 2), (c / 2, c / 2)]
        measures = {}
    else:
        b.block(0, 0, w, h)
        ends = [(5, 4), (12, 11), (19, 4)]
        for p in ends:
            b.ring(*p, d)
        measures = b.circle(*ends[1], d)
    x, y = b.on((w + 1, h + 10))
    for p in ends:
        u, v = b.on(p)
        long = math.dist((u, v), (x, y))
        r = d / 2 * b.k
        u, v = u + (x - u) / long * r, v + (y - v) / long * r
        b.s.line(u, v, x, y, THIN)
        b.end(u, v, math.degrees(math.atan2(v - y, u - x)))
    b.s.line(x, y, x + 5, y, THIN)
    know(b, 0, say, b.write(x + 8, y, parts_of(say), at="left"))
    b.s.labels["sizes"][-1]["measures"] = measures


@drawer("bolt")
def bolt(b, d, long=26, form="dashed", say="", at="end", head=True):
    """A bolt from its side. `form`: how its thread is drawn; `at`: its size stands across the end, along the length, or at a leader."""
    b.place(-long / 2 * b.k - (18 if at == "leader" else 6), -4)
    r, s = d / 2, b.s
    if head:
        b.block(-0.7 * d, -0.85 * d, 0, 0.85 * d)
    b.block(0, -r, long, r)
    b.axis((-0.7 * d - 8 / b.k, 0), (long + 8 / b.k, 0))
    start = long * 0.3
    if form == "dashed":
        for y in (-0.83 * r, 0.83 * r):
            b.shape((start, y), (long, y), close=False, dash=DASH, width=0.7)
        b.shape((start, -r), (start, r), close=False)
    elif form == "bars":  # long and short lines across, in turn
        x, i = start, 0
        while x < long - 0.4:
            q = r if i % 2 == 0 else 0.75 * r
            b.shape((x, -q), (x, q), close=False, width=0.5 if i % 2 == 0 else 1.1)
            x, i = x + 0.75, i + 1
    else:
        for side in (-1, 1):
            n = round((long - start) / 1.5)
            step = (long - start) / n / 2
            b.shape(*((start + i * step, side * (r if i % 2 == 0 else 0.8 * r)) for i in range(2 * n + 1)), close=False, width=0.7)
    if at == "end":
        tips, _ = rig(b, (long, -r), (long, r), -26, way="upright", whole=False)
        (x, y1), (_, y2) = tips
        for a, c in ((y1, (y1 + y2) / 2 - 8), ((y1 + y2) / 2 + 8, y2)):
            s.line(x, a, x, c, THIN)
        know(b, 0, say, b.write(x, (y1 + y2) / 2, say), points=((long, -r), (long, r)), tips=tips)
    elif at == "length":
        tips, _ = rig(b, (0, -r), (long, -r), -34)
        know(b, 0, say, b.write((tips[0][0] + tips[1][0]) / 2, tips[0][1] + 7, say))
    elif at == "leader":
        x, y = b.on((long * 0.75, r))
        note(b, (x, y), (x + 12, y + 34), say, shoulder=4)
    else:
        words(b, 0, -58, "TITLE: " + say, "title")
        know(b, 0, say, b.s.labels["others"][-1]["box"])
        b.s.labels["sizes"][-1]["box"] = b.s.labels["others"].pop()["box"]


@drawer("ring_of_holes")
def ring_of_holes(b, d, big, count=6, at=0.72, say=""):
    """Holes on a dash-dot circle that has no size; only the outside and the hole have one."""
    b.place(-34, -8)
    b.ring(0, 0, big)
    b.ring(0, 0, big * at, centre=False, width=0.35, dash=CHAIN)
    first, second = say.split(" // ")[:2]
    for i in range(count):
        t = math.radians(360 / count * i)
        b.ring(big * at / 2 * math.cos(t), big * at / 2 * math.sin(t), d, centre=False)
    t = math.radians(360 / count)
    p = big * at / 2 * math.cos(t), big * at / 2 * math.sin(t)
    note(b, *ray(b, p, d, 48, 34), first, b.circle(*p, d), shoulder=4)
    note(b, *ray(b, (0, 0), big, -38, 24), second, b.circle(0, 0, big), first=1, shoulder=4)


@drawer("tagged")
def tagged(b, say="", form="table", colour=False):
    """Holes with letters. `table`: what they are stands in a table with a whole note in a cell; `note`: in a general note."""
    b.place(-54, 22 if form == "table" else 12)
    b.block(-14, -10, 16, 10)
    d1, d2 = 6, 5
    some = [(-8, 5, d1, "A"), (0, 5, d1, "A"), (8, 5, d1, "A")] + ([(-8, -5, d2, "B"), (8, -5, d2, "B")] if form == "table" else [])
    for x, y, d, c in some:
        if colour:
            b.s.ink(BLUE if c == "A" else RED)
        b.ring(x, y, d, centre=False)
        u, v = b.on((x, y))
        with letters(b, 8):
            b.other(u + d / 2 * b.k + 5, v + d / 2 * b.k - 1, c, "hole letter")
    b.s.ink((0, 0, 0))
    rows = say.split(" // ")
    if form == "note":
        words(b, -40, -44, "NOTES:", at="left")
        box = words(b, -40, -60, "1. " + rows[0], at="left")
        b.s.labels["others"].pop()
        know(b, 0, rows[0], box)
        b.s.labels["sizes"][-1]["measures"] = b.circle(-8, 5, d1)
        return
    x1, _, _, y2 = b.frame
    x, top = x1 + 104, y2 - 34
    s = b.s
    lines = [["TAG", "SIZE", "QTY"], ["A", rows[0], "3"], ["B", rows[1], "2"]]
    wide, y = (24, 60, 24), top
    values = 0
    for i, (tag, size, count) in enumerate(lines):
        cell = [size] if i == 0 else size.split(" ~ ")
        high = 13 * len(cell) + 3
        with letters(b, 7.5):
            if colour and i:
                s.ink(BLUE if i == 1 else RED)
            b.other(x + 12, y - high / 2, tag, "table")
            for j, text in enumerate(cell):
                spot = x + 27, y - 9 - 13 * j
                if i == 0 or text.startswith("!"):
                    b.other(*spot, parts_of(text.lstrip("!")), "table", at="left")
                else:
                    place = (-8, 5, d1) if i == 1 else (-8, -5, d2)
                    know(b, values, text, b.write(*spot, parts_of(text), at="left"), circle=place)
                    values += 1
            b.other(x + 96, y - high / 2, count, "table")
            s.ink((0, 0, 0))
        s.line(x, y, x + sum(wide), y, THIN)
        y -= high
    s.line(x, y, x + sum(wide), y, THIN)
    for i in range(4):
        u = x + sum(wide[:i])
        s.line(u, top, u, y, THIN)


@drawer("pipe")
def pipe(b, d, say=""):
    """A pipe end whose leader has only THREAD T, and a table with a column T."""
    b.k = MM  # it is drawn in mm, for its size is only a letter
    b.place(-70, 14)
    b.block(0, -d / 2, 22, d / 2)
    for y in (-0.42 * d, 0.42 * d):
        b.shape((12, y), (22, y), close=False, dash=DASH, width=0.7)
    b.axis((-3, 0), (25, 0))
    x, y = b.on((18, d / 2))
    b.leader((x, y), (x + 10, y + 26), [[("THREAD T", None)]], shoulder=4)
    x, y = b.on((0, 0))
    cells = grid(b, x, y - d / 2 * b.k - 22, (40, 60), [("NO.", "T"), ("1", say)], row=15, size=8)
    know(b, 0, say, cells[1][1])


@drawer("on_a_face")
def on_a_face(b, say="", angle=48):
    """A leader that ends with a dot inside a face."""
    b.place(-24, -24)
    b.block(-15, -9, 15, 9)
    x, y = b.on((-3, 1))
    t = math.radians(angle)
    rows = [[(r, None)] for r in say.split(" // ")]
    b.leader((x, y), (x + 74 * math.cos(t), y + 74 * math.sin(t)), rows, shoulder=5, form="dot")
