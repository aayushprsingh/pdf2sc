"""The ways to draw that a line of the table can name (#301): the common ones here, which most new lines need, and all others in the ways_*.py
beside it. README.md lists them. All shapes and values are made up. Original code, no packages.
"""

import math

import ways_frames  # noqa: F401
import ways_holes  # noqa: F401
import ways_lengths  # noqa: F401
import ways_marks  # noqa: F401
import ways_page  # noqa: F401
import ways_parts  # noqa: F401
import ways_rounds  # noqa: F401
import ways_std_beside  # noqa: F401
import ways_std_holes  # noqa: F401
import ways_std_lines  # noqa: F401
import ways_std_shapes  # noqa: F401
import ways_std_views  # noqa: F401
from hand import DASH, THIN
from mark import clear, dims, its_rounds, note, parts_of, ray, told
from single import drawer

UP = {"gap": 0}  # how words stand at an upright line: level in its gap, else along it


@drawer("bar")
def bar(b, wide, high=None, off=-30, dy=8, dx=0, say="", **how):
    """A block with one level size. `bar 40 text=over say=40`."""
    high = high or (0.6 if b.k > 10 else 14)
    b.place(-wide / 2 * b.k + dx, -high / 2 * b.k + dy)
    b.block(0, 0, wide, high)
    above = off > 0
    dims(b, (0, high if above else 0), (wide, high if above else 0), off, say, **how)


@drawer("post")
def post(b, high, wide=None, off=30, dx=10, say="", text="gap", **how):
    """A block with one upright size, left of it, or right of it with an `off` below 0."""
    wide = wide or (0.7 if b.k > 10 else 18)
    b.place(-wide / 2 * b.k + dx, -high / 2 * b.k)
    b.block(0, 0, wide, high)
    x = 0 if off > 0 else wide
    dims(b, (x, 0), (x, high), off, say, text=text, **{"turn": UP.get(text), **how})


@drawer("plate")
def plate(b, d, wide=None, high=None, angle=58, out=36, dx=-36, dy=-26, inner=0, dash=0, side=1, say="", shoulder=6, **how):
    """A plate with one hole and its note. `inner`: a smaller round in it; `dash`: a dashed round about it, as of a thread. The first size of the
    note belongs to the inner round when there is one."""
    inch = b.k > 10
    wide, high = wide or (1.2 if inch else 30), high or (0.8 if inch else 20)
    b.place(dx, dy)
    b.block(-wide / 2, -high / 2, wide / 2, high / 2)
    b.ring(0, 0, d)
    if inner:
        b.ring(0, 0, inner, centre=False)
    if dash:
        b.ring(0, 0, dash, centre=False, dash=DASH, width=0.7)
    out = clear(b, say, high / 2 * b.k, d, angle, out)
    note(b, *ray(b, (0, 0), d, angle, out), say, its_rounds(b, 0, 0, d, inner, dash), side=side, shoulder=shoulder, **how)


@drawer("shaft")
def shaft(b, d, long=None, off=32, dx=14, say="", text="over", dash=False, **how):
    """A round bar from its side, with its diameter across. `dash`: the size stands at the dashed lines of a bore."""
    inch = b.k > 10
    long = long or (1.3 if inch else 34)
    b.place(-long / 2 * b.k + dx, 0)
    if dash:
        room = 0.2 if inch else 5
        b.block(0, -d / 2 - room, long, d / 2 + room)
        for y in (-d / 2, d / 2):
            b.shape((0, y), (long, y), close=False, dash=DASH, width=0.7)
    else:
        b.block(0, -d / 2, long, d / 2)
    b.axis((-6 / b.k, 0), (long + 6 / b.k, 0))
    x = 0 if off > 0 else long
    dims(b, (x, -d / 2), (x, d / 2), off, say, text=text, **{"turn": UP.get(text), **how})


@drawer("corner")
def corner(b, r, angle=45, out=22, wide=None, high=None, dx=-50, dy=-42, inside=False, side=1, say="", shoulder=6, **how):
    """A block with a round corner and its radius at a leader; `inside`: the arrow comes from the middle of the round."""
    inch = b.k > 10
    w, h = wide or (1.2 if inch else 30), high or (0.9 if inch else 23)
    b.place(dx, dy)
    b.shape((w, h - r), (w, 0), (0, 0), (0, h), (w - r, h), close=False)
    b.ring(w - r, h - r, 2 * r, centre=False, end=90)
    (x, y), t, long = b.on((w - r, h - r)), math.radians(angle), r * b.k
    spot = lambda q: (x + q * math.cos(t), y + q * math.sin(t))
    note(b, spot(long), spot(long + out), say, b.circle(w - r, h - r, 2 * r), side=side, shoulder=shoulder, **({"through": (x, y)} if inside else {}), **how)


@drawer("chain")
def chain(b, *places, off=-28, dy=4, high=None, total="", way="level", say="", text="gap", **how):
    """Sizes one after the other: `chain 0 12 30 say=12 // 18`; `total`: the whole under them."""
    high = high or (0.5 if b.k > 10 else 13)
    words = say.split(" // ")
    if way == "level":
        b.place(-places[-1] / 2 * b.k, dy)
        b.block(0, 0, places[-1], high)
        at = lambda u: (u, 0)
    else:
        b.place(4, -places[-1] / 2 * b.k)
        b.block(0, 0, high, places[-1])
        at, off = (lambda u: (0, u)), abs(off)
        how.setdefault("turn", UP.get(text))
    for u in places[1:-1]:
        b.shape(*((u, 0), (u, high)) if way == "level" else ((0, u), (high, u)), close=False)
    for i, (p, q) in enumerate(zip(places, places[1:])):
        dims(b, at(p), at(q), off, words[i], i, text=text, extend=(i == 0, True), **how)
    if total:
        dims(b, at(0), at(places[-1]), 1.85 * off, words[len(places) - 1], len(places) - 1, text=text, **how)


@drawer("base")
def base(b, *places, first=-20, step=-19, dy=16, high=None, way="level", side=1, say="", text="gap", **how):
    """Sizes from one edge, one line farther out than the other. `way=upright`: from the lower edge; `side=-1`: from the right edge."""
    high = high or (0.5 if b.k > 10 else 13)
    words, last = say.split(" // "), places[-1]
    if way == "level":
        b.place(-last / 2 * b.k, dy)
        b.block(0, 0, last, high)
        at = (lambda u: (u, 0)) if side > 0 else (lambda u: (last - u, 0))
    else:
        b.place(30, -last / 2 * b.k)
        b.block(0, 0, high, last)
        at, first, step = (lambda u: (0, u)), abs(first), abs(step)
        how.setdefault("turn", UP.get(text))
    for u in places[:-1]:
        b.shape(at(u), (at(u)[0], high) if way == "level" else (high, u), close=False)
    for i, u in enumerate(places):
        ends = (at(0), at(u)) if side > 0 or way != "level" else (at(u), at(0))
        dims(b, *ends, first + step * i, words[i], i, text=text, extend=(True, True), **how)


@drawer("wedge")
def wedge(b, turn, r=78, long=None, dx=-70, dy=-40, say="", **how):
    """A wedge with its angle."""
    long = long or (1.3 if b.k > 10 else 33)
    b.place(dx, dy)
    t = math.radians(turn)
    b.shape((0, 0), (long, 0), (long, long * math.tan(t)) if turn < 50 else (long * 0.7 * math.cos(t), long * 0.7 * math.sin(t)))
    an_angle(b, (0, 0), r, 0, turn, say, **how)


def an_angle(b, corner_, r, start, end, say, i=0, **how):
    value, _, more = told(b, i)
    if abs(end - start - value) > 0.6:
        raise ValueError(f"{b.case.name}: the angle is not drawn as it says")
    b.angle(corner_, r, start, end, parts_of(say), value, **more, **how)


@drawer("framed")
def framed(b, angle=50, dx=-34, dy=-30, reach=30, at="face", say=""):
    """A frame with its sign, value and letters, at a face, at a slanted leader, or from below: `framed say=⌖ ^ .01 ^ A`."""
    wide, high = 90, 40
    b.place(dx, dy)
    x, y = b.on((0, 0))
    b.s.path([(x - wide / 2, y - high / 2), (x + wide / 2, y - high / 2), (x + wide / 2, y + high / 2), (x - wide / 2, y + high / 2)], 1.4, close=True)
    if at == "side":
        tip, bend = (x + wide / 2, y + 6), (x + wide / 2 + 14, y + 6 + reach)
    elif at == "below":
        tip, bend = (x + 10, y - high / 2), (x + 10, y - high / 2 - reach * 0.7)
    else:
        t = math.radians(angle)
        tip, bend = (x, y + high / 2), (x + reach * math.cos(t), y + high / 2 + reach * math.sin(t))
    b.s.line(*tip, *bend, THIN)
    b.s.line(*bend, bend[0] + 8, bend[1], THIN)
    b.end(*tip, math.degrees(math.atan2(tip[1] - bend[1], tip[0] - bend[0])))
    b.other(bend[0] + 8, bend[1], ("frame", *say.split(" ^ ")), "tolerance frame", at="left")
