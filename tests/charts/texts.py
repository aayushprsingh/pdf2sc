"""The text chart (#266): what stands on drawings, as rows of words without a part, in one kind of letters, one height and one direction. Each row
knows what it means: a size with its value, a thread, or no size. The rows stand in cases/a-text.txt, and all values are made up. Original code, no packages.
"""

import math

from ink import Ink
from paper import around
from table import FOLDER, lines_of, parts_of
from title import MARGIN

PAPERS = ((1191, 842), (1684, 1191), (2384, 1684))  # A3, A2, A1
TURNS = {"level": 0, "slanted": 30, "upright": 90}
HEIGHTS = (2.0, 2.5, 3.5)


def rows():
    """{kind: [(words, what they mean)]} from the table: a kind is a block of the sheet. A row that means "letters" is there for its letters only."""
    out = {}
    for case in lines_of(FOLDER / "a-text.txt"):
        kind, _, words = case.how[1].partition(": ")
        answer = case.answers[0]
        out.setdefault(kind, []).append((parts_of(words), None if answer["kind"] == "letters" else answer))
    return out


ROWS = rows()
SMALL = 6  # the numbers in circles and the heads, in points: smaller than each text that is read


def chart_name(font, form, high, turn):
    return f"{font}, {form}, {high:g} mm, {turn}".replace(" ", "-").replace(",", "")


class Block:
    """The rows of one kind, one after the other across their direction, so that each stands by itself."""

    def __init__(self, s, name, first, turn):
        self.name, self.first, self.turn, self.rows = name, first, turn, ROWS[name]
        high = s.size
        apart = 1.75 if name == "general notes" else 3.6
        steps = []
        for parts, _ in self.rows:  # what is written in two rows, or has a frame, needs more room
            steps.append((apart + (0 if isinstance(parts, str) else 0.8)) * high)
        a = math.radians(turn)
        self.starts, at = [], 0.0
        for step in steps:
            at += step
            self.starts.append((at / math.sin(a), 0.0) if turn == 90 else (0.0, -at / math.cos(a)))
        self.before = 4.6 * high + 2 * SMALL  # from the number in its circle to the words
        boxes = []
        for (x, y), (parts, _) in zip(self.starts, self.rows):
            long = s.long(parts)
            for u, v in ((-self.before - SMALL, -0.5 * high), (long, -0.5 * high), (-self.before - SMALL, 1.2 * high), (long, 1.2 * high)):
                boxes.append((x + u * math.cos(a) - v * math.sin(a), y + u * math.sin(a) + v * math.cos(a)) * 2)
        self.box = around(*boxes)
        self.wide = max(self.box[2] - self.box[0], s.wide(name.upper(), SMALL)) + 5 * high
        self.high = self.box[3] - self.box[1] + 5.5 * high + 2 * SMALL

    def draw(self, s, x, top):
        """With its upper left corner at (x, top)."""
        s.put(x, top - SMALL, self.name.upper(), SMALL + 1)
        a = math.radians(self.turn)
        dx, dy = x - self.box[0], top - 2 * SMALL - 3.5 * s.size - self.box[3]
        for i, ((u, v), (parts, means)) in enumerate(zip(self.starts, self.rows)):
            u, v = u + dx, v + dy
            box = s.write(u, v, parts, turn=self.turn)
            number = str(self.first + i)
            if self.name != "general notes" or not i:
                mx, my = u - self.before * math.cos(a) - 0.35 * s.size * math.sin(a), v - self.before * math.sin(a) + 0.35 * s.size * math.cos(a)
                s.ring(mx, my, SMALL + 0.5, 0.35)
                s.put(mx - s.wide(number, SMALL) / 2, my - 0.36 * SMALL, number, SMALL)
            s.labels["texts"].append({"number": self.first + i, "family": self.name, "parts": parts, "means": means or {"kind": "letters"}, "box": s.box_down(box), "turn": self.turn})


def bar(s):
    """One small bar with its length, beside the title block. A page of numbers without one dimension line is no drawing, and a reader is right
    to take no size from it: then the chart would say nothing about its letters."""
    x, y, long = MARGIN + 60, MARGIN + 25, 108
    s.path([(x, y), (x + long, y), (x + long, y + 11), (x, y + 11)], 1.4, close=True)
    low, half = y - 13, s.long("1.50") / 2 + 4
    for u, way in ((x, 180), (x + long, 0)):
        s.line(u, y - 2, u, low - 5, 0.5)
        s.line(u, low, x + long / 2 + (half if way == 0 else -half), low, 0.5)
        s.tip(u, low, way)
    box = s.write(x + long / 2 - half + 4, low - 0.36 * s.size, "1.50")
    s.is_other("a dimension", box, "1.50")


def chart(font, form="text", high=2.5, turn="level"):
    """The sheet with all rows, on the smallest paper that has room."""
    for width, height in PAPERS:
        s = Ink(width, height, font, form, high)
        s.labels["texts"] = []
        blocks, first = [], 1
        for name in ROWS:
            blocks.append(Block(s, name, first, TURNS[turn]))
            first += len(ROWS[name])
        left, low = MARGIN + 14, s.titled("LETTERS AND SIGNS", "A", "INCHES") + 10
        # From the highest block to the lowest, each as far up as there is room below those that are there.
        places = []
        for block in sorted(blocks, key=lambda b: -b.high):
            spots = []
            for x in (left, *(x + b.wide for b, x, _ in places)):
                over = [top - b.high for b, u, top in places if u < x + block.wide - 0.01 and x < u + b.wide - 0.01]
                if x + block.wide <= width - MARGIN - 6:
                    spots.append((-min(over, default=height - MARGIN - 12), x))
            if not spots or -min(spots)[0] - block.high < low:
                break
            places.append((block, min(spots)[1], -min(spots)[0]))
        if len(places) < len(blocks):
            continue
        bar(s)
        for block, x, top in places:
            block.draw(s, x, top)
        s.labels["texts"].sort(key=lambda t: t["number"])
        s.labels = {"format": "pdf2sc chart, 1", "made": {"chart": "text", "font": font, "form": form, "high_mm": high, "turn": turn},
                    "page": {"width": width, "height": height, "unit": "point", "from": "top left"}, "unit": "inch", "scale": "1:1", **s.labels}
        return s
    raise ValueError(f"{font}, {high} mm, {turn}: no paper has room for it")
