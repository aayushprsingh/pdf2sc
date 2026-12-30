"""Made-up sheets for the hunt (#301), second batch: what only the lines or only the words can say. Each gives (the sheet, the
truth). All parts are made up; none is a real part or a size from a standard. Original code; draws with tests/drawings/pen.py.
"""

from cases1 import BAR, INCH, THIRD, bar_front, cover, inch_plate, middle, titled, truth, wall_hole
from sheets import DEEP, DIA, FRONT, SIDE, TOP, box, dashed, pen, rod, sheet

FIRST = [("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1"), ("PROJECTION", "FIRST ANGLE")]


def large_plate(middle_d, middle_note, about, deep=None):
    """A plate of 500 x 300 x 20 at 1:5: four holes of 10 in its corners, and two in the middle of its long sides."""
    def draw():
        s = pen.Sheet(size=11, scale=0.2)
        s.frame([("TITLE", "BASE"), ("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:5"), ("PROJECTION", "THIRD ANGLE")], notes=("MADE UP. NO REAL PART.",))
        s.view(150, 250)
        box(s, 500, 300)
        corners = [(x, y) for x in (40, 460) for y in (40, 260)]
        for x, y in corners:
            s.hole(x, y, 10)
        for y in (40, 260):
            s.hole(250, y, middle_d)
        s.leader(40, 260, 5, 120, -30, f"4X {DIA}10 THRU", 10, count=4, drop=50)
        s.leader(250, 260, middle_d / 2, 60, 30, middle_note, middle_d, count=2, drop=50)
        s.across((0, 0), (40, 0), -34, "40", 40)
        s.across((40, 0), (250, 0), -34, "210", 210)
        s.across((250, 0), (460, 0), -34, "210", 210)
        s.across((0, 0), (500, 0), -62, "500", 500)
        s.across((500, 0), (500, 40), -34, "40", 40)
        s.across((500, 40), (500, 260), -34, "220", 220)
        s.across((500, 0), (500, 300), -62, "300", 300)
        s.view(620, 250)
        box(s, 20, 300)
        for y in (40, 260):
            dashed(s, ((0, y - 5), (20, y - 5)), ((0, y + 5), (20, y + 5)))
        s.across((0, 0), (20, 0), -34, "20", 20)
        long = deep or 20
        holes = [((x, 20.0, y), 10.0) for x, y in corners] + [((250.0, 20.0 if deep is None else 0.0, y), float(middle_d)) for y in (40, 260)]
        return s, truth(about, 500 * 300 * 20 - 4 * rod(10, 20) - 2 * rod(middle_d, long), (500, 20, 300), holes)
    return draw


def low_hole_bare():
    """The stepped block with its hole in the low step, and no hidden line on the whole sheet."""
    s = sheet("STEPPED BLOCK").view(*FRONT)
    s.edge([(0, 0), (90, 0), (90, 30), (50, 30), (50, 18), (0, 18)], close=True)
    s.across((0, 0), (90, 0), -34, "90", 90)
    s.across((0, 18), (50, 18), 60, "50", 50)
    s.across((0, 0), (0, 18), 34, "18", 18)
    s.across((90, 0), (90, 30), -34, "30", 30)
    s.view(*SIDE)
    box(s, 40, 30)
    s.across((0, 0), (40, 0), -34, "40", 40)
    s.view(*TOP)
    box(s, 90, 40)
    s.edge([(50, 0), (50, 40)])
    s.hole(25, 20, 10)
    s.leader(25, 20, 5, 140, -40, f"{DIA}10 {DEEP}12", 10, drop=60)
    s.across((0, 40), (25, 40), 34, "25", 25)
    s.across((0, 0), (0, 20), 34, "20", 20)
    return s, truth("no hidden lines: the hole is in the low step, 12 deep from that face", 40 * (90 * 18 + 40 * 12) - rod(10, 12), (90, 40, 30), [((25.0, 20.0, 18.0), 10.0)])


def step_in_depth(hidden):
    """A block whose left half stands back by 22: the hole of the front view is in that face, 12 deep from it."""
    def draw():
        s = sheet("STEPPED BLOCK").view(*FRONT)
        box(s, 90, 30)
        s.edge([(50, 0), (50, 30)])
        s.hole(25, 15, 10)
        s.leader(25, 15, 5, 140, -40, f"{DIA}10 {DEEP}12", 10, drop=50)
        s.across((0, 0), (90, 0), -34, "90", 90)
        s.across((0, 0), (25, 0), -60, "25", 25)
        s.across((90, 0), (90, 30), -34, "30", 30)
        s.across((90, 0), (90, 15), -60, "15", 15)
        s.view(*SIDE)
        box(s, 40, 30)
        s.across((0, 0), (40, 0), -34, "40", 40)
        s.view(*TOP)
        s.edge([(0, 22), (50, 22), (50, 0), (90, 0), (90, 40), (0, 40)], close=True)
        s.across((0, 40), (50, 40), 34, "50", 50)
        s.across((0, 22), (0, 40), 34, "18", 18)
        if hidden:
            dashed(s, ((20, 22), (20, 34)), ((30, 22), (30, 34)), ((20, 34), (30, 34)))
            s.view(*SIDE)
            dashed(s, ((22, 0), (22, 30)), ((22, 10), (34, 10)), ((22, 20), (34, 20)), ((34, 10), (34, 20)))
        return s, truth("the hole is in the face that stands back, 12 deep from it", 30 * (90 * 40 - 50 * 22) - rod(10, 12), (90, 40, 30), [((25.0, 22.0, 15.0), 10.0)])
    return draw


def square_plain():
    """A round head and a square shank, in one view: only the crossed thin lines say that the shank is flat. Its size is a plain 16."""
    s = sheet("DRIVE PIN").view(150, 260)
    box(s, 40, 30)
    s.edge([(40, 7), (90, 7), (90, 23), (40, 23)])
    for a, b in (((40, 7), (90, 23)), ((40, 23), (90, 7))):
        s.line(*s.at(*a), *s.at(*b), 0.25)
    middle(s, (-4, 15), (94, 15))
    s.across((0, 0), (40, 0), -34, "40", 40)
    s.across((0, 0), (90, 0), -60, "90", 90)
    s.across((0, 0), (0, 30), 34, f"{DIA}30", 30, kind="diameter")
    s.across((90, 7), (90, 23), -60, "16", 16)
    return s, truth("the shank is square, 16 across: the crossed thin lines say so", rod(30, 40) + 16 * 16 * 50, (90, 30, 30))


def thin_pocket():
    """A plate with a window. The outline is drawn heavy, the edges inside in a lighter pen, as many hands and programs do."""
    s = sheet("FRAME PLATE").view(*FRONT)
    box(s, 80, 50)
    s.edge([(25, 15), (55, 15), (55, 35), (25, 35)], close=True, width=0.5)
    s.across((0, 0), (80, 0), -60, "80", 80)
    s.across((0, 0), (25, 0), -34, "25", 25)
    s.across((25, 0), (55, 0), -34, "30", 30)
    s.across((0, 0), (0, 50), 60, "50", 50)
    s.across((0, 0), (0, 15), 34, "15", 15)
    s.across((0, 15), (0, 35), 34, "20", 20)
    s.view(*SIDE)
    box(s, 12, 50)
    dashed(s, ((0, 15), (12, 15)), ((0, 35), (12, 35)))
    s.across((0, 0), (12, 0), -34, "12", 12)
    return s, truth("the window of 30 x 20 goes through", 12 * (80 * 50 - 30 * 20), (80, 12, 50))


def half():
    """A plate of 120 x 60 x 8 that is the same on both sides of its middle: only the left half is drawn, as far as the middle line."""
    s = sheet("STRAP").view(*FRONT)
    s.edge([(60, 0), (0, 0), (0, 60), (60, 60)])
    s.line(*s.at(60, -6), *s.at(60, 66), 0.25, "10 2 2 2")
    for y in (-4, 64):
        for dy in (-1.2, 1.2):
            s.line(s.at(60, y)[0] - 4, s.at(60, y)[1] + dy, s.at(60, y)[0] + 4, s.at(60, y)[1] + dy, 0.25)
    s.hole(20, 30, 8)
    s.leader(20, 30, 4, 120, -30, f"2X {DIA}8 THRU", 8, count=2, drop=40)
    s.across((0, 0), (20, 0), -34, "20", 20)
    s.across((0, 0), (60, 0), -60, "60", 60)
    s.across((0, 0), (0, 60), 60, "60", 60)
    s.across((0, 0), (0, 30), 34, "30", 30)
    s.text(s.at(64, 30)[0], s.at(64, 30)[1], "SYM")
    s.view(*SIDE)
    box(s, 8, 60)
    dashed(s, ((0, 26), (8, 26)), ((0, 34), (8, 34)))
    s.across((0, 0), (8, 0), -34, "8", 8)
    return s, truth("drawn half: the part is 120 long, with two holes", 8 * 120 * 60 - 2 * rod(8, 8), (120, 8, 60))


def far_bore():
    """A boss of 24 on the far side, and a bore of 16 that begins at the end of the boss and is 8 deep: both are dashed circles."""
    s = sheet("COVER").view(*FRONT)
    box(s, 80, 40)
    for d in (24, 16):
        s.arc(*s.at(30, 18), d / 2 * s.unit, width=0.35, dash="4 2")
    s.leader(30, 18, 12, 40, 40, f"{DIA}24", 24)
    s.leader(30, 18, 8, 150, -40, f"{DIA}16 {DEEP}8", 16, drop=50)
    s.across((0, 0), (80, 0), -34, "80", 80)
    s.across((0, 0), (0, 40), 60, "40", 40)
    s.across((0, 40), (30, 40), 34, "30", 30)
    s.across((0, 0), (0, 18), 34, "18", 18)
    s.view(*SIDE)
    box(s, 10, 40)
    s.edge([(10, 6), (15, 6), (15, 30), (10, 30)])
    dashed(s, ((15, 10), (7, 10)), ((15, 26), (7, 26)), ((7, 10), (7, 26)))
    s.across((0, 0), (10, 0), -34, "10", 10)
    s.across((0, 40), (15, 40), 34, "15", 15)
    return s, truth("the bore begins at the far end of the boss and is 8 deep", 80 * 40 * 10 + rod(24, 5) - rod(16, 8), (80, 15, 40))


def channel():
    """A channel, 100 long. A hole of 8 goes through its right wall only: the front view has its dashed walls there and nowhere else."""
    s = sheet("CHANNEL").view(*FRONT)
    s.edge([(0, 0), (60, 0), (60, 40), (54, 40), (54, 6), (6, 6), (6, 40), (0, 40)], close=True)
    dashed(s, ((54, 21), (60, 21)), ((54, 29), (60, 29)))
    s.across((0, 0), (60, 0), -34, "60", 60)
    s.across((0, 0), (0, 40), 34, "40", 40)
    s.across((0, 40), (6, 40), 34, "6", 6)
    s.across((54, 40), (60, 40), 34, "6", 6)
    s.across((0, 0), (0, 6), 60, "6", 6)
    s.view(480, 230)
    box(s, 100, 40)
    dashed(s, ((0, 6), (100, 6)))
    s.hole(30, 25, 8)
    s.leader(30, 25, 4, 60, 30, f"{DIA}8 THRU", 8, drop=40)
    s.across((0, 0), (100, 0), -34, "100", 100)
    s.across((0, 40), (30, 40), 34, "30", 30)
    s.across((100, 0), (100, 25), -34, "25", 25)
    return s, truth("the hole is in the right wall only", 100 * (60 * 6 + 2 * 34 * 6) - rod(8, 6), (60, 100, 40))


def broken():
    """A pin of 440 with a head of 40, drawn with a break: the shank is 400 long and stands 70 long on the paper."""
    s = sheet("LONG PIN").view(150, 260)
    box(s, 40, 30)
    for a, b in ((40, 70), (80, 110)):
        s.edge([(a, 5), (b, 5)])
        s.edge([(a, 25), (b, 25)])
    s.edge([(110, 5), (110, 25)])
    for x in (70, 80):
        s.edge([(x, 3), (x - 1.5, 10), (x + 1.5, 20), (x, 27)], width=0.25)
    middle(s, (-4, 15), (114, 15))
    s.across((0, 0), (40, 0), -34, "40", 40)
    s.across((0, 0), (110, 0), -60, "440", 440)
    s.across((0, 0), (0, 30), 34, f"{DIA}30", 30, kind="diameter")
    s.across((110, 5), (110, 25), -34, f"{DIA}20", 20, kind="diameter")
    return s, truth("drawn with a break: 440 long", rod(30, 40) + rod(20, 400), (440, 30, 30))


def ordinate():
    """A plate of 100 x 60 x 8 whose places are given from one corner: a number at the end of each thin line, and no arrows."""
    s = sheet("PLATE").view(*FRONT)
    box(s, 100, 60)
    for x in (15, 85):
        s.hole(x, 30, 7)
    s.leader(85, 30, 3.5, 60, 30, f"2X {DIA}7 THRU", 7, count=2, drop=60)
    for x in (0, 15, 85, 100):
        u, v = s.at(x, 0)
        s.line(u, v - 3, u, v - 30, 0.25)
        s.text(u - s.wide(str(x)) / 2, v - 42, str(x))
    for y in (0, 30, 60):
        u, v = s.at(0, y)
        s.line(u - 3, v, u - 30, v, 0.25)
        s.text(u - 34 - s.wide(str(y)), v - 4, str(y))
    s.view(*SIDE)
    box(s, 8, 60)
    dashed(s, ((0, 26.5), (8, 26.5)), ((0, 33.5), (8, 33.5)))
    s.across((0, 0), (8, 0), -34, "8", 8)
    return s, truth("sizes from one corner, without arrows", 8 * 100 * 60 - 2 * rod(7, 8), (100, 8, 60), [((15.0, 8.0, 30.0), 7.0), ((85.0, 8.0, 30.0), 7.0)])


def revised_in_the_block():
    """The length was 80 and is crossed out; the new one stands in the row of the revision."""
    s = pen.Sheet(size=11)
    s.frame([("TITLE", "ANGLE BAR"), ("REV B", "LENGTH 85 WAS 80"), *THIRD], notes=("MADE UP. NO REAL PART.",))
    s.view(*FRONT)
    bar_front(s)
    x, y = s.at(40, 0)
    s.line(x - 12, y - 30, x + 12, y - 30, 0.6)
    s.view(*SIDE)
    box(s, 20, 40)
    s.edge([(0, 10), (20, 10)])
    s.across((0, 0), (20, 0), -34, "20", 20)
    return s, truth("80 is crossed out; the revision row says that the length is 85", 20 * (85 * 10 + 30 * 10), (85, 20, 40))


def dual():
    """Each size in mm, and in inches in brackets behind it."""
    s = pen.Sheet(size=11)
    s.frame([("TITLE", "ANGLE BAR"), ("DIMENSIONS IN", "MILLIMETERS [INCHES]"), ("SCALE", "1:1"), ("PROJECTION", "THIRD ANGLE")], notes=("MADE UP. NO REAL PART.",))
    s.view(*FRONT)
    s.edge([(0, 0), (80, 0), (80, 10), (10, 10), (10, 40), (0, 40)], close=True)
    s.across((0, 0), (80, 0), -34, "80 [3.15]", 80)
    s.across((0, 0), (0, 40), 40, "40 [1.57]", 40)
    s.across((80, 0), (80, 10), -34, "10 [.39]", 10)
    s.across((0, 40), (10, 40), 30, "10 [.39]", 10)
    s.view(*SIDE)
    box(s, 20, 40)
    s.edge([(0, 10), (20, 10)])
    s.across((0, 0), (20, 0), -34, "20 [.79]", 20)
    return s, truth("mm, with inches in brackets", BAR, (80, 20, 40))


def limits():
    """The length as two limits above each other."""
    s = sheet("ANGLE BAR").view(*FRONT)
    s.edge([(0, 0), (80, 0), (80, 10), (10, 10), (10, 40), (0, 40)], close=True)
    s.across((0, 0), (80, 0), -34, "", 80, stack=("80.2", "79.8"))
    s.across((0, 0), (0, 40), 40, "40", 40)
    s.across((80, 0), (80, 10), -34, "10", 10)
    s.across((0, 40), (10, 40), 30, "10", 10)
    s.view(*SIDE)
    box(s, 20, 40)
    s.edge([(0, 10), (20, 10)])
    s.across((0, 0), (20, 0), -34, "20", 20)
    return s, truth("the length is 79.8 to 80.2", BAR, (80, 20, 40))


CASES = {
    "first-drawn-third-said": wall_hole("first", THIRD, "drawn in first angle, and the title block says THIRD ANGLE"),
    "third-drawn-first-said": wall_hole("third", FIRST, "drawn in third angle, and the title block says FIRST ANGLE"),
    "near-equal": large_plate(10.5, f"2X {DIA}10.5 THRU", "at 1:5, four holes of 10 and two of 10.5"),
    "six-holes": large_plate(10, f"2X {DIA}10 {DEEP}8", "four holes of 10 go through, two are 8 deep", deep=8),
    "low-hole-bare": low_hole_bare,
    "step-in-depth": step_in_depth(True),
    "step-in-depth-bare": step_in_depth(False),
    "square-plain": square_plain,
    "thin-pocket": thin_pocket,
    "half": half,
    "far-bore": far_bore,
    "channel": channel,
    "broken": broken,
    "ordinate": ordinate,
    "revised-in-the-block": revised_in_the_block,
    "dual": dual,
    "limits": limits,
    "inch-metric-thread": inch_plate(4.5, 2.5, 0.25, 5 / INCH, ("4.50", "2.50", ".25", "M6 THRU", "2.25", "1.25"), 1, "1:1", "an M6 thread on an inch sheet: its drill is 5 mm"),
    "mm-inch-thread": cover("1/4-20 UNC THRU", None, rod(0.201 * INCH, 10) - rod(6, 10), "a 1/4-20 thread on a mm sheet: its drill is .201 inch"),
}
