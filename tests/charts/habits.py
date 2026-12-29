"""Families 8 and 9 of the dimension charts (#266): the same length with each kind of arrow, gap and habit, and the traps: words with a number
that are no size. All shapes, names and numbers are made up. Original code, no packages.
"""

import math

from families import Family, bar
from hand import CHAIN, THIN
from paper import DEG

ARROWS = Family(8, "arrows, lines and habits", "mm")
PAIRS = (("filled arrows", "fill"), ("open arrows", "open"), ("closed, empty arrows", "closed"), ("slashes", "slash"), ("dots", "dot"), ("thick ticks", "tick"), ("no arrows at all", "none"))
for name, form in PAIRS:
    ARROWS.box(name)(lambda b, form=form: b.dim(*bar(b, 40, 16), -30, "40", 40, text="over", ends=(form, form)))


@ARROWS.box("a circle at the zero")
def _(b):
    b.dim(*bar(b, 40, 16), -30, "40", 40, text="over", ends=("origin", "fill"))


@ARROWS.box("half heads")
def _(b):
    p, q = bar(b, 40, 16)
    b.dim(p, q, -30, "40", 40, text="over", ends=("none", "none"))
    y = b.on(p)[1] - 30
    for (x, _), way in ((b.on(p), 1), (b.on(q), -1)):
        b.s.path([(x, y), (x + way * 8.5, y), (x + way * 8.5, y + 2.2)], 0, close=True, fill=True)


@ARROWS.box("extension lines touch the part")
def _(b):
    b.dim(*bar(b, 40, 16), -30, "40", 40, gap=0)


@ARROWS.box("a wide gap at the part")
def _(b):
    b.dim(*bar(b, 40, 16), -34, "40", 40, gap=12)


@ARROWS.box("extension lines end at the arrows")
def _(b):
    b.dim(*bar(b, 40, 16), -30, "40", 40, over=0)


@ARROWS.box("all lines equally thick")
def _(b):
    b.dim(*bar(b, 40, 16), -30, "40", 40, width=1.4)


@ARROWS.box("between the edges of the part")
def _(b):
    b.place(-20 * b.k, -14 * b.k)
    b.block(0, 0, 40, 28)
    b.dim((0, 14), (40, 14), 0.001, "40", 40, extend=(False, False))


def both_ways(name, across, up, **how):
    """A block with its width and its height, as one habit has it."""
    @ARROWS.box(name)
    def _(b):
        b.place(-46, -26)
        b.block(0, 0, 40, 24)
        turn = how.get("turn")
        b.dim((0, 0), (40, 0), -24, across, 40 if across == "40" else 40.5, **{**how, "turn": None})
        b.dim((40, 0), (40, 24), -30, up, 24, **{**how, "turn": turn})


both_ways("habit: ANSI, all level, in a gap", "40", "24", turn=0)
both_ways("habit: ISO, along and over the line", "40", "24", text="over")
both_ways("habit: JIS, over the line, open arrows", "40", "24", text="over", ends=("open", "open"))


@ARROWS.box("habit: DIN, a comma for the point")
def _(b):
    b.dim(*bar(b, 40.5, 16), -30, "40,5", 40.5, text="over")


# 9: traps
TRAPS = Family(9, "traps that are no size", "inch")


def trap(b, x, y, parts, kind, **how):
    """Words with a number, or a letter, that must not become a size."""
    b.other(b.x + x, b.y + y, parts, kind, **how)


def body(b, w=1.2, h=0.6, dx=0, dy=-8):
    b.place(dx, dy)
    b.block(-w / 2, -h / 2, w / 2, h / 2)


@TRAPS.box("letters of a section")
def _(b):
    body(b)
    s = b.s
    s.line(b.x - 62, b.y, b.x + 62, b.y, 1.0, CHAIN)
    for w in (-1, 1):
        s.line(b.x + 62 * w, b.y, b.x + 62 * w, b.y + 18, 1.0)
        b.end(b.x + 62 * w, b.y + 24, 90)
        trap(b, 74 * w, 20, "A", "section letter")


@TRAPS.box("words under a section")
def _(b):
    body(b, dy=6)
    b.hatch((-0.6, -0.3), (0.6, -0.3), (0.6, 0.3), (-0.6, 0.3))
    trap(b, 0, -42, "SECTION A-A", "caption")


@TRAPS.box("letters under a detail")
def _(b):
    b.place(0, 10)
    b.ring(0, 0, 1, centre=False, width=THIN)
    b.shape((-0.45, -0.1), (0, -0.1), (0, 0.2), (0.3, 0.2), close=False)
    trap(b, 0, -52, "DETAIL C", "caption")
    trap(b, 0, -68, "SCALE 2:1", "caption")


@TRAPS.box("how large it is drawn")
def _(b):
    body(b, dy=6)
    trap(b, 0, -44, "SCALE 1/2", "caption")


@TRAPS.box("numbers of the parts, in circles")
def _(b):
    body(b, dy=-20)
    for i, x in enumerate((-0.3, 0.3)):
        tip = b.on((x, 0))
        b.s.line(*tip, tip[0] + 14, tip[1] + 44, THIN)
        b.end(*tip, 0, "dot")
        b.s.ring(tip[0] + 16.5, tip[1] + 53, 10, 0.7)
        trap(b, tip[0] + 16.5 - b.x, tip[1] + 53 - b.y, f"{i + 31}", "item number")


@TRAPS.box("a change in a triangle")
def _(b):
    body(b, dx=-14)
    x, y = b.x + 70, b.y + 20
    b.s.path([(x - 13, y - 9), (x + 13, y - 9), (x, y + 14)], 0.7, close=True)
    trap(b, 70, 17, "2", "revision")


@TRAPS.box("a note number in a hexagon")
def _(b):
    body(b, dx=-14)
    x, y = b.x + 72, b.y + 14
    b.s.path([(x + 12 * math.cos(math.radians(60 * i)), y + 12 * math.sin(math.radians(60 * i))) for i in range(6)], 0.7, close=True)
    trap(b, 72, 14, "4", "flag note")


@TRAPS.box("zones at the edge of a frame")
def _(b):
    s = b.s
    b.place(0, 0)
    x, y = b.x - 84, b.y - 40
    s.path([(x, y + 80), (x + 168, y + 80), (x + 168, y)], 1.0)
    s.path([(x, y + 94), (x + 182, y + 94), (x + 182, y)], 0.5)
    for i, c in enumerate("4321"):
        trap(b, x + 21 + 42 * i - b.x, y + 87 - b.y, c, "zone")
        s.line(x + 42 * i, y + 80, x + 42 * i, y + 94, 0.5)
    for i, c in enumerate("BA"):
        trap(b, x + 175 - b.x, y + 60 - 40 * i - b.y, c, "zone")


@TRAPS.box("a day, with its word")
def _(b):
    trap(b, 0, 0, "DATE 03/14/2026", "date")


@TRAPS.box("a day alone")
def _(b):
    trap(b, 0, 0, "2026-03-14", "date")


@TRAPS.box("number of the drawing")
def _(b):
    trap(b, 0, 0, "DWG NO 4471-203", "drawing number")


@TRAPS.box("a part number at a leader")
def _(b):
    body(b, dx=-20, dy=-20)
    tip = b.on((0.3, 0.3))
    b.leader(tip, (tip[0] + 10, tip[1] + 26), [[("PN 91251", None)]], shoulder=5)
    b.s.is_other("part number", (tip[0] + 18, tip[1] + 20, tip[0] + 75, tip[1] + 33), "PN 91251")


def surface(b, words, side, form):
    """The sign of a surface with its number, on the upper edge of a block."""
    body(b, dy=-20)
    x, y = b.on((0, 0.3))
    s = b.s
    s.path([(x - 7, y + 12), (x, y), (x + 15, y + 26)], 0.7)
    if form == "bar":
        s.line(x - 7, y + 12, x + 7, y + 12, 0.7)
    if form == "long":
        s.line(x + 15, y + 26, x + 48, y + 26, 0.7)
    trap(b, side[0], y + side[1] - b.y, words, "surface")


TRAPS.box("roughness, a number")(lambda b: surface(b, "63", (-9, 20), "open"))
TRAPS.box("roughness, machined")(lambda b: surface(b, "125", (-11, 20), "bar"))
TRAPS.box("roughness, Ra")(lambda b: surface(b, "Ra 1.6", (33, 19), "long"))


@TRAPS.box("a weld")
def _(b):
    b.place(-30, -36)
    b.shape((-0.6, 0), (0.6, 0), (0.6, 0.15), (0.08, 0.15), (0.08, 0.8), (-0.08, 0.8), (-0.08, 0.15), (-0.6, 0.15))
    s, tip = b.s, b.on((0.08, 0.15))
    x, y = tip[0] + 32, tip[1] + 34
    s.line(*tip, x, y, THIN)
    b.end(*tip, 180 + math.degrees(math.atan2(34, 32)))
    s.line(x, y, x + 72, y, THIN)
    s.path([(x + 32, y), (x + 32, y - 11), (x + 43, y)], 0.7)
    trap(b, x + 19 - b.x, y - 8 - b.y, "1/4", "weld")
    trap(b, x + 58 - b.x, y - 8 - b.y, "2-6", "weld")


@TRAPS.box("a datum")
def _(b):
    body(b, dy=8)
    x, y = b.on((0, -0.3))
    b.s.path([(x - 5, y), (x + 5, y), (x, y - 8)], 0, close=True, fill=True)
    b.s.line(x, y - 8, x, y - 22.3, THIN)
    trap(b, 0, y - 30.5 - b.y, ("frame", "A"), "datum")


@TRAPS.box("a tolerance frame")
def _(b):
    body(b, dx=-20, dy=-20)
    tip = b.on((0.3, 0.3))
    b.s.line(*tip, tip[0], tip[1] + 28, THIN)
    b.s.line(tip[0], tip[1] + 28, tip[0] + 8, tip[1] + 28, THIN)
    b.end(*tip, 270)
    trap(b, tip[0] + 8 - b.x, tip[1] + 28 - b.y, ("frame", "\u27c2", ".005", "A"), "tolerance frame", at="left")


@TRAPS.box("hardness and heat")
def _(b):
    trap(b, 0, 8, "HARDEN TO 58-62 HRC", "note")
    trap(b, 0, -8, f"TEMPER AT 350{DEG}F", "note")


@TRAPS.box("text to be cut into the part")
def _(b):
    body(b, 1.6, 0.6)
    trap(b, 0, 0, "MODEL 750-12", "marking")
