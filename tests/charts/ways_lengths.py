"""Ways to give a length that need a shape of their own (#301): numbers on a bent line, centre lines as extension lines, letters for numbers, breaks,
pictorial views, coordinates. All shapes and values are made up. Original code, no packages.
"""

import math

from hand import CHAIN, THIN
from mark import dims, grid, know, letters, note, rig, told, zigzag
from single import drawer
from table import parts_of


@drawer("pulled")
def pulled(b, wide, off=-26, run=14, drop=-16, shelf=10, side=1, way="level", say=""):
    """A narrow place with arrows from outside; the tail of one arrow bends to a level number that stands away from it."""
    v = "upright" if way == "upright" else "level"
    high = 12 if b.k < 10 else 0.5
    b.place(-10 * side - wide / 2 * b.k, 6)
    if v == "level":
        b.shape((-high, 0), (0, 0), (0, high / 3), (wide, high / 3), (wide, 0), (wide + high, 0), (wide + high, high), (-high, high))
        ends = (0, 0), (wide, 0)
    else:
        b.shape((0, 0), (high * 1.6, 0), (high * 1.6, wide), (0, wide))
        ends, off = ((high * 1.6, 0), (high * 1.6, wide)), -abs(off)
    tips, (c, i) = rig(b, *ends, off, "out", v, tail=run)
    x, y = tips[1 if side > 0 else 0]
    x, y = x + side * run * c, y + side * run * i
    way_out = side if v == "level" else 1
    far = (x, y + drop) if v == "level" else (x + abs(drop), y)
    b.s.path([(x, y), far, (far[0] + shelf * way_out, far[1])], THIN)
    box = b.write(far[0] + (shelf + 3) * way_out, far[1], parts_of(say), at="left" if way_out > 0 else "right")
    know(b, 0, say, box, points=ends, tips=tips)


@drawer("to_axis")
def to_axis(b, edge, wide, hole=6, say=""):
    """From the edge of a plate to the centre line of a hole: the long dash-dot line is the extension line."""
    b.place(-wide / 2 * b.k, -4)
    b.block(0, 0, wide, 18)
    for x in (edge, wide - 8):
        b.ring(x, 9, hole, centre=False)
        b.s.line(*b.on((x - hole / 2 - 2, 9)), *b.on((x + hole / 2 + 2, 9)), 0.35, CHAIN)
        b.axis((x, 21), (x, -12.5 if x == edge else -2))
    dims(b, (0, 0), (edge, 0), -30, say, extend=(True, False))


@drawer("on_a_line")
def on_a_line(b, wide, at="digit", say=""):
    """The number lies on another line: a centre line runs through a digit, or the last digit touches the arrow."""
    b.place(-wide / 2 * b.k, -6)
    b.block(0, 0, wide, 14)
    long = b.s.long(parts_of(say))
    if at == "digit":
        x = wide / 2 - (long * 0.18) / b.k
        b.axis((x, 17), (x, -16))
        dims(b, (0, 0), (wide, 0), -30, say, text="over")
    elif at == "edge":  # the number stands across an edge of the part
        dims(b, (0, 0), (wide, 0), 0.6 * 14 * b.k, say, text="over", extend=(False, False), slide=0)
        b.shape((wide * 0.5, 0), (wide * 0.5, 14), close=False, width=0.7)
    else:
        dims(b, (0, 0), (wide, 0), -30, say, text="over", slide=(wide * b.k - long) / 2 - 1)


@drawer("lettered")
def lettered(b, kind="letters", say=""):
    """Letters in place of numbers, with their values in a table; `mixed`: some sizes are numbers."""
    k = [0, 12, 30, 42]
    b.place(-21 * b.k, 14)
    b.shape((0, 0), (42, 0), (42, 5), (30, 5), (30, 10), (12, 10), (12, 5), (0, 5))
    names = ("A", "B", "C") if kind == "letters" else ("12", "A", "B")
    place = []
    for i, (p, q) in enumerate(zip(k, k[1:])):
        tips, _ = rig(b, (p, 0), (q, 0), -20, extend=(i == 0, True), whole=False)
        (x1, y), (x2, _) = tips
        half = b.s.long(names[i]) / 2 + 3
        b.s.line(x1, y, (x1 + x2) / 2 - half, y, THIN)
        b.s.line((x1 + x2) / 2 + half, y, x2, y, THIN)
        place.append((b.write((x1 + x2) / 2, y, names[i]), tips, ((p, 0), (q, 0))))
    x, y = b.on((0, 0))
    values = say.split(" // ")
    cells = grid(b, x, y - 44, [30] * 4, [("NO.", *[n for n in names if n.isalpha()][:3])[:4], ("1", *values)] if kind == "letters" else [("NO.", "A", "B"), ("1", *values)], row=15, size=8)
    column = 0
    for i, name in enumerate(names):
        box, tips, points = place[i]
        if name.isalpha():
            column += 1
            know(b, i, values[column - 1], cells[1][column], points=points, tips=tips, by_letter=name)
        else:
            know(b, i, name, box, points=points, tips=tips)


@drawer("detail")
def detail(b, value, times=4, say=""):
    """A small groove in a circle, and beside it the same larger, with the size only there."""
    b.place(-88, -10)
    w = value
    b.shape((0, 0), (22, 0), (22, 10), (14 + w, 10), (14 + w, 9), (14, 9), (14, 10), (0, 10))
    x, y = b.on((14 + w / 2, 9.5))
    b.s.ring(x, y, 11, THIN)
    b.other(x + 14, y + 12, "A", "detail letter")
    k = b.k
    b.place(30, 2)
    b.k = k * times
    cx, cy = b.on((w / 2, 0))
    b.s.ring(cx, cy, 40, THIN)
    b.shape((-1.8, 1), (0, 1), (0, 0), (w, 0), (w, 1), (w + 1.8, 1), close=False)
    b.dim((0, 1), (w, 1), 11, parts_of(say), told(b)[0], text="over", drawn=value * times)
    b.k = k
    b.other(cx, cy - 52, "DETAIL A", "caption")
    b.other(cx, cy - 66, f"SCALE {times}:1", "caption")


@drawer("across_inside")
def across_inside(b, wide, high=30, gap=0, inset=0, form="fill", say="", way="level"):
    """The size line lies inside the part, and its arrows end on the edges of the part or float beside them: no extension lines."""
    b.place(-wide / 2 * b.k, -high / 2 * b.k)
    b.block(0, 0, wide, high)
    if way == "upright":
        dims(b, (wide / 2, 0), (wide / 2, high), 0.001, say, extend=(False, False), turn=0)
    elif inset:
        tips, _ = rig(b, (gap, inset), (wide - gap, inset), 0.001, form=form, extend=(False, False))
        box = b.write((tips[0][0] + tips[1][0]) / 2, tips[0][1] + 8, parts_of(say))
        know(b, 0, say, box, points=((0, 0), (wide, 0)), tips=tips)
    else:
        dims(b, (0, high * 0.4), (wide, high * 0.4), 0.001, say, extend=(False, False))


@drawer("isometric")
def isometric(b, long, deep, high, skew=True, say=""):
    """A block in a pictorial view with its three sizes along the three axes; the numbers lean with them or stay level."""
    b.place(-8, -34)
    c, i = math.cos(math.radians(30)), math.sin(math.radians(30))
    on = lambda x, y, z: ((x - y) * c, (x + y) * i + z)
    for a, *more in (((0, 0, 0), (long, 0, 0), (long, 0, high), (0, 0, high), (0, 0, 0)), ((0, 0, 0), (0, deep, 0), (0, deep, high), (0, 0, high)), ((0, deep, high), (long, deep, high), (long, 0, high))):
        b.shape(on(*a), *(on(*p) for p in more), close=False)
    out = 26 / b.k
    values = say.split(" // ")
    for n, (p, q, away, turn) in enumerate((((0, 0, 0), (long, 0, 0), (0, -out, 0), 30), ((0, 0, 0), (0, deep, 0), (-out, 0, 0), -30), ((long, 0, 0), (long, 0, high), (out, 0, 0), 90))):
        u, v = b.on(on(*p)), b.on(on(*q))
        far = tuple(b.k * n_ for n_ in on(*away))
        tips = [(u[0] + far[0], u[1] + far[1]), (v[0] + far[0], v[1] + far[1])]
        for (x, y), (x2, y2) in zip((u, v), tips):
            b.s.line(x + far[0] * 0.12, y + far[1] * 0.12, x2 + far[0] * 0.2, y2 + far[1] * 0.2, THIN)
        way = math.degrees(math.atan2(tips[1][1] - tips[0][1], tips[1][0] - tips[0][0]))
        b.s.line(*tips[0], *tips[1], THIN)
        b.end(*tips[0], way + 180)
        b.end(*tips[1], way)
        x, y = (tips[0][0] + tips[1][0]) / 2, (tips[0][1] + tips[1][1]) / 2
        if skew:
            side = -8 if turn != 90 else 8
            t = math.radians(turn)
            box = b.write(x - side * math.sin(t) if turn != 90 else x + 8, y + side * math.cos(t) if turn != 90 else y, values[n], turn=turn)
        else:
            box = b.write(x + (12, -12, 12)[n], y - (6, 6, 0)[n], values[n])
        value = told(b, n)[0]
        if abs((long, deep, high)[n] - value) > 0.01:
            raise ValueError(f"{b.case.name}: a side is not as long as it says")
        points = [b.s.shown(*u), b.s.shown(*v)]
        know(b, n, values[n], box, tips=tips, turn=turn if skew else 0, pictorial=True)
        b.s.labels["sizes"][-1]["measures"] = {"points": points}


@drawer("broken")
def broken(b, drawn, say="", kind="end", high=12):
    """A part that is not shown whole: `end`: the size line is cut off by a zigzag; `line`: the size line has a zigzag in its middle; `bar`: a round bar
    with S-shaped ends and a gap."""
    b.place(-drawn / 2 * b.k, 2)
    if kind == "end":
        b.shape((drawn, high), (0, high), (0, 0), (drawn, 0), close=False)
        zigzag(b, (b.on((drawn, 0))[0], b.on((0, 0))[1] - 5), (b.on((drawn, 0))[0], b.on((0, high))[1] + 5))
        x, y = b.on((0, 0))
        x2, y = b.on((drawn, 0))[0], y - 30
        b.s.line(x, y + 27, x, y - 5, THIN)
        half = b.s.long(parts_of(say)) / 2 + 3
        m = (x + x2) / 2
        b.s.line(x, y, m - half, y, THIN)
        zigzag(b, (m + half, y), (x2 + 6, y))
        b.end(x, y, 180)
        know(b, 0, say, b.write(m, y, parts_of(say)), partly=True)
        return
    if kind == "line":
        b.block(0, 0, drawn, high)
        tips, _ = rig(b, (0, 0), (drawn, 0), -30, whole=False)
        zigzag(b, *tips)
        know(b, 0, say, b.write(b.on((drawn * 0.25, 0))[0], tips[0][1] + 8, parts_of(say)), points=((0, 0), (drawn, 0)), tips=tips, drawn=drawn)
        return
    m = drawn / 2
    for a, side in ((0, 1), (drawn, -1)):
        e = m - side * 2
        b.shape((e, high), (a, high), (a, 0), (e, 0), close=False)
        for y1, way in ((0, 1), (high / 2, -1)):
            b.shape(*((e + way * 1.4 * math.sin(math.pi * t / 8), y1 + high / 2 * t / 8) for t in range(9)), close=False, width=0.7)
    tips, _ = rig(b, (0, 0), (drawn, 0), -30)
    know(b, 0, say, b.write((tips[0][0] + tips[1][0]) / 2, tips[0][1] + 8, parts_of(say)), points=((0, 0), (drawn, 0)), tips=tips, drawn=drawn)


@drawer("two_crossing")
def two_crossing(b, wide, high, say=""):
    """The extension line of one size runs through the first digit of the other one."""
    b.place(-wide / 2 * b.k + 12, -high / 2 * b.k + 6)
    b.block(0, 0, wide, high)
    first, second = say.split(" // ")
    dims(b, (0, 0), (wide, 0), -26, first)
    x = b.on((0, 0))[0] - 24
    tips = [(x, b.on((0, 0))[1]), (x, b.on((0, high))[1])]
    for _, y in tips:
        b.s.line(x - 5, y, b.on((0, 0))[0] - 3, y, THIN)
    b.s.line(*tips[0], *tips[1], THIN)
    b.end(*tips[0], 270)
    b.end(*tips[1], 90)
    y = (tips[0][1] + tips[1][1]) / 2
    long = b.s.long(second)
    know(b, 1, second, b.write(x + 4, y, second, at="left"), points=((0, 0), (0, high)), tips=tips)
    b.s.line(x + 4 + long * 0.22, y - 22, x + 4 + long * 0.22, y + 22, THIN)  # of a size that lies farther out


@drawer("long_extension")
def long_extension(b, say=""):
    """The extension line of a step passes two other sizes before its own arrow meets it."""
    b.place(-20 * b.k, 28)
    b.shape((0, 0), (40, 0), (40, 6), (28, 6), (28, 12), (0, 12))
    a, c, e = say.split(" // ")
    dims(b, (0, 0), (40, 0), -22, a, 0)
    dims(b, (0, 0), (14, 0), -44, c, 1)
    dims(b, (28, 6), (40, 0), -88, e, 2, way="level", gap=3)


@drawer("sharp")
def sharp(b, wide, r=5, say=""):
    """To the sharp corner that is not there: two thin lines cross outside of the round."""
    b.place(-wide / 2 * b.k, -14)
    h = 16
    b.shape((wide - r, h), (0, h), (0, 0), (wide, 0), (wide, h - r), close=False)
    b.ring(wide - r, h - r, 2 * r, centre=False, end=90)
    b.s.line(*b.on((wide - r, h)), *b.on((wide + 2, h)), THIN)
    b.s.line(*b.on((wide, h - r)), *b.on((wide, h + 2)), THIN)
    dims(b, (0, h), (wide, h), 26, say, gap=8)


@drawer("one_end")
def one_end(b, say=""):
    """One extension line, one arrow, and the words at its tail; nothing shows the second end."""
    b.place(-46, -14)
    b.block(0, 0, 20, 14)
    x, y = b.on((20, 14))
    b.s.line(x, y + 3, x, y + 26, THIN)
    b.s.line(x, y + 20, x + 22, y + 20, THIN)
    b.end(x, y + 20, 180)
    b.other(x + 25, y + 20, parts_of(say), "reference", at="left")


@drawer("few")
def few(b, wide, high, say=""):
    """A plate with holes and notches, and only its width and height are given."""
    b.place(-wide / 2 * b.k + 12, -high / 2 * b.k + 8)
    edge = [(0, 0)]
    for x in (8, 16, 24):
        edge += [(x, 0), (x, 3), (x + 4, 3), (x + 4, 0)]
    edge += [(wide, 0), (wide, high)]
    for x in (28, 20, 12):
        edge += [(x, high), (x, high - 3), (x - 4, high - 3), (x - 4, high)]
    b.shape(*edge, (0, high))
    for x, y in ((6, 9), (wide - 6, 9), (6, high - 9), (wide - 6, high - 9)):
        b.ring(x, y, 3, centre=False)
    first, second = say.split(" // ")
    dims(b, (0, 0), (wide, 0), -24, first, 0)
    dims(b, (0, 0), (0, high), 26, second, 1, turn=0)


# Coordinates
@drawer("points")
def points(b, say=""):
    """Holes whose places are words at them, and a small cross for the zero."""
    b.place(0, -6)
    b.block(-34, -22, 34, 22)
    x, y = b.on((0, 0))
    b.s.line(x - 5, y, x + 5, y, THIN)
    b.s.line(x, y - 5, x, y + 5, THIN)
    with letters(b, 7):
        b.other(x, y - 13, "O (0,0)", "zero")
    for (u, v), text in zip(((-20, 12), (20, 12), (20, -12)), say.split(" // ")):
        b.ring(u, v, 5, centre=False)
        p, q = b.on((u, v))
        with letters(b, 7.5):
            b.other(p, q + (13 if v > 0 else 13), text, "coordinate")


@drawer("ordinates")
def ordinates(b, *places, bent=(), zero=0, say=""):
    """Lines from places of the edge to their numbers, the values from a zero. `bent`: how far each line steps aside, in points."""
    low, high = min(places), max(places)
    b.place(-(low + high) / 2 * b.k, 4)
    b.block(low - 4, 0, high + 4, 14)
    for u in places:
        if u not in (low, high) or zero:
            b.ring(u, 7, 1.6, centre=False)
    values = say.split(" // ")
    x0, y0 = b.on((zero, 0))
    for i, (u, said) in enumerate(zip(places, values)):
        x, y = b.on((u, 0))
        off = bent[i] if bent else 0
        b.s.path([(x, y - 3), (x, y - 12), (x + off, y - 24), (x + off, y - 34)] if off else [(x, y - 3), (x, y - 34)], THIN)
        text = parts_of(said)
        box = b.write(x + off, y - 38, text, 90, "right")
        value, kind, more = told(b, i)
        if abs(abs(u - zero) - value) > 0.02:
            raise ValueError(f"{b.case.name}: {said} is not where it says")
        cnt = more.pop("count")
        b.know(text, box, value, kind, {"points": [b.s.shown(x0, y0), b.s.shown(x, y)]}, None, 90, cnt, ordinate=True, **more)


@drawer("crowded")
def crowded(b, say=""):
    """Twelve sizes in a small place, some of them with one arrow for two."""
    values = say.split(" // ")
    k = [0, 7, 13, 20, 28, 34, 40]
    b.place(-20 * b.k + 8, -12)
    b.block(0, 0, 40, 20)
    for u in k[1:-1]:
        b.shape((u, 0), (u, 20), close=False, width=0.7)
    for v in (6, 13):
        b.shape((0, v), (40, v), close=False, width=0.7)
    with letters(b, 7.5):
        for i, (p, q) in enumerate(zip(k, k[1:])):
            dims(b, (p, 0), (q, 0), -13, values[i], i, text="over", extend=(i == 0, True))
        for i, (p, q) in enumerate(((0, 20), (20, 40))):
            dims(b, (p, 0), (q, 0), -25, values[6 + i], 6 + i, text="over", extend=(i == 0, True))
        dims(b, (0, 0), (40, 0), -37, values[8], 8, text="over")
        for i, (p, q) in enumerate(((0, 6), (6, 13), (13, 20))):
            dims(b, (0, p), (0, q), 13, values[9 + i], 9 + i, text="over", extend=(i == 0, True))


@drawer("spaces")
def spaces(b, count, step, say="", form="line"):
    """Equal steps in one text: at one size line over all of them, or as words at the row of holes."""
    whole = count * step
    b.place(-whole / 2 * b.k, 0)
    b.block(-6, 0, whole + 6, 13)
    for i in range(count + 1):
        b.ring(i * step, 6.5, 3.4)
    if form == "line":
        b.dim((0, 0), (whole, 0), -28, parts_of(say), told(b)[0], count=told(b)[2]["count"], text="over", spread=whole)
    else:
        x, y = b.on((step, 8.2))
        note(b, (x, y), (x + 10, y + 30), say, {"points": [b.s.shown(*b.on((0, 6.5))), b.s.shown(*b.on((step, 6.5)))]}, shoulder=4)


@drawer("both_views")
def both_views(b, say=""):
    """The same width is given in two views."""
    first, second = say.split(" // ")
    b.place(-15 * b.k, 28)
    b.block(0, 0, 30, 8)
    dims(b, (0, 0), (30, 0), -16, first, 0)
    b.place(-15 * b.k, -46)
    b.block(0, 0, 30, 12)
    dims(b, (0, 0), (30, 0), -20, second, 1)


@drawer("centre")
def centre(b, wide, high=16, turned=False, sign=True, say=""):
    """A size from the middle of a part, whose centre line has the sign of a C and an L at its end."""
    b.place(0, -4)
    b.block(-wide, -high / 2, wide, high / 2)
    dims(b, (0, -high / 2), (wide, -high / 2), -28, say, extend=(False, True))
    x, y = b.on((0, high / 2))
    b.axis((0, -high / 2 - 12.5), (0, high / 2 + 5))
    if sign:
        with letters(b, 11):
            b.other(x - 2, y + 24, "C", "centre line sign", turn=90 if turned else 0)
            b.other(x + 3, y + 21, "L", "centre line sign", turn=90 if turned else 0)