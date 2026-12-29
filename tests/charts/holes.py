"""Families 4 and 7 of the dimension charts (#266): holes, and slots, squares, hexagons, flats, keyways, knurls and sheet metal. All shapes and
values are made up; the threads are usual ones, with their usual pitch. Original code, no packages.
"""

import math

from families import Family
from hand import DASH, THIN
from paper import CBORE, DEEP, DEG, DIA

SINK, SQUARE = "\u2335", "\u25a1"
HOLES = Family(4, "holes", "inch")


def plate(b, *rounds, dx=-34, dy=-30, w=1.3, h=0.8):
    """A plate whose zero is the middle of its hole, with these rounds in it: diameters, or (diameter, dash)."""
    b.place(dx, dy)
    b.block(-w / 2, -h / 2, w / 2, h / 2)
    for i, one in enumerate(rounds):
        d, dash = one if isinstance(one, tuple) else (one, "")
        b.ring(0, 0, d, centre=not i, dash=dash, width=0.7 if dash else 1.4)


def hole(b, value, d=None, x=0, y=0, kind="diameter", **more):
    return {"value": value, "kind": kind, "measures": b.circle(x, y, d or value), **more}


def callout(b, d, rows, angle=58, out=44, **how):
    """`out` grows with the rows, so that the last one stands above the plate."""
    high = 0.4 * b.k + ((len(rows) - 1) * 1.55 + 0.9) * b.s.size
    b.at_round(0, 0, d, angle, max(out, high / math.sin(math.radians(angle)) - d / 2 * b.k), rows, shoulder=6, **how)


@HOLES.box("through")
def _(b):
    plate(b, 0.375)
    callout(b, 0.375, [[(f"{DIA}.375 THRU", hole(b, 0.375))]])


@HOLES.box("blind, with its depth")
def _(b):
    plate(b, 0.406)
    callout(b, 0.406, [[(f"{DIA}.406", hole(b, 0.406)), (f"{DEEP} .50", hole(b, 0.5, 0.406, kind="depth"))]])


@HOLES.box("blind, depth in words")
def _(b):
    plate(b, 0.437)
    callout(b, 0.437, [[(f"{DIA}.437", hole(b, 0.437)), ("X", None), (".50 DEEP", hole(b, 0.5, 0.437, kind="depth"))]])


@HOLES.box("counterbore")
def _(b):
    plate(b, 0.5, 0.281, dx=-44)
    callout(b, 0.5, [[(f"{DIA}.281 THRU", hole(b, 0.281))], [(f"{CBORE} {DIA}.500", hole(b, 0.5)), (f"{DEEP} .25", hole(b, 0.25, 0.5, kind="depth"))]], out=40)


@HOLES.box("countersink")
def _(b):
    plate(b, 0.531, 0.25, dx=-44)
    callout(b, 0.531, [[(f"{DIA}.250 THRU", hole(b, 0.25))], [(f"{SINK} {DIA}.531 X 82{DEG}", hole(b, 0.531, angle=82))]], out=40)


@HOLES.box("spotface in words")
def _(b):
    plate(b, 0.625, 0.344, dx=-44)
    callout(b, 0.625, [[(f"{DIA}.344 THRU", hole(b, 0.344))], [(f"{DIA}.625 SPOTFACE", hole(b, 0.625))]], out=40)


def threaded(b, words, big, small, rows=(), **more):
    plate(b, small, (big, DASH), dx=-44)
    callout(b, big, [[(words, hole(b, None, big, kind="thread", says=words, **more))], *rows])


@HOLES.box("thread in inches")
def _(b):
    threaded(b, "1/2-13 UNC-2B", 0.5, 0.42)


@HOLES.box("metric thread")
def _(b):
    threaded(b, "M10x1.5", 0.394, 0.335)


@HOLES.box("thread, number and depth")
def _(b):
    threaded(b, "#10-24 UNC", 0.19, 0.15, [[(f"{DEEP} .38", hole(b, 0.38, 0.19, kind="depth"))]])


@HOLES.box("a note in four rows")
def _(b):
    plate(b, 0.563, 0.312, (0.375, DASH), dx=-50, dy=-40)
    callout(b, 0.563, [[(f"{DIA}.312", hole(b, 0.312)), (f"{DEEP} .90", hole(b, 0.9, 0.312, kind="depth"))],
                     [("3/8-16 UNC-2B", hole(b, None, 0.375, kind="thread", says="3/8-16 UNC-2B"))], [(f"{DEEP} .70", hole(b, 0.7, 0.375, kind="depth"))],
                     [(f"{CBORE} {DIA}.563", hole(b, 0.563)), (f"{DEEP} .10", hole(b, 0.1, 0.563, kind="depth"))]], angle=64)


def corners(b):
    b.place(-40, -26)
    b.block(-0.75, -0.42, 0.75, 0.42)
    for x in (-0.5, 0.5):
        for y in (-0.2, 0.2):
            b.ring(x, y, 0.23)


@HOLES.box("four holes, one note")
def _(b):
    corners(b)
    b.at_round(0.5, 0.2, 0.23, 60, 28, [[(f"4X {DIA}.23", hole(b, 0.23, x=0.5, y=0.2, count=4))], [("THRU", None)]], shoulder=5)


@HOLES.box("a circle of bolts")
def _(b):
    b.place(-44, -8)
    b.ring(0, 0, 1.5)
    b.ring(0, 0, 1.1, centre=False, width=0.35, dash="10 2 2 2")
    b.cross(0, 0, 1.5)
    for i in range(6):
        t = math.radians(60 * i)
        b.ring(0.55 * math.cos(t), 0.55 * math.sin(t), 0.18, centre=False)
    x, y = 0.55 * math.cos(math.radians(60)), 0.55 * math.sin(math.radians(60))
    b.at_round(x, y, 0.18, 35, 34, [[(f"6X {DIA}.18 EQ SP", hole(b, 0.18, x=x, y=y, count=6))], [(f"ON {DIA}1.10 B.C.", hole(b, 1.1, bolts=True))]], shoulder=5)


@HOLES.box("letters and a table")
def _(b):
    s = b.s
    b.place(-52, -10)
    b.block(-0.6, -0.55, 0.6, 0.55)
    for x, y, d, c in ((-0.35, 0.25, 0.266, "A"), (0.3, 0.25, 0.266, "A"), (0, -0.25, 0.391, "B")):
        b.ring(x, y, d)
        u, v = b.on((x + d / 2, y + d / 2))
        b.other(u + 5, v + 4, c, "hole letter")
    x, top = b.x + 62, b.y + 30
    for i, row in enumerate((("HOLE", "SIZE", "QTY"), ("A", f"{DIA}.266", "2"), ("B", f"{DIA}.391", "1"))):
        for u, words in zip((14, 45, 73), row):
            b.other(x + u, top - 8 - 16 * i, words, "table")
    for i in range(4):
        s.line(x, top - 16 * i, x + 84, top - 16 * i, THIN)
    for u in (0, 28, 62, 84):
        s.line(x + u, top, x + u, top - 48, THIN)
    b.s.labels["sizes"] += [{"text": f"{DIA}.266", "value": 0.266, "kind": "diameter", "count": 2, "view": len(s.labels["views"]) - 1, "box": s.box_down((x + 28, top - 32, x + 62, top - 16)), "turn": 0,
                             "line": None, "measures": b.circle(-0.35, 0.25, 0.266), "table": "A"},
                            {"text": f"{DIA}.391", "value": 0.391, "kind": "diameter", "count": 1, "view": len(s.labels["views"]) - 1, "box": s.box_down((x + 28, top - 48, x + 62, top - 32)), "turn": 0,
                             "line": None, "measures": b.circle(0, -0.25, 0.391), "table": "B"}]


def bored(b, d=0.4, deep=0.8, w=1.5, dx=0):
    """A block with a hole from above, whose sides are hidden lines."""
    b.place(dx, -44)
    b.block(-w / 2, 0, w / 2, 0.8)
    for x in (-d / 2, d / 2):
        b.shape((x, 0.8), (x, 0.8 - deep), close=False, dash=DASH, width=0.7)
    if deep < 0.8:
        b.shape((-d / 2, 0.8 - deep), (0, 0.8 - deep - 0.12), (d / 2, 0.8 - deep), close=False, dash=DASH, width=0.7)
    b.axis((0, -0.1), (0, 0.95))


@HOLES.box("on the side view, a dimension")
def _(b):
    bored(b, 0.5)
    b.dim((-0.25, 0.8), (0.25, 0.8), 28, f"{DIA}.50", 0.5, kind="diameter", text="over")


@HOLES.box("on the side view, a leader")
def _(b):
    bored(b, 0.4, dx=-20)
    x, y = b.on((0.2, 0.8))
    label = {"value": 0.4, "kind": "diameter", "measures": {"points": [b.s.shown(*b.on((-0.2, 0.8))), b.s.shown(x, y)]}}
    b.leader((x, y), (x + 14, y + 22), [[(f"{DIA}.40 THRU", label)]], shoulder=6)


@HOLES.box("depth on the side view")
def _(b):
    bored(b, 0.4, 0.5, dx=-14)
    b.dim((0.2, 0.3), (0.2, 0.8), -64, ".50", 0.5, turn=0, extend=(True, True))
    b.dim((-0.2, 0.8), (0.2, 0.8), 24, f"{DIA}.40", 0.4, kind="diameter", text="over")


@HOLES.box("leader to the middle")
def _(b):
    plate(b, 0.453)
    callout(b, 0.453, [[(f"{DIA}.453 THRU", hole(b, 0.453))]], middle=True, out=48)


@HOLES.box("leader without a shoulder")
def _(b):
    plate(b, 0.469)
    b.at_round(0, 0, 0.469, 58, 44, [[(f"{DIA}.469 THRU", hole(b, 0.469))]], shoulder=0)


@HOLES.box("the word DRILL")
def _(b):
    plate(b, 0.359)
    callout(b, 0.359, [[(".359 DRILL", hole(b, 0.359))]])


@HOLES.box("drill and ream in words")
def _(b):
    plate(b, 0.515, dx=-44)
    callout(b, 0.515, [[("DRILL .500", hole(b, 0.5, 0.515))], [("REAM .515", hole(b, 0.515))]], out=36)


# 7: other forms
FORMS = Family(7, "slots, squares and sheet metal", "inch")


def slot(b, long=0.6, r=0.2, dx=0, dy=-4):
    """A plate with a slot; `long`: between the two middles."""
    b.place(dx, dy)
    b.block(-0.85, -0.42, 0.85, 0.42)
    for y in (-r, r):
        b.shape((-long / 2, y), (long / 2, y), close=False)
    for w in (-1, 1):
        b.ring(w * long / 2, 0, 2 * r, centre=False, start=90 if w < 0 else -90, end=270 if w < 0 else 90)
        b.cross(w * long / 2, 0)


@FORMS.box("slot, its length and width")
def _(b):
    slot(b, dx=-8)
    b.dim((-0.5, 0), (0.5, 0), -48, "1.00", 1, gap=4)
    b.dim((0.3, -0.2), (0.3, 0.2), -60, ".40", 0.4, turn=0)


@FORMS.box("slot, its middles and radius")
def _(b):
    slot(b, dx=-14, dy=-2)
    b.dim((-0.3, 0), (0.3, 0), -50, ".60", 0.6, gap=16)
    b.at_round(0.3, 0, 0.4, 50, 36, [[("2X R.20", hole(b, 0.2, 0.4, x=0.3, kind="radius", count=2))]], shoulder=5)


@FORMS.box("slot, a note")
def _(b):
    slot(b, dx=-14, dy=-14)
    tip = b.on((0.2, 0.2))
    b.leader(tip, (tip[0] + 22, tip[1] + 40), [[(".40 X 1.00 SLOT", {"value": 0.4, "kind": "length", "by": 1, "measures": {"points": [b.s.shown(*b.on((0.2, -0.2))), b.s.shown(*tip)]}})]], shoulder=5)


@FORMS.box("square, with its sign")
def _(b):
    b.place(0, 4)
    b.block(-0.4, -0.4, 0.4, 0.4)
    b.dim((-0.4, -0.4), (0.4, -0.4), -28, f"{SQUARE}.80", 0.8, square=True)


@FORMS.box("square, in words")
def _(b):
    b.place(0, 4)
    b.block(-0.4, -0.4, 0.4, 0.4)
    b.dim((-0.4, -0.4), (0.4, -0.4), -28, ".80 SQ", 0.8, square=True)


def hexagon(b, flats=1.0):
    r = flats / math.sqrt(3)
    b.shape(*((r * math.cos(math.radians(60 * i)), r * math.sin(math.radians(60 * i))) for i in range(6)))
    b.cross(0, 0, 2 * r)
    return r


@FORMS.box("hexagon, across its flats")
def _(b):
    b.place(16, -4)
    r = hexagon(b)
    b.dim((-r / 2, -0.5), (-r / 2, 0.5), 54, "1.00", 1, turn=0)


@FORMS.box("hexagon, a note")
def _(b):
    b.place(-34, -12)
    r = hexagon(b)
    tip = b.on((0.75 * r, 0.25))
    b.leader(tip, (tip[0] + 18, tip[1] + 26), [[("1.00 HEX", {"value": 1, "kind": "length", "measures": {"points": [b.s.shown(*b.on((0, -0.5))), b.s.shown(*b.on((0, 0.5)))]}})]], shoulder=5)


@FORMS.box("a flat on a shaft")
def _(b):
    b.place(18, -4)
    y = 0.3
    x = math.sqrt(0.25 - y * y)
    t = math.degrees(math.asin(y / 0.5))
    b.ring(0, 0, 1, start=180 - t, end=360 + t)
    b.shape((-x, y), (x, y), close=False)
    b.dim((0, -0.5), (-x, y), 62, ".80", 0.8, way="upright", turn=0)


def keyed(b, w=0.25, deep=0.62):
    """A shaft with a keyway at its top; `deep`: from its bottom to the bottom of the keyway, above the middle."""
    top = math.sqrt(0.25 - w * w / 4)
    t = math.degrees(math.acos(w))
    b.ring(0, 0, 1, start=180 - t, end=360 + t)
    b.shape((-w / 2, top), (-w / 2, deep - 0.5), (w / 2, deep - 0.5), (w / 2, top), close=False)
    return top


@FORMS.box("a keyway, width and rest")
def _(b):
    b.place(14, -14)
    top = keyed(b, 0.4, 0.8)
    b.dim((-0.2, top), (0.2, top), 26, ".40", 0.4, text="over")
    b.dim((0, -0.5), (-0.2, 0.3), 58, ".80", 0.8, way="upright", turn=0)


@FORMS.box("a keyway, a note")
def _(b):
    b.place(-48, -14)
    keyed(b, 0.25, 0.86)
    tip = b.on((0.125, 0.42))
    b.leader(tip, (tip[0] + 20, tip[1] + 28), [[(".25 X .12 KEYWAY", {"value": 0.25, "kind": "length", "by": 0.12, "measures": {"points": [b.s.shown(*b.on((-0.125, 0.42))), b.s.shown(*tip)]}})]], shoulder=5)


def knurled(b):
    b.place(-54, -14)
    b.block(0, -0.3, 1.4, 0.3)
    for turn in (30, -30):
        b.hatch((0.1, -0.3), (1.3, -0.3), (1.3, 0.3), (0.1, 0.3), turn=turn)
    for x in (0.1, 1.3):
        b.shape((x, -0.3), (x, 0.3), close=False, width=0.5)
    x, y = b.on((0.9, 0.3))
    return (x, y), (x + 12, y + 26)


@FORMS.box("a knurl in words")
def _(b):
    b.leader(*knurled(b), [[("MED KNURL", None)]], shoulder=5)


@FORMS.box("a knurl with its pitch")
def _(b):
    b.leader(*knurled(b), [[("KNURL P0.8", {"value": None, "kind": "none", "measures": {}})]], shoulder=5)


def sheet(b, words, value):
    b.place(-50, -20)
    b.shape((0, 0), (1.2, 0), (1.2, 0.5), (0.8, 0.9), (0, 0.9))
    b.ring(0.35, 0.45, 0.3)
    tip = b.on((0.9, 0.3))
    b.leader(tip, (tip[0] + 26, tip[1] - 6), [[(words, {"value": value, "kind": "length", "measures": {}, "thick": True})]], shoulder=5, form="dot")


@FORMS.box("thickness, THK")
def _(b):
    sheet(b, ".125 THK", 0.125)


@FORMS.box("thickness, t =")
def _(b):
    sheet(b, "t=.125", 0.125)


@FORMS.box("thickness, a gauge number")
def _(b):
    sheet(b, "16 GA", None)
    b.s.labels["sizes"][-1]["kind"] = "none"


@FORMS.box("thickness from the side")
def _(b):
    b.place(-60, -6)
    b.block(0, 0, 1.3, 0.12)
    b.dim((1.3, 0), (1.3, 0.12), -24, ".12", 0.12, text="outside", arrows="out", turn=0)


def bent(b, t=0.1, r=0.15):
    """A bent sheet from its side: a leg to the right and one up."""
    b.place(-46, -44)
    o = r + t
    b.shape((o, 0), (1.3, 0), (1.3, t), (o, t), close=False)
    b.shape((0, o), (0, 1), (t, 1), (t, o), close=False)
    for d in (2 * r, 2 * o):
        b.ring(o, o, d, centre=False, start=180, end=270)
    return o


@FORMS.box("a bend, legs and radius")
def _(b):
    o = bent(b)
    b.dim((0, 0.25), (1.3, 0), -24, "1.30", 1.3, way="level")
    b.at_round(o, o, 0.3, 225, -50, [[("R.15", hole(b, 0.15, 0.3, x=o, y=o, kind="radius"))]], shoulder=5)


@FORMS.box("a bend, a note")
def _(b):
    b.place(-60, -36)
    b.block(0, 0, 1.6, 0.8)
    b.s.line(*b.on((0.9, 0)), *b.on((0.9, 0.8)), THIN, "10 2 2 2")
    tip = b.on((0.9, 0.6))
    b.leader(tip, (tip[0] + 14, tip[1] + 32), [[(f"UP 90{DEG} R.12", {"value": 0.12, "kind": "radius", "measures": {}, "angle": 90})]], shoulder=5)


@FORMS.box("stock size, written on the part")
def _(b):
    b.place(-60, -20)
    b.block(0, 0, 1.6, 0.7)
    b.other(*b.on((0.8, 0.35)), "PL .25 X 4 X 6", "stock")
