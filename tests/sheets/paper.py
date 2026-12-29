"""A sheet that knows the place of all that is drawn on it (#266): the pen of tests/drawings with colours, with widths of lines and
arrows that a style chooses, and with a list of labels. Places are points of the page from its lower left corner; in the
labels they are counted from the top left corner, y down, as in tests/drawings/truth.json. Original code, no packages.
"""

import importlib.util
import math
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("pen", HERE.parent / "drawings/pen.py")
pen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pen)

DIA, DEEP, CBORE, PM, DEG = "\u00d8", "\u21a7", "\u2334", "\u00b1", "\u00b0"
# Helvetica's letters from the space to the tilde, in thousandths of their size: Adobe's public metrics of the 14 fonts that each PDF
# program has. pen.py knows the capitals only.
LETTERS = dict(zip(map(chr, range(32, 127)), (
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, *[556] * 10, 278, 278, 584, 584, 584, 556, 1015,
    667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611,
    278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278,
    556, 500, 722, 500, 500, 500, 334, 260, 334, 584)))
LETTERS |= {DIA: 778, PM: 584, DEG: 400}
CAP = 0.72  # how high a capital or a digit is, in sizes
BLACK = (0, 0, 0)


def around(*boxes):
    return (min(b[0] for b in boxes), min(b[1] for b in boxes), max(b[2] for b in boxes), max(b[3] for b in boxes))


def apart(a, b, room=0.0):
    return a[2] + room <= b[0] or b[2] + room <= a[0] or a[3] + room <= b[1] or b[3] + room <= a[1]


class Paper(pen.Sheet):
    def __init__(self, width, height, look):
        super().__init__(width, height, unit=1.0, signs=look["signs"], size=look["size"], digits=look["digits"])
        self.look, self.colour = look, BLACK
        self.reach = None  # the box around what was drawn since `measure`
        self.labels = {"views": [], "sizes": [], "others": []}

    def measure(self):
        self.reach = None
        return self

    def reaches(self, *points):
        for x, y in points:
            self.reach = around(self.reach or (x, y, x, y), (x, y, x, y))

    def ink(self, colour):
        """What is drawn from now on has this colour."""
        if colour != self.colour:
            self.colour = colour
            red, green, blue = (f"{n:.2f}" for n in colour)
            self.out.append(f"{red} {green} {blue} RG {red} {green} {blue} rg")

    def box_down(self, box):
        """A box as the labels have it: the top left corner first."""
        x1, y1, x2, y2 = box
        return [*self.shown(x1, y2), *self.shown(x2, y1)]

    # Lines
    def line(self, x1, y1, x2, y2, width=0.35, dash=""):
        super().line(x1, y1, x2, y2, round(width, 2), dash)
        self.reaches((x1, y1), (x2, y2))

    def path(self, points, width, close=False, fill=False, dash=""):
        way = " ".join(f"{x:.3f} {y:.3f} {'l' if i else 'm'}" for i, (x, y) in enumerate(points)) + (" h" if close else "")
        self.out.append(f"{way} f" if fill else f"{width:.2f} w [{dash}] 0 d {way} S")
        self.reaches(*points)

    def ring(self, x, y, r, width, dash=""):
        super().arc(x, y, r, width=round(width, 2), dash=dash)
        self.reaches((x - r, y - r), (x + r, y + r))

    def tip(self, x, y, angle):
        """An arrow whose tip is at (x, y) and points along `angle`."""
        a, long, form = math.radians(angle), self.look["arrow"], self.look["arrows"]
        if form == "slash":
            b, half = a + math.radians(45), long / 2
            self.path([(x - half * math.cos(b), y - half * math.sin(b)), (x + half * math.cos(b), y + half * math.sin(b))], 1.0)
            return
        ends = [(x - long * math.cos(a + s), y - long * math.sin(a + s)) for s in (self.look["spread"], -self.look["spread"])]
        if form == "open":
            self.path([ends[0], (x, y), ends[1]], self.look["thin"])
        else:
            self.path([(x, y), *ends], 0, close=True, fill=True)

    # Letters
    def wide(self, words, size=None):
        drawn = lambda c: c in pen.DRAWN and (self.signs != "text" or c in (DEEP, CBORE))
        return sum(pen.DRAWN[c] if drawn(c) else LETTERS[c] / 1000 for c in words) * (size or self.size)

    def put(self, x, y, words, size=None, turn=0):
        """Words from (x, y) on; gives the box around them, on the page."""
        size = size or self.size
        self.text(x, y, words, round(size, 2), turn)
        co, si, long = math.cos(math.radians(turn)), math.sin(math.radians(turn)), self.wide(words, size)
        low, high = -0.13 * size, 0.8 * size  # signs reach a little under the line and above the capitals
        corners = [(x + u * co - v * si, y + u * si + v * co) for u in (0, long) for v in (low, high)]
        self.reaches(*corners)
        xs, ys = zip(*corners)
        return min(xs), min(ys), max(xs), max(ys)

    # Labels
    def is_size(self, words, value, kind, box, measures, line=None, count=1, turn=0):
        """`measures`: the points or the round of the view that this size belongs to; `line`: the ends of its dimension line."""
        self.labels["sizes"].append({
            "text": words, "value": value, "kind": kind, "count": count, "view": len(self.labels["views"]) - 1, "box": self.box_down(box),
            "turn": turn, "line": line and [self.shown(*p) for p in line], "measures": measures})

    def is_other(self, kind, box, words=None):
        """All that is no view and no size."""
        self.labels["others"].append({"kind": kind, "box": self.box_down(box), **({"text": words} if words else {})})
