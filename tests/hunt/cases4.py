"""Made-up sheets for the hunt (#301), fourth batch: the unit, a size that is not to scale, the stock, a section, two parts in one
row, and holes that look alike. Each gives (the sheet, the truth). All parts are made up; none is a real part or a size from a
standard. Original code; draws with tests/drawings/pen.py.
"""

from cases1 import BAR, truth
from sheets import DEEP, DIA, FRONT, SIDE, box, dashed, pen, rod, sheet

USUAL = [("SCALE", "1:1"), ("PROJECTION", "THIRD ANGLE")]


def bar(rows, words=("80", "40", "10", "10", "20"), notes=(), more=None, about="", long=80, needs_a_mark=False):
    """The bar, 80 long on the paper. `rows`: the title block; `words`: its five sizes as the sheet writes them; `more` draws after
    the length."""
    def draw():
        s = pen.Sheet(size=11)
        s.frame([("TITLE", "ANGLE BAR"), *rows], notes=("MADE UP. NO REAL PART.", *notes))
        s.view(*FRONT)
        s.edge([(0, 0), (80, 0), (80, 10), (10, 10), (10, 40), (0, 40)], close=True)
        s.across((0, 0), (80, 0), -34, words[0], long)
        if more:
            more(s)
        s.across((0, 0), (0, 40), 40, words[1], 40)
        s.across((80, 0), (80, 10), -34, words[2], 10)
        s.across((0, 40), (10, 40), 30, words[3], 10)
        s.view(*SIDE)
        box(s, 20, 40)
        s.edge([(0, 10), (20, 10)])
        s.across((0, 0), (20, 0), -34, words[4], 20)
        return s, truth(about, 20 * (long * 10 + 30 * 10), (long, 20, 40), needs_a_mark=needs_a_mark)
    return draw


MM = [("DIMENSIONS IN", "MILLIMETERS"), *USUAL]
CM = ("8", "4", "1", "1", "2")


def underline(s):
    x, y, _, wide = s.last
    s.line(x - 1, y - 1.8, x + wide + 1, y - 1.8, 0.5)


def stamp(s):
    """METRIC in a box, as a sheet has it that was drawn on a form for inches."""
    s.box(560, 150, ["METRIC"])


def stock(s):
    """The outline of the stock around the front view in a thin chain line, 85 x 45, with its two sizes."""
    corners = [(-2.5, -2.5), (82.5, -2.5), (82.5, 42.5), (-2.5, 42.5)]
    s.edge(corners, close=True, width=0.25, dash="12 2 2 2 2 2")
    s.across(corners[0], corners[1], -62, "85", 85)
    s.across(corners[0], corners[3], 68, "45", 45)


def hatch(s, x0, z0, x1, z1, step=3.0):
    """Thin lines at 45 degrees in a box of the view."""
    c = x0 - z1 + step / 2
    while c < x1 - z0:
        a, b = max(x0, z0 + c), min(x1, z1 + c)
        if b > a:
            s.line(*s.at(a, a - c), *s.at(b, b - c), 0.2)
        c += step


def section():
    """A plate with a hole of 6 through it and a hole of 10 that is 6 deep. The view at the right is the section A-A through the hole of 10."""
    s = sheet("COVER").view(*FRONT)
    box(s, 80, 40)
    s.hole(60, 32, 6)
    s.leader(60, 32, 3, 40, 60, f"{DIA}6 THRU", 6, drop=60)
    s.hole(30, 18, 10)
    s.leader(30, 18, 5, 150, -40, f"{DIA}10 {DEEP}6", 10, drop=50)
    s.line(*s.at(30, -9), *s.at(30, 49), 0.25, "10 2 2 2")
    for z in (-9, 49):
        x, y = s.at(30, z)
        s.line(x, y, x + 14, y, 0.8)
        s.arrow(x + 14, y, 0)
        s.text(x + 17, y - 4, "A")
    s.across((60, 40), (80, 40), 34, "20", 20)
    s.across((80, 32), (80, 40), -34, "8", 8)
    s.across((0, 0), (80, 0), -34, "80", 80)
    s.across((0, 0), (0, 40), 60, "40", 40)
    s.across((0, 40), (30, 40), 34, "30", 30)
    s.across((0, 0), (0, 18), 34, "18", 18)
    s.view(*SIDE)
    box(s, 10, 40)
    s.edge([(0, 13), (6, 13), (6, 23), (0, 23)])
    for part in ((0, 0, 10, 13), (0, 23, 10, 40), (6, 13, 10, 23)):
        hatch(s, *part)
    s.across((0, 0), (10, 0), -34, "10", 10)
    s.text(s.at(-6, 0)[0], s.at(0, -22)[1] - 30, "SECTION A-A")
    return s, truth("a section instead of the side view", 80 * 40 * 10 - rod(6, 10) - rod(10, 6), (80, 10, 40))


def back_counterbore():
    """A hole of 6 through a plate, with a counterbore of 12 from the far side, 4 deep: its circle is dashed."""
    s = sheet("COVER").view(*FRONT)
    box(s, 80, 40)
    s.hole(30, 18, 6)
    s.arc(*s.at(30, 18), 6 * s.unit, width=0.35, dash="4 2")
    s.leader(30, 18, 3, 40, 60, f"{DIA}6 THRU", 6, drop=50)
    s.leader(30, 18, 6, 150, -40, f"{DIA}12 {DEEP}4", 12, drop=50)
    s.across((0, 0), (80, 0), -34, "80", 80)
    s.across((0, 0), (0, 40), 60, "40", 40)
    s.across((0, 40), (30, 40), 34, "30", 30)
    s.across((0, 0), (0, 18), 34, "18", 18)
    s.view(*SIDE)
    box(s, 10, 40)
    dashed(s, ((0, 15), (10, 15)), ((0, 21), (10, 21)), ((10, 12), (6, 12)), ((10, 24), (6, 24)), ((6, 12), (6, 24)))
    s.across((0, 0), (10, 0), -34, "10", 10)
    return s, truth("the counterbore is on the far side", 80 * 40 * 10 - rod(6, 10) - rod(12, 4) + rod(6, 4), (80, 10, 40))


def plate(holes, notes, sizes, about, thick=8):
    """A plate of 100 x 60. `holes`: (x, z, d as drawn, d of the part); `notes`: (which hole, angle, words); `sizes`: calls of `across`."""
    def draw():
        s = sheet("PLATE").view(*FRONT)
        box(s, 100, 60)
        for x, z, d, _ in holes:
            s.hole(x, z, d)
        for i, angle, words in notes:
            x, z, d, _ = holes[i]
            s.leader(x, z, d / 2, angle, 30 if 0 <= angle % 360 < 90 or angle % 360 > 270 else -30, words, d, drop=40)
        for a, b, off, words in sizes:
            s.across(a, b, off, words, 0)
        s.across((0, 0), (100, 0), -62, "100", 100)
        s.across((100, 0), (100, 60), -62, "60", 60)
        s.view(*SIDE)
        box(s, thick, 60)
        for _, z, d, _ in holes:
            dashed(s, ((0, z - d / 2), (thick, z - d / 2)), ((0, z + d / 2), (thick, z + d / 2)))
        s.across((0, 0), (thick, 0), -34, f"{thick}", thick)
        volume = thick * 6000 - sum(rod(real, thick) for *_, real in holes)
        return s, truth(about, volume, (100, thick, 60), [((float(x), float(thick), float(z)), float(real)) for x, z, _, real in holes])
    return draw


DIAGONAL = plate([(20, 15, 8, 8), (80, 45, 8, 8)], [(1, 60, f"2X {DIA}8 THRU")],
                 [((0, 0), (20, 0), -34, "20"), ((80, 60), (100, 60), 34, "20"), ((0, 0), (0, 15), 34, "15"), ((100, 45), (100, 60), -34, "15")],
                 "two holes with the same numbers from opposite corners")
MIXED = plate([(12, 12, 7, 7), (88, 12, 7, 7), (12, 48, 7, 7), (88, 48, 7, 7), (50, 12, 6.8, 6.8), (50, 48, 6.8, 6.8)],
              [(2, 120, f"4X {DIA}7 THRU"), (5, 60, "2X M8 THRU")],
              [((0, 0), (12, 0), -34, "12"), ((12, 0), (50, 0), -34, "38"), ((50, 0), (88, 0), -34, "38"),
               ((100, 0), (100, 12), -34, "12"), ((100, 12), (100, 48), -34, "36")],
              "four holes of 7 and two threads M8, whose drill of 6.8 looks like them")


def two_in_line():
    """Two parts in one row: a plate with its side view, and a block with its side view. All four are 40 high."""
    s = sheet("ITEMS 1 AND 2").view(110, 250)
    box(s, 80, 40)
    s.hole(40, 20, 8)
    s.leader(40, 20, 4, 60, 30, f"{DIA}8 THRU", 8, drop=50)
    s.across((0, 0), (80, 0), -62, "80", 80)
    s.across((0, 0), (40, 0), -34, "40", 40)
    s.across((0, 0), (0, 40), 62, "40", 40)
    s.across((0, 0), (0, 20), 34, "20", 20)
    s.text(110, 420, "ITEM 1")
    s.view(390, 250)
    box(s, 6, 40)
    dashed(s, ((0, 16), (6, 16)), ((0, 24), (6, 24)))
    s.across((0, 0), (6, 0), -34, "6", 6)
    s.view(500, 250)
    box(s, 30, 40)
    s.hole(15, 20, 5)
    s.leader(15, 20, 2.5, 60, 30, f"{DIA}5 THRU", 5, drop=50)
    s.across((0, 0), (30, 0), -62, "30", 30)
    s.across((0, 0), (15, 0), -34, "15", 15)
    s.text(500, 420, "ITEM 2")
    s.view(660, 250)
    box(s, 10, 40)
    dashed(s, ((0, 17.5), (10, 17.5)), ((0, 22.5), (10, 22.5)))
    s.across((0, 0), (10, 0), -34, "10", 10)
    return s, truth("two parts in one row: one body alone is neither, and never a mix of the two", 80 * 40 * 6 - rod(8, 6), (80, 6, 40))


def thousands():
    """A plate of 1250 x 1000 x 20 at 1:10, its sizes with a comma for the thousands, as many sheets from the US write mm."""
    s = pen.Sheet(size=11, scale=0.1)
    s.frame([("TITLE", "BASE"), ("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:10"), ("PROJECTION", "THIRD ANGLE")], notes=("MADE UP. NO REAL PART.",))
    s.view(130, 190)
    box(s, 1250, 1000)
    s.hole(625, 500, 100)
    s.leader(625, 500, 50, 50, 30, f"{DIA}100 THRU", 100, drop=50)
    s.across((0, 0), (1250, 0), -62, "1,250", 1250)
    s.across((0, 0), (625, 0), -34, "625", 625)
    s.across((0, 0), (0, 1000), 62, "1,000", 1000)
    s.across((0, 0), (0, 500), 34, "500", 500)
    s.view(640, 190)
    box(s, 20, 1000)
    dashed(s, ((0, 450), (20, 450)), ((0, 550), (20, 550)))
    s.across((0, 0), (20, 0), -34, "20", 20)
    return s, truth("1,250 is 1250 mm", 1250 * 1000 * 20 - rod(100, 20), (1250, 20, 1000))


CASES = {
    "underlined": bar(MM, ("85", "40", "10", "10", "20"), more=underline, about="85 is underlined: not to scale, the part is 85 long", long=85),
    "overridden": bar(MM, ("85", "40", "10", "10", "20"), about="the number says 85 and the line is 80 long: the number counts", long=85),
    "stock": bar(MM, more=stock, about="the stock of 85 x 45 is drawn around the part in a thin chain line: the part is 80 x 40"),
    "section": section,
    "back-counterbore": back_counterbore,
    "diagonal-holes": DIAGONAL,
    "holes-and-threads": MIXED,
    "two-in-line": two_in_line,
    "metric-only": bar(USUAL, notes=("METRIC",), about="only the word METRIC names the unit"),
    "metric-stamp": bar([("UNLESS NOTED", "DIMENSIONS ARE IN INCHES"), *USUAL], more=stamp, about="a form for inches with the stamp METRIC: the sizes are mm"),
    "metric-note": bar([("UNLESS NOTED", "DIMENSIONS ARE IN INCHES"), *USUAL], notes=("METRIC",), about="a form for inches with the note METRIC: the sizes are mm"),
    "inch-form": bar([("UNLESS NOTED", "DIMENSIONS ARE IN INCHES"), *USUAL], about="a form for inches, the scale 1:1, and lines that are 80 mm long for the number 80: one of the three is wrong", needs_a_mark=True),
    "centimetres": bar([("DIMENSIONS IN", "CENTIMETERS"), *USUAL], CM, about="the sizes are in cm: the bar is 80 mm long"),
    "cm-short": bar([("DIMENSIONS IN", "CM"), *USUAL], CM, about="the sizes are in cm: the bar is 80 mm long"),
    "cm-note": bar(USUAL, CM, notes=("ALL DIMENSIONS IN cm.",), about="the sizes are in cm: the bar is 80 mm long"),
    "thousands": thousands,
}
