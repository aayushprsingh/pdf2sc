"""Views, sections and lines as the drawing standards allow them (#301, STANDARDS.md). Each has a size or two that must come out right whatever the
view shows beside it. All shapes and values are made up. Original code, no packages.
"""

import math

from hand import CHAIN, DASH, THIN
from mark import dims, letters, note, ray, words
from single import drawer
from ways_page import filled

TWO_DASH = "14 2 2 2 2 2"


def two(b, a, c, say, below=-22, right=-24):
    """A width under a part and a height at its right: `a` is its lower left corner, `c` its upper right one."""
    first, *more = say.split(" // ")
    dims(b, a, (c[0], a[1]), below, first, 0)
    if more:
        dims(b, (c[0], a[1]), c, right, more[0], 1, turn=0)


@drawer("half_part")
def half_part(b, half, high, form="strokes", whole=True, say=""):
    """One half of a part up to its middle line. `strokes`: two short ones across each end of that line; `over`: the edges run a little past it. The
    width is that of the whole and has one arrow, or goes `whole=no` from the edge to the middle line."""
    b.place(-half / 2 * b.k + 6, -high / 2 * b.k + 6)
    past = half + (2.5 if form == "over" else 0)
    b.shape((past, 0), (0, 0), (0, high * 0.3), (6, high * 0.3), (6, high * 0.7), (0, high * 0.7), (0, high), (past, high), close=False)
    b.axis((half, -4.5), (half, high + 4.5))
    if form == "strokes":
        for y in (-4, high + 3):
            for off in (0, 1):
                b.shape((half - 1.7, y + off), (half + 1.7, y + off), close=False, width=0.6)
    first, second = say.split(" // ")
    dims(b, (0, 0), (0, high), 24, second, 1, turn=0)
    if whole:
        x, y = b.on((0, 0))
        end, y = b.on((half, 0))[0] + 12, y - 32
        room = b.s.long(first) / 2 + 3
        m = (x + end) / 2
        b.s.line(x, y + 29, x, y - 5, THIN)
        b.s.line(x, y, m - room, y, THIN)
        b.s.line(m + room, y, end, y, THIN)
        b.end(x, y, 180)
        value, kind = b.case.answers[0]["value"], b.case.answers[0]["kind"]
        b.know(first, b.write(m, y, first), value, kind, {}, half=True)
    else:
        dims(b, (0, 0), (half, 0), -32, first, 0, extend=(True, False))
    b.s.labels["sizes"].append(b.s.labels["sizes"].pop(-2))


@drawer("slanted_view")
def slanted_view(b, wide, high, turn, say=""):
    """A view that stands turned on the sheet by the angle under it."""
    b.place(-20, -34)
    t = math.radians(turn)
    on = lambda u, v: (u * math.cos(t) - v * math.sin(t), u * math.sin(t) + v * math.cos(t))
    b.shape(on(0, 0), on(wide, 0), on(wide, high), on(0, high))
    b.ring(*on(wide * 0.3, high / 2), 5)
    first, second, *rows = say.split(" // ")
    dims(b, on(0, high), on(wide, high), 18, first, 0)
    dims(b, on(wide, 0), on(wide, high), -18, second, 1)
    for i, row in enumerate(rows):
        words(b, -50, -62 - 13 * i, row, "caption", size=8)


@drawer("cut_view")
def cut_view(b, form, say=""):
    """Sections. `number`: the hatch leaves room for a number; `half`: one half of a bushing cut, one from outside; `rib`: a rib that has no hatch; `thin`: a gasket all black; `front`: a thin line of long and
    two short dashes for what stands before the cut; `turned_hole`: a flange whose hole is turned into the cut; `local`: a piece cut open in a wavy line."""
    b.place(-20 * b.k, -26)
    if form == "half":
        b.block(0, 0, 40, 26)
        cut = (0, 18), (40, 18), (40, 26), (0, 26)
        b.shape((0, 18), (40, 18), close=False)
        b.hatch(*cut)
        b.axis((-3, 13), (43, 13))
        two(b, (0, 0), (40, 26), say)
    elif form == "rib":
        b.shape((0, 0), (40, 0), (40, 6), (12, 6), (12, 26), (0, 26))
        b.shape((12, 26), (36, 6), close=False)
        b.hatch((0, 0), (40, 0), (40, 6), (12, 6), (12, 26), (0, 26))
        first, second = say.split(" // ")
        dims(b, (0, 0), (40, 0), -22, first, 0)
        dims(b, (40, 0), (40, 6), -24, second, 1, turn=0, text="outside", arrows="out", tail=12)
    elif form == "thin":
        for y in (0, 10.8):
            b.block(0, y, 40, y + 10)
            b.hatch((0, y), (40, y), (40, y + 10), (0, y + 10), turn=45 if y else 135)
        filled(b, (0, 10), (40, 10), (40, 10.8), (0, 10.8), colour="black")
        two(b, (0, 0), (40, 20.8), say)
    elif form == "front":
        some = (0, 0), (40, 0), (40, 20), (0, 20)
        b.shape(*some)
        b.hatch(*some)
        b.shape((12, 20), (12, 9), (24, 9), (24, 20), close=False, width=THIN, dash=TWO_DASH)
        two(b, (0, 0), (40, 20), say)
    elif form == "number":
        some = (0, 0), (40, 0), (40, 24), (0, 24)
        b.shape(*some)
        x, room = 26, (22, 9, 30, 15)
        b.hatch(*some[:2], (40, 12), (room[2], 12), (room[2], room[1]), (room[0], room[1]), (room[0], room[3]), (room[2], room[3]), (room[2], 12), (40, 12), *some[2:])
        first, second = say.split(" // ")
        dims(b, (0, 0), (40, 0), -22, first, 0)
        dims(b, (x, 0), (x, 24), 0.001, second, 1, extend=(False, False), turn=0)
    elif form == "local":
        b.block(0, 0, 40, 18)
        wave = [(10 + 16 * i / 20, 18 - 11 * math.sin(math.pi * i / 20) - 0.7 * math.sin(i * 1.6)) for i in range(21)]
        b.shape(*wave, close=False, width=THIN)
        b.shape((15, wave[8][1]), (15, 18), close=False)
        b.shape((21, wave[12][1]), (21, 18), close=False)
        for some in ((wave[0], *wave[1:9], (15, 18)), ((21, 18), *wave[13:21])):
            b.hatch(*some, step=4)
        two(b, (0, 0), (40, 18), say)
    else:
        b.place(-96, -10)
        b.block(0, -17, 9, 17)
        for y in (-12, 12):
            for side in (-2, 2):
                b.shape((0, y + side), (9, y + side), close=False)
            b.axis((-2, y), (11, y))
        for y1, y2 in ((-17, -14), (-10, 10), (14, 17)):
            b.hatch((0, y1), (9, y1), (9, y2), (0, y2))
        first, second = say.split(" // ")
        dims(b, (0, -17), (9, -17), -22, first, 0, text="outside", arrows="out", tail=12)
        b.place(34, -10)
        b.ring(0, 0, 34)
        b.ring(0, 0, 24, centre=False, width=0.35, dash=CHAIN)
        for a in (45, 135, 225, 315):
            t = math.radians(a)
            b.ring(12 * math.cos(t), 12 * math.sin(t), 4, centre=False)
        p = 12 * math.cos(math.radians(45)), 12 * math.sin(math.radians(45))
        note(b, *ray(b, p, 4, 70, 38), second, b.circle(*p, 4), first=1, shoulder=4, side=-1)


@drawer("arm")
def arm(b, wide, high, form="inside", say=""):
    """A long arm and the shape of its cross section. `inside`: turned in its place, in thin lines; `beside`: under the arm, tied to it by a middle line."""
    b.place(-wide / 2 * b.k, 10 if form == "beside" else -14)
    b.block(0, 0, wide, high)
    x, y = wide * 0.6, high / 2 if form == "inside" else -13
    oval = [(x + 3 * math.cos(math.radians(t)), y + high / 2 * math.sin(math.radians(t))) for t in range(0, 360, 15)]
    b.shape(*oval, width=THIN if form == "inside" else 1.4)
    b.hatch(*oval, step=4)
    b.axis((x, y - high / 2 - 2), (x, high + 2))
    first, second = say.split(" // ")
    dims(b, (0, high), (wide, high), 24, first, 0)
    dims(b, (0, 0), (0, high), 24, second, 1, turn=0)


@drawer("some_teeth")
def some_teeth(b, wide, pitch, say=""):
    """A rack of which only two teeth are drawn, the others are a thin line; count and pitch stand in the notes."""
    b.place(-wide / 2 * b.k, -14)
    tooth = lambda x: [(x, 8), (x + pitch * 0.3, 14), (x + pitch * 0.6, 14), (x + pitch * 0.9, 8)]
    b.shape(*tooth(2), *tooth(2 + pitch), (2 + 2 * pitch, 8), close=False)
    b.shape((2 + 2 * pitch, 14), (wide, 14), close=False, width=THIN)
    b.shape((2 + 2 * pitch, 8), (wide, 8), close=False, width=THIN)
    b.shape((2, 8), (0, 8), (0, 0), (wide, 0), (wide, 14), close=False)
    first, second = say.split(" // ")
    dims(b, (0, 0), (wide, 0), -24, first, 0)
    x, y = b.on((2 + pitch * 1.45, 14))
    note(b, (x, y), (x + 20, y + 30), second, {}, first=1, shoulder=5)


@drawer("line_in_face")
def line_in_face(b, wide, high, form="soft", say=""):
    """One line in the face of a part. `soft`: it stops before the outline, an edge between two round faces; `bend`: from edge to edge of a flat sheet, here
    it is bent; `meet`: the straight line where two round bodies meet; `raw`: the finished part in long and two short dashes inside the raw one."""
    b.place(-wide / 2 * b.k, -high / 2 * b.k + 6)
    b.block(0, 0, wide, high)
    rows = say.split(" // ")
    if form == "soft":
        b.shape((2, high * 0.6), (wide - 2, high * 0.6), close=False, width=THIN)
    elif form == "bend":
        b.shape((wide * 0.4, 0), (wide * 0.4, high), close=False, width=THIN)
        x, y = b.on((wide * 0.4, high * 0.7))
        b.other(x + 5, y, rows[2], "note", at="left")
    elif form == "meet":
        x = wide * 0.5
        b.axis((-3, high / 2), (wide + 3, high / 2))
        b.axis((x, -3), (x, high + 3))
        for side in (-4, 4):
            b.shape((x + side, 0), (x + side, high), close=False)
    else:
        b.shape((3, 3), (wide - 3, 3), (wide - 3, high - 3), (3, high - 3), width=THIN, dash=TWO_DASH)
        dims(b, (0, 0), (wide, 0), -40, rows[0], 0)
        dims(b, (3, 3), (wide - 3, 3), -3 * b.k - 18, rows[1], 1, gap=4)
        return
    two(b, (0, 0), (wide, high), " // ".join(rows[:2]))


@drawer("oblique")
def oblique(b, wide, high, deep, say=""):
    """A block in a slanted view whose lines to the back are drawn half as long as they are."""
    b.place(-wide / 2 * b.k - 16, -36)
    c = deep / 2 * math.cos(math.radians(45))
    b.block(0, 0, wide, high)
    b.shape((0, high), (c, high + c), (wide + c, high + c), (wide + c, c), (wide, 0), close=False)
    b.shape((wide, high), (wide + c, high + c), close=False)
    first, second, third = say.split(" // ")
    dims(b, (0, 0), (wide, 0), -22, first, 0)
    dims(b, (0, 0), (0, high), 22, second, 1, turn=0)
    dims(b, (wide, 0), (wide + c, c), -18, third, 2, nts=True, turn=0)


@drawer("by_arrow")
def by_arrow(b, wide, say="", form="same"):
    """A view that an arrow with a letter names, at any place. `form=small`: a small letter at the arrow and a capital over the view."""
    first, second = say.split(" // ")
    b.place(-98, -14)
    b.block(0, 0, wide, 12)
    b.block(wide - 8, 0, wide, 20)
    dims(b, (0, 0), (wide, 0), -24, first, 0)
    x, y = b.on((-1, 6))
    b.s.line(x + 40, y + 50, x + 40, y + 24, 1.0)
    b.end(x + 40, y + 21, 270)
    b.other(x + 49, y + 42, "b" if form == "small" else "B", "view letter")
    b.place(28, 10)
    b.block(0, 0, 20, 10)
    b.ring(10, 5, 4, centre=False)
    dims(b, (0, 0), (20, 0), -22, second, 1)
    x, y = b.on((10, 10))
    b.other(x, y + 14, "B" if form == "small" else "VIEW B", "view letter")


@drawer("mirror_sign")
def mirror_sign(b, wide, say=""):
    """The sign of a view from above in a mirror: the cone stands over its rings, and the arrow is black. For building sheets."""
    b.place(-70, -10)
    b.block(0, 0, wide, 12)
    dims(b, (0, 0), (wide, 0), -24, say)
    s, x, y = b.s, b.frame[2] - 40, b.frame[1] + 80
    s.path([(x - 5, y + 40), (x + 5, y + 40), (x + 10, y + 16), (x - 10, y + 16)], 0.7, close=True)
    for r in (5, 10):
        s.ring(x, y, r, 0.7)
    s.line(x, y - 14, x, y + 46, 0.35, CHAIN)
    s.line(x - 14, y, x + 14, y, 0.35)
    b.place(-70, 50)
    s.line(*b.on((4, 0)), *b.on((14, 0)), 1.0)
    b.end(*b.on((16, 0)), 0)


@drawer("slot_view")
def slot_view(b, long, wide, say=""):
    """A shaft with a keyway, and over it only the shape of the slot, tied to it by a middle line."""
    b.place(-22 * b.k, -28)
    b.block(0, 0, 44, 14)
    b.axis((-3, 7), (47, 7))
    x, r = 12, wide / 2
    b.shape((x, 14), (x, 10), (x + long, 10), (x + long, 14), close=False, dash=DASH, width=0.7)
    m = 24
    for side in (-r, r):
        b.shape((x + r, m + side), (x + long - r, m + side), close=False)
    b.ring(x + r, m, wide, centre=False, start=90, end=270)
    b.ring(x + long - r, m, wide, centre=False, start=-90, end=90)
    b.axis((x + long / 2, 6), (x + long / 2, m + r + 2))
    first, second = say.split(" // ")
    dims(b, (0, 0), (44, 0), -22, first, 0)
    dims(b, (x, m), (x + long, m), 24, second, 1, gap=4)


@drawer("angle_pair")
def angle_pair(b, form="first", say=""):
    """A step block from the front and from above, with the sign of the projection: first angle has the view from above under the front view."""
    first = form == "first"
    front, above = (22, -44) if first else (-46, 14)
    b.place(-94, front)
    b.shape((0, 0), (34, 0), (34, 14), (22, 14), (22, 7), (0, 7))
    b.place(-94, above)
    b.block(0, 0, 34, 10)
    b.shape((22, 0), (22, 10), close=False)
    b.ring(8, 3.5, 4, centre=False)
    one, two_, three = say.split(" // ")
    b.place(-94, min(front, above))
    dims(b, (0, 0), (34, 0), -20, one, 0)
    b.place(-94, front)
    dims(b, (34, 0), (34, 14), -22, two_, 1, turn=0)
    b.place(-94, above)
    dims(b, (34, 0), (34, 10), -22, three, 2, turn=0)
    s, x, y = b.s, b.frame[2] - 40, b.frame[1] + 34
    cone, ring = (x - 14, x + 18) if first else (x + 14, x - 18)
    s.path([(cone - 10, y - 8), (cone + 10, y - 4), (cone + 10, y + 4), (cone - 10, y + 8)] if first else [(cone - 10, y - 4), (cone + 10, y - 8), (cone + 10, y + 8), (cone - 10, y + 4)], 0.7, close=True)
    for r in (4, 8):
        s.ring(ring, y, r, 0.7)
    s.line(x - 32, y, x + 32, y, 0.35, CHAIN)


@drawer("tall_number")
def tall_number(b, wide, say=""):
    """The number of a part in the list, twice as high as the sizes and without a circle."""
    first, number = say.split(" // ")
    b.place(-wide / 2 * b.k, -14)
    b.block(0, 0, wide, 12)
    dims(b, (0, 0), (wide, 0), -24, first)
    x, y = b.on((wide * 0.7, 8))
    b.s.line(x, y, x + 20, y + 40, THIN)
    b.end(x, y, 0, "dot")
    with letters(b, 2 * b.s.size):
        b.other(x + 26, y + 50, number, "item number")
