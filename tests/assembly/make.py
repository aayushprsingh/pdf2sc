"""Draws the sheets of tests/assembly (#293): a made-up shaft with two collars that is one turned part on some sheets and three parts put
together on others, and a plate that stands beside another part. The lines of the views are the same, so only the signs around them say
which it is: numbers in circles that point to it, a list of parts with quantities, AS LISTED, names of parts below the views.

truth.json has for each sheet what has to come: "right" with the volume and box by school arithmetic, "marked" for the same part with a
question whether the sheet shows one, "none" for no part and a reason. Original code, no packages; it draws with tests/drawings/pen.py.
Usage: python3 -I tests/assembly/make.py [folder]
"""

import importlib.util
import json
import math
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("pen", HERE.parent / "drawings/pen.py")
pen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pen)

DIA = "\u00d8"
# How long each piece of the shaft is, and its diameter, in mm.
SHAFT = ((24, 16), (18, 34), (40, 16), (16, 30), (22, 16))
LONG, WIDE = sum(p[0] for p in SHAFT), max(p[1] for p in SHAFT)
PLATE = (100, 50, 8)  # long, wide, thick
HEADS = ("ITEM", "QTY", "NAME", "MATERIAL")
THREE = (("1", "1", "SHAFT", "STEEL"), ("2", "1", "COLLAR", "BRONZE"), ("3", "2", "RING", "BRONZE"))
BLOCK = (("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1"), ("PROJECTION", "THIRD ANGLE"))


def outline(pieces):
    """The upper half of a turned part from the left end, x along the axis."""
    x, points = 0, []
    for long, wide in pieces:
        points += [(x, wide / 2), (x + long, wide / 2)]
        x += long
    return points


def balloon(s, x, y, words, to=None, r=9, dot=False):
    """A number in a circle at a point of the sheet, and its line to another one, with an arrow or a dot."""
    s.arc(x, y, r, width=0.5)
    s.text(x - s.wide(words, 9) / 2, y - 3.2, words, 9)
    if to:
        way = math.atan2(to[1] - y, to[0] - x)
        s.line(x + r * math.cos(way), y + r * math.sin(way), *to, 0.35)
        if dot:
            s.out.append(" ".join(f"{to[0] + 1.6 * math.cos(k * math.pi / 6):.3f} {to[1] + 1.6 * math.sin(k * math.pi / 6):.3f} {'l' if k else 'm'}" for k in range(12)) + " h f")
        else:
            s.arrow(*to, math.degrees(way))


def listed(s, rows, x, y, lines=True, heads=HEADS, up=False):
    """A list of parts with its upper left corner there. `up`: the heads stand below, and it is read upwards."""
    wide, high = (36, 32, 66, 66), 16
    rows = [heads, *rows]
    rows = rows[::-1] if up else rows
    for i, row in enumerate(rows):
        for k, words in enumerate(row):
            s.text(x + sum(wide[:k]) + 4, y - high * (i + 1) + 5, words, 8)
    if lines:
        for i in range(len(rows) + 1):
            s.line(x, y - high * i, x + sum(wide), y - high * i, 0.5)
        for k in range(len(wide) + 1):
            s.line(x + sum(wide[:k]), y, x + sum(wide[:k]), y - high * len(rows), 0.5)


def shaft(pieces=SHAFT, material="STEEL", title="SPINDLE", rows=(), more=lambda s: None):
    """The shaft from the side and from its end, with all its sizes."""
    s = pen.Sheet(size=10, words="gap")
    s.view(110, 330)
    top = outline(pieces)
    s.edge(top + [(x, -y) for x, y in reversed(top)], close=True)
    for (x, a), (_, b) in zip(top[1::2], top[2::2]):
        s.edge([(x, -min(a, b)), (x, min(a, b))])
    s.line(*s.at(-4, 0), *s.at(LONG + 4, 0), 0.25, "10 2 2 2")
    x = 0
    for i, (long, _) in enumerate(pieces[:-1]):
        s.across((x, -WIDE / 2), (x + long, -WIDE / 2), -30, f"{long}", long)
        x += long
    s.across((0, -WIDE / 2), (LONG, -WIDE / 2), -58, f"{LONG}", LONG)
    x = 0
    for i, (long, wide) in enumerate(pieces):
        if i in (0, 1, 3):
            at = x if i < 3 else x + long
            off = {0: 22, 1: 52, 3: -78}[i]
            s.across((at, -wide / 2), (at, wide / 2), off, f"{DIA}{wide}", wide)
        x += long
    s.view(600, 330)
    for wide in sorted({p[1] for p in pieces}):
        s.hole(0, 0, wide, centre=wide == WIDE)
    s.frame([("TITLE", title), ("MATERIAL", material), *BLOCK, *rows])
    s.view(110, 330)
    more(s)
    return s


def three_circles(s, dot=False):
    """One at each part, as an assembly has them."""
    for words, x, at in (("1", 62, (62, 4)), ("2", 33, (33, 12)), ("3", 90, (90, 10))):
        (u, v), to = s.at(x + 8, 0), s.at(*at)
        balloon(s, u, v + 100, words, to, dot=dot)


def assembly(s):
    three_circles(s)
    listed(s, THREE, 590, 560)


def from_below(s):
    """Dots for arrows, a list without lines that is read upwards."""
    three_circles(s, dot=True)
    listed(s, THREE, 590, 560, lines=False, heads=("POS", "QTY", "DESCRIPTION", "MATERIAL"), up=True)


def one_circle(s):
    """One part, its number in a circle and a list with one row."""
    balloon(s, *(a + b for a, b in zip(s.at(62, 0), (20, 100))), "1", s.at(62, 4))
    listed(s, (("1", "1", "SPINDLE", "STEEL"),), 590, 560)


def inspected(s):
    """The numbers of an inspection plan: each beside a size, below its words or below the end of an upright line."""
    for i, one in enumerate(list(s.sizes), 1):
        (x1, y1), (x2, y2) = one["points"]
        x, y = one["at"][0], s.height - one["at"][1]
        balloon(s, x, s.height - max(y1, y2) - 14 if abs(x1 - x2) < 1 else y - 14, str(i), r=7)


def exploded():
    """The same three parts taken apart along their axis, with the sizes of the shaft alone."""
    s = pen.Sheet(size=10, words="gap")
    s.view(90, 330)
    for x, long, wide in ((0, 90, 16), (110, 18, 34), (145, 16, 30)):
        s.edge([(x, -wide / 2), (x + long, -wide / 2), (x + long, wide / 2), (x, wide / 2)], close=True)
    s.line(*s.at(-4, 0), *s.at(168, 0), 0.25, "10 2 2 2")
    s.across((0, -8), (90, -8), -40, "90", 90)
    s.across((0, -8), (0, 8), 30, f"{DIA}16", 16)
    for words, x, y in (("1", 45, 4), ("2", 119, 12), ("3", 153, 10)):
        u, v = s.at(x + 6, 0)
        balloon(s, u, v + 95, words, s.at(x, y))
    listed(s, THREE, 590, 560)
    s.text(250, 215, "EXPLODED VIEW", 10)
    s.frame([("TITLE", "SHAFT WITH COLLARS"), ("MATERIAL", "AS LISTED"), *BLOCK])
    return s


def plate(names=(), beside=True):
    """A plate in three views, and another part that stands in line with none of them."""
    long, wide, thick = PLATE
    s = pen.Sheet(size=10, words="gap")
    s.view(100, 350)
    s.edge([(0, 0), (long, 0), (long, wide), (0, wide)], close=True)
    s.across((0, 0), (long, 0), -34, f"{long}", long)
    s.across((0, 0), (0, wide), 34, f"{wide}", wide)
    s.view(460, 350)
    s.edge([(0, 0), (thick, 0), (thick, wide), (0, wide)], close=True)
    s.across((0, wide), (thick, wide), 26, f"{thick}", thick)
    s.view(100, 525)
    s.edge([(0, 0), (long, 0), (long, thick), (0, thick)], close=True)
    if beside:
        s.view(560, 185)
        s.edge([(0, 0), (30, 0), (30, 30), (0, 30)], close=True)
        s.view(700, 185)
        s.edge([(0, 0), (12, 0), (12, 30), (0, 30)], close=True)
        s.across((0, 0), (12, 0), -26, "12", 12)
    for words, (x, y) in zip(names, ((190, 285), (590, 140))):
        s.text(x, y, words, 10)
    s.frame([("TITLE", "CLAMP PLATES" if beside else "CLAMP PLATE"), ("MATERIAL", "STEEL"), *BLOCK])
    return s


def turned():
    volume = sum(math.pi / 4 * d * d * long for long, d in SHAFT)
    return {"volume_mm3": volume, "box_mm": [LONG, WIDE, WIDE]}


def flat():
    return {"volume_mm3": math.prod(PLATE), "box_mm": list(PLATE)}


# The name: what has to come, the part when there is one, and the sheet.
SHEETS = {
    # Several signs.
    "all-signs": ("none", None, lambda: shaft(material="AS LISTED", title="SHAFT WITH COLLARS", more=assembly)),
    "list-from-below": ("none", None, lambda: shaft(title="SHAFT WITH COLLARS", more=from_below)),
    "circles-and-as-listed": ("none", None, lambda: shaft(material="AS LISTED", more=three_circles)),
    "list-and-title": ("none", None, lambda: shaft(title="SHAFT ASSEMBLY", more=lambda s: listed(s, THREE, 590, 560))),
    "exploded": ("none", None, exploded),
    "beside-each-other": ("none", None, lambda: plate(("ITEM 1 - 1 REQD", "ITEM 2 - 4 REQD"))),
    # One sign.
    "circles-alone": ("marked", turned(), lambda: shaft(more=three_circles)),
    "list-alone": ("marked", turned(), lambda: shaft(more=lambda s: listed(s, THREE, 590, 560))),
    "as-listed-alone": ("marked", turned(), lambda: shaft(material="AS LISTED")),
    # One part.
    "one-part": ("right", turned(), shaft),
    "one-part-one-circle": ("right", turned(), lambda: shaft(more=one_circle)),
    "one-part-inspected": ("right", turned(), lambda: shaft(more=inspected)),
    "one-part-of-assembly": ("right", turned(), lambda: shaft(rows=(("NEXT ASSEMBLY", "4410-02"), ("USED ON", "PUMP"), ("QTY", "2")))),
    "one-plate": ("right", flat(), lambda: plate(("ITEM 1 - 1 REQD",), beside=False)),
}


def main():
    out = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
    out.mkdir(parents=True, exist_ok=True)
    truth = {}
    for name, (state, part, sheet) in SHEETS.items():
        (out / f"{name}.pdf").write_bytes(sheet().pdf())
        truth[name] = {"is": state, **(part or {})}
    rows = ",\n".join(f" {json.dumps(name)}: {json.dumps(one)}" for name, one in truth.items())
    (out / "truth.json").write_text("{\n" + rows + "\n}\n", encoding="utf-8")


if __name__ == "__main__":
    main()
