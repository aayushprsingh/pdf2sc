"""A small scanned sheet with one dimension text (#309, #310, #311): the text in a font or in single strokes, its dimension line with arrows, level,
upright or slanted, at the height that it has on real sheets, scanned with 300 dots per inch. Original code, no packages.
"""

import functools
import math

import cases
import faces
import fonts
import paint
import signs
import text_rows

DPI = 300
HEIGHTS = (1.8, 2.5, 3.2, 3.5, 5.0)  # mm, a capital
WAYS = ("level", "upright", "slanted")
LINES = ("below", "gap", "touching")
# The fonts of signs (signs, signs-2, signs-3) have no letters of a drawing; each other one is a face of its own.
FACES = (*faces.CAD, *(name for name in fonts.FONTS if not name.startswith("signs")), *fonts.MORE)
NAMES = {**cases.NAMES, "+": "plus", "'": "prime", '"': "double-prime", "×": "times"}
SMALL = 0.62  # height of the digits in a stacked fraction and of two limits, in heights of a capital
SPACE = 0.5
LINE = 0.045  # half the width of a thin line
# The reader learns from the whole sheet how high its letters are; a sheet with ".5" alone has "no letters". So another text without a digit
# stands below, in the same letters and with the same damage. It is not judged: `apart` says on which side of the line between them a point is.
BESIDE = "SECTION"


@functools.cache
def letter(face, c):
    """(contours, how far the next letter stands) of one letter, a capital is 1 high. A sign that a font lacks is drawn by our strokes."""
    if face not in faces.CAD and c in fonts_has(face):
        return faces.set_in(face, c), fonts.font(face).wide(c) / fonts.font(face).cap
    if c in "()/":
        shapes = cases.line_of(c, 0)
    elif c in "[]":
        x = 0.0 if c == "[" else 0.25
        shapes = [(signs.WIDE, [(0.25 - x, 1.1), (x, 1.1), (x, -0.1), (0.25 - x, -0.1)])]
    else:
        shapes = signs.strokes(NAMES.get(c, c.upper()), 0)
    lean, wide, _ = faces.CAD.get(face, (0.0, 1.0, 0.0))
    left = min(x for _, points in shapes for x, _ in points)
    shapes = [(nib, [((x - left) * wide + y * lean, y) for x, y in points]) for nib, points in shapes]
    pen = faces.pen(face)
    right = max(x - y * lean for _, points in shapes for x, y in points)
    contours = [[(x + pen + 0.07, y) for x, y in k] for k in faces.widened(shapes, pen)]
    return contours, right + 2 * pen + 0.17


@functools.cache
def fonts_has(face):
    f = fonts.font(face)
    every = {c for row in text_rows.every() for c in row["text"]} | set(BESIDE)
    return frozenset(c for c in every if f.has(c) and (c == " " or f.outline(c)))


def moved(contours, dx, dy, k=1.0):
    return [[(x * k + dx, y * k + dy) for x, y in c] for c in contours]


def in_row(face, words):
    """(contours, width) of words side by side."""
    out, at = [], 0.0
    for c in words:
        if c == " ":
            at += SPACE
            continue
        contours, wide = letter(face, c)
        out += moved(contours, at, 0)
        at += wide
    return out, at


def bar(x1, y1, x2, y2, half=LINE):
    return faces.piece((x1, y1), (x2, y2), half)


def row_with_fractions(face, words):
    out, at = [], 0.0
    for piece in text_rows.cut(words):
        if isinstance(piece, str):
            contours, wide = in_row(face, piece)
            out += moved(contours, at, 0)
            at += wide
            continue
        rows = [in_row(face, digits) for digits in piece]
        wide = max(w for _, w in rows) * SMALL
        at += 0.12
        for (contours, w), y in zip(rows, (0.62, -0.24)):
            out += moved(contours, at + (wide - w * SMALL) / 2, y, SMALL)
        out.append(bar(at - 0.02, 0.5, at + wide + 0.02, 0.5, faces.pen(face) * 0.8))
        at += wide + 0.15
    return out, at


def text_shapes(face, text):
    """(contours, left, foot, right, head) of the whole text; its first row stands on 0."""
    out, lines, wide = [], 0, 0.0
    for where, words in text_rows.rows_of(text):
        contours, w = row_with_fractions(face, words)
        if where == "below":
            lines += 1
            contours = moved(contours, 0, -1.65 * lines)
        elif where:
            contours, w = moved(contours, wide + 0.2, 0.74 if where == "over" else -0.36, SMALL), 0.0
        else:
            wide = w
        out += contours
    xs, ys = zip(*(p for c in out for p in c))
    box = min(xs), min(ys), max(xs), max(ys)
    if text_rows.boxed(text)[1]:
        x0, y0, x1, y1 = box[0] - 0.45, -0.4, box[2] + 0.45, 1.4
        out += [bar(x0, y0, x1, y0), bar(x1, y0, x1, y1), bar(x1, y1, x0, y1), bar(x0, y1, x0, y0)]
        box = x0, y0, x1, y1
    return out, *box


def end_at(contours, y):
    """How far to the right the letters reach at this height."""
    hits = [p[0] + (y - p[1]) / (q[1] - p[1]) * (q[0] - p[0]) for c in contours for p, q in zip(c, (*c[1:], c[0])) if (p[1] <= y) != (q[1] <= y)]
    return max(hits) if hits else max(x for c in contours for x, _ in c)


def dimension(line, contours, left, foot, right):
    """The dimension line with its two arrows and the two lines that it goes to. A line that touches runs into the side of the last letter, where
    a decimal point stays to be seen."""
    a, b = left - 2.6, right + 2.6
    y = foot - 0.5 if line == "below" else 0.5
    start = end_at(contours, y) - 0.04 if line == "touching" else right + 0.45
    out = [bar(a, y, b, y)] if line == "below" else [bar(a, y, left - 0.45, y), bar(start, y, b, y)]
    out += [[(a, y), (a + 1.0, y + 0.17), (a + 1.0, y - 0.17)][::-1], [(b, y), (b - 1.0, y - 0.17), (b - 1.0, y + 0.17)][::-1]]
    return [*out, bar(a, y - 1.0, a, y + 0.5), bar(b, y - 1.0, b, y + 0.5)]


def sheet(face, text, mm, way="level", line="below", angle=30.0, dpi=DPI):
    """{w, h, grey, cap, width, apart}: the picture, how many pixels high a capital is, how wide the paper is in points, and which side is judged."""
    contours, left, foot, right, _ = text_shapes(face, text)
    drawn = dimension(line, contours, left, foot, right)
    low = min(foot, *(y for k in drawn for _, y in k))
    beside = moved(in_row(face, BESIDE)[0], left - 2.6, low - 3.0)
    layers = [contours, drawn, beside]  # painted one after the other: where a line crosses a letter both are ink
    if way == "slanted":
        c, s = math.cos(math.radians(angle)), math.sin(math.radians(angle))
        layers = [[[(x * c - y * s, x * s + y * c) for x, y in k] for k in layer] for layer in layers]
    cap, room = mm / 25.4 * dpi, 0.9
    xs, ys = zip(*(p for layer in layers for k in layer for p in k))
    x0, y1 = min(xs) - room, max(ys) + room
    paper = paint.Paper(math.ceil((max(xs) + room - x0) * cap), math.ceil((y1 - min(ys) + room) * cap))
    for layer in layers:
        paper.fill([[((x - x0) * cap, (y1 - y) * cap) for x, y in k] for k in layer])
    w, h, grey = paper.w, paper.h, paper.grey(paper=250.0, ink=20.0)
    # u, v: a place on the picture as a share of its width and height. How far it stands above the middle between the two texts: a*u + b*v + d.
    turn = math.radians(angle if way == "slanted" else 0)
    a, b = -math.sin(turn) * w / cap, -math.cos(turn) * h / cap
    d = -math.sin(turn) * x0 + math.cos(turn) * y1 - (low - 1.0)
    if way == "upright":
        a, b, d = b, -a, d + a
        w, h, grey = paint.quarter(w, h, grey)
    return {"w": w, "h": h, "grey": grey, "cap": cap, "width": w * 72 / dpi, "apart": (a, b, d)}
