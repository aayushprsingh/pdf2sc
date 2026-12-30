"""The nine families of the dimension charts (#266): a sheet for each, with up to twenty numbered boxes. This file has the sheet and the first two
families, lengths and chains; rounds.py, holes.py, limits.py and habits.py have the others. Where a habit of drawing comes from stands
in README.md. All shapes and values are made up. Original code, no packages.
"""

import json
import math

from hand import THIN, Box
from ink import INCH_K, MM, Ink
from title import MARGIN

FAMILIES = {}
WIDTH, HEIGHT, ACROSS, DOWN, APART = 1191, 842, 5, 4, 7


class Family:
    def __init__(self, number, name, unit):
        self.name, self.unit, self.boxes = name, unit, []
        FAMILIES[number] = self

    def box(self, name):
        def keep(draw):
            self.boxes.append((name, draw))
            return draw
        return keep


def family(number, font="strokes, sans", form="text", high=2.5, only=None):
    """The sheet of one family. `only`: nothing but the box with this number, at its place."""
    load()
    one = FAMILIES[number]
    s = Ink(WIDTH, HEIGHT, font, form, high)
    low = s.titled(one.name, f"B{number}", "INCHES" if one.unit == "inch" else "MILLIMETERS") + APART
    wide, high_ = (WIDTH - 2 * MARGIN - (ACROSS + 1) * APART) / ACROSS, (HEIGHT - MARGIN - low - DOWN * APART) / DOWN
    for i, (name, draw) in enumerate(one.boxes):
        if only in (None, i + 1):
            x, y = MARGIN + APART + i % ACROSS * (wide + APART), HEIGHT - MARGIN - (i // ACROSS + 1) * (high_ + APART)
            draw(Box(s, i + 1, name, x, y, wide, high_, INCH_K if one.unit == "inch" else MM))
    s.labels = {"format": "pdf2sc chart, 1", "made": {"chart": f"B{number}", "family": one.name, "font": font, "form": form, "high_mm": high},
                "page": {"width": WIDTH, "height": HEIGHT, "unit": "point", "from": "top left"}, "unit": one.unit, "scale": "1:1",
                "points_per_unit": round(INCH_K if one.unit == "inch" else MM, 6), **json.loads(json.dumps(s.labels))}
    return s


BOX = (WIDTH - 2 * MARGIN - (ACROSS + 1) * APART) / ACROSS, 181.0  # how large a box is


def load():
    """The other files add their families to FAMILIES."""
    import habits  # noqa: F401, PLC0415
    import holes  # noqa: F401, PLC0415
    import limits  # noqa: F401, PLC0415
    import rounds  # noqa: F401, PLC0415


# 1: lengths
LENGTHS = Family(1, "lengths", "inch")


def bar(b, wide=1.5, high=0.6, dy=8):
    """A plain block whose lower left corner is the zero, with room below it."""
    b.place(-wide / 2 * b.k, -high / 2 * b.k + dy)
    b.block(0, 0, wide, high)
    return (0, 0), (wide, 0)


@LENGTHS.box("text over the line")
def _(b):
    b.dim(*bar(b), -30, "1.50", 1.5, text="over")


@LENGTHS.box("text in a gap of the line")
def _(b):
    b.dim(*bar(b), -30, "1.50", 1.5)


@LENGTHS.box("text under the line")
def _(b):
    b.dim(*bar(b), -24, "1.50", 1.5, text="under")


@LENGTHS.box("arrows from outside, text beside")
def _(b):
    b.dim(*bar(b, 0.3), -30, ".30", 0.3, text="outside", arrows="out")


@LENGTHS.box("arrows from outside, text between")
def _(b):
    b.dim(*bar(b, 0.65), -30, ".650", 0.65, text="between", arrows="out")


def narrow(b, form):
    """Three narrow places side by side: where two arrows have no room, there is one dot or one slash."""
    at = [0, 0.5, 0.9, 1.3, 1.8]
    b.place(-0.9 * b.k, -14)
    b.shape((0, 0), (1.8, 0), (1.8, 0.4), (1.3, 0.4), (1.3, 0.7), (0.9, 0.7), (0.9, 0.4), (0.5, 0.4), (0.5, 0.7), (0, 0.7))
    for i, (p, q) in enumerate(zip(at, at[1:])):
        inner = [form if 0 < n < 4 or form == "slash" else "fill" for n in (i, i + 1)]
        b.dim((p, 0), (q, 0), -30, f"{q - p:.2f}"[1:], round(q - p, 3), text="over", ends=inner, extend=(i == 0, True))


@LENGTHS.box("narrow places with dots")
def _(b):
    narrow(b, "dot")


@LENGTHS.box("narrow places with slashes")
def _(b):
    narrow(b, "slash")


@LENGTHS.box("text on a shoulder")
def _(b):
    b.dim(*bar(b, 0.2), -26, ".20", 0.2, text="shelf", arrows="out", shelf=(34, -18))


@LENGTHS.box("slanted extension lines")
def _(b):
    b.place(-54, -14)
    b.shape((0, 0), (1.5, 0), (1.5, 0.35), (0, 0.6))
    b.dim((0, 0), (1.5, 0), -30, "1.50", 1.5, lean=25)


def slope(b):
    b.place(-50, -34)
    b.shape((0, 0), (1.4, 0), (1.4, 0.95), (0, 0.25))
    return (0, 0.25), (1.4, 0.95), round(math.hypot(1.4, 0.7), 2)


@LENGTHS.box("along a slope, text along")
def _(b):
    p, q, long = slope(b)
    b.dim(p, q, 24, f"{long:.2f}", long, text="over")


@LENGTHS.box("along a slope, text level")
def _(b):
    p, q, long = slope(b)
    b.dim(p, q, 24, f"{long:.2f}", long, turn=0)


@LENGTHS.box("upright, text turned")
def _(b):
    b.place(-30, -40)
    b.block(0, 0, 1.2, 1)
    b.dim((0, 0), (0, 1), 30, "1.00", 1, text="over")


@LENGTHS.box("upright, text level")
def _(b):
    b.place(-30, -40)
    b.block(0, 0, 1.2, 1)
    b.dim((0, 0), (0, 1), 32, "1.00", 1, turn=0)


@LENGTHS.box("half a dimension, one arrow")
def _(b):
    b.place(-40, -14)
    b.shape((0, 0.7), (1.0, 0.7), (1.0, 0), (0, 0), close=False)
    b.axis((0, -0.55), (0, 0.85))
    b.dim((-0.2, 0), (1.0, 0), -28, "2.00", 2, arrows="half", extend=(False, True), partly=True)
    b.s.labels["sizes"][-1]["measures"] = {"points": [b.s.shown(*b.on((-1, 0))), b.s.shown(*b.on((1, 0)))]}


@LENGTHS.box("not to scale, underlined")
def _(b):
    b.dim(*bar(b), -30, ("under", "2.00"), 2, drawn=1.5)


@LENGTHS.box("not to scale, in words")
def _(b):
    b.dim(*bar(b), -30, "2.00 NTS", 2, drawn=1.5)


@LENGTHS.box("reference, in brackets")
def _(b):
    b.dim(*bar(b), -30, "(1.50)", 1.5, reference=True)


@LENGTHS.box("reference, in words")
def _(b):
    b.dim(*bar(b), -30, "1.50 REF", 1.5, reference=True)


@LENGTHS.box("basic size in a box")
def _(b):
    b.dim(*bar(b), -30, ("box", "1.500"), 1.5, basic=True)


@LENGTHS.box("between two hole middles")
def _(b):
    b.place(-65, -14)
    b.block(0, 0, 1.8, 0.8)
    for x in (0.4, 1.4):
        b.ring(x, 0.4, 0.3)
    b.dim((0.4, 0), (1.4, 0), -28, "1.00", 1)


# 2: chains
CHAINS = Family(2, "chains", "mm")
STEPS = (0, 12, 32, 47)


def stairs(b, dy=0, k=STEPS):
    """A block with steps down to the right; the zero is its lower left corner."""
    b.place(-k[-1] / 2 * b.k, dy)
    b.shape((0, 0), (k[3], 0), (k[3], 5), (k[2], 5), (k[2], 11), (k[1], 11), (k[1], 17), (0, 17))


def chain(b, off, k=STEPS, text="gap", **how):
    for i, (p, q) in enumerate(zip(k, k[1:])):
        b.dim((p, 0), (q, 0), off, f"{q - p}", q - p, text=text, extend=(i == 0, True), **how)


@CHAINS.box("one after the other")
def _(b):
    stairs(b)
    chain(b, -28)


@CHAINS.box("one after the other, and the whole")
def _(b):
    stairs(b, 8)
    chain(b, -24)
    b.dim((0, 0), (47, 0), -48, "47", 47)


@CHAINS.box("the whole only for reference")
def _(b):
    stairs(b, 8)
    chain(b, -24)
    b.dim((0, 0), (47, 0), -48, "(47)", 47, reference=True)


def from_base(b, step, text="gap", slide=(0, 0, 0)):
    for i, q in enumerate(STEPS[1:]):
        b.dim((0, 0), (q, 0), -(22 + step * i), f"{q}", q, text=text, slide=slide[i], extend=(i == 2, True))


@CHAINS.box("from one base line")
def _(b):
    stairs(b, 14)
    from_base(b, 20)


@CHAINS.box("from one base line, text over")
def _(b):
    stairs(b, 14)
    from_base(b, 20, "over")


@CHAINS.box("from one base line, staggered")
def _(b):
    stairs(b, 14)
    from_base(b, 14, slide=(0, 18, -18))


def ordinates(b, places, wide, words, turn=90, bend=None):
    """Sizes from a zero: a line from each place to its number, no arrow. `bend`: a line that steps aside where two stand close."""
    s = b.s
    for i, (u, said) in enumerate(zip(places, words)):
        x, y = b.on((u, 0) if turn == 90 else (0, u))
        off = (bend or {}).get(i, 0)
        if turn == 90:
            some = [(x, y - 3), (x, y - 10), (x + off, y - 20), (x + off, y - 28)] if off else [(x, y - 3), (x, y - 28)]
            at, how = (x + off, y - 31), "right"
        else:
            some, at, how = [(x - 3, y), (x - 28, y)], (x - 31, y), "right"
        s.path(some, THIN)
        box = b.write(*at, said, turn, how)
        zero = b.on((0, 0))
        b.know(said, box, places[i], "length", {"points": [s.shown(*zero), s.shown(x, y)]}, None, turn, ordinate=True)


@CHAINS.box("ordinates from a zero, turned")
def _(b):
    stairs(b, 0)
    ordinates(b, STEPS, 47, [f"{n}" for n in STEPS])


@CHAINS.box("ordinates, level")
def _(b):
    b.place(-30, -58)
    b.shape((0, 0), (32, 0), (32, 12), (20, 12), (20, 26), (10, 26), (10, 40), (0, 40))
    ordinates(b, (0, 12, 26, 40), 32, ("0", "12", "26", "40"), turn=0)


@CHAINS.box("ordinates with a bent line")
def _(b):
    k = (0, 18, 21, 47)
    stairs(b, 0, k)
    ordinates(b, k, 47, [f"{n}" for n in k], bend={2: 9})


@CHAINS.box("running sizes, over the line")
def _(b):
    stairs(b, 0)
    s = b.s
    y = b.on((0, 0))[1] - 26
    for i, q in enumerate(STEPS):
        x = b.on((q, 0))[0]
        s.line(x, y + 23, x, y - 5, THIN)
        if i:
            s.line(b.on((STEPS[i - 1], 0))[0] + (2.6 if i == 1 else 0), y, x, y, THIN)
            b.end(x, y, 0)
            box = b.write(x - 3, y + 7, f"{q}", at="right")
            b.know(f"{q}", box, q, "length", {"points": [s.shown(*b.on((0, 0))), s.shown(*b.on((q, 0)))]}, [s.shown(*(b.on((0, 0))[0], y)), s.shown(x, y)], running=True)
    b.end(b.on((0, 0))[0], y, 0, "origin")


@CHAINS.box("running sizes, at the ends")
def _(b):
    stairs(b, 0)
    s = b.s
    y = b.on((0, 0))[1] - 24
    for i, q in enumerate(STEPS):
        x = b.on((q, 0))[0]
        s.line(x, y + 21, x, y - 6, THIN)
        if i:
            s.line(b.on((STEPS[i - 1], 0))[0] + (2.6 if i == 1 else 0), y, x, y, THIN)
            b.end(x, y, 0)
        box = b.write(x, y - 9, f"{q}", 90, "right")
        b.know(f"{q}", box, q, "length", {"points": [s.shown(*b.on((0, 0))), s.shown(*b.on((q, 0)))]}, [s.shown(*(b.on((0, 0))[0], y)), s.shown(x, y)], 90, running=True)
    b.end(b.on((0, 0))[0], y, 0, "origin")


@CHAINS.box("upright, one after the other")
def _(b):
    b.place(-20, -60)
    b.shape((0, 0), (32, 0), (32, 12), (20, 12), (20, 26), (10, 26), (10, 42), (0, 42))
    for i, (p, q) in enumerate(((0, 12), (12, 26), (26, 42))):
        b.dim((0, p), (0, q), 26, f"{q - p}", q - p, turn=0, extend=(i == 0, True))


@CHAINS.box("a narrow place in a chain")
def _(b):
    k = (0, 21, 25, 47)
    stairs(b, 6, k)
    b.dim((0, 0), (21, 0), -28, "21", 21)
    b.dim((25, 0), (47, 0), -28, "22", 22)
    x1, x2, y = b.on((21, 0))[0], b.on((25, 0))[0], b.on((0, 0))[1] - 28
    b.s.line(x1, y, x2, y, THIN)
    b.s.line((x1 + x2) / 2, y, x2 + 12, y - 20, THIN)
    b.s.line(x2 + 12, y - 20, x2 + 22, y - 20, THIN)
    box = b.write(x2 + 25, y - 20, "4", at="left")
    b.know("4", box, 4, "length", {"points": [b.s.shown(*b.on((21, 0))), b.s.shown(*b.on((25, 0)))]}, [b.s.shown(x1, y), b.s.shown(x2, y)])


@CHAINS.box("equal steps with a count")
def _(b):
    b.place(-25 * b.k, -10)
    b.block(0, 0, 50, 16)
    for i in range(5):
        b.ring(5 + 10 * i, 8, 5)
    b.dim((5, 0), (45, 0), -26, "4X 10 (=40)", 10, count=4, spread=40)


@CHAINS.box("the same on both sides")
def _(b):
    b.place(0, -8)
    b.block(-24, 0, 24, 18)
    b.axis((0, -10), (0, 22))
    for w in (-1, 1):
        b.ring(15 * w, 9, 6)
    b.dim((-15, 0), (0, 0), -24, "15", 15, extend=(True, False))
    b.dim((0, 0), (15, 0), -24, "15", 15, extend=(False, True))
    b.dim((-24, 0), (24, 0), -46, "48", 48)


@CHAINS.box("above and below the part")
def _(b):
    stairs(b, -24)
    chain(b, -26, text="over")
    b.dim((0, 17), (47, 5), 20, "47", 47, way="level", text="over")
