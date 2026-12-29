"""Draws three made-up workshop parts as a CAD program shows them on the screen (#163): three views, a shaded picture view
beside them, each size in two units such as 40 [1.575in], a diameter at a leader, one line of notes. No frame and no title
block. The parts are no real ones. It writes a PDF for each, and truth.json with the sizes and the volume by school
arithmetic; paint.mjs paints the pictures from them. Original code.
Usage: python3 tests/shots/make.py [folder]   (default: beside this file)
"""

import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "drawings"))
from pen import MM, Sheet  # noqa: E402

THIN = 0.35
HIDDEN = {"width": THIN, "dash": "4 2"}
MIDDLE = {"width": 0.25, "dash": "10 2 2 2"}


def two(value, before=""):
    """The size as the sheet says it: millimeters first, inches with three digits behind them."""
    return f"{before}{value:g} [{value / 25.4:.3f}in]"


class Shot(Sheet):
    """A sheet as a picture of the screen, with sizes in two units."""

    def __init__(self, **more):
        super().__init__(900, 640, MM, size=12, **more)

    def far(self, a, b, off, value, **more):
        self.across(a, b, off, two(value), value, **more)

    def lead(self, x, y, d, angle, dx, before="Ø", value=None, **more):
        kind = "radius" if before.endswith("R") else "diameter"
        value = value or d
        self.leader(x, y, d / 2 if kind == "diameter" else d, angle, dx, two(value, before), value, kind=kind, **more)

    def hidden(self, *lines):
        for a, b in lines:
            self.edge([a, b], **HIDDEN)

    def middle(self, *lines):
        for a, b in lines:
            self.edge([a, b], **MIDDLE)

    def solid(self, x, y, faces, k):
        """The shaded view: each face is (grey, points of the part), from the back to the front."""
        def at(p):
            u, v, w = p
            return x + (u + v) * k * math.cos(math.radians(30)), y + (w + (v - u) / 2) * k

        for grey, points in faces:
            path = " ".join(f"{a:.3f} {b:.3f} {'l' if i else 'm'}" for i, (a, b) in enumerate(map(at, points)))
            self.out.append(f"{grey} g 0.9 w [] 0 d {path} h B 0 g")


def prism(points, deep):
    """The faces of an outline (x, z) that is `deep`: those that are seen from the right, from above and from the front."""
    out = []
    for (a, b), (c, d) in zip(points, points[1:] + points[:1]):
        up, right = a - c, d - b  # the outline runs against the clock
        if up > 1e-9 or right > 1e-9:
            out.append((0.72 if abs(up) > abs(right) else 0.5, [(a, 0, b), (c, 0, d), (c, deep, d), (a, deep, b)]))
    return [*sorted(out, key=lambda f: sum(p[0] + p[2] for p in f[1])), (0.6, [(a, 0, b) for a, b in points])]


def ring(x, y, z, d, way):
    turn = [math.radians(15 * i) for i in range(24)]
    r = d / 2
    return 0.35, [{"x": (x, y + r * math.cos(t), z + r * math.sin(t)), "y": (x + r * math.cos(t), y, z + r * math.sin(t)),
                   "z": (x + r * math.cos(t), y + r * math.sin(t), z)}[way] for t in turn]


def shelf_bracket():
    """An angle of 60 x 50 x 40, 6 thick, with a hole in each leg."""
    wide, high, deep, thick, d = 60, 50, 40, 6, 8
    along, up, side = 40, 34, 14  # the holes: from the back of the wall, above the foot, and that of the wall from the front
    s = Shot()
    s.view(110, 100)
    profile = [(0, 0), (wide, 0), (wide, thick), (thick, thick), (thick, high), (0, high)]
    s.edge(profile, close=True)
    s.hidden(*[((along + e, 0), (along + e, thick)) for e in (-d / 2, d / 2)], *[((0, up + e), (thick, up + e)) for e in (-d / 2, d / 2)])
    s.middle(((along, -3), (along, thick + 3)), ((-3, up), (thick + 3, up)))
    s.far((0, 0), (wide, 0), -34, wide)
    s.far((0, 0), (0, high), 30, high)
    s.far((wide, 0), (wide, thick), -26, thick, narrow=True)
    s.view(110, 100 + (high + 26) * MM)
    s.edge([(0, 0), (wide, 0), (wide, deep), (0, deep)], close=True)
    s.edge([(thick, 0), (thick, deep)])
    s.hidden(*[((0, side + e), (thick, side + e)) for e in (-d / 2, d / 2)])
    s.hole(along, deep / 2, d)
    s.far((0, 0), (0, deep), 30, deep)
    s.far((0, deep), (along, deep), 26, along)
    s.far((wide, 0), (wide, deep / 2), -30, deep / 2)
    s.lead(along, deep / 2, d, 235, -30, drop=34)
    s.view(110 + (wide + 48) * MM, 100)
    s.edge([(0, 0), (deep, 0), (deep, high), (0, high)], close=True)
    s.edge([(0, thick), (deep, thick)])
    s.hidden(*[((deep / 2 + e, 0), (deep / 2 + e, thick)) for e in (-d / 2, d / 2)])
    s.hole(side, up, d)
    s.far((deep, 0), (deep, up), -30, up)
    s.far((0, 0), (side, 0), -34, side)
    s.lead(side, up, d, 40, 26, drop=52)
    s.solid(560, 440, [*prism(profile, deep), ring(along, deep / 2, thick, d, "z"), ring(thick, side, up, d, "x")], 1.7)
    s.text(110, 34, "BREAK ALL SHARP EDGES. THIRD ANGLE PROJECTION.", 10)
    return s, deep * (wide * thick + (high - thick) * thick) - 2 * math.pi / 4 * d**2 * thick, [wide, deep, high]


def hinge_block():
    """A foot of 70 x 24 x 10 with two holes, and an eye with a round top and a bore above it."""
    wide, deep, foot, eye, axis, bore, d = 70, 24, 10, 30, 30, 12, 6
    left, right, r = (wide - eye) / 2, (wide + eye) / 2, eye / 2
    holes = (10, 60)
    s = Shot(words="gap")
    s.view(100, 110)
    s.edge([(left, foot), (0, foot), (0, 0), (wide, 0), (wide, foot), (right, foot)])
    s.edge([(left, foot), (left, axis)])
    s.edge([(right, foot), (right, axis)])
    s.arc(*s.at(wide / 2, axis), r * MM, 0, 180)
    s.hole(wide / 2, axis, bore)
    for x in holes:
        s.hidden(*[((x + e, 0), (x + e, foot)) for e in (-d / 2, d / 2)])
        s.middle(((x, -3), (x, foot + 3)))
    s.far((0, 0), (wide, 0), -46, wide)
    s.far((0, 0), (left, 0), -20, left, narrow=True)
    s.far((0, 0), (0, foot), 24, foot, narrow=True)
    s.far((wide, 0), (wide, axis), -44, axis)
    s.lead(wide / 2, axis, r, 140, -26, before="R")
    s.lead(wide / 2, axis, bore, 48, 30, drop=52)
    s.view(100, 110 + (axis + r + 26) * MM)
    s.edge([(0, 0), (wide, 0), (wide, deep), (0, deep)], close=True)
    for x in (left, right):
        s.edge([(x, 0), (x, deep)])
    s.hidden(*[((wide / 2 + e, 0), (wide / 2 + e, deep)) for e in (-bore / 2, bore / 2)])
    s.middle(((wide / 2, -3), (wide / 2, deep + 3)))
    for x in holes:
        s.hole(x, deep / 2, d)
    s.far((0, deep), (holes[0], deep), 24, holes[0], narrow=True)
    s.far((holes[0], deep), (holes[1], deep), 50, holes[1] - holes[0])
    s.far((wide, 0), (wide, deep), -40, deep)
    s.far((0, 0), (0, deep / 2), 34, deep / 2)
    s.lead(holes[1], deep / 2, d, 300, 40, before="2X Ø", drop=52, count=2)
    s.view(100 + (wide + 62) * MM, 110)
    s.edge([(0, 0), (deep, 0), (deep, axis + r), (0, axis + r)], close=True)
    s.edge([(0, foot), (deep, foot)])
    s.hidden(*[((0, axis + e), (deep, axis + e)) for e in (-bore / 2, bore / 2)], *[((deep / 2 + e, 0), (deep / 2 + e, foot)) for e in (-d / 2, d / 2)])
    s.middle(((-3, axis), (deep + 3, axis)), ((deep / 2, -3), (deep / 2, foot + 3)))
    top = [(wide / 2 + r * math.cos(math.radians(a)), axis + r * math.sin(math.radians(a))) for a in range(0, 181, 12)]
    s.solid(600, 430, [*prism([(0, 0), (wide, 0), (wide, foot), (0, foot)], deep), *[ring(x, deep / 2, foot, d, "z") for x in holes],
                       *prism([(left, foot), (right, foot), *top], deep), ring(wide / 2, 0, axis, bore, "y")], 1.7)
    s.text(100, 28, "REMOVE BURRS. BORE FOR A 12 MM PIN. THIRD ANGLE PROJECTION.", 10)
    area = wide * foot + eye * (axis - foot) + math.pi / 2 * r**2
    return s, deep * (area - math.pi / 4 * bore**2) - 2 * math.pi / 4 * d**2 * foot, [wide, deep, axis + r]


def drill_guide():
    """A block of 60 x 40 x 30 with three guide holes from above and a cross hole that is seen from the right only."""
    wide, deep, high, cross = 60, 40, 30, 5
    guides = ((15, 6.5), (30, 8.5), (45, 10.5))
    y, z = 8, 12  # the cross hole
    s = Shot()
    s.view(110, 110)
    s.edge([(0, 0), (wide, 0), (wide, high), (0, high)], close=True)
    for x, d in guides:
        s.hidden(*[((x + e, 0), (x + e, high)) for e in (-d / 2, d / 2)])
        s.middle(((x, -3), (x, high + 3)))
    s.hidden(*[((0, z + e), (wide, z + e)) for e in (-cross / 2, cross / 2)])
    s.middle(((-3, z), (wide + 3, z)))
    s.far((0, 0), (wide, 0), -34, wide)
    s.far((0, 0), (0, high), 32, high)
    s.view(110, 110 + (high + 34) * MM)
    s.edge([(0, 0), (wide, 0), (wide, deep), (0, deep)], close=True)
    for x, d in guides:
        s.hole(x, deep / 2, d)
    s.hidden(*[((0, y + e), (wide, y + e)) for e in (-cross / 2, cross / 2)])
    s.middle(((-3, y), (wide + 3, y)))
    s.far((0, 0), (0, deep), 58, deep)
    s.far((0, 0), (0, deep / 2), 30, deep / 2)
    for i, (x, d) in enumerate(guides):
        s.far((0, deep), (x, deep), 24 + 24 * i, x, **({"narrow": True} if x < 20 else {}))
    s.lead(*guides[0][:1], deep / 2, guides[0][1], 250, 22, drop=88)
    s.lead(*guides[1][:1], deep / 2, guides[1][1], 285, 84, drop=70)
    s.lead(*guides[2][:1], deep / 2, guides[2][1], 25, 50, drop=30)
    s.view(110 + (wide + 60) * MM, 110)
    s.edge([(0, 0), (deep, 0), (deep, high), (0, high)], close=True)
    for _, d in guides:
        s.hidden(*[((deep / 2 + e, 0), (deep / 2 + e, high)) for e in (-d / 2, d / 2)])
    s.middle(((deep / 2, -3), (deep / 2, high + 3)))
    s.hole(y, z, cross)
    s.far((0, 0), (y, 0), -26, y, narrow=True)
    s.far((0, 0), (0, z), 34, z)
    s.lead(y, z, cross, 62, 60, drop=84)
    s.solid(590, 430, [*prism([(0, 0), (wide, 0), (wide, high), (0, high)], deep), *[ring(x, deep / 2, high, d, "z") for x, d in guides], ring(wide, y, z, cross, "x")], 1.7)
    s.text(110, 34, "HARDEN AFTER DRILLING. THIRD ANGLE PROJECTION.", 10)
    cut = sum(math.pi / 4 * d**2 for _, d in guides) * high + math.pi / 4 * cross**2 * wide
    return s, wide * deep * high - cut, [wide, deep, high]


PARTS = {"shelf-bracket": shelf_bracket, "hinge-block": hinge_block, "drill-guide": drill_guide}

if __name__ == "__main__":
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
    out.mkdir(parents=True, exist_ok=True)
    truth = {}
    for name, draw in PARTS.items():
        sheet, volume, box = draw()
        (out / f"{name}.pdf").write_bytes(sheet.pdf())
        truth[name] = {"unit": "mm", "box": box, "volume": round(volume, 3), "sizes": sheet.sizes}
    # Each size in a line of its own.
    parts = []
    for name, part in truth.items():
        sizes = ",\n".join("  " + json.dumps(s, ensure_ascii=False) for s in part.pop("sizes"))
        parts.append(f'"{name}": {json.dumps(part)[:-1]}, "sizes": [\n{sizes}\n]}}')
    (out / "truth.json").write_text("{\n" + ",\n".join(parts) + "\n}\n", encoding="utf-8")
