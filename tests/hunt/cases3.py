"""Made-up sheets for the hunt (#301), third batch: a size that a revision crossed out, and ways of writing a size. Each gives
(the sheet, the truth). All parts are made up; none is a real part or a size from a standard. Original code; draws with
tests/drawings/pen.py.
"""

import sheets
from cases1 import BAR, INCH, THIRD, bored, cover, inch_plate, truth
from sheets import DIA, FRONT, SIDE, box, pen, rod


def struck_bar(strike, rows=(), notes=(), about="", long=85):
    """The bar whose length 80 is crossed out. `strike`: "line" or "x"; `rows`: more rows of the title block; `notes`: of the sheet."""
    def draw():
        s = pen.Sheet(size=11)
        s.frame([("TITLE", "ANGLE BAR"), *rows, *THIRD], notes=("MADE UP. NO REAL PART.", *notes))
        s.view(*FRONT)
        s.edge([(0, 0), (80, 0), (80, 10), (10, 10), (10, 40), (0, 40)], close=True)
        s.across((0, 0), (80, 0), -34, "80", 80)
        x, y, _, wide = s.last
        if strike == "line":
            s.line(x - 3, y + 3.6, x + wide + 3, y + 3.6, 0.6)
        elif strike == "x":
            s.line(x - 2, y - 1, x + wide + 2, y + 8.5, 0.6)
            s.line(x - 2, y + 8.5, x + wide + 2, y - 1, 0.6)
        s.across((0, 0), (0, 40), 40, "40", 40)
        s.across((80, 0), (80, 10), -34, "10", 10)
        s.across((0, 40), (10, 40), 30, "10", 10)
        s.view(*SIDE)
        box(s, 20, 40)
        s.edge([(0, 10), (20, 10)])
        s.across((0, 0), (20, 0), -34, "20", 20)
        return s, truth(about, 20 * (long * 10 + 30 * 10), (long, 20, 40), needs_a_mark=True)
    return draw


def bar_with(change, about, volume=BAR, size=(80, 20, 40)):
    """The bar with other sizes at its foot: `change` draws them in the front view."""
    def draw():
        s = sheets.sheet("ANGLE BAR").view(*FRONT)
        s.edge([(0, 0), (80, 0), (80, 10), (10, 10), (10, 40), (0, 40)], close=True)
        s.across((0, 0), (0, 40), 40, "40", 40)
        change(s)
        s.view(*SIDE)
        box(s, 20, 40)
        s.edge([(0, 10), (20, 10)])
        s.across((0, 0), (20, 0), -34, "20", 20)
        return s, truth(about, volume, size)
    return draw


def reference(s):
    """Wall 10 and foot 70 make 80. The length for reference says 85."""
    s.across((0, 0), (80, 0), -34, "(85)", 85)
    s.across((10, 10), (80, 10), 20, "70", 70)
    s.across((80, 0), (80, 10), -34, "10", 10)
    s.across((0, 40), (10, 40), 30, "10", 10)


def typical(s):
    """One 10 TYP for both thicknesses."""
    s.across((0, 0), (80, 0), -34, "80", 80)
    s.across((0, 40), (10, 40), 30, "10 TYP", 10)


def block(deep, hole=f"{DIA}10", about="", drill=()):
    def draw():
        s, volume, size = sheets.block(deep, hole, *drill)
        return s, truth(about or f"the hole of the block, written \"{hole}{deep}\": 12 deep", volume, size)
    return draw


def plate(words, about, hole=0.5, wide=4.5):
    full = ("4.50", "2.50", ".25", words[1], "2.25", "1.25") if words[0] is None else (words[0], "2.50", ".25", words[1], "2.25", "1.25")
    return inch_plate(wide, 2.5, 0.25, hole, full, 1, "1:1", about)


TWO = dict(more=bored, volume=rod(6, 15))
CASES = {
    "struck-only": struck_bar("line", about="80 is crossed out and nothing stands for it: the part is not 80 long for sure", long=80),
    "struck-x": struck_bar("x", about="80 is crossed out with two strokes: the part is not 80 long for sure", long=80),
    "struck-note": struck_bar("line", notes=("3. REV B: LENGTH 85 WAS 80.",), about="80 is crossed out; note 3 says that the length is 85"),
    "struck-row": struck_bar("line", rows=(("REV B", "LENGTH 85 WAS 80"),), about="80 is crossed out; the revision row says that the length is 85"),
    "reference": bar_with(reference, "10 and 70 make 80; the length for reference says 85"),
    "typical": bar_with(typical, "one 10 TYP for both thicknesses"),
    "inline-limits": plate(("4.500/4.490", ".500/.498"), "two limits in one line: 4.500/4.490 and a hole of .500/.498"),
    "count-hyphen": cover(f"2-{DIA}6 THRU", about="2-\u00d86: two holes of 6, as many sheets write a count", **TWO),
    "count-holes": cover(f"{DIA}6 THRU 2 HOLES", about="\u00d86 THRU 2 HOLES", **TWO),
    "dia-word": cover("6 DIA THRU", about="6 DIA THRU"),
    "drill-word": cover("DRILL 6 THRU", about="DRILL 6 THRU"),
    "number-drill": plate((None, "#7 DRILL THRU"), "a #7 drill is .201 inch", hole=0.201),
    "letter-drill": plate((None, "F DRILL THRU"), "an F drill is .257 inch", hole=0.257),
    "depth-x": block(" X 12 DP"),
    "depth-dash": block(" - 12 DEEP"),
    "depth-mm": block(" x 12mm deep"),
    "thread-x": block(" X 12 DEEP", "7/16-14 UNC", "a thread of 7/16-14, 12 deep: its drill is .368 inch", (0.368 * INCH,)),
}
