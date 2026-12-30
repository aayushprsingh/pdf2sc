"""Draws the sheets of tests/looks (#163): made-up plates in looks that are easy as a PDF and hard as a picture. truth.json has for each
its volume and box by school arithmetic, for a plate that is 10 mm thick, which no sheet says.
Original code, no packages; it draws with tests/drawings/pen.py. Usage: python3 -I tests/looks/make.py [folder]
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

THICK = 10
PEN = 1.6
GREY, BLACK = "0.55 g 0.55 G", "0 g 0 G"


def two_tones():
    """The part is black, and its sizes are painted over it in grey: arrows end on the black lines, and leaders run across them. The large
    hole has its size as a plain length from side to side."""
    s = pen.Sheet(width=560, height=420, unit=4 * pen.MM, size=12, words="gap")
    long, wide, r, edge, small, large = 30, 20, 3, 5, 3, 8
    s.view(110, 90)
    s.edge([(r, 0), (long - r, 0)], width=PEN)
    s.edge([(r, wide), (long - r, wide)], width=PEN)
    s.edge([(0, r), (0, wide - r)], width=PEN)
    s.edge([(long, r), (long, wide - r)], width=PEN)
    for x, y, start in ((long - r, wide - r, 0), (r, wide - r, 90), (r, r, 180), (long - r, r, 270)):
        s.arc(*s.at(x, y), r * s.unit, start, start + 90, width=PEN)
    for x in (edge, long - edge):
        for y in (edge, wide - edge):
            s.arc(*s.at(x, y), small / 2 * s.unit, width=PEN)
    s.arc(*s.at(long / 2, wide / 2), large / 2 * s.unit, width=PEN)
    s.out.append(GREY)
    s.across((0, 0), (long, 0), -44, f"{long}", long)
    s.across((0, 0), (0, wide), 44, f"{wide}", wide)
    s.across((edge, wide - edge), (long - edge, wide - edge), 70, f"{long - 2 * edge}", long - 2 * edge)
    s.across((long - edge, edge), (long - edge, wide - edge), -86, f"{wide - 2 * edge}", wide - 2 * edge)
    s.across((long / 2 - large / 2, wide / 2), (long / 2 + large / 2, wide / 2), -76, f"{large}", large)
    s.leader(edge, wide - edge, small / 2, 135, -24, f"4x\u00d8{small}", small, count=4, drop=88)
    s.leader(long - r, r, r, 315, 20, f"4xR{r}", r, kind="radius", count=4, drop=30)
    s.out.append(BLACK)
    area = long * wide - (4 - math.pi) * r**2 - 4 * math.pi / 4 * small**2 - math.pi / 4 * large**2
    return s, {"volume_mm3": area * THICK, "box_mm": [long, wide, THICK]}


def runs_on():
    """A plate with a step. The heavy edge of the step goes on as the thin line of a size, without a gap between them."""
    s = pen.Sheet(width=560, height=420, unit=4 * pen.MM, size=12, words="gap")
    long, wide, up, left, hole = 30, 20, 8, 12, 5
    s.view(130, 110)
    s.edge([(0, 0), (long, 0), (long, up), (left, up), (left, wide), (0, wide)], close=True, width=PEN)
    s.across((0, 0), (long, 0), -44, f"{long}", long)
    s.across((0, 0), (0, wide), 44, f"{wide}", wide)
    s.across((0, wide), (left, wide), 34, f"{left}", left)
    s.across((long, 0), (long, up), -44, f"{up}", up)
    s.arc(*s.at(left / 2, wide - 6), hole / 2 * s.unit, width=PEN)
    s.across((0, wide - 6), (0, wide), 22, "6", 6)
    s.across((0, wide), (left / 2, wide), 14, f"{left // 2}", left / 2)
    s.leader(left / 2, wide - 6, hole / 2, 20, 24, f"\u00d8{hole}", hole, drop=60)
    for y in (0, up):
        (x1, y1), x2 = s.at(long, y), s.at(long, y)[0] + 48
        s.line(x1, y1, x2, y1, 0.25)
    return s, {"volume_mm3": (long * up + left * (wide - up) - math.pi / 4 * hole**2) * THICK, "box_mm": [long, wide, THICK]}


def flats(slots):
    """A disc with a flat at each side. Its two round sides are arcs of one circle, with one size for both, and no size says where the hole
    is: it is drawn in the middle. `slots`: also a slot above and one below that hole, along two circles around it, each end 4 from the
    middle. The sizes of these two circles point at a thin line that goes on along each."""
    s = pen.Sheet(width=760, height=480, unit=4 * pen.MM, size=12, words="gap")
    r, half, hole = 16, 13, 8
    s.view(390, 250)
    up = math.sqrt(r**2 - half**2)
    lean = math.degrees(math.acos(half / r))
    for x in (half, -half):
        s.edge([(x, -up), (x, up)], width=PEN)
    for start in (lean, 180 + lean):
        s.arc(*s.at(0, 0), r * s.unit, start, start + 180 - 2 * lean, width=PEN)
    s.arc(*s.at(0, 0), hole / 2 * s.unit, width=PEN)
    area = 2 * (r**2 * math.asin(half / r) + half * up) - math.pi / 4 * hole**2
    s.out.append(GREY)
    s.across((-half, -up), (half, -up), -110, f"{2 * half}", 2 * half)
    s.leader(0, 0, r, 70, 30, f"2xR{r}", r, kind="radius", count=2, drop=40)
    s.leader(0, 0, hole / 2, 315, 24, f"\u00d8{hole}", hole, drop=50)
    if slots:
        inner, outer, wide = 9, 12, 8
        beside = [math.degrees(math.asin(wide / 2 / q)) for q in (inner, outer)]
        s.out.append(BLACK)
        for side in (90, 270):
            for q, a in zip((inner, outer), beside):
                s.arc(*s.at(0, 0), q * s.unit, side - a, side + a, width=PEN)
        for y in (1, -1):
            for x in (wide / 2, -wide / 2):
                s.edge([(x, y * math.sqrt(q**2 - x**2)) for q in (inner, outer)], width=PEN)
        s.out.append(GREY)
        for q, a, far, drop in ((inner, beside[0], 42, 100), (outer, beside[1], 30, 70)):
            s.arc(*s.at(0, 0), q * s.unit, 90 + a + 2, 90 + far + 4, width=0.25)
            s.leader(0, 0, q, 90 + far, -24, f"2xR{q}", q, kind="radius", count=2, drop=drop)
        y = math.sqrt(outer**2 - wide**2 / 4)
        for x in (-wide / 2, 0):
            s.across((x, y), (x + wide / 2, y), 24, f"{wide // 2}", wide / 2)
        under = [wide / 2 * math.sqrt(q**2 - wide**2 / 4) + q**2 * math.asin(wide / 2 / q) for q in (inner, outer)]
        area -= 2 * (under[1] - under[0])
    s.out.append(BLACK)
    return s, {"volume_mm3": area * THICK, "box_mm": [2 * half, 2 * r, THICK]}


def main():
    folder = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
    truth = {}
    for name, draw in (("two-tones", two_tones), ("runs-on", runs_on), ("flats", lambda: flats(False)), ("flats-slots", lambda: flats(True))):
        sheet, truth[name] = draw()
        (folder / f"{name}.pdf").write_bytes(sheet.pdf())
    (folder / "truth.json").write_text(json.dumps(truth, indent=1) + "\n")


if __name__ == "__main__":
    main()
