"""Made-up sheets for the hunt (#301), first batch: each gives (the sheet, the truth of the part that a person would make from it).
The truth: volume in mm3, box as wide, deep and high as the front view stands, and for some the middles of the holes from the low
corner of the box with their diameters. All parts are made up; none is a real part or a size from a standard. Original code;
the base sheets are those of plugin/importer/ci/sheets.py, drawn again here with one thing changed.
"""

import math

from sheets import DEEP, DIA, FRONT, SIDE, TOP, box, cone, dashed, pen, rod, sheet

INCH = 25.4
THIRD = [("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1"), ("PROJECTION", "THIRD ANGLE")]


def truth(about, volume, size, holes=None, k=1.0, needs_a_mark=False):
    out = {"about": about, "volume_mm3": volume * k**3, "box_mm": [n * k for n in size], "needs_a_mark": needs_a_mark}
    if holes is not None:
        out["holes"] = holes
    return out


def titled(title, rows=THIRD, **look):
    s = pen.Sheet(size=11, **look)
    s.frame([("TITLE", title), *rows], notes=("MADE UP. NO REAL PART.",))
    return s


def middle(s, a, b):
    s.line(*s.at(*a), *s.at(*b), 0.25, "10 2 2 2")


# ---- the bar of sheets.py, and what is changed on it
def bar_front(s, long="80"):
    s.edge([(0, 0), (80, 0), (80, 10), (10, 10), (10, 40), (0, 40)], close=True)
    s.across((0, 0), (80, 0), -34, long, 80)
    s.across((0, 0), (0, 40), 40, "40", 40)
    s.across((80, 0), (80, 10), -34, "10", 10)
    s.across((0, 40), (10, 40), 30, "10", 10)


BAR = 20 * (80 * 10 + 30 * 10)


def bar():
    s = sheet("ANGLE BAR").view(*FRONT)
    bar_front(s)
    s.view(*SIDE)
    box(s, 20, 40)
    s.edge([(0, 10), (20, 10)])
    s.across((0, 0), (20, 0), -34, "20", 20)
    return s, truth("the bar as it is: the harness works", BAR, (80, 20, 40))


def revised():
    """The length was 80. A revision crossed it out and wrote 85 beside it; the lines were not drawn again."""
    s = sheet("ANGLE BAR").view(*FRONT)
    s.edge([(0, 0), (80, 0), (80, 10), (10, 10), (10, 40), (0, 40)], close=True)
    s.across((0, 0), (80, 0), -34, "80", 80)
    x, y, _, wide = s.last
    s.line(x - 2, y + 3.6, x + wide + 2, y + 3.6, 0.6)
    s.text(x + wide + 8, y, "85")
    s.across((0, 0), (0, 40), 40, "40", 40)
    s.across((80, 0), (80, 10), -34, "10", 10)
    s.across((0, 40), (10, 40), 30, "10", 10)
    s.view(*SIDE)
    box(s, 20, 40)
    s.edge([(0, 10), (20, 10)])
    s.across((0, 0), (20, 0), -34, "20", 20)
    return s, truth("80 is crossed out, 85 stands beside it: the part is 85 long", 20 * (85 * 10 + 30 * 10), (85, 20, 40))


def wall_hole(angle, rows=(("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1")), about=None):
    """The bar with a hole through its wall, 6 from the front. Its side view stands LEFT of the front view, without hidden lines.
    `angle`: how the draftsman drew it; `rows`: what the title block says, by default no projection."""
    def draw():
        s = titled("ANGLE BAR", rows).view(330, 230)
        bar_front(s)
        s.view(120, 230)
        box(s, 20, 40)
        u = 14 if angle == "third" else 6  # third angle: seen from the left, the front is at the right of the view
        if angle == "first":
            s.edge([(0, 10), (20, 10)])  # seen from the right: the foot stands before the wall
        s.hole(u, 28, 6)
        s.leader(u, 28, 3, 120, -30, f"{DIA}6 THRU", 6)
        s.across((0, 0), (20, 0), -34, "20", 20)
        near, far = ((20, 0), (u, 28)) if angle == "third" else ((0, 0), (u, 28))
        s.across((min(near[0], u), 40), (max(near[0], u), 40), 30, "6", 6)
        s.across((0, 0), (0, 28), 34, "28", 28)
        return s, truth(about or f"{angle} angle and no word says so: the hole is 6 from the front", BAR - rod(6, 10), (80, 20, 40), [((5.0, 6.0, 28.0), 6.0)])
    return draw


def two_parts():
    """Two bars on one sheet, the second below the first."""
    s = sheet("ANGLE BARS, ITEMS 1 AND 2").view(150, 350)
    bar_front(s)
    s.view(560, 350)
    box(s, 20, 40)
    s.edge([(0, 10), (20, 10)])
    s.across((0, 0), (20, 0), -34, "20", 20)
    s.text(150, 510, "ITEM 1")
    s.view(150, 140)
    s.edge([(0, 0), (60, 0), (60, 8), (8, 8), (8, 30), (0, 30)], close=True)
    s.across((0, 0), (60, 0), -34, "60", 60)
    s.across((0, 0), (0, 30), 40, "30", 30)
    s.across((60, 0), (60, 8), -34, "8", 8)
    s.across((0, 30), (8, 30), 30, "8", 8)
    s.view(400, 140)
    box(s, 15, 30)
    s.edge([(0, 8), (15, 8)])
    s.across((0, 0), (15, 0), -34, "15", 15)
    s.text(150, 250, "ITEM 2")
    return s, truth("two parts: one body alone is neither", BAR, (80, 20, 40))


# ---- the cover of sheets.py
def cover(note=f"{DIA}6 THRU", more=None, volume=0.0, about="the cover as it is"):
    def draw():
        s = sheet("COVER").view(*FRONT)
        box(s, 80, 40)
        s.arc(*s.at(30, 18), 8 * s.unit, width=0.35, dash="4 2")
        s.leader(30, 18, 8, 40, 40, f"{DIA}16", 16)
        s.hole(60, 32, 6)
        s.leader(60, 32, 3, 40, 60, note, 6, drop=60)
        s.across((60, 40), (80, 40), 34, "20", 20)
        s.across((80, 32), (80, 40), -34, "8", 8)
        s.across((0, 0), (80, 0), -34, "80", 80)
        s.across((0, 0), (0, 40), 60, "40", 40)
        s.across((0, 40), (30, 40), 34, "30", 30)
        s.across((0, 0), (0, 18), 34, "18", 18)
        s.view(*SIDE)
        box(s, 10, 40)
        s.edge([(10, 10), (15, 10), (15, 26), (10, 26)])
        dashed(s, ((0, 29), (10, 29)), ((0, 35), (10, 35)))
        s.across((0, 0), (10, 0), -34, "10", 10)
        s.across((0, 40), (15, 40), 34, "15", 15)
        if more:
            more(s)
        return s, truth(about, 80 * 40 * 10 + rod(16, 5) - rod(6, 10) - volume, (80, 15, 40))
    return draw


def sunk(s):
    """A countersink of 12 at 90 degrees: its circle in the front view, its slanted walls dashed in the side view."""
    s.view(*FRONT)
    s.hole(60, 32, 12, centre=False)
    s.view(*SIDE)
    dashed(s, ((0, 26), (3, 29)), ((0, 38), (3, 35)))


def bored(s):
    """A hole of 6 through the plate and the boss, in the middle of the boss."""
    s.view(*FRONT)
    s.hole(30, 18, 6)
    s.view(*SIDE)
    dashed(s, ((0, 15), (15, 15)), ((0, 21), (15, 21)))


# ---- the block of sheets.py, its hole in the low step
def low_hole():
    s = sheet("STEPPED BLOCK").view(*FRONT)
    s.edge([(0, 0), (90, 0), (90, 30), (50, 30), (50, 18), (0, 18)], close=True)
    dashed(s, ((20, 18), (20, 6)), ((30, 18), (30, 6)), ((20, 6), (30, 6)))
    s.across((0, 0), (90, 0), -34, "90", 90)
    s.across((0, 18), (50, 18), 60, "50", 50)
    s.across((0, 0), (0, 18), 34, "18", 18)
    s.across((90, 0), (90, 30), -34, "30", 30)
    s.view(*SIDE)
    box(s, 40, 30)
    s.across((0, 0), (40, 0), -34, "40", 40)
    dashed(s, ((0, 18), (40, 18)), ((15, 18), (15, 6)), ((25, 18), (25, 6)), ((15, 6), (25, 6)))
    s.view(*TOP)
    box(s, 90, 40)
    s.edge([(50, 0), (50, 40)])
    s.hole(25, 20, 10)
    s.leader(25, 20, 5, 140, -40, f"{DIA}10 {DEEP}12", 10, drop=60)
    s.across((0, 40), (25, 40), 34, "25", 25)
    s.across((0, 0), (0, 20), 34, "20", 20)
    return s, truth("the hole is in the low step, 12 deep from that face", 40 * (90 * 18 + 40 * 12) - rod(10, 12), (90, 40, 30), [((25.0, 20.0, 18.0), 10.0)])


# ---- the pin of sheets.py
def pin(middle_size=f"{DIA}20", end=True, about="the pin as it is"):
    def draw():
        s = sheet("PIN").view(150, 260)
        box(s, 40, 30)
        s.edge([(40, 5), (88, 5), (90, 7), (90, 23), (88, 25), (40, 25)])
        s.edge([(88, 5), (88, 25)])
        middle(s, (-4, 15), (94, 15))
        s.across((0, 0), (40, 0), -34, "40", 40)
        s.across((0, 0), (90, 0), -60, "90", 90)
        s.across((0, 0), (0, 30), 34, f"{DIA}30", 30, kind="diameter")
        s.across((90, 7), (90, 23), -60, f"{DIA}16", 16, kind="diameter")
        s.across((90, 5), (90, 25), -100, middle_size, 20, kind="diameter")
        s.across((88, 25), (90, 25), 34, "2", 2, narrow=True)
        if end:
            s.view(560, 260)
            s.hole(15, 15, 30)
            s.hole(15, 15, 20, centre=False)
            s.hole(15, 15, 16, centre=False)
        return s, truth(about, rod(30, 40) + rod(20, 48) + cone(20, 16, 2), (90, 30, 30))
    return draw


def square_end():
    """A round head of 30 and a square shank of 16, in one view: the crossed thin lines and SQ say that it is flat."""
    s = sheet("DRIVE PIN").view(150, 260)
    box(s, 40, 30)
    s.edge([(40, 7), (90, 7), (90, 23), (40, 23)])
    for a, b in (((40, 7), (90, 23)), ((40, 23), (90, 7))):
        s.line(*s.at(*a), *s.at(*b), 0.25)
    middle(s, (-4, 15), (94, 15))
    s.across((0, 0), (40, 0), -34, "40", 40)
    s.across((0, 0), (90, 0), -60, "90", 90)
    s.across((0, 0), (0, 30), 34, f"{DIA}30", 30, kind="diameter")
    s.across((90, 7), (90, 23), -60, "16 SQ", 16)
    return s, truth("the shank is square, 16 across: SQ and the crossed lines say so", rod(30, 40) + 16 * 16 * 50, (90, 30, 30))


# ---- a plate in inches, with its sizes written as a shop writes them
def inch_plate(wide, high, thick, hole, words, scale, said, about):
    """`words`: how the sheet writes wide, high, thick, the hole, and the two distances of the hole."""
    def draw():
        s = pen.Sheet(size=11, unit=pen.INCH, scale=scale)
        s.frame([("TITLE", "PLATE"), ("DIMENSIONS IN", "INCHES"), ("SCALE", said), ("PROJECTION", "THIRD ANGLE")], notes=("MADE UP. NO REAL PART.",))
        s.view(170, 250)
        box(s, wide, high)
        x, y = wide / 2, high / 2
        s.hole(x, y, hole)
        s.leader(x, y, hole / 2, 50, 30, words[3] if " " in words[3] else f"{DIA}{words[3]} THRU", hole, drop=50)
        s.across((0, 0), (wide, 0), -60, words[0], wide)
        s.across((0, 0), (x, 0), -34, words[4], x)
        s.across((0, 0), (0, high), 60, words[1], high)
        s.across((0, 0), (0, y), 34, words[5], y)
        s.view(560, 250)
        box(s, thick, high)
        dashed(s, ((0, y - hole / 2), (thick, y - hole / 2)), ((0, y + hole / 2), (thick, y + hole / 2)))
        s.across((0, 0), (thick, 0), -34, words[2], thick)
        return s, truth(about, wide * high * thick - rod(hole, thick), (wide, thick, high), k=INCH)
    return draw


CASES = {
    "bar": bar,
    "revised": revised,
    "wall-hole-third": wall_hole("third"),
    "wall-hole-first": wall_hole("first"),
    "two-parts": two_parts,
    "boss-bored": cover(more=bored, volume=rod(6, 15), about="a second hole of 6 goes through the plate and the boss: 15 long"),
    "countersink": cover(f"{DIA}6 THRU, CSK {DIA}12 X 90\u00b0", sunk, math.pi * 36, "the hole has a countersink of 12 at 90 degrees"),
    "low-hole": low_hole,
    "pin-thread": pin("M20", about="M20 at the middle of the pin is a thread outside: the pin is 20 there"),
    "pin-one-view": pin(end=False, about="the pin in one view"),
    "square-end": square_end,
    "feet": inch_plate(30, 12, 0.5, 2, ("2'-6\"", "1'-0\"", "1/2\"", "2\"", "1'-3\"", "6\""), 0.25, "3\" = 1'-0\"", "feet and inches: 30 x 12 x 1/2 inch"),
    "hyphen": inch_plate(4.5, 2.5, 0.25, 0.5, ("4-1/2", "2-1/2", "1/4", "1/2", "2-1/4", "1-1/4"), 1, "1:1", "fractions with a hyphen: 4-1/2 x 2-1/2 x 1/4 inch"),
}
