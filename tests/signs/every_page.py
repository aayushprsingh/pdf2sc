"""The tiny sheets of all signs (#311): a sign alone, at the size 40, in a row of text or in the cells of a frame, as a PDF or as a picture. Built
from the sheets of the surface sign (finish_page.py). Original code, no packages.
"""

import functools

import by_shape
import cases
import faces
import finish_page as sheet
import hand
import signs
from every_cases import AROUND, PLAIN, text_of

K = sheet.K
X, Y = 180.0, 200.0
AFTER = ("prime", "double-prime", "times", "degree", "plus-over-minus")
GAP = {"point": 0.12, "prime": 0.12, "double-prime": 0.12, "degree": 0.12}  # they stand closer to their number
SAME = by_shape.CAP / sheet.EM  # the font made here is set in the size of the text beside it
ON_TOP = {"arc-length": 0.35}  # how far over the number


@functools.cache
def names():
    """The sign that a character of a text stands for."""
    out = {row["unicode"]: name for name, row in reversed(signs.rows().items()) if len(row["unicode"]) == 1 and row["unicode"] != "-"}
    return out | {".": "point", ",": "comma", "-": "minus", "Ø": "diameter", "°": "degree", "±": "plus-minus", "/": "/", "(": "(", ")": ")", ":": ":", "'": "prime", '"': "double-prime"}


def pieces(text, name):
    """A row of text in parts: ("text", words) and ("sign", name)."""
    out, words = [], ""
    for ch in text:
        ch = PLAIN.get(ch, ch)
        if ch == "@" or not ch.encode("cp1252", "ignore"):
            out += [("text", words)] if words else []
            out.append(("sign", name if ch == "@" else names()[ch]))
            words = ""
        else:
            words += ch
    return [*out, *([("text", words)] if words else [])]


def shapes_of(name, c, own=True):
    """The strokes of a sign as this case makes it."""
    shapes = signs.strokes(name, c["way"] if own else 0)
    return hand.by_hand(shapes, f"{c['name']}/{name}", c["trouble"]) if c["by"] == "hand" else shapes


class Sheet:
    """One page, filled from the left to the right."""

    def __init__(self, c):
        self.c, self.out, self.fonts, self.more = c, [], "", []

    def sign(self, name, x, y, right=False):
        """A sign whose left (or right) end stands at x; how wide it is, in points."""
        c, own = self.c, name == self.c["sign"]
        if c["by"] == "text" and text_of(name):
            words = text_of(name)
            wide = sheet.text_wide(words) * K
            self.out.append(sheet.said(escaped(words), x - wide * right, y))
            return wide
        if c["by"] in ("lines", "hand", "text"):
            shapes = shapes_of(name, c, own)
            a, b = sheet.ends(shapes)
            self.out.append(sheet.drawn(shapes, x - K * (b if right else a), y))
            return K * (b - a)
        contours = faces.set_in(c["by"], c["glyph"]) if own and c["glyph"] else faces.widened(signs.strokes(name, 0), 0.05)
        a, b = min(u for k in contours for u, _ in k), max(u for k in contours for u, _ in k)
        n = len(self.more) // 4 + 2
        self.fonts += f" /F{n} {len(self.more) + 6} 0 R"
        self.more += sheet.one_letter([[((u - a) * SAME, v * SAME) for u, v in k] for k in contours], c["called"] if own else chr(0xE001 + n), len(self.more) + 6)
        self.out.append(f"BT /F{n} {K / by_shape.CAP:.3f} Tf {x - K * (b - a) * right:.3f} {y:.3f} Td <0001> Tj ET")
        return K * (b - a)

    def row(self, text, x, y):
        """A row of text with signs in it; where it ends. A sign keeps a little room to what stands beside it."""
        for kind, what in pieces(text, self.c["sign"]):
            if kind == "text":
                lead = len(what) - len(what.lstrip(" "))
                x += lead * 0.3 * K
                if what.strip(" "):
                    self.out.append(sheet.said(escaped(what.strip(" ")), x, y))
                    x += sheet.text_wide(what.strip(" ")) * K + (len(what) - len(what.rstrip(" "))) * 0.3 * K + 0.12 * K
            else:
                x += self.sign(what, x, y) + 0.15 * K
        return x

    def frame(self, cells, x, y):
        """A tolerance frame, two capitals high; where it ends."""
        lines = []
        for cell in cells:
            end = self.row(cell, x + 0.45 * K, y + 0.5 * K) + 0.3 * K
            lines.append(f"{x:.2f} {y:.2f} {end - x:.2f} {2 * K:.2f} re S")
            x = end
        self.out.append("q 0.7 w " + " ".join(lines) + " Q")
        return x

    def text(self, text, x, y):
        """Rows and frames as usual.py writes them."""
        for i, line in enumerate(text.split("\n")):
            at, foot = x, y - 2 * K * i
            if "|" in line:
                before, *cells, after = line.split("|")
                at = self.frame(cells, self.row(before, at, foot + 0.5 * K), foot)
                self.row(after, at + 0.2 * K, foot + 0.5 * K)
            else:
                self.row(line, at, foot)

    def done(self):
        return by_shape.pdf("\n".join(self.out), self.fonts, self.more)


def escaped(words):
    return words.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")


def stands_behind(name):
    return name in AFTER or signs.rows()[name]["stands"].startswith(("after", "behind"))


def around(name, wide):
    """Brackets, a box or a line for a number so wide, in place of the strokes of the list, which have a number of their own."""
    if name == "reference-brackets":
        return [(1, signs.bow(-0.05, 0.5, 0.3, 0.75, 130, 230)), (1, signs.bow(wide + 0.05, 0.5, 0.3, 0.75, 50, -50))]
    if name == "basic-frame":
        return [(1, [(-0.3, -0.35), (wide + 0.3, -0.35), (wide + 0.3, 1.35), (-0.3, 1.35), (-0.3, -0.35)])]
    return [(1, [(-0.1, -0.22), (wide + 0.1, -0.22)])]


def pdf(c):
    page, name = Sheet(c), c["sign"]
    if c["part"] == "frame":
        page.text(c["text"], X, Y + 5 * K)
        page.out += [sheet.size_40(X, Y), sheet.drawn(around("basic-frame", sheet.text_wide("40")), X, Y, 0.03)]
        return page.done()
    if c["part"] == "usual":
        page.out.append(sheet.PLATE)
        page.text(c["text"], X, Y)
        return page.done()
    page.out.append(sheet.size_40(X, Y) if c["near"] else sheet.PLATE)
    wide = sheet.text_wide("40") * K
    if name and not c["near"]:
        page.sign(name, X, Y)
    elif name in AROUND:
        if c["by"] == "text":
            page.out[0] = page.out[0].replace("(40)", "(\\(40\\))", 1)
        else:
            shapes = around(name, wide / K)
            page.out.append(sheet.drawn(hand.by_hand(shapes, c["name"], c["trouble"]) if c["by"] == "hand" else shapes, X, Y))
    elif name in ON_TOP:
        page.sign(name, X, Y + ON_TOP[name] * K)
    elif name and stands_behind(name):
        page.sign(name, X + wide + GAP.get(name, 0.35) * K, Y)
    elif name:
        page.sign(name, X - GAP.get(name, gap(name)) * K, Y, True)
    return page.done()


def gap(name):
    """How far a sign stands before the 40. A letter or digit is a word of its own; a sign of no number keeps off a little."""
    row = signs.rows()[name]
    return 1.2 if row["family"] in ("digit", "letter") or name == "thread-text" else 0.25 if row["at_a_number"].startswith("before") else 0.6


def letter(ch, c):
    """The shape of one character of a row, for a picture."""
    way = 3 if c["way"] == 2 else c["way"]  # the third way to write a 0 has a slash, as a diameter has
    if ch in "()/":
        return cases.line_of(ch, way)
    if ch == ":":
        return [(1, [(0.05, 0.1), (0.07, 0.12)]), (1, [(0.05, 0.6), (0.07, 0.62)])]
    return signs.strokes(names().get(ch, ch), way)


def joined(parts, moved, ends):
    """[(shapes, room before them)] in one row."""
    out, at = [], 0.0
    for shapes, room in parts:
        a, b = ends(shapes)
        out += moved(shapes, at + room - a)
        at += room + b - a
    return out


def in_row(c, text):
    """[(the shape, the room before it)] of a row; for a font as contours."""
    font = c["by"] not in ("lines", "hand")
    out, room = [], 0.0
    for ch in text:
        if ch == " ":
            room += 0.45
            continue
        if ch == "@" and not c["sign"]:  # it only says which cell: a number alone
            continue
        if ch == "@":
            shape = (faces.set_in(c["by"], c["glyph"]) if c["glyph"] else faces.widened(signs.strokes(c["sign"], 0), 0.05)) if font else signs.strokes(c["sign"], c["way"])
        else:
            shape = faces.set_in("plain", PLAIN.get(ch, ch)) if font and faces.font("plain").has(PLAIN.get(ch, ch)) else faces.widened(letter(ch, c), 0.05) if font else letter(ch, c)
        out.append((shape, room))
        room = 0.24
    return out


def text_beside(c):
    """The row with the 40 and the sign, as text."""
    name = c["sign"]
    if not name:
        return "40"
    if stands_behind(name):
        return "40@" if name in GAP or name == "times" else "40 @"
    row = signs.rows()[name]
    return "@   40" if row["family"] in ("digit", "letter") or name == "thread-text" else "@40" if row["at_a_number"].startswith("before") else "@ 40"


def strokes_of(c):
    """The row of a picture as strokes, or as contours for a font."""
    name, font = c["sign"], c["by"] not in ("lines", "hand")
    if font:
        moved, ends = (lambda s, d: [[(x + d, y) for x, y in k] for k in s]), (lambda s: (min(x for k in s for x, _ in k), max(x for k in s for x, _ in k)))
    else:
        moved, ends = sheet.moved, sheet.ends
    if c["near"] and name in (*AROUND, *ON_TOP):
        number = joined(in_row({**c, "sign": ""}, "40"), moved, ends)
        over = around(name, ends(number)[1]) if name in AROUND else sheet.moved(signs.strokes(name, c["way"]), 0, 0.3)
        return [*number, *(faces.widened(over, 0.05) if font else over)]
    text = text_beside(c) if c["near"] else cell_of(c["text"]) if c["part"] == "usual" else "@"
    return joined(in_row(c, text), moved, ends)


def cell_of(text):
    """The cell of a frame that has the sign, or the row itself."""
    return next(cell for cell in text.replace("\n", "|").split("|") if "@" in cell).strip()


def picture(c):
    shapes = strokes_of(c)
    if c["by"] == "hand":
        out = hand.on_paper(hand.by_hand(shapes, c["name"], c["trouble"]), c["name"], c["trouble"])
    else:
        out = cases.printed(faces.widened(shapes, 0.05) if c["by"] == "lines" else shapes, c["name"], sheet.MM, False, False)
    if not c["near"] and c["part"] != "usual" and cases.door(c["sign"]) == "symbol":
        out["ask"] = "symbol"
    out["framed"] = "|" in c["text"] or c["sign"].startswith("circled-")
    return out
