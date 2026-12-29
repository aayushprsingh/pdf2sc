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


def two_ears(slots):
    """A round plate with a round ear at each side. No size says where the large hole is: it is drawn in the middle. `slots`: also two
    slots along circles around that hole. The sizes of these two circles point at a thin line that goes on along each."""
    s = pen.Sheet(width=760, height=480, unit=4 * pen.MM, size=12, words="gap")
    half, ear, small, large, hole = 20, 3, 3, 10, 9
    s.view(390, 250)
    turn = math.asin((large - ear) / half)
    lean = math.degrees(turn)
    for a in (1, -1):
        for b in (1, -1):
            ends = [(a * (x + r * math.sin(turn)), b * r * math.cos(turn)) for x, r in ((0, large), (half, ear))]
            s.edge(ends, width=PEN)
    for x, r, start, end in ((0, large, 90 - lean, 90 + lean), (0, large, 270 - lean, 270 + lean),
                             (half, ear, lean - 90, 90 - lean), (-half, ear, 90 + lean, 270 - lean)):
        s.arc(*s.at(x, 0), r * s.unit, start, end, width=PEN)
    for x, d in ((-half, small), (half, small), (0, hole)):
        s.arc(*s.at(x, 0), d / 2 * s.unit, width=PEN)
    slope = math.sqrt(half**2 - (large - ear) ** 2)
    area = 2 * large**2 * turn + 2 * ear**2 * (math.pi / 2 - turn) + 2 * (large + ear) * slope
    area -= math.pi / 4 * (2 * small**2 + hole**2)
    s.out.append(GREY)
    s.across((-half, 0), (half, 0), 150, f"{2 * half}", 2 * half)
    s.leader(-half, 0, ear, 135, -24, f"2xR{ear}", ear, kind="radius", count=2, drop=30)
    s.leader(-half, 0, small / 2, 225, -24, f"2x\u00d8{small}", small, count=2, drop=60)
    s.leader(0, 0, large, 285, 30, f"2xR{large}", large, kind="radius", count=2, drop=40)
    s.leader(0, 0, hole / 2, 315, 24, f"\u00d8{hole}", hole, drop=110)
    if slots:
        inner, outer, high = 11, 13, 6
        under = [math.degrees(math.asin(high / 2 / r)) for r in (inner, outer)]
        s.out.append(BLACK)
        for side in (0, 180):
            for r, a in zip((inner, outer), under):
                s.arc(*s.at(0, 0), r * s.unit, side - a, side + a, width=PEN)
        for x in (1, -1):
            for y in (high / 2, -high / 2):
                s.edge([(x * math.sqrt(r**2 - y**2), y) for r in (inner, outer)], width=PEN)
        s.out.append(GREY)
        for r, a, far, drop in ((inner, under[0], 50, 44), (outer, under[1], 30, 30)):
            s.arc(*s.at(0, 0), r * s.unit, 180 + a + 2, 180 + far + 4, width=0.25)
            s.leader(0, 0, r, 180 + far, -24, f"2xR{r}", r, kind="radius", count=2, drop=drop)
        x = -math.sqrt(outer**2 - high**2 / 4)
        s.across((x, -high / 2), (x, high / 2), 24, f"{high}", high)
        under = [high / 2 * math.sqrt(r**2 - high**2 / 4) + r**2 * math.asin(high / 2 / r) for r in (inner, outer)]
        area -= 2 * (under[1] - under[0])
    s.out.append(BLACK)
    return s, {"volume_mm3": area * THICK, "box_mm": [2 * (half + ear), 2 * large, THICK]}


def main():
    folder = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
    truth = {}
    for name, draw in (("two-tones", two_tones), ("runs-on", runs_on), ("two-ears", lambda: two_ears(False)), ("two-ears-slots", lambda: two_ears(True))):
        sheet, truth[name] = draw()
        (folder / f"{name}.pdf").write_bytes(sheet.pdf())
    (folder / "truth.json").write_text(json.dumps(truth, indent=1) + "\n")


if __name__ == "__main__":
    main()
