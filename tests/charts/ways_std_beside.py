"""What the drawing standards let stand beside a part (#301, STANDARDS.md): `beside <what> say=40 // words`: a bar with its length, and over it a
note, a frame, a weld sign, a surface sign or a kind of line. The length must come out as if nothing stood there. All shapes and values are made up.
Original code, no packages.
"""

import math

from hand import CHAIN, THIN
from mark import dims, know, letters, note, ray, words
from single import drawer
from table import parts_of

ASIDES = {}


def aside(draw):
    ASIDES[draw.__name__.replace("_", " ").strip()] = draw  # as a line of the table is read
    return draw


@drawer("beside")
def beside(b, what, wide=40, high=9, say="", **how):
    """A bar with its length under it, and over it what a standard allows there: `beside weld say=40 // a4 // 120`. The names are in ways_std_beside.py."""
    if b.k > 10:
        wide, high = 1.5, 0.35
    b.place(-wide / 2 * b.k, -42)
    b.block(0, 0, wide, high)
    first, *rows = say.split(" // ")
    dims(b, (0, 0), (wide, 0), -22, first)
    ASIDES[what](b, *b.on((wide * 0.4, high)), rows, **how)


def arrow(b, x, y, dx=22, dy=34, form="fill", shelf=0):
    """A leader to (x, y); gives its other end."""
    u, v = x + dx, y + dy
    b.s.line(x, y, u, v, THIN)
    if form:
        b.end(x, y, math.degrees(math.atan2(-dy, -dx)), form)
    if shelf:
        b.s.line(u, v, u + shelf, v, THIN)
    return u + shelf, v


def cell_frame(b, x, y, cells, at="left"):
    return b.other(x, y, ("frame", *cells.split(" ^ ")), "tolerance frame", at=at)


def triangle(b, x, y, angle, size=8, fill=True):
    """A datum triangle with its foot at (x, y)."""
    t = math.radians(angle)
    on = lambda u, v: (x + u * math.cos(t) - v * math.sin(t), y + u * math.sin(t) + v * math.cos(t))
    b.s.path([on(0, size * 0.6), on(0, -size * 0.6), on(size, 0)], 0 if fill else 0.7, close=True, fill=fill)
    return on(size, 0)


# Words
@aside
def words_(b, x, y, rows, form="fill", inside=0):
    """Rows of words at a leader; a row without ! is an answer. `form`: arrow, dot in the face, or wavy."""
    y -= inside
    if form == "wavy":
        b.s.path([(x - 8 + i, y + 2 * math.sin(i * 0.8)) for i in range(17)], THIN)
        note_at(b, x, y, rows, None)
    else:
        note_at(b, x, y, rows, form)


def note_at(b, x, y, rows, form):
    high = 26 + 15 * (len(rows) - 1)
    if form:
        note(b, (x, y), (x - 30, y + high), " // ".join(rows), first=1, shoulder=5, form=form)
        return
    u, v = arrow(b, x, y, -30, high, None, 5)
    for i, row in enumerate(rows):
        b.other(u + 3, v - 15 * i, parts_of(row.lstrip("!")), "note", at="left")


@aside
def layers(b, x, y, rows):
    """One leader through several layers, a dot in each, and a row of words for each."""
    n = len(rows)
    for i in range(1, n):
        b.shape((0, 9 * i / n), (40, 9 * i / n), close=False, width=0.7)
    top = y + 58
    for i in range(n):
        b.end(x, y - (i + 0.5) * 9 / n * b.k, 270, "dot")
    b.s.line(x, y - (n - 0.5) * 9 / n * b.k, x, top, THIN)
    for i, row in enumerate(rows):
        b.s.line(x, top - 15 * i, x + 8, top - 15 * i, THIN)
        b.other(x + 11, top - 15 * i, row, "note", at="left")


@aside
def six_sided(b, x, y, rows, sides=6):
    """Two letters in a six-sided sign behind a size at a leader."""
    u, v = arrow(b, x, y, -34, 40, shelf=5)
    box = b.write(u + 3, v, rows[0], at="left")
    know(b, 1, rows[0], box)
    m = box[2] + 14
    b.s.path([(m + 10 * math.cos(2 * math.pi * i / sides), v + 10 * math.sin(2 * math.pi * i / sides)) for i in range(sides)], 0.7, close=True)
    with letters(b, 7.5):
        b.other(m, v, rows[1], "statistics sign")


# Kinds of lines
@aside
def stretch(b, x, y, rows, form="wanted", datum=""):
    """A thick line beside a face, over the length that its size names; perhaps with a datum triangle. `wanted`: long and short dashes; `allowed`: only
    short ones."""
    long = float(rows[0]) if rows else 25
    p, q = (4, 9), (4 + long, 9)
    b.s.line(b.on(p)[0], y + 4, b.on(q)[0], y + 4, 1.8, CHAIN if form == "wanted" else "5 3")
    if rows:
        dims(b, p, q, 22, rows[0], 1, gap=8)
    if datum:
        u, v = b.on((4 + long * 0.25, 9))
        u, v = triangle(b, u, v + 5, 90)
        b.s.line(u, v, u, v + 28, THIN)
        b.other(u, v + 37, ("frame", datum), "datum")


@aside
def corner_sign(b, x, y, rows):
    """The sign for the state of an edge: a leader to the corner, two short lines at a right angle, and a number."""
    x, y = b.on((40, 9))
    u, v = arrow(b, x, y, -26, 34)
    b.s.path([(u - 2, v + 13), (u - 2, v), (u + 14, v)], 0.7)
    b.other(u + 2, v + 7, rows[0], "edge sign", at="left")


@aside
def level(b, x, y, rows, form="open"):
    """The mark of a height: a triangle that stands on a level line, its height over it. `form=half`: one half of it is black."""
    x += 30
    b.s.line(x - 34, y + 2, x + 40, y + 2, THIN)
    b.s.path([(x, y + 2), (x - 6, y + 12), (x + 6, y + 12)], 0.7, close=True)
    if form == "half":
        b.s.path([(x, y + 2), (x - 6, y + 12), (x, y + 12)], 0, close=True, fill=True)
    b.s.line(x + 6, y + 12, x + 40, y + 12, THIN)
    b.other(x + 9, y + 20, rows[0], "level", at="left")


@aside
def taper(b, x, y, rows):
    """The sign of a fall: a flat triangle, and its number beside it."""
    b.s.path([(x - 20, y + 14), (x + 8, y + 14), (x - 20, y + 22)], 0.7, close=True)
    b.other(x + 13, y + 18, rows[0], "slope", at="left")


# Frames
@aside
def frame(b, x, y, rows, over="", under="", ring=0, form="fill", hook=""):
    """`say=40 // ⌖ ^ 0.1 ^ A ;; ⟂ ^ 0.2 ^ B`: one or more frames at a leader. `over`, `under`: words; `ring`: circles at the bend, for all around
    or all over; `hook=triangle`: a line from its end to a datum triangle at the face; `hook=angle`: an angle at the arrow."""
    slant, shelf = (-30, 8) if hook == "angle" else (-12, 14)  # steep, so that no row under the frame meets the leader
    u, v = arrow(b, x, y, slant, 40, form)
    for r in range(ring):
        b.s.ring(u, v, 3.2 + 2.6 * r, THIN)
    b.s.line(u, v, u + shelf, v, THIN)
    top, low, right = v, v, u
    for cells in rows[0].split(" ;; "):
        box = cell_frame(b, u + shelf, low, cells)
        low, right = low - (box[3] - box[1]), max(right, box[2])
    if over:
        b.other(u + shelf + 2, top + 15, over, "note", at="left")
    if under:
        b.other(u + shelf + 2, low + 2, under, "note", at="left")
    if hook == "triangle":
        p, q = b.on((36, 9))
        end = triangle(b, p, q, 90)
        b.s.path([(right, top), (p, top), end] if right < p else [(right, top), end], THIN)
    if hook == "angle":
        b.s.ring(x, y, 26, THIN, "", round(math.degrees(math.atan2(40, -30))), 180)
        b.other(x - 28, y + 13, rows[1], "angle of a frame", at="right")


@aside
def spots(b, x, y, rows, form="cross"):
    """Where the fixture touches: a cross, two crosses with a thin line, or a hatched round, each with its half circle sign."""
    u, v = b.on((8, 4.5))
    mark = lambda p, q: [b.s.line(p - 3.5, q - 3.5 * w, p + 3.5, q + 3.5 * w, 0.8) for w in (-1, 1)]
    if form == "area":
        ring = [(8 + 3 * math.cos(math.radians(t)), 4.5 + 3 * math.sin(math.radians(t))) for t in range(0, 360, 20)]
        b.shape(*ring, width=THIN, dash="8 2 2 2 2 2")
        b.hatch(*ring, step=4)
    else:
        mark(u, v)
    if form == "line":
        p, q = b.on((30, 4.5))
        mark(p, q)
        b.s.line(u, v, p, q, THIN)
    m, n, r = u + 24, v + 58, 13
    b.s.line(u + 1, v + 2, m - 4, n - r + 0.7, THIN)
    b.s.ring(m, n, r, THIN)
    b.s.line(m - r, n, m + r, n, THIN)
    upper, lower = rows if len(rows) > 1 else ("", rows[0])
    with letters(b, 7):
        if upper:
            b.other(m, n + 5.5, upper, "datum target")
        b.other(m, n - 5.5, lower, "datum target")


@drawer("two_ways")
def two_ways(b, d, say=""):
    """A hole with its diameter, and two frames: the arrow of one is level, that of the other upright, and each value holds along its own arrow."""
    b.place(-10, -26)
    b.block(-16, -10, 16, 10)
    b.ring(0, 0, d)
    first, level_, upright = say.split(" // ")
    r = d / 2 * b.k
    x, y = b.on((0, 0))
    note(b, (x - r * 0.7, y - r * 0.7), (x - r * 0.7 - 30, y - r * 0.7 - 34), first, b.circle(0, 0, d), side=-1, shoulder=5)
    b.s.line(x + r, y, x + 62, y, THIN)
    b.end(x + r, y, 180)
    cell_frame(b, x + 62, y, level_)
    b.s.line(x, y + r, x, y + 60, THIN)
    b.end(x, y + r, 270)
    cell_frame(b, x, y + 68, upright, "middle")


@drawer("on_axis")
def on_axis(b, wide, say=""):
    """A stepped shaft with its length. A datum triangle and the arrow of a frame stand on its middle line, which means the axis of all of its steps."""
    b.place(-wide / 2 * b.k - 14, -14)
    b.block(0, -8, wide * 0.6, 8)
    b.block(wide * 0.6, -5, wide, 5)
    b.axis((-10, 0), (wide + 16, 0))
    first, letter, cells = say.split(" // ")
    dims(b, (0, -8), (wide, -5), -22, first, way="level")
    x, y = b.on((-6, 0))
    u, v = triangle(b, x, y, 270)
    b.s.line(u, v, u, v - 12, THIN)
    b.other(u, v - 21, ("frame", letter), "datum")
    x, y = arrow(b, *b.on((wide + 10, 0)), -14, 50)
    cell_frame(b, x, y, cells, "right")


# Surfaces
@aside
def rough(b, x, y, rows, form="bar", second="", left="", right="", at="face", key=""):
    """The sign of a surface with its words. `left`: the stock to leave; `right`: the direction of the marks; `second`: another sign in brackets;
    `key`: this short sign means the long one; `at`: on the face, on an extension line, or on a frame."""
    s = b.s
    if at == "line":
        x = b.x + (x - b.x) / 0.4  # the end of the bar
        s.line(x + 3, y, x + 26, y, THIN)
        x += 16
    if at == "frame":
        u, v = arrow(b, x, y, -30, 30, shelf=8)
        box = cell_frame(b, u, v, rows.pop())
        x, y = (box[0] + box[2]) / 2 - 10, box[3]

    def sign(p, q, long=0.0, bar=True, up=0):
        s.path([(p - 4.5, q + 8), (p, q), (p + 9 + 0.5 * up, q + 16 + up), *([(p + 9 + 0.5 * up + long, q + 16 + up)] if long else [])], 0.7)
        if bar:
            s.line(p - 4.5, q + 8, p + 4.5, q + 8, 0.7)
    if key:
        words(b, -34, 66, "=", "surface")
        x1, y1, x2, y2 = b.frame
        m, n = (x1 + x2) / 2 - 56, (y1 + y2) / 2 + 52
        sign(m, n)
        long = s.long(rows[0]) + 8
        sign(m + 42, n, long)
        b.other(m + 55, n + 9.5, rows[0], "surface", at="left")
        sign(x, y)
        return
    long = max(s.long(parts_of(r)) for r in rows) + 8
    more = 12 * (len(rows) - 1)
    sign(x, y, long, form == "bar", more)
    for i, row in enumerate(rows):
        b.other(x + 13 + 0.5 * more, y + 9.5 - 12 * i + more, parts_of(row), "surface", at="left")
    if left:
        b.other(x - 7, y + 6, str(left), "surface", at="right")
    if right:
        b.other(x + 13 + long, y + 7, str(right), "surface", at="left")
    if second:
        p = x + long + 24
        b.other(p, y + 9, "(", "surface")
        sign(p + 9, y + 2, 0, form == "bar")
        b.other(p + 24, y + 9, ")", "surface")


@drawer("rough_size")
def rough_size(b, d, say=""):
    """A hole note, and right behind it the sign of a surface with its value."""
    b.place(-40, -26)
    b.block(-15, -10, 15, 10)
    b.ring(0, 0, d)
    first, value = say.split(" // ")
    tip, bend = ray(b, (0, 0), d, 58, 44)
    note(b, tip, bend, first, b.circle(0, 0, d), shoulder=5)
    x, y = bend[0] + 20 + b.s.long(first), bend[1] - 4
    b.s.path([(x - 4.5, y + 8), (x, y), (x + 9, y + 16), (x + 30, y + 16)], 0.7)
    b.s.line(x - 4.5, y + 8, x + 4.5, y + 8, 0.7)
    b.other(x + 12, y + 9.5, value, "surface", at="left")


# Welds
@aside
def weld(b, x, y, rows, kind="fillet", ring=False, flag=False, far=False, fork="", lines=True):
    """The sign of a weld on its line, with a dashed line for the far side: `say=40 // a4 // 120`: before the sign, and behind it."""
    s = b.s
    u, v = arrow(b, x, y, -26, 44)
    if lines:
        s.line(u, v - 3.5, u + 92, v - 3.5, THIN, "5 3")
    s.line(u, v, u + 92, v, THIN)
    if ring:
        s.ring(u, v, 4, THIN)
    if flag:
        s.path([(u, v), (u, v + 20), (u + 11, v + 15), (u, v + 11)], 0.7, fill=False)
    m, w = u + 46, -1 if far else 1
    z = v - 3.5 if far else v
    if kind == "fillet":
        s.path([(m, z), (m, z + 11 * w), (m + 11, z)], 0.7)
    elif kind == "butt":
        s.path([(m - 6, z + 11 * w), (m, z), (m + 6, z + 11 * w)], 0.7)
    else:
        s.ring(m + 2, z + 6 * w, 5.5, 0.7)
    before, after = [*rows, ""][:2]
    if before:
        b.other(m - 9, z + 7 * w, before, "weld", at="right")
    if after:
        b.other(m + 15, z + 7 * w, after, "weld", at="left")
    if fork:
        p = u + 92
        for way in (-1, 1):
            s.line(p, v, p + 8, v + 8 * way, THIN)
        b.other(p + 11, v, str(fork), "weld", at="left")
