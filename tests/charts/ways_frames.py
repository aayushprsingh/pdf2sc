"""Frames, datums and tolerances whose meaning depends on what they are tied to (#301): at a face, at a size, under a note. A frame is no size; the size
beside it is one, and must not take a number from the frame. Signs after their names in the Unicode standard. All values are made up. Original code,
no packages.
"""

import math

from hand import THIN
from mark import dims, know, letters, note, ray, rig, told
from ink import MM
from single import drawer
from table import parts_of


def frame_at(b, x, y, cells, at="left", turn=0):
    """A frame at a place of the page; gives its box. `cells`: `⌖ ^ .01 ^ A`."""
    return b.other(x, y, ("frame", *cells.split(" ^ ")), "tolerance frame", at=at, turn=turn)


def triangle(b, x, y, angle, filled=True, line=10):
    """The foot of a datum on a face; `angle`: the way from the face to the letter. Gives the end of its line."""
    t = math.radians(angle)
    on = lambda u, v: (x + u * math.cos(t) - v * math.sin(t), y + u * math.sin(t) + v * math.cos(t))
    b.s.path([on(0, 5), on(0, -5), on(8, 0)], 0 if filled else 0.7, close=True, fill=filled)
    b.s.line(*on(8, 0), *on(8 + line, 0), THIN)
    return on(8 + line, 0)


@drawer("datum")
def datum(b, at="face", filled=True, letter="A", say="", old=False):
    """A datum letter at a face, in line with the arrow of a size, or under a frame. `old`: the letter stands between two dashes."""
    cell = f"-{letter}-" if old else letter
    b.place(-14 * b.k, -20 if at == "frame" else -8)
    b.block(0, 0, 28, 14)
    if at == "face":
        x, y = b.on((8, 0))
        if old:
            b.other(x, y - 9, ("frame", cell), "datum")
        else:
            x, y = triangle(b, x, y, 270, filled)
            b.other(x, y - 8, ("frame", cell), "datum")
        if say:
            dims(b, (0, 14), (28, 14), 24, say)
    elif at == "size":
        dims(b, (0, 14), (28, 14), 24, say)
        x, y = b.on((28, 14))
        if old:
            b.other(x + 16, y + 24, ("frame", cell), "datum")
        else:
            x, y = triangle(b, x + 0.5, y + 24, 0, filled)
            b.other(x, y, ("frame", cell), "datum", at="left")
    elif at == "line":
        x, y = b.on((28, 0))
        b.s.line(x + 3, y, x + 46, y, THIN)
        b.other(x + 34, y - 9 if old else y - 26, ("frame", cell), "datum")
        if not old:
            triangle(b, x + 34, y, 270, filled)
        if say:
            dims(b, (0, 14), (28, 14), 24, say)
    else:
        x, y = b.on((14, 14))
        box = frame_at(b, x + 14, y + 46, "⟂ ^ 0.05 ^ C")
        b.s.path([(x, y), (x, y + 46), (x + 14, y + 46)], THIN)
        b.end(x, y, 270)
        if old:
            b.other((box[0] + box[2]) / 2, box[1] - 8.6, ("frame", cell), "datum")
        else:
            x, y = triangle(b, (box[0] + box[2]) / 2 - 8, box[1], 270, filled, 5)
            b.other(x, y - 8, ("frame", cell), "datum")
        if say:
            dims(b, (0, 0), (28, 0), -24, say)


@drawer("frame_below")
def frame_below(b, d, four=False, say=""):
    """A hole note with its frame right under it, one leader for both. The frames stand after `//`, `;;` between two of them. `four`: four such holes."""
    inch = b.k > 10
    u = 1 / 25.4 if inch else 1
    b.place(-46, -30)
    b.block(-15 * u, (-18 if four else -8) * u, (7 if four else 13) * u, 8 * u)
    for x, y in ((0, 0), (-9, 0), (0, -10), (-9, -10))[:4 if four else 1]:
        b.ring(x, y, d)
    first, cells = say.split(" // ")
    tip, bend = ray(b, (0, 0), d, 58, 52)
    note(b, tip, bend, first, b.circle(0, 0, d), shoulder=5)
    y = bend[1] - 17
    for one in cells.split(" ;; "):
        frame_at(b, bend[0] + 8, y, one)
        y -= 16.5


@drawer("frame_of_size")
def frame_of_size(b, wide, say="", datum_=""):
    """A length with a frame hanging under its number, and perhaps a datum box under that."""
    b.place(-wide / 2 * b.k, 16)
    b.block(0, 0, wide, 12)
    first, cells = say.split(" // ")
    dims(b, (0, 0), (wide, 0), -26, first)
    x, y = b.on((wide / 2, 0))
    box = frame_at(b, x, y - 26 - 17, cells, at="middle")
    if datum_:
        b.other(x, box[1] - 9, ("frame", datum_), "datum")


@drawer("frame_to")
def frame_to(b, d, to="axis", say=""):
    """A shaft with its diameter. The arrow of the frame meets the arrow of the size and means the middle line, or stands beside it and means the
    surface."""
    b.place(-66, -14)
    b.block(0, -d / 2, 28, d / 2)
    b.axis((-2, 0), (30, 0))
    first, cells = say.split(" // ")
    dims(b, (28, -d / 2), (28, d / 2), -30, first, turn=0)
    x, y = b.on((28, d / 2))
    x += 30 if to == "axis" else 14
    b.s.path([(x, y), (x, y + 34), (x + 6, y + 34)], THIN) if to == "axis" else b.s.path([(x - 24, y), (x - 24, y + 34), (x - 18, y + 34)], THIN)
    b.end(x if to == "axis" else x - 24, y, 270)
    frame_at(b, x + 6 if to == "axis" else x - 18, y + 34, cells)


@drawer("odd_frame")
def odd_frame(b, kind, say=""):
    """Frames in other forms: `rows` with one sign for two rows, `pair` with two signs over each other and one value, `flag` with a pointed box behind,
    `around` with a circle at the corner of the leader, `arrow` with a two-way arrow under it, `empty` cells."""
    b.k = MM
    b.place(-46, -24)
    b.block(-12, -7, 12, 7)
    s, z = b.s, b.s.size
    x, y = b.on((0, 7))
    s.path([(x, y), (x + 18, y + 40), (x + 30, y + 40)], THIN)
    b.end(x, y, math.degrees(math.atan2(-40, -18)))
    x, y = x + 30, y + 40
    cells = say.split(" // ")
    if kind == "rows":
        sign, *rows = cells
        high = 1.62 * z
        s.path([(x, y - high), (x + 1.7 * z, y - high), (x + 1.7 * z, y + high), (x, y + high)], THIN, close=True)
        b.other(x + 0.85 * z, y, sign, "tolerance frame")
        for i, row in enumerate(rows):
            frame_at(b, x + 1.7 * z, y + (0.81 - 1.62 * i) * z, row)
    elif kind == "pair":
        high, wide = 1.4 * z, 2.6 * z
        s.path([(x, y - high), (x + wide, y - high), (x + wide, y + high), (x, y + high)], THIN, close=True)
        s.path([(x + wide, y - high), (x + 2.2 * wide, y - high), (x + 2.2 * wide, y + high), (x + wide, y + high)], THIN)
        for i, row in enumerate(cells[:2]):
            b.other(x + wide / 2, y + (0.6 - 1.2 * i) * z, row, "tolerance frame")
        b.other(x + 1.6 * wide, y, cells[2], "tolerance frame")
    elif kind == "flag":
        box = frame_at(b, x, y, cells[0])
        x, low, high = box[2], box[1], box[3]
        long = s.long(cells[1]) + 10
        s.path([(x, (low + high) / 2), (x + 7, low), (x + 7 + long, low), (x + 7 + long, high), (x + 7, high)], THIN, close=True)
        b.other(x + 9 + long / 2, y, cells[1], "tolerance frame")
    elif kind == "around":
        s.ring(x - 12, y, 4, THIN)
        frame_at(b, x, y, cells[0])
    elif kind == "arrow":
        box = frame_at(b, x, y, cells[0])
        b.other((box[0] + box[2]) / 2, box[1] - 9, "A \u2194 B", "between")
        for u, c in ((-12, "A"), (12, "B")):
            p, q = b.on((u, -7))
            b.s.line(p, q - 2, p, q - 12, THIN)
            b.other(p, q - 19, c, "point")
    elif kind == "words":
        box = frame_at(b, x, y, cells[0])
        b.other(box[0], box[1] - 9, cells[1], "note", at="left")
    elif kind == "empty":
        for i in range(6):
            s.line(x + i * 14, y - 8, x + i * 14, y + 8, THIN)
        for v in (-8, 8):
            s.line(x, y + v, x + 70, y + v, THIN)
        u, v = b.on((4, -7))
        u, v = triangle(b, u, v, 270)
        s.path([(u - 8, v), (u + 8, v), (u + 8, v - 15), (u - 8, v - 15)], THIN, close=True)
    else:  # one box without inner lines
        long = s.long(cells[0]) + 10
        s.path([(x, y - 8), (x + long, y - 8), (x + long, y + 9), (x, y + 9)], THIN, close=True)
        b.other(x + 5, y, cells[0], "tolerance frame", at="left")


@drawer("leaning_frame")
def leaning_frame(b, say=""):
    """A block in a pictorial view, and a frame that lies in its plane as a slanted parallelogram."""
    b.place(-30, -40)
    c, i = math.cos(math.radians(30)), 0.5
    on = lambda x, y, z: ((x - y) * c, (x + y) * i + z)
    long, deep, high = 24, 14, 12
    for a, *more in (((0, 0, 0), (long, 0, 0), (long, 0, high), (0, 0, high), (0, 0, 0)), ((0, 0, 0), (0, deep, 0), (0, deep, high), (0, 0, high)), ((0, deep, high), (long, deep, high), (long, 0, high))):
        b.shape(on(*a), *(on(*p) for p in more), close=False)
    x, y = b.on(on(long * 0.7, 0, high * 0.4))
    s = b.s
    start = x + 30, y - 24
    s.line(x, y, start[0] - 6, start[1] + 6, THIN)
    b.end(x, y, math.degrees(math.atan2(y - start[1] - 6, x - start[0] + 6)))
    # the letters lean with the plane: turned by 30 degrees and slanted against it
    t = math.radians(30)
    before = len(s.out)
    box = s.write(start[0], start[1], ("frame", *say.split(" ^ ")))
    drawn, (u, v) = s.out[before:], start
    s.out[before:] = [f"q {math.cos(t):.4f} {math.sin(t):.4f} 0 1 {u - u * math.cos(t):.3f} {-u * math.sin(t):.3f} cm", *drawn, "Q"]
    rise = (box[2] - box[0]) * math.sin(t)
    s.is_other("tolerance frame", (box[0], box[1] - 1, box[0] + (box[2] - box[0]) * math.cos(t), box[3] + rise), say.replace(" ^ ", "|"))


# Two units, and tolerances, in forms that the tolerance sheets do not have
@drawer("two_rows")
def two_rows(b, wide, say="", small=0):
    """A length with two rows in one gap of its line; `small`: how high the second one is, as a part of the first."""
    inch = b.k > 10
    b.place(-wide / 2 * b.k, 8)
    b.block(0, 0, wide, 0.5 if inch else 13)
    first, second = say.split(" // ")
    tips, _ = rig(b, (0, 0), (wide, 0), -34, whole=False)
    (x1, y), (x2, _) = tips
    m, size = (x1 + x2) / 2, b.s.size
    half = max(b.s.long(parts_of(first)), b.s.long(parts_of(second))) / 2 + 4
    b.s.line(x1, y, m - half, y, THIN)
    b.s.line(m + half, y, x2, y, THIN)
    one = b.write(m, y + 0.6 * size, parts_of(first))
    with letters(b, size * (small or 1)):
        two = b.write(m, y - 0.6 * size, parts_of(second))
    know(b, 0, f"{first} {second}", (min(one[0], two[0]), two[1], max(one[2], two[2]), one[3]), points=((0, 0), (wide, 0)), tips=tips)


@drawer("on_the_line")
def on_the_line(b, wide, say="", at="line", d=0):
    """Two limits with a level line between them, which is the line of the size itself, or the shoulder of a leader."""
    upper, lower = say.split(" // ")
    size = b.s.size
    if at == "line":
        b.place(-wide / 2 * b.k, 8)
        b.block(0, 0, wide, 13 if b.k < 10 else 0.5)
        tips, _ = rig(b, (0, 0), (wide, 0), -34)
        (x1, y), (x2, _) = tips
        m = (x1 + x2) / 2
        boxes = [b.write(m, y + 0.62 * size, upper), b.write(m, y - 0.62 * size, lower)]
        measures = {"points": ((0, 0), (wide, 0)), "tips": tips}
    else:
        b.place(-40, -26)
        b.block(-14, -9, 14, 9)
        b.ring(0, 0, d)
        tip, (x, y) = ray(b, (0, 0), d, 55, 50)
        long = max(b.s.wide(upper), b.s.wide(lower)) + 6
        b.s.path([tip, (x, y), (x + long, y)], THIN)
        b.end(*tip, 235)
        boxes = [b.write(x + long / 2, y + 0.62 * size, upper), b.write(x + long / 2, y - 0.62 * size, lower)]
        measures = {"circle": (0, 0, d)}
    know(b, 0, f"{upper} {lower}", (min(p[0] for p in boxes), boxes[1][1], max(p[2] for p in boxes), boxes[0][3]), **measures)


@drawer("half_high")
def half_high(b, d, say=""):
    """A sign and a count at half height before the stack of two units: `half_high 4.5 say=6X Ø // 4.5 // [.177]`."""
    front, upper, lower = say.split(" // ")
    b.place(-46, -26)
    b.block(-13, -13, 13, 6)
    for i in range(6):
        b.ring((i % 3 - 1) * 8, -8 * (i // 3), d)
    tip, (x, y) = ray(b, (0, 0), d, 55, 46)
    b.s.path([tip, (x, y), (x + 6, y)], THIN)
    b.end(*tip, 235)
    one = b.write(x + 9, y, front, at="left")
    size = b.s.size
    two = [b.write(one[2] + 3, y + n * 0.6 * size, w, at="left") for n, w in ((1, upper), (-1, lower))]
    know(b, 0, f"{front}{upper} {lower}", (one[0], two[1][1], max(p[2] for p in two), two[0][3]), circle=(0, 0, d))


@drawer("target")
def target(b, say=""):
    """Datum targets: a circle with a level bar, letter and number in its lower half, and a line to a cross on the face."""
    b.place(0, -22)
    b.block(-16, -9, 16, 9)
    for i, name in enumerate(say.split(" // ")):
        x, y = b.on(((-10, 0, 11)[i], (-3, 4, -2)[i]))
        for w in (-1, 1):
            b.s.line(x - 4, y - 4 * w, x + 4, y + 4 * w, 0.8)
        u, v = b.on(((-10, 0, 11)[i] + 3, 9))
        v += 28
        b.s.line(x + 1, y + 2, u, v - 11, THIN)
        b.s.ring(u, v, 11, THIN)
        b.s.line(u - 11, v, u + 11, v, THIN)
        with letters(b, 7):
            b.other(u, v - 4.8, name, "datum target")


@drawer("told_twice")
def told_twice(b, d, say=""):
    """A diameter whose tolerance is given in both units, each beside its own value."""
    first, second = say.split(" // ")
    b.place(-54, -26)
    b.block(-13, -9, 13, 9)
    b.ring(0, 0, d)
    tip, (x, y) = ray(b, (0, 0), d, 55, 56)
    b.s.path([tip, (x, y), (x + 5, y)], THIN)
    b.end(*tip, 235)
    one = b.write(x + 8, y, parts_of(first), at="left")
    two = b.write(x + 8, y - 2 * b.s.size, parts_of(second), at="left")
    know(b, 0, f"{first} {second}", (one[0], two[1], max(one[2], two[2]), one[3]), circle=(0, 0, d))


@drawer("keyway")
def keyway(b, wide, say=""):
    """A narrow keyway with two limits over each other, the arrows from outside."""
    u = 1 / 25.4 if b.k > 10 else 1
    b.place(-20, -16)
    r, half, deep = 13 * u, wide / 2, 5 * u
    a = math.degrees(math.asin(half / r))
    b.ring(0, 0, 2 * r, centre=False, start=round(90 + a), end=round(450 - a))
    top = math.sqrt(r * r - half * half)
    b.shape((half, top), (half, r - deep), (-half, r - deep), (-half, top), close=False)
    b.cross(0, 0)
    value, kind, more = told(b)
    b.dim((-half, r), (half, r), 22, parts_of(say), value, kind=kind, text="outside", arrows="out", **more)
