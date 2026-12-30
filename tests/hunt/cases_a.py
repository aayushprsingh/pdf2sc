"""Made-up sheets for the second hunt (#301), batch a: turned parts. Each gives (the sheet, the truth of the part that a person
would make from it). The truth: volume in mm3 and the box as the front view stands. All parts are made up; none is a real part
or a size from a standard. Original code; draws with tests/drawings/pen.py and the helpers of plugin/importer/ci/sheets.py.
"""

import math

from sheets import DIA, box, cone, dashed, pen, rod, sheet

THIRD = [("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1"), ("PROJECTION", "THIRD ANGLE")]
AT, END = (150, 260), (560, 260)


def truth(about, volume, size, holes=None, k=1.0, needs_a_mark=False):
    out = {"about": about, "volume_mm3": volume * k**3, "box_mm": [n * k for n in size], "needs_a_mark": needs_a_mark}
    if holes is not None:
        out["holes"] = holes
    return out


def middle(s, a, b):
    s.line(*s.at(*a), *s.at(*b), 0.25, "10 2 2 2")


def hatch(s, x0, y0, x1, y1, step=3.0):
    """Thin lines at 45 degrees in a box of the view."""
    high = y1 - y0
    c = x0 - high + step / 2
    while c < x1:
        a, b = max(0.0, x0 - c), min(high, x1 - c)
        if b - a > 0.4:
            s.line(*s.at(c + a, y0 + a), *s.at(c + b, y0 + b), 0.25)
        c += step


def segment(r, deep):
    """The area that a flat cuts from a circle, `deep` from its rim."""
    return r * r * math.acos((r - deep) / r) - (r - deep) * math.sqrt(2 * r * deep - deep * deep)


def keyway_area(r, wide, deep, n=2000):
    """The area of a keyway of this width whose floor is `deep` under the rim, by small strips."""
    floor, total = r - deep, 0.0
    for i in range(n):
        x = -wide / 2 + (i + 0.5) * wide / n
        total += (math.sqrt(r * r - x * x) - floor) * wide / n
    return total


def flat(side, end=False):
    """A shaft of 30 x 90 with a flat for a set screw, 4 deep and 30 long at its right end, drawn in profile: `side` of the middle."""
    def draw():
        s = sheet("SHAFT").view(*AT)
        if side == "top":
            s.edge([(0, 0), (90, 0), (90, 26), (60, 26), (60, 30), (0, 30)], close=True)
            s.across((90, 0), (90, 26), -34, "26", 26)
        else:
            s.edge([(0, 0), (60, 0), (60, 4), (90, 4), (90, 30), (0, 30)], close=True)
            s.across((90, 4), (90, 30), -34, "26", 26)
        middle(s, (-4, 15), (94, 15))
        s.across((0, 0), (90, 0), -60, "90", 90)
        s.across((60, 30), (90, 30), 34, "30", 30)
        s.across((0, 0), (0, 30), 34, f"{DIA}30", 30, kind="diameter")
        s.text(*s.at(62, 45), "FLAT")
        if end:
            s.view(*END)
            s.hole(15, 15, 30)
            y = 26 if side == "top" else 4
            half = math.sqrt(15 * 15 - 11 * 11)
            s.edge([(15 - half, y), (15 + half, y)])
        return s, truth(f"a flat on one side only ({side}), 4 deep and 30 long: the shaft stays round", rod(30, 90) - 30 * segment(15, 4), (90, 30, 26))
    return draw


def keyway():
    """A shaft of 30 x 90 with a keyway in profile on top, 30 long and 4 deep; its width stands in the note."""
    s = sheet("SHAFT").view(*AT)
    s.edge([(0, 0), (90, 0), (90, 30), (60, 30), (60, 26), (30, 26), (30, 30), (0, 30)], close=True)
    middle(s, (-4, 15), (94, 15))
    s.across((0, 0), (90, 0), -60, "90", 90)
    s.across((0, 30), (30, 30), 34, "30", 30)
    s.across((30, 30), (60, 30), 34, "30", 30)
    s.across((0, 0), (0, 30), 34, f"{DIA}30", 30, kind="diameter")
    s.across((90, 0), (90, 26), -34, "26", 26)
    s.text(*s.at(30, 52), "KEYWAY 8 WIDE")
    return s, truth("a keyway of 8 x 4 x 30 in profile: the shaft stays round", rod(30, 90) - 30 * keyway_area(15, 8, 4), (90, 30, 30))


def far_keyway():
    """A keyway of 6 x 3 on the far side of the shaft: a dashed box about the middle line, and dashed lines in the view of the end."""
    s = sheet("SHAFT").view(*AT)
    box(s, 90, 30)
    dashed(s, ((30, 12), (60, 12)), ((30, 18), (60, 18)), ((30, 12), (30, 18)), ((60, 12), (60, 18)))
    middle(s, (-4, 15), (94, 15))
    s.across((0, 0), (90, 0), -60, "90", 90)
    s.across((0, 30), (30, 30), 34, "30", 30)
    s.across((30, 30), (60, 30), 34, "30", 30)
    s.across((0, 0), (0, 30), 34, f"{DIA}30", 30, kind="diameter")
    s.view(*END)
    s.hole(15, 15, 30)
    edge = math.sqrt(15 * 15 - 3 * 3)
    dashed(s, ((15 - edge, 12), (3, 12)), ((15 - edge, 18), (3, 18)), ((3, 12), (3, 18)))
    s.text(*s.at(-4, -14), "KEYWAY 6 WIDE X 3 DEEP")
    return s, truth("a keyway of 6 x 3 x 30 on the far side: no hollow inside of the shaft", rod(30, 90) - 30 * keyway_area(15, 6, 3), (90, 30, 30))


def cross_hole(called):
    """A hole of 6 across the shaft, 20 from its right end, its axis upright in both views: two dashed lines from rim to rim."""
    def draw():
        s = sheet("SHAFT").view(*AT)
        box(s, 90, 30)
        dashed(s, ((67, 0), (67, 30)), ((73, 0), (73, 30)))
        s.line(*s.at(70, -4), *s.at(70, 34), 0.25, "10 2 2 2")
        middle(s, (-4, 15), (94, 15))
        s.across((0, 0), (90, 0), -60, "90", 90)
        s.across((70, 0), (90, 0), -34, "20", 20)
        s.across((0, 0), (0, 30), 34, f"{DIA}30", 30, kind="diameter")
        if called == "leader":
            x, y = s.at(73, 22)
            s.arrow(x, y, 180)
            s.line(x, y, x + 40, y + 40, 0.25)
            s.line(x + 40, y + 40, x + 60, y + 40, 0.25)
            s.text(x + 63, y + 36, f"{DIA}6")
        else:
            s.across((67, 30), (73, 30), 34, f"{DIA}6", 6, kind="diameter", narrow=True)
        s.view(*END)
        s.hole(15, 15, 30)
        dashed(s, ((12, 0.3), (12, 29.7)), ((18, 0.3), (18, 29.7)))
        return s, truth("a hole of 6 across the shaft, drawn hidden in both views", rod(30, 90) - rod(6, 30), (90, 30, 30))
    return draw


def half_section(low):
    """A bush of 40 x 50 with a bore of 16, drawn as a half section: one half cut and hatched, the other from outside."""
    def draw():
        s = sheet("BUSH").view(170, 250)
        box(s, 50, 40)
        middle(s, (-4, 20), (54, 20))
        wall = 12 if low else 28
        s.edge([(0, wall), (50, wall)])
        hatch(s, 0, 0, 50, 12) if low else hatch(s, 0, 28, 50, 40)
        s.across((0, 0), (50, 0), -34, "50", 50)
        s.across((0, 0), (0, 40), 60, f"{DIA}40", 40, kind="diameter")
        # The bore: one arrow at its wall, the line ends beyond the middle, as in every half section.
        x, y = s.at(50, wall)
        way = 1 if low else -1
        s.line(x + 2, y, x + 38, y, 0.25)
        s.arrow(x + 34, y, -90 if low else 90)
        s.line(x + 34, y, x + 34, y + way * 12 * s.unit, 0.25)
        s.text(x + 38, y + way * 5 * s.unit, f"{DIA}16")
        return s, truth("a half section: the bore of 16 goes through", rod(40, 50) - rod(16, 50), (50, 40, 40))
    return draw


def knurled(lean=45):
    """A knob of 40 x 30 with a bore of 12, its left 20 knurled: crossed thin lines on the view from the side."""
    def draw():
        s = sheet("KNOB").view(170, 250)
        box(s, 30, 40)
        s.edge([(20, 0), (20, 40)])
        hatch(s, 0, 0, 20, 40, 4)
        for i in range(-10, 6):  # the other way
            c = i * 4 + 2
            a, b = max(0.0, c - 20), min(40.0, c)
            if b - a > 0.4:
                s.line(*s.at(c - a, a), *s.at(c - b, b), 0.25)
        dashed(s, ((0, 14), (30, 14)), ((0, 26), (30, 26)))
        middle(s, (-4, 20), (34, 20))
        s.across((0, 0), (30, 0), -34, "30", 30)
        s.across((0, 0), (20, 0), -60, "20", 20)
        s.across((0, 0), (0, 40), 60, f"{DIA}40", 40, kind="diameter")
        s.across((30, 14), (30, 26), -34, f"{DIA}12", 12, kind="diameter")
        s.text(*s.at(0, 48), "DIAMOND KNURL")
        s.view(470, 250)
        s.hole(20, 20, 40)
        s.hole(20, 20, 12, centre=False)
        return s, truth("a knurled knob: the bore of 12 goes through", rod(40, 30) - rod(12, 30), (30, 40, 40))
    return draw


def flange_section():
    """A flange of 80 x 12 with a hub of 40, 30 long in all, a bore of 20, and four holes of 9 on a circle of 60: one view, cut."""
    s = sheet("FLANGE").view(170, 200)
    s.edge([(0, 0), (12, 0), (12, 20), (30, 20), (30, 60), (12, 60), (12, 80), (0, 80)], close=True)
    for y in (30, 50):
        s.edge([(0, y), (30, y)])
    for y in (5.5, 14.5, 65.5, 74.5):
        s.edge([(0, y), (12, y)])
    for y0, y1 in ((0, 5.5), (14.5, 30), (50, 65.5), (74.5, 80)):
        hatch(s, 0, y0, 12, y1)
    hatch(s, 12, 20, 30, 30)
    hatch(s, 12, 50, 30, 60)
    middle(s, (-4, 40), (34, 40))
    for y in (10, 70):
        middle(s, (-3, y), (15, y))
    s.across((0, 0), (12, 0), -34, "12", 12)
    s.across((0, 0), (30, 0), -60, "30", 30)
    s.across((0, 0), (0, 80), 90, f"{DIA}80", 80, kind="diameter")
    s.across((0, 10), (0, 70), 60, f"{DIA}60", 60, kind="diameter")
    s.across((30, 20), (30, 60), -60, f"{DIA}40", 40, kind="diameter")
    s.across((30, 30), (30, 50), -34, f"{DIA}20", 20, kind="diameter")
    x, y = s.at(12, 72)
    s.arrow(x, y, 180)
    s.line(x, y, x + 40, y + 40, 0.25)
    s.line(x + 40, y + 40, x + 60, y + 40, 0.25)
    s.text(x + 63, y + 36, f"4 HOLES {DIA}9 EQUI-SPACED")
    return s, truth("four holes of 9 on a circle of 60, no groove", rod(80, 12) + rod(40, 18) - rod(20, 30) - 4 * rod(9, 12), (30, 80, 80))


def tube():
    """A tube of 40 with a wall of 3, 50 long, in one view: the bore dashed."""
    s = sheet("SPACER TUBE").view(170, 250)
    box(s, 50, 40)
    dashed(s, ((0, 3), (50, 3)), ((0, 37), (50, 37)))
    middle(s, (-4, 20), (54, 20))
    s.across((0, 0), (50, 0), -34, "50", 50)
    s.across((0, 0), (0, 40), 60, f"{DIA}40", 40, kind="diameter")
    s.across((50, 3), (50, 37), -34, f"{DIA}34", 34, kind="diameter")
    return s, truth("a tube in one view: the bore of 34 goes through", rod(40, 50) - rod(34, 50), (50, 40, 40))


def groove(detail=False, relief=False):
    """A shaft of 30 x 90 with a groove of 3 down to 24, 40 from the left. `detail`: its sizes stand only in a view at 5:1.
    `relief`: the groove is the relief of a thread M30x2 at the right of it."""
    def draw():
        s = sheet("SHAFT").view(*AT)
        s.edge([(0, 0), (40, 0), (40, 3), (43, 3), (43, 0), (90, 0), (90, 30), (43, 30), (43, 27), (40, 27), (40, 30), (0, 30)], close=True)
        s.edge([(40, 3), (40, 27)])
        s.edge([(43, 3), (43, 27)])
        middle(s, (-4, 15), (94, 15))
        s.across((0, 0), (90, 0), -60, "90", 90)
        s.across((0, 0), (40, 0), -34, "40", 40)
        s.across((0, 0), (0, 30), 34, f"{DIA}30", 30, kind="diameter")
        if relief:
            s.across((90, 0), (90, 30), -34, "M30x2", 30, kind="diameter")
        if detail:
            s.arc(*s.at(41.5, 28), 14, width=0.25)
            s.text(s.at(41.5, 28)[0] + 12, s.at(41.5, 28)[1] + 12, "A")
            s.view(520, 380, pen.MM * 5)
            s.edge([(0, 6), (5, 6), (5, 3), (8, 3), (8, 6), (13, 6)])
            s.across((5, 6), (8, 6), 30, "3", 3)
            s.across((8, 3), (8, 6), -70, "3", 3)
            s.text(520, 350, "DETAIL A")
            s.text(520, 336, "SCALE 5:1")
            s.unit = pen.MM
        else:
            s.across((40, 30), (43, 30), 34, "3", 3, narrow=True)
            s.across((43, 3), (43, 27), -20, f"{DIA}24", 24, kind="diameter")
        s.view(*END)
        s.hole(15, 15, 30)
        return s, truth("a groove of 3 down to 24", rod(30, 90) - 3 * math.pi / 4 * (900 - 576), (90, 30, 30))
    return draw


def taper():
    """A pin of 60 that is 20 at the left and tapers 1:10: only the large end has its size."""
    s = sheet("TAPER PIN").view(*AT)
    s.edge([(0, 0), (60, 3), (60, 17), (0, 20)], close=True)
    middle(s, (-4, 10), (64, 10))
    s.across((0, 0), (60, 0), -40, "60", 60)
    s.across((0, 0), (0, 20), 34, f"{DIA}20", 20, kind="diameter")
    s.text(*s.at(15, 28), "TAPER 1:10")
    return s, truth("a taper of 1:10 on the diameter: 14 at the small end", cone(20, 14, 60), (60, 20, 20))


def both_ends():
    """A bush of 40 x 60: a bore of 30, 15 deep from the left, one of 24, 20 deep from the right, and 12 through. Views of both ends."""
    s = sheet("BUSH").view(300, 250)
    box(s, 60, 40)
    dashed(s, ((0, 5), (15, 5)), ((0, 35), (15, 35)), ((15, 5), (15, 35)), ((40, 8), (60, 8)), ((40, 32), (60, 32)), ((40, 8), (40, 32)),
           ((15, 14), (40, 14)), ((15, 26), (40, 26)))
    middle(s, (-4, 20), (64, 20))
    s.across((0, 0), (60, 0), -34, "60", 60)
    s.across((0, 40), (15, 40), 34, "15", 15)
    s.across((40, 40), (60, 40), 34, "20", 20)
    s.across((0, 0), (0, 40), 60, f"{DIA}40", 40, kind="diameter")
    s.across((0, 5), (0, 35), 34, f"{DIA}30", 30, kind="diameter")
    s.across((60, 8), (60, 32), -34, f"{DIA}24", 24, kind="diameter")
    s.across((60, 14), (60, 26), -60, f"{DIA}12", 12, kind="diameter")
    s.view(80, 250)
    for d in (40, 30, 12):
        s.hole(20, 20, d, centre=d == 40)
    s.view(600, 250)
    for d in (40, 24, 12):
        s.hole(20, 20, d, centre=d == 40)
    return s, truth("bores from both ends", rod(40, 60) - rod(30, 15) - rod(24, 20) - rod(12, 25), (60, 40, 40))


CASES = {
    "flat-top": flat("top"),
    "flat-bottom": flat("bottom"),
    "flat-top-end": flat("top", True),
    "keyway-profile": keyway,
    "far-keyway": far_keyway,
    "cross-hole": cross_hole("size"),
    "cross-hole-leader": cross_hole("leader"),
    "half-section-low": half_section(True),
    "half-section-up": half_section(False),
    "knurled": knurled(),
    "flange-section": flange_section,
    "tube": tube,
    "groove": groove(),
    "groove-detail": groove(detail=True),
    "thread-relief": groove(relief=True),
    "taper": taper,
    "both-ends": both_ends,
}
