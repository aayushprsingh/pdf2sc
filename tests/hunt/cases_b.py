"""Made-up sheets for the second hunt (#301), batch b: what the lines of a sheet cannot show. Two numbers at one hole, fractions
with a level bar, a note for the far side, ISO habits, patterns of holes, tables, sheet metal. Each gives (the sheet, the truth).
All parts are made up; none is a real part or a size from a standard. Original code; draws with tests/drawings/pen.py.
"""

import math

from cases_a import THIRD, middle, truth
from sheets import DEEP, DIA, box, dashed, pen, rod

BORE = "\u2334"
INCH = 25.4
NO_WORD = [("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1")]


def titled(title, rows=THIRD, **look):
    s = pen.Sheet(size=11, **look)
    s.frame([("TITLE", title), *rows], notes=("MADE UP. NO REAL PART.",))
    return s


def plate(note, about, drawn=10.0, true=10.0, second=None, more=None, less=0.0, hidden=True, holes=None):
    """A plate of 100 x 60 x 12 with one hole in its middle. `note`: what its leader says, `second`: a line below that;
    `drawn`: how wide the circle is drawn, `true`: how wide the hole is; `less`: what else is cut away."""
    def draw():
        s = titled("PLATE").view(170, 250)
        box(s, 100, 60)
        s.hole(50, 30, drawn)
        x, y = s.leader(50, 30, drawn / 2, 50, 30, note, drawn, drop=50)
        if second:
            s.text(x, y - 14, second)
        s.across((0, 0), (100, 0), -60, "100", 100)
        s.across((0, 0), (50, 0), -34, "50", 50)
        s.across((0, 0), (0, 60), 60, "60", 60)
        s.across((0, 0), (0, 30), 34, "30", 30)
        s.view(560, 250)
        box(s, 12, 60)
        if hidden:
            dashed(s, ((0, 30 - drawn / 2), (12, 30 - drawn / 2)), ((0, 30 + drawn / 2), (12, 30 + drawn / 2)))
        s.across((0, 0), (12, 0), -34, "12", 12)
        if more:
            more(s)
        return s, truth(about, 100 * 60 * 12 - rod(true, 12) - less, (100, 12, 60), holes)
    return draw


REAMED = "the hole is reamed to 10: the drill of 9.8 is only the step before"


def far_side(s):
    """A second hole, 10 wide and 5 deep, from the near side: so the two sides of the plate are not alike."""
    s.view(170, 250)
    s.hole(20, 45, 10)
    s.leader(20, 45, 5, 120, -30, f"{DIA}10 {DEEP}5", 10, drop=30)
    s.across((0, 60), (20, 60), 34, "20", 20)
    s.across((0, 45), (0, 60), 90, "15", 15)


def stacked(thick):
    """A plate in inches, its fractions written with a level bar: 4 1/32 x 2 1/64, and so thick."""
    def fraction(s, top, low):
        x, y, turn, wide = s.last
        co, si = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        on = lambda u, v: (x + u * co - v * si, y + u * si + v * co)
        small = 6.6
        w = max(s.wide(top, small), s.wide(low, small))
        u = wide + 1.5
        s.text(*on(u + (w - s.wide(top, small)) / 2, 5.0), top, small, turn)
        s.text(*on(u + (w - s.wide(low, small)) / 2, -2.6), low, small, turn)
        (x1, y1), (x2, y2) = on(u - 0.5, 3.6), on(u + w + 0.5, 3.6)
        s.line(x1, y1, x2, y2, 0.4)

    def draw():
        wide, high, deep = 4 + 1 / 32, 2 + 1 / 64, 0.25
        s = pen.Sheet(size=11, unit=pen.INCH)
        s.frame([("TITLE", "PLATE"), ("DIMENSIONS IN", "INCHES"), ("SCALE", "1:1"), ("PROJECTION", "THIRD ANGLE")], notes=("MADE UP. NO REAL PART.",))
        s.view(170, 250)
        box(s, wide, high)
        s.hole(2, 1, 0.5)
        s.leader(2, 1, 0.25, 50, 30, f"{DIA}.500 THRU", 0.5, drop=50)
        s.across((0, 0), (wide, 0), -60, "4", wide)
        fraction(s, "1", "32")
        s.across((0, 0), (2, 0), -34, "2", 2)
        s.across((0, 0), (0, high), 60, "2", high)
        fraction(s, "1", "64")
        s.across((0, 0), (0, 1), 34, "1", 1)
        s.view(560, 250)
        box(s, deep, high)
        dashed(s, ((0, 0.75), (deep, 0.75)), ((0, 1.25), (deep, 1.25)))
        if thick == "stacked":
            s.across((0, 0), (deep, 0), -34, "", deep)
            fraction(s, "1", "4")
        else:
            s.across((0, 0), (deep, 0), -34, ".250", deep, narrow=True)
        return s, truth("fractions with a level bar: 4 1/32 x 2 1/64 x 1/4 inch", wide * high * deep - rod(0.5, deep), (wide, deep, high), k=INCH)
    return draw


def plan(angle, rows=NO_WORD):
    """The angle bar with a hole through its foot, 6 from the front, and a plan in place of the side view: above the front
    view in third angle, below it in first angle."""
    def draw():
        s = titled("ANGLE BAR", rows).view(150, 330 if angle == "first" else 170)
        s.edge([(0, 0), (80, 0), (80, 10), (10, 10), (10, 40), (0, 40)], close=True)
        dashed(s, ((47, 0), (47, 10)), ((53, 0), (53, 10)))
        s.across((0, 0), (80, 0), -34, "80", 80)
        s.across((0, 0), (0, 40), 40, "40", 40)
        s.across((80, 0), (80, 10), -34, "10", 10)
        s.across((0, 40), (10, 40), 30, "10", 10)
        s.view(150, 170 if angle == "first" else 380)
        box(s, 80, 20)
        s.edge([(10, 0), (10, 20)])
        front = 6  # the front of the part is the lower edge of the plan in both: away from the front view in first angle
        s.hole(50, front, 6)
        s.leader(50, front, 3, 30, 40, f"{DIA}6 THRU", 6, drop=60)
        if angle == "first":
            s.across((0, 0), (50, 0), -34, "50", 50)
        else:
            s.across((0, 20), (50, 20), 34, "50", 50)
        s.across((80, 0), (80, 6), -34, "6", 6)
        s.across((0, 0), (0, 20), 34, "20", 20)
        return s, truth(f"{angle} angle, a plan and no side view: the hole is 6 from the front", 20 * (80 * 10 + 30 * 10) - rod(6, 10), (80, 20, 40), [((50.0, 6.0, 10.0), 6.0)])
    return draw


def iso(classes):
    """The angle bar as an ISO sheet writes it: a comma, and with `classes` the letters of the fits behind the numbers."""
    def draw():
        s = titled("WINKEL / ANGLE", [("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1"), ("TOLERANCES", "ISO 2768-mK")]).view(150, 230)
        s.edge([(0, 0), (80, 0), (80, 12.5), (12.5, 12.5), (12.5, 40), (0, 40)], close=True)
        s.across((0, 0), (80, 0), -34, "80 \u00b10,2" if classes else "80", 80)
        s.across((0, 0), (0, 40), 40, "40h11" if classes else "40", 40)
        s.across((80, 0), (80, 12.5), -34, "12,5", 12.5)
        s.across((0, 40), (12.5, 40), 30, "12,5", 12.5)
        s.view(560, 230)
        box(s, 20, 40)
        s.edge([(0, 12.5), (20, 12.5)])
        s.across((0, 0), (20, 0), -34, "20 js12" if classes else "20", 20)
        return s, truth("an ISO sheet with a comma: 12,5 is 12.5", 20 * (80 * 12.5 + 27.5 * 12.5), (80, 20, 40))
    return draw


def pitch_chain():
    """A strip of 140 x 40 x 10 with six holes of 6, 20 apart: the chain is written 5x20 (=100)."""
    s = titled("STRIP").view(150, 250)
    box(s, 140, 40)
    for i in range(6):
        s.hole(20 + 20 * i, 20, 6)
    s.leader(120, 20, 3, 60, 30, f"6X {DIA}6 THRU", 6, count=6, drop=50)
    s.across((0, 0), (20, 0), -34, "20", 20)
    s.across((20, 0), (120, 0), -34, "5x20 (=100)", 100)
    s.across((0, 0), (140, 0), -62, "140", 140)
    s.across((0, 0), (0, 40), 60, "40", 40)
    s.across((0, 0), (0, 20), 34, "20", 20)
    s.view(640, 250)
    box(s, 10, 40)
    dashed(s, ((0, 17), (10, 17)), ((0, 23), (10, 23)))
    s.across((0, 0), (10, 0), -34, "10", 10)
    return s, truth("six holes, 5 gaps of 20", 140 * 40 * 10 - 6 * rod(6, 10), (140, 10, 40), [((20.0 + 20 * i, 10.0, 20.0), 6.0) for i in range(6)])


def bolt_circle(drawn=4):
    """A square plate of 100 x 10 with a bore of 30 and holes of 9 on a circle of 70, at 45 degrees. `drawn`: 3 when one place is left out."""
    def draw():
        s = titled("END PLATE").view(150, 200)
        box(s, 100, 100)
        s.hole(50, 50, 30)
        s.arc(*s.at(50, 50), 35 * s.unit, width=0.25, dash="10 2 2 2")
        k = 35 / math.sqrt(2)
        places = [(50 + k, 50 + k), (50 - k, 50 + k), (50 - k, 50 - k), (50 + k, 50 - k)][:drawn]
        for x, y in places:
            s.hole(x, y, 9, centre=False)
        note = f"4X {DIA}9 THRU EQ SP ON {DIA}70" if drawn == 4 else f"3X {DIA}9 THRU ON {DIA}70, 4 EQUAL PLACES, ONE LEFT OUT"
        s.leader(50 + k, 50 + k, 4.5, 40, 30, note, 9, count=drawn, drop=60)
        s.leader(50, 50, 15, 200, -30, f"{DIA}30", 30, drop=120)
        s.across((0, 0), (100, 0), -60, "100", 100)
        s.across((0, 0), (50, 0), -34, "50", 50)
        s.across((0, 0), (0, 100), 60, "100", 100)
        s.across((0, 0), (0, 50), 34, "50", 50)
        s.view(600, 200)
        box(s, 10, 100)
        dashed(s, ((0, 35), (10, 35)), ((0, 65), (10, 65)))
        for y in sorted({round(p[1], 3) for p in places}):
            dashed(s, ((0, y - 4.5), (10, y - 4.5)), ((0, y + 4.5), (10, y + 4.5)))
        s.across((0, 0), (10, 0), -34, "10", 10)
        return s, truth(f"{drawn} holes of 9 on a circle of 70", 100 * 100 * 10 - rod(30, 10) - drawn * rod(9, 10), (100, 10, 100),
                        [((50.0, 10.0, 50.0), 30.0)] + [((round(x, 3), 10.0, round(y, 3)), 9.0) for x, y in places])
    return draw


def table(s, x, y, rows, wide=46):
    for i, row in enumerate(rows):
        for k, words in enumerate(row):
            s.text(x + 4 + k * wide, y - 14 * i - 10, words, 9)
        s.line(x, y - 14 * i, x + wide * len(row), y - 14 * i, 0.35)
    s.line(x, y - 14 * len(rows), x + wide * len(rows[0]), y - 14 * len(rows), 0.35)
    for k in range(len(rows[0]) + 1):
        s.line(x + k * wide, y, x + k * wide, y - 14 * len(rows), 0.35)


def hole_table():
    """A plate of 120 x 80 x 10, its three holes named by letters, their places and sizes in a table from the lower left corner."""
    s = titled("BASE PLATE").view(150, 230)
    box(s, 120, 80)
    places = [("A1", 20, 20, 8), ("A2", 100, 20, 8), ("B1", 60, 55, 16)]
    for name, x, y, d in places:
        s.hole(x, y, d)
        s.text(s.at(x, y)[0] + d / 2 * s.unit + 3, s.at(x, y)[1] + d / 2 * s.unit + 2, name, 9)
    s.across((0, 0), (120, 0), -34, "120", 120)
    s.across((0, 0), (0, 80), 40, "80", 80)
    s.text(150, 215, "X0", 8)
    table(s, 560, 520, [("HOLE", "X", "Y", "SIZE"), ("A1", "20", "20", f"{DIA}8 THRU"), ("A2", "100", "20", f"{DIA}8 THRU"), ("B1", "60", "55", f"{DIA}16 THRU")], 50)
    s.view(600, 230)
    box(s, 10, 80)
    dashed(s, ((0, 16), (10, 16)), ((0, 24), (10, 24)), ((0, 47), (10, 47)), ((0, 63), (10, 63)))
    s.across((0, 0), (10, 0), -34, "10", 10)
    return s, truth("three holes from a table", 120 * 80 * 10 - 2 * rod(8, 10) - rod(16, 10), (120, 10, 80),
                    [((float(x), 10.0, float(y)), float(d)) for _, x, y, d in places])


def family(numbers):
    """The angle bar as a family of three: the view is the -1. `numbers`: its sizes are numbers and the table holds the others;
    else the sizes are letters and the table holds all."""
    def draw():
        s = titled("ANGLE BAR -1, -2, -3").view(150, 230)
        s.edge([(0, 0), (80, 0), (80, 10), (10, 10), (10, 40), (0, 40)], close=True)
        s.across((0, 0), (80, 0), -34, "80" if numbers else "A", 80)
        s.across((0, 0), (0, 40), 40, "40" if numbers else "B", 40)
        s.across((80, 0), (80, 10), -34, "10", 10)
        s.across((0, 40), (10, 40), 30, "10", 10)
        s.view(560, 230)
        box(s, 20, 40)
        s.edge([(0, 10), (20, 10)])
        s.across((0, 0), (20, 0), -34, "20", 20)
        table(s, 560, 520, [("DASH", "A", "B"), ("-1", "80", "40"), ("-2", "100", "40"), ("-3", "120", "50")])
        if numbers:
            s.text(150, 200, "-1 SHOWN. FOR -2 AND -3 SEE TABLE.", 9)
        return s, truth("a family: the -1 as drawn is 80 x 20 x 40, and a letter is no size", 20 * (80 * 10 + 30 * 10), (80, 20, 40), needs_a_mark=not numbers)
    return draw


def flat_pattern(edge_view):
    """Only the developed blank of a bracket: 76 x 40 x 2, a bend line 30 from the left, and the note says to bend it."""
    def draw():
        s = titled("BRACKET, FLAT PATTERN").view(150, 250)
        box(s, 76, 40)
        s.line(*s.at(30, -4), *s.at(30, 44), 0.25, "10 2 2 2")
        s.text(s.at(30, 44)[0] - 20, s.at(30, 44)[1] + 6, "BEND UP 90\u00b0 R2")
        s.across((0, 0), (76, 0), -60, "76", 76)
        s.across((0, 0), (30, 0), -34, "30", 30)
        s.across((0, 0), (0, 40), 40, "40", 40)
        if edge_view:
            s.view(150, 130)
            box(s, 76, 2)
            s.across((76, 0), (76, 2), -34, "2", 2, narrow=True)
        else:
            s.text(150, 150, "MATERIAL 2 THK")
        return s, truth("a flat pattern: the part is bent, so a flat plate needs its mark", 76 * 40 * 2, (76, 2, 40), needs_a_mark=True)
    return draw


def iso_thread():
    """A stud of 20 x 60 with a thread M20 on its right 30, drawn by ISO: thin lines for the root, a full line where it ends."""
    s = titled("STUD").view(150, 260)
    box(s, 60, 20)
    s.edge([(30, 0), (30, 20)])
    for y in (1.35, 18.65):
        s.line(*s.at(30, y), *s.at(60, y), 0.25)
    middle(s, (-4, 10), (64, 10))
    s.across((0, 0), (60, 0), -60, "60", 60)
    s.across((30, 0), (60, 0), -34, "30", 30)
    s.across((0, 0), (0, 20), 34, f"{DIA}20", 20, kind="diameter")
    s.across((60, 0), (60, 20), -34, "M20", 20, kind="diameter")
    s.view(560, 260)
    s.hole(10, 10, 20)
    s.arc(*s.at(10, 10), 8.65 * s.unit, 0, 270, width=0.25)
    return s, truth("a thread outside by ISO: the stud is 20 all along", rod(20, 60), (60, 20, 20))


CASES = {
    "ream-drill-first": plate(f"DRILL {DIA}9.8, REAM {DIA}10 H7", REAMED),
    "ream-drill-first-bare": plate("DRILL 9.8 THRU, REAM 10 H7", REAMED),
    "ream-two-lines": plate(f"{DIA}9.8 DRILL THRU", REAMED, second=f"{DIA}10 H7 REAM"),
    "ream-last": plate(f"{DIA}10 H7 (DRILL {DIA}9.8 FIRST)", "the hole is 10: the drill of 9.8 is only the step before"),
    "core-bore": plate(f"CORE {DIA}8, BORE {DIA}10 H7", "a cast hole of 8 is bored to 10"),
    "fit-class": plate(f"{DIA}10H7 THRU", "the control: a fit behind the number"),
    "m8x1": plate("M8x1", "a fine thread M8x1: the drill is 7, by plugin/src/build/thread_table.rs", drawn=7.0, true=7.0),
    "far-side-note": plate(f"{DIA}6.6 THRU, {BORE}{DIA}11 {DEEP}6.4 FAR SIDE", "the counterbore is on the far side, the blind hole on the near one",
                           drawn=6.6, true=6.6, more=far_side, less=rod(10, 5) + rod(11, 6.4) - rod(6.6, 6.4), hidden=False),
    "stacked-fractions": stacked("stacked"),
    "stacked-fractions-decimal-thick": stacked("decimal"),
    "third-plan": plan("third"),
    "first-plan": plan("first"),
    "first-plan-said": plan("first", NO_WORD + [("PROJECTION", "FIRST ANGLE")]),
    "iso-comma": iso(False),
    "iso-classes": iso(True),
    "pitch-chain": pitch_chain,
    "bolt-circle": bolt_circle(),
    "bolt-circle-one-out": bolt_circle(3),
    "hole-table": hole_table,
    "family-letters": family(False),
    "family-numbers": family(True),
    "flat-pattern": flat_pattern(False),
    "flat-pattern-edge": flat_pattern(True),
    "iso-thread": iso_thread,
}
