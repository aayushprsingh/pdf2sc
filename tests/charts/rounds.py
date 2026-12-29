"""Families 3 and 5 of the dimension charts (#266): rounds, and angles with chamfers, tapers and slopes. All shapes and values are made up.
Original code, no packages.
"""

import math

from families import Family
from hand import THIN
from paper import DEG, DIA

ROUNDS = Family(3, "rounds", "inch")


@ROUNDS.box("diameter across, in the line")
def _(b):
    b.place(0, -4)
    b.ring(0, 0, 1.25)
    c, i = math.cos(math.radians(35)) * 0.625, math.sin(math.radians(35)) * 0.625
    b.dim((-c, -i), (c, i), 0.001, f"{DIA}1.25", 1.25, kind="diameter", extend=(False, False), slide=18)


@ROUNDS.box("diameter at a leader")
def _(b):
    b.place(-30, -14)
    b.ring(0, 0, 0.95)
    b.at_round(0, 0, 0.95, 50, 26, [[(f"{DIA}.95", {"value": 0.95, "kind": "diameter", "measures": b.circle(0, 0, 0.95)})]])


@ROUNDS.box("diameter outside, extension lines")
def _(b):
    b.place(0, 8)
    b.ring(0, 0, 1.1)
    b.dim((-0.55, 0), (0.55, 0), -58, f"{DIA}1.10", 1.1, kind="diameter")


def pin(b, d=0.8, long=1.4, dx=16):
    """A round bar from its side: its middle at the left end is the zero."""
    b.place(-long / 2 * b.k + dx, 0)
    b.block(0, -d / 2, long, d / 2)
    b.axis((-0.1, 0), (long + 0.1, 0))


@ROUNDS.box("diameter on the side view")
def _(b):
    pin(b)
    b.dim((0, -0.4), (0, 0.4), 30, f"{DIA}.80", 0.8, kind="diameter", text="over")


@ROUNDS.box("diameter on the side view, level")
def _(b):
    pin(b)
    b.dim((0, -0.4), (0, 0.4), 34, f"{DIA}.80", 0.8, kind="diameter", turn=0)


@ROUNDS.box("half shown, one arrow")
def _(b):
    b.place(-40, -30)
    b.shape((0, 0), (0, 0.8), (1.4, 0.8), (1.4, 0), close=False)
    b.axis((-0.1, 0), (1.5, 0))
    b.dim((0, -0.15), (0, 0.8), 28, f"{DIA}1.60", 1.6, kind="diameter", arrows="half", extend=(False, True), text="over", partly=True)
    b.s.labels["sizes"][-1]["measures"] = {"points": [b.s.shown(*b.on((0, -0.8))), b.s.shown(*b.on((0, 0.8)))]}


@ROUNDS.box("through the middle to the outside")
def _(b):
    b.place(-36, -10)
    b.ring(0, 0, 0.9)
    c, i = math.cos(math.radians(40)), math.sin(math.radians(40))
    far = b.on((-0.45 * c, -0.45 * i))
    b.at_round(0, 0, 0.9, 40, 28, [[(f"{DIA}.90", {"value": 0.9, "kind": "diameter", "measures": b.circle(0, 0, 0.9)})]], inside=True)
    b.s.line(*far, *b.on((0, 0)), THIN)
    b.end(*far, 220)


@ROUNDS.box("a small round, arrows from outside")
def _(b):
    b.place(0, 4)
    b.block(-0.7, -0.4, 0.7, 0.4)
    b.ring(0, 0, 0.25)
    b.dim((-0.125, 0), (0.125, 0), -50, f"{DIA}.25", 0.25, kind="diameter", text="outside", arrows="out", gap=11)


def corner(b, r, dx=-46, dy=-44, w=1.3, h=0.95):
    """A block with a round upper right corner of this radius; gives the middle of the round."""
    b.place(dx, dy)
    b.shape((w, h - r), (w, 0), (0, 0), (0, h), (w - r, h), close=False)
    b.ring(w - r, h - r, 2 * r, centre=False, end=90)
    return w - r, h - r


def radius(b, words, value, mid, **more):
    return [[(words, {"value": value, "kind": "radius", "measures": b.circle(*mid, 2 * value), **more})]]


@ROUNDS.box("radius from its middle")
def _(b):
    mid = corner(b, 0.6)
    x, y = b.on(mid)
    b.cross(*mid, over=4)
    e = b.on((mid[0] + 0.6 * math.cos(math.radians(40)), mid[1] + 0.6 * math.sin(math.radians(40))))
    b.leader(e, (e[0] + 14, e[1] + 14 * math.tan(math.radians(40))), radius(b, "R.60", 0.6, mid), through=(x, y))


@ROUNDS.box("radius without a middle")
def _(b):
    mid = corner(b, 0.3)
    b.at_round(*mid, 0.6, 45, 24, radius(b, "R.30", 0.3, mid))


@ROUNDS.box("radius, arrow and text inside")
def _(b):
    mid = corner(b, 0.8, dx=-52)
    x, y = b.on(mid)
    e = b.on((mid[0] + 0.8 * math.cos(math.radians(30)), mid[1] + 0.8 * math.sin(math.radians(30))))
    b.dim(mid, ((e[0] - b.x) / b.k, (e[1] - b.y) / b.k), 0.001, "R.80", 0.8, kind="radius", arrows="half", extend=(False, False), slide=-6)
    b.cross(*mid, over=3)
    b.s.labels["sizes"][-1] |= {"measures": b.circle(*mid, 1.6)}


@ROUNDS.box("a far middle, bent line")
def _(b):
    b.place(0, 26)  # the middle of the round lies 3 below its top
    half = math.degrees(math.asin(0.9 / 3))
    b.ring(0, -3, 6, centre=False, start=90 - half, end=90 + half)
    edge = 3 * math.cos(math.radians(half)) - 3
    b.shape((-0.9, edge), (-0.9, -0.9), (0.9, -0.9), (0.9, edge), close=False)
    tip, way = b.on((0, 0)), 1
    s = b.s
    s.path([(tip[0], tip[1]), (tip[0], tip[1] - 34), (tip[0] - 14, tip[1] - 26), (tip[0] - 14, tip[1] - 56)], THIN)
    b.end(*tip, 90)
    box = b.write(tip[0] + 5, tip[1] - 18, "R3.00", at="left")
    b.know("R3.00", box, 3, "radius", b.circle(0, -3, 6), partly=True)


@ROUNDS.box("radius of a ball")
def _(b):
    b.place(-50, -22)
    b.shape((1, 0.8), (0, 0.8), (0, 0), (1, 0), close=False)
    b.ring(1, 0.4, 0.8, centre=False, start=-90, end=90)
    b.axis((-0.1, 0.4), (1.55, 0.4))
    b.at_round(1, 0.4, 0.8, 50, 22, radius(b, "SR.40", 0.4, (1, 0.4), ball=True), shoulder=6)


@ROUNDS.box("diameter of a ball")
def _(b):
    b.place(-30, -14)
    b.ring(0, 0, 1.05)
    b.at_round(0, 0, 1.05, 50, 24, [[(f"S{DIA}1.05", {"value": 1.05, "kind": "diameter", "measures": b.circle(0, 0, 1.05), "ball": True})]])


@ROUNDS.box("full radius")
def _(b):
    b.place(-60, -20)
    b.shape((1.0, 0.6), (0, 0.6), (0, 0), (1.0, 0), close=False)
    b.ring(1.0, 0.3, 0.6, centre=False, start=-90, end=90)
    b.dim((0, 0), (0, 0.6), 22, ".60", 0.6, turn=90)
    tip = b.on((1.0 + 0.3 * math.cos(0.8), 0.3 + 0.3 * math.sin(0.8)))
    b.leader(tip, (tip[0] + 14, tip[1] + 18), [[("FULL R", None)]], shoulder=6)


def four(b):
    """A plate with four round corners."""
    b.place(-62, -40)
    w, h, r = 1.4, 0.9, 0.2
    for p, q in (((r, 0), (w - r, 0)), ((r, h), (w - r, h)), ((0, r), (0, h - r)), ((w, r), (w, h - r))):
        b.shape(p, q, close=False)
    for x, y, a in ((r, r, 180), (w - r, r, 270), (w - r, h - r, 0), (r, h - r, 90)):
        b.ring(x, y, 2 * r, centre=False, start=a, end=a + 90)
    return w - r, h - r


@ROUNDS.box("four rounds, one radius, TYP")
def _(b):
    mid = four(b)
    b.at_round(*mid, 0.4, 45, 20, radius(b, "R.20 TYP", 0.2, mid), shoulder=5)


@ROUNDS.box("four rounds with a count")
def _(b):
    mid = four(b)
    b.at_round(*mid, 0.4, 45, 20, radius(b, "4X R.20", 0.2, mid, count=4), shoulder=5)


@ROUNDS.box("two rounds, one middle")
def _(b):
    b.place(-20, -8)
    b.ring(0, 0, 1.2)
    b.ring(0, 0, 0.6, centre=False)
    b.at_round(0, 0, 1.2, 40, 14, [[(f"{DIA}1.20", {"value": 1.2, "kind": "diameter", "measures": b.circle(0, 0, 1.2)})]], shoulder=6)
    b.at_round(0, 0, 0.6, 140, 40, [[(f"{DIA}.60", {"value": 0.6, "kind": "diameter", "measures": b.circle(0, 0, 0.6)})]], side=-1, shoulder=6)


@ROUNDS.box("the word DIA")
def _(b):
    b.place(-40, -14)
    b.ring(0, 0, 1)
    b.at_round(0, 0, 1, 45, 22, [[("1.00 DIA", {"value": 1, "kind": "diameter", "measures": b.circle(0, 0, 1)})]])


@ROUNDS.box("length of an arc")
def _(b):
    b.place(0, -56)
    r, a = 1.1, 32
    b.ring(0, 0, 2 * r, centre=False, start=90 - a, end=90 + a)
    b.ring(0, 0, 1.3, centre=False, start=90 - a, end=90 + a)
    spot = lambda q, t: (q * math.cos(math.radians(t)), q * math.sin(math.radians(t)))
    for t in (90 - a, 90 + a):
        b.shape(spot(0.65, t), spot(r, t), close=False)
    long = round(2 * math.radians(a) * r, 2)
    b.angle((0, 0), 98, 90 - a, 90 + a, f"\u2312{long:.2f}", 0, text="over", out=11)
    b.s.labels["sizes"][-1] |= {"value": long, "kind": "length", "arc": True}


# 5: angles and chamfers
ANGLES = Family(5, "angles and chamfers", "inch")


def wedge(b, turn=35, dx=-66, dy=-44, long=1.5):
    """A wedge with its corner at the zero."""
    b.place(dx, dy)
    t = math.radians(turn)
    b.shape((0, 0), (long, 0), (long, long * math.tan(t)))
    return (0, 0)


@ANGLES.box("arrows inside, text in the arc")
def _(b):
    b.angle(wedge(b), 78, 0, 35, f"35{DEG}", 35, sides=False)


@ANGLES.box("arrows from outside")
def _(b):
    b.place(-64, -30)
    b.shape((0, 0), (1.3, 0), (1.3, 1.3 * math.tan(math.radians(15))))
    b.angle((0, 0), 118, 0, 15, f"15{DEG}", 15, arrows="out", out=16)


@ANGLES.box("text outside the arc")
def _(b):
    b.angle(wedge(b, dx=-76, long=1.2), 100, 0, 35, f"35{DEG}", 35, text="over", out=15)


@ANGLES.box("degrees and minutes")
def _(b):
    b.angle(wedge(b, 32.5, dx=-76, long=1.2), 100, 0, 32.5, f"32{DEG}30'", 32.5, text="over", out=22)


@ANGLES.box("a groove")
def _(b):
    b.place(0, -34)
    w = 0.6 * math.tan(math.radians(30))
    b.shape((0, 0.3), (w, 0.9), (0.85, 0.9), (0.85, 0), (-0.85, 0), (-0.85, 0.9), (-w, 0.9))
    b.angle((0, 0.3), 66, 60, 120, f"60{DEG}", 60, text="over", out=11)


@ANGLES.box("a right angle")
def _(b):
    b.place(-40, -40)
    b.shape((0, 0), (1.2, 0), (1.2, 0.3), (0.3, 0.3), (0.3, 1.1), (0, 1.1))
    b.angle((0.3, 0.3), 40, 0, 90, f"90{DEG}", 90, sides=False)


@ANGLES.box("a small draft")
def _(b):
    b.place(-62, -14)
    b.shape((0, 0), (1.5, 0), (1.5, 0.4 + 1.5 * math.tan(math.radians(3))), (0, 0.4))
    b.s.line(*b.on((0, 0.4)), *b.on((1.85, 0.4)), THIN)
    b.s.line(*b.on((1.55, 0.4 + 1.55 * math.tan(math.radians(3)))), *b.on((1.85, 0.4 + 1.85 * math.tan(math.radians(3)))), THIN)
    b.angle((0, 0.4), 126, 0, 3, f"3{DEG}", 3, arrows="out", sides=False, slide=13.5)


@ANGLES.box("an angle with TYP")
def _(b):
    b.angle(wedge(b, 30, dx=-76, long=1.2), 100, 0, 30, f"30{DEG} TYP", 30, text="over", out=26)


def bevel(b, c=0.25, words=None, more=None):
    """A block with a cut corner, and a leader to the middle of the cut."""
    b.place(-67, -44)
    w, h = 1.2, 0.9
    b.shape((0, 0), (w, 0), (w, h - c), (w - c, h), (0, h))
    if words:
        tip = b.on((w - c / 2, h - c / 2))
        b.leader(tip, (tip[0] + 14, tip[1] + 18), [[(words, {"value": c, "kind": "chamfer", "measures": {"points": [b.s.shown(*b.on((w - c, h))), b.s.shown(*b.on((w, h - c)))]}, **(more or {})})]], shoulder=5)
    return w, h, c


for name, words in (("size x angle", f".25 X 45{DEG}"), ("angle x size", f"45{DEG} X .25"), ("size x size", ".25 X .25"), ("the letter C", "C.25"), ("the word CHAM", f".25 X 45{DEG} CHAM"),
                    ("a count before it", f"2X .25 X 45{DEG}")):
    ANGLES.box(name.replace(DEG, " degrees"))(lambda b, words=words: bevel(b, words=words, more={"count": 2} if words[:2] == "2X" else None))


@ANGLES.box("a chamfer as two sizes")
def _(b):
    w, h, c = bevel(b, 0.35)
    b.dim((w - c, h), (w, h - c), 20, ".35", c, way="level", text="over")
    b.angle((w - c, h), 40, -45, 0, f"45{DEG}", 45, text="over", out=16)


def cone(b, d1=0.8, d2=0.5, long=1.4):
    b.place(-long / 2 * b.k, -8)
    b.shape((0, -d1 / 2), (long, -d2 / 2), (long, d2 / 2), (0, d1 / 2))
    b.axis((-0.1, 0), (long + 0.1, 0))
    return b.on((long / 2, (d1 + d2) / 4))


@ANGLES.box("a taper with its sign")
def _(b):
    x, y = cone(b, 0.8, 0.52)
    b.leader((x, y), (x + 16, y + 24), [[("\u2332 1:5", {"value": 0.2, "kind": "taper", "measures": {}})]], shoulder=6)


@ANGLES.box("a taper in words")
def _(b):
    x, y = cone(b, 0.8, 0.73)
    b.leader((x, y), (x - 6, y + 24), [[("TAPER .600 PER FT", {"value": 0.05, "kind": "taper", "measures": {}})]], shoulder=4)


@ANGLES.box("a slope with its sign")
def _(b):
    b.place(-58, -26)
    b.shape((0, 0), (1.5, 0), (1.5, 0.6), (0, 0.45))
    x, y = b.on((0.7, 0.52))
    b.leader((x, y), (x + 12, y + 22), [[("\u2333 1:10", {"value": 0.1, "kind": "slope", "measures": {}})]], shoulder=6)


@ANGLES.box("angle of a countersink")
def _(b):
    b.place(0, -40)
    w = 0.15 + 0.3 * math.tan(math.radians(41))
    b.shape((-0.15, 0), (-0.8, 0), (-0.8, 0.8), (-w, 0.8), (-0.15, 0.5), close=True)
    b.shape((0.15, 0), (0.8, 0), (0.8, 0.8), (w, 0.8), (0.15, 0.5), close=True)
    b.hatch((-0.15, 0), (-0.8, 0), (-0.8, 0.8), (-w, 0.8), (-0.15, 0.5))
    b.hatch((0.15, 0), (0.8, 0), (0.8, 0.8), (w, 0.8), (0.15, 0.5))
    b.shape((-0.15, 0.5), (0.15, 0.5), close=False)
    b.axis((0, -0.1), (0, 0.95))
    apex = 0.5 - 0.15 / math.tan(math.radians(41))
    b.angle((0, apex), 58, 49, 131, f"82{DEG}", 82, text="over", out=11)
