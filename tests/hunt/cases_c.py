"""Made-up sheets for the second hunt (#301), batch c: a thread in a bore, holes in the face of a flange, a file of two sheets,
a blank that is bent on its middle, a thickness by gauge. Each gives (the sheet, the truth). All parts are made up; none is a
real part or a size from a standard. Original code; draws with tests/drawings/pen.py.
"""

from cases_a import THIRD, middle, truth
from cases_b import plate, titled
from sheets import DEEP, DIA, box, dashed, rod, sheet


def tapped_bush(drawn):
    """A bush of 40 x 50 with a thread M12x1.5 from end to end. `drawn`: how wide its dashed lines stand apart; many sheets
    draw the nominal 12, others the drill. The drill of 10.5 is the one of plugin/src/build/thread_table.rs."""
    def draw():
        s = sheet("THREADED BUSH").view(170, 250)
        box(s, 50, 40)
        low, high = 20 - drawn / 2, 20 + drawn / 2
        dashed(s, ((0, low), (50, low)), ((0, high), (50, high)))
        middle(s, (-4, 20), (54, 20))
        s.across((0, 0), (50, 0), -34, "50", 50)
        s.across((0, 0), (0, 40), 60, f"{DIA}40", 40, kind="diameter")
        s.across((50, low), (50, high), -34, "M12x1.5", 12, kind="diameter")
        s.view(470, 250)
        s.hole(20, 20, 40)
        s.hole(20, 20, drawn, centre=False)
        return s, truth("a thread M12x1.5 in the bore: the hole is its drill, 10.5, not 12", rod(40, 50) - rod(10.5, 50), (50, 40, 40))
    return draw


def flange_blind(hidden):
    """A flange of 80 x 20 with a hub of 40 at its right, 40 long in all. Four holes of 6, 8 deep, in the face around the hub:
    the view of the right end shows them, on a circle of 60."""
    def draw():
        s = sheet("FLANGE").view(170, 200)
        s.edge([(0, 0), (20, 0), (20, 20), (40, 20), (40, 60), (20, 60), (20, 80), (0, 80)], close=True)
        s.edge([(20, 20), (20, 60)])
        middle(s, (-4, 40), (44, 40))
        if hidden:
            for y in (10, 70):
                dashed(s, ((12, y - 3), (20, y - 3)), ((12, y + 3), (20, y + 3)), ((12, y - 3), (12, y + 3)))
        s.across((0, 0), (20, 0), -34, "20", 20)
        s.across((0, 0), (40, 0), -60, "40", 40)
        s.across((0, 0), (0, 80), 60, f"{DIA}80", 80, kind="diameter")
        s.across((40, 20), (40, 60), -34, f"{DIA}40", 40, kind="diameter")
        s.view(500, 200)
        s.hole(40, 40, 80)
        s.hole(40, 40, 40, centre=False)
        s.arc(*s.at(40, 40), 30 * s.unit, width=0.25, dash="10 2 2 2")
        for x, y in ((10, 40), (70, 40), (40, 10), (40, 70)):
            s.hole(x, y, 6, centre=False)
        s.leader(40, 70, 3, 60, 20, f"4X {DIA}6 {DEEP}8", 6, count=4, drop=45)
        s.across((10, 40), (70, 40), -150, f"{DIA}60", 60, kind="diameter")
        return s, truth("four holes of 6, 8 deep, from the face around the hub", rod(80, 20) + rod(40, 20) - 4 * rod(6, 8), (40, 80, 80))
    return draw


class Two:
    """A file of two sheets: the pages of two pen.Sheet, written as pen.Sheet.pdf writes one."""

    def __init__(self, first, second):
        self.sheets = (first, second)

    def pdf(self):
        objects = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [4 0 R 7 0 R] /Count 2 >>",
                   "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"]
        for n, s in enumerate(self.sheets):
            first = 4 + 3 * n
            body = "\n".join(s.out)
            content = f"q 1 0 0 1 0 0 cm\n/X1 Do\nQ"
            objects += [
                f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {s.width} {s.height}] /Contents {first + 1} 0 R /Resources << /XObject << /X1 {first + 2} 0 R >> >> >>",
                f"<< /Length {len(content)} >>\nstream\n{content}\nendstream",
                f"<< /Type /XObject /Subtype /Form /BBox [0 0 {s.width} {s.height}] /Resources << /Font << /F1 3 0 R >> >> /Length {len(body.encode('cp1252'))} >>\nstream\n{body}\nendstream",
            ]
        data, places = b"%PDF-1.4\n", []
        for i, o in enumerate(objects, 1):
            places.append(len(data))
            data += f"{i} 0 obj\n".encode() + o.encode("cp1252") + b"\nendobj\n"
        table = "".join(f"{p:010d} 00000 n \n" for p in places)
        return data + f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n{table}trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{len(data)}\n%%EOF\n".encode()


def two_sheets(said, hidden=False):
    """Sheet 1: the plate with its hole, front and side, with or without hidden lines. Sheet 2: the view from the rear with two
    holes of 8, 5 deep, in the rear face. `said`: sheet 1 says SHEET 1 OF 2 in its title block."""
    def draw():
        first, _ = plate(f"{DIA}10 THRU", "", hidden=hidden)()
        if said:
            first.text(first.width - 270, 24 + 17 * 4 + 6, "SHEET 1 OF 2", 9)
        s = titled("PLATE, VIEW FROM THE REAR", THIRD + [("SHEET", "2 OF 2")]).view(170, 250)
        box(s, 100, 60)
        s.hole(50, 30, 10)
        for x in (20, 80):
            s.hole(x, 45, 8)
        s.leader(80, 45, 4, 50, 30, f"2X {DIA}8 {DEEP}5", 8, count=2, drop=40)
        s.across((0, 60), (20, 60), 34, "20", 20)
        s.across((20, 60), (80, 60), 34, "60", 60)
        s.across((0, 45), (0, 60), 40, "15", 15)
        return Two(first, s), truth("sheet 2 has two holes of 8, 5 deep, in the rear face", 100 * 60 * 12 - rod(10, 12) - 2 * rod(8, 5), (100, 12, 60))
    return draw


def bent_on_the_middle():
    """The blank of a bracket, 76 x 40 x 2, with its edge view: it is bent on its middle line, which has no size."""
    s = titled("BRACKET, FLAT PATTERN").view(150, 250)
    box(s, 76, 40)
    s.line(*s.at(38, -4), *s.at(38, 44), 0.25, "10 2 2 2")
    s.text(s.at(38, 44)[0] - 40, s.at(38, 44)[1] + 6, "BEND UP 90\u00b0 R2 ON THIS LINE")
    s.across((0, 0), (76, 0), -34, "76", 76)
    s.across((0, 0), (0, 40), 40, "40", 40)
    s.view(560, 250)
    box(s, 2, 40)
    s.across((0, 0), (2, 0), -34, "2", 2, narrow=True)
    return s, truth("a blank that is bent on its middle: a flat plate needs its mark", 76 * 40 * 2, (76, 2, 40), needs_a_mark=True)


def bent_with_a_hole(line="10 2 2 2", words="BEND UP 90\u00b0 R2 ON THIS LINE"):
    """The same blank with a hole of 6, 15 from the left, and the hidden lines of the hole in its edge view."""
    def draw():
        s = titled("BRACKET, FLAT PATTERN").view(150, 250)
        box(s, 76, 40)
        s.line(*s.at(38, -4), *s.at(38, 44), 0.25, line)
        s.text(s.at(38, 44)[0] - 40, s.at(38, 44)[1] + 6, words)
        s.hole(15, 20, 6)
        s.leader(15, 20, 3, 120, -30, f"{DIA}6 THRU", 6, drop=60)
        s.across((0, 0), (76, 0), -60, "76", 76)
        s.across((0, 0), (15, 0), -34, "15", 15)
        s.across((0, 0), (0, 40), 60, "40", 40)
        s.across((0, 0), (0, 20), 34, "20", 20)
        s.view(560, 250)
        box(s, 2, 40)
        dashed(s, ((0, 17), (2, 17)), ((0, 23), (2, 23)))
        s.across((0, 0), (2, 0), -34, "2", 2, narrow=True)
        return s, truth("a blank that is bent on its middle: a flat plate needs its mark", 76 * 40 * 2 - rod(6, 2), (76, 2, 40), needs_a_mark=True)
    return draw


def flange_through():
    """The flange with four holes of 9 through it, their hidden lines in the view from the side."""
    s = sheet("FLANGE").view(170, 200)
    s.edge([(0, 0), (20, 0), (20, 20), (40, 20), (40, 60), (20, 60), (20, 80), (0, 80)], close=True)
    s.edge([(20, 20), (20, 60)])
    middle(s, (-4, 40), (44, 40))
    for y in (10, 70):
        dashed(s, ((0, y - 4.5), (20, y - 4.5)), ((0, y + 4.5), (20, y + 4.5)))
    s.across((0, 0), (20, 0), -34, "20", 20)
    s.across((0, 0), (40, 0), -60, "40", 40)
    s.across((0, 0), (0, 80), 60, f"{DIA}80", 80, kind="diameter")
    s.across((40, 20), (40, 60), -34, f"{DIA}40", 40, kind="diameter")
    s.view(500, 200)
    s.hole(40, 40, 80)
    s.hole(40, 40, 40, centre=False)
    s.arc(*s.at(40, 40), 30 * s.unit, width=0.25, dash="10 2 2 2")
    for x, y in ((10, 40), (70, 40), (40, 10), (40, 70)):
        s.hole(x, y, 9, centre=False)
    s.leader(40, 70, 4.5, 60, 20, f"4X {DIA}9 THRU", 9, count=4, drop=45)
    s.across((10, 40), (70, 40), -150, f"{DIA}60", 60, kind="diameter")
    return s, truth("four holes of 9 through the flange", rod(80, 20) + rod(40, 20) - 4 * rod(9, 20), (40, 80, 80))


def tube_of_stock(where, material=f"TUBE {DIA}40 X 3 WALL", bore=True):
    """A spacer cut from tube, in one view: 40 outside, 50 long. Only the material says the wall of 3. `bore`: the bore is
    drawn dashed; without it the view is the plain box of a sheet that only says where to cut."""
    def draw():
        rows = THIRD + ([("MATERIAL", material)] if where == "block" else [])
        s = titled("SPACER", rows).view(170, 250)
        box(s, 50, 40)
        if bore:
            dashed(s, ((0, 3), (50, 3)), ((0, 37), (50, 37)))
        middle(s, (-4, 20), (54, 20))
        s.across((0, 0), (50, 0), -34, "50", 50)
        s.across((0, 0), (0, 40), 60, f"{DIA}40", 40, kind="diameter")
        if where == "note":
            s.text(170, 400, "MAKE FROM TUBE 40 OD X 3 WALL")
        return s, truth("cut from tube with a wall of 3: the bore of 34 is dashed, and only the material says its size", rod(40, 50) - rod(34, 50), (50, 40, 40), needs_a_mark=True)
    return draw


def one_of_two():
    """One file with one page, and its title block says SHEET 1 OF 2: the other sheet is another file."""
    s, _ = plate(f"{DIA}10 THRU", "")()
    s.text(s.width - 270, 24 + 17 * 4 + 6, "SHEET 1 OF 2", 9)
    return s, truth("the sheet says that it is 1 of 2: what the other one adds, nobody knows", 100 * 60 * 12 - rod(10, 12), (100, 12, 60), needs_a_mark=True)


def gauge():
    """An angle of sheet metal, 80 x 40 x 20, drawn 1.9 thick: its thickness stands as 14 GA at both legs."""
    t = 1.9
    s = titled("ANGLE, SHEET METAL").view(150, 230)
    s.edge([(0, 0), (80, 0), (80, t), (t, t), (t, 40), (0, 40)], close=True)
    s.across((0, 0), (80, 0), -34, "80", 80)
    s.across((0, 0), (0, 40), 40, "40", 40)
    s.across((80, 0), (80, t), -34, "14 GA", t, narrow=True)
    s.view(560, 230)
    box(s, 20, 40)
    s.edge([(0, t), (20, t)])
    s.across((0, 0), (20, 0), -34, "20", 20)
    return s, truth("14 GA is a gauge, not 14 mm: the sheet is drawn 1.9 thick", 20 * (80 * t + (40 - t) * t), (80, 20, 40), needs_a_mark=True)


CASES = {
    "tapped-bush-nominal": tapped_bush(12),
    "tapped-bush-drill": tapped_bush(10.5),
    "flange-blind": flange_blind(False),
    "flange-blind-hidden": flange_blind(True),
    "two-sheets": two_sheets(False),
    "two-sheets-said": two_sheets(True),
    "two-sheets-hidden": two_sheets(False, True),
    "two-sheets-hidden-said": two_sheets(True, True),
    "bent-on-the-middle": bent_on_the_middle,
    "bent-with-a-hole": bent_with_a_hole(),
    "bent-thin-line": bent_with_a_hole(""),
    "flange-through": flange_through,
    "tube-of-stock": tube_of_stock("block"),
    "tube-of-stock-note": tube_of_stock("note"),
    "tube-dashed-only": tube_of_stock("nowhere"),
    "tube-no-bore": tube_of_stock("block", "TUBE 40 OD X 3 WALL", bore=False),
    "tube-no-bore-erw": tube_of_stock("block", "ERW TUBE 40 X 3", bore=False),
    "tube-no-bore-sign": tube_of_stock("block", bore=False),
    "fold-line": bent_with_a_hole(words="FOLD LINE"),
    "fold-up": bent_with_a_hole(words="FOLD UP 90"),
    "roll-rad": bent_with_a_hole(words="ROLL TO 150 RAD"),
    "one-of-two": one_of_two,
    "gauge": gauge,
}
