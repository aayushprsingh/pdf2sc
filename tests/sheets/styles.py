"""The styles of the made-up sheets as data (#266). A style is what it changes of BASE: a pair of numbers is a range and a list is a
choice, and the seed takes one of each. So two sheets of one style differ as much as two programs do. What is usual was looked up on the
published sheets in tests/public and is written down in docs/decisions/266-made-up-sheets.md. Original code, no packages.
"""

import math
import random


class Luck:
    """Chance that is the same for the same words, on each computer: only `random()` is promised to stay as it is."""

    def __init__(self, words):
        self.chance = random.Random(words)

    def between(self, low, high):
        return round(low + (high - low) * self.chance.random(), 3)

    def pick(self, some):
        return some[int(self.chance.random() * len(some))]

    def take(self, said):
        if isinstance(said, tuple) and len(said) == 2 and not isinstance(said[0], str):
            return self.between(*said)
        return self.pick(said) if isinstance(said, list) else said


BASE = {
    # Lines, in points of 1/72 inch
    "thick": (1.0, 1.9), "thin_share": (0.35, 0.5), "dash": ["4 2", "5 2.5", "6 3"], "chain": ["10 2 2 2", "12 3 3 3", "8 2 1 2"],
    # Arrows: their form, how long they are, and half of their angle
    "arrows": ["fill", "fill", "fill", "open", "slash"], "arrow": (6.5, 10), "spread": (0.14, 0.24),
    # Letters and numbers
    "size": (8.5, 12), "signs": ["text", "drawn"], "words": ["above", "gap"], "upright": [True, True, False], "lead": [".", ".", "0."],
    "through": ["THRU", "THRU", "THRU ALL"],
    # Dimensions: the gap at the outline, how far lines go over, the first line, the next ones; leaders
    "gap": (0.8, 4), "over": (3, 7), "first": (25, 36), "step": (20, 27), "lift": (22, 34), "shoulder": (8, 18), "from_middle": [True, False],
    # The sheet
    "papers": ["usual"], "space": (16, 44), "zones": [False, False, True], "title": ["rows", "cells", "strip"], "border": (0.7, 1.6), "digits": [2, 3],
    "ink": (0, 0, 0), "ink_hidden": (0, 0, 0), "ink_centre": (0, 0, 0), "ink_sizes": (0, 0, 0),
    # What it says of itself
    "angle": "third", "names_angle": True, "angle_symbol": [True, False], "names_unit": True, "tolerance": [True, True, False],
    # What else is on it, by its name in ASIDES (asides.py); how often each
    "asides": (),
    # Its letters. "font": of our own (letters.py), inside of the PDF; "lines": strokes, "filled": shapes, and no text. `hand`: whose hand it is,
    # none is a plotter; `pen`: how wide its line is, in sizes. `named`: does the PDF say which letter each shape of the font is, and
    # `own_table`: does the font itself? `block_letters`: another kind in the title block.
    "letters": "helvetica", "hand": None, "pen": (0.07, 0.11), "named": True, "own_table": True, "block_letters": None,
}

STYLES = {
    "tidy": {"about": "nothing but the views, their sizes, a frame and a title block that names all"},
    "marks": {"about": "a logo, a stamp and small symbols beside the views",
              "asides": [("logo", "stamp", "small symbol"), ("logo", "small symbol", "small symbol"), ("stamp", "small symbol", "small symbol")]},
    "pictures": {"about": "a picture of the part in lines, a shaded one, or both, beside the views",
                 "asides": [("line picture",), ("shaded picture",), ("line picture", "shaded picture")]},
    "no-unit": {"about": "no word names the unit; the numbers are written as in mm or as in inches", "names_unit": False},
    "angle": {"about": "first or third angle, and only a symbol says which, or nothing does", "angle": ["first", "first", "third"], "names_angle": False},
    "colour": {"about": "coloured sizes, and short notes that are not level", "asides": ("aslant note", "aslant note"),
               "ink_sizes": [(0, 0, 0.8), (0.8, 0, 0), (0, 0.45, 0.1), (0.6, 0, 0.6)], "ink_centre": [(0, 0, 0), (0.8, 0, 0), (0.4, 0.4, 0.4)],
               "ink_hidden": [(0, 0, 0), (0, 0, 0), (0.4, 0.4, 0.4)]},
    "hand": {"about": "a font that looks like lettering by hand", "letters": "font", "hand": (0, 1)},
    "no-table": {"about": "a font whose letters the PDF does not name: a person reads them, a copy of the text is nonsense", "letters": "font", "named": False,
                 "hand": [None, None, 0.5], "own_table": [True, False]},
    "lines": {"about": "letters as strokes or as filled shapes, plain or by hand, and no text; sometimes the title block is text",
              "letters": ["lines", "lines", "filled"], "hand": [None, None, 0.25, 0.75], "block_letters": [None, None, "helvetica"]},
}


def looks(style, luck):
    """What a sheet of this style looks like, with the luck of its seed."""
    said = {**BASE, **STYLES[style]}
    # A colour, a triple, is no range; and all is taken in one order, so that a new entry at the end changes nothing before it.
    look = {name: luck.take(said[name]) for name in said if name != "about"}
    look["thin"] = max(0.35, look["thick"] * look["thin_share"])
    # The rules of drawing ask for room for the number between two lines.
    look["step"] = max(look["step"], 1.9 * look["size"])
    look["spread"] = min(look["spread"], math.pi / 4)
    return look
