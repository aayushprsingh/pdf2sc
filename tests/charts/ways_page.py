"""What stands around the sizes on a sheet, and the look of its lines (#301): colours, fills, hatch, extra views, title blocks, lists. All names, numbers
and shapes are made up. Original code, no packages.
"""

import math

from hand import CHAIN, DASH, THIN
from mark import dims, grid, know, letters, middle, note, words
from ink import MM
from single import drawer

BLACK, WHITE = (0.0, 0.0, 0.0), (1.0, 1.0, 1.0)
COLOURS = {"blue": (0.05, 0.2, 0.85), "red": (0.85, 0.1, 0.1), "green": (0.0, 0.55, 0.2), "grey": (0.4, 0.4, 0.4), "pale": (0.8, 0.8, 0.8), "black": BLACK, "white": WHITE}


def filled(b, *points, colour):
    b.s.ink(COLOURS[colour])
    b.s.path([b.on(p) for p in points], 0, close=True, fill=True)
    b.s.ink(BLACK)


@drawer("coloured")
def coloured(b, wide, high, colour="blue", fill="", width=THIN, say=""):
    """The part in black and its sizes in a colour, or the part as a filled face with the size over it."""
    b.place(-wide / 2 * b.k, -high / 2 * b.k + 6)
    corners = (0, 0), (wide, 0), (wide, high), (0, high)
    if fill:
        filled(b, *corners, colour=fill)
        b.s.ink(WHITE)
        for x in (7, wide - 7):
            b.ring(x, high * 0.72, 5, centre=False)
        b.s.ink(COLOURS[colour])
        dims(b, (0, high * 0.35), (wide, high * 0.35), 0.001, say, extend=(False, False), width=width)
    else:
        b.block(0, 0, wide, high)
        said = say.split(" // ")
        b.s.ink(COLOURS[colour])
        dims(b, (0, 0), (wide, 0), -26, said[0], 0, width=width)
        if len(said) > 1:
            dims(b, (wide, 0), (wide, high), -26, said[1], 1, turn=0, width=width)
    b.s.ink(BLACK)


@drawer("cut_ring")
def cut_ring(b, d, long, say="", patch=True):
    """A cut ring with hatch, and the number on a white patch inside of it."""
    b.place(-long / 2 * b.k, 0)
    wall = 9
    for side in (-1, 1):
        y1, y2 = side * d / 2, side * (d / 2 + wall)
        b.block(0, min(y1, y2), long, max(y1, y2))
        b.hatch((0, min(y1, y2)), (long, min(y1, y2)), (long, max(y1, y2)), (0, max(y1, y2)))
    b.axis((-3, 0), (long + 3, 0))
    y = d / 2 + wall / 2
    (x1, v), (x2, _) = b.on((0, y)), b.on((long, y))
    m, half = (x1 + x2) / 2, b.s.long(say) / 2 + 4
    if patch:
        b.s.ink(WHITE)
        b.s.path([(m - half, v - 7), (m + half, v - 7), (m + half, v + 7), (m - half, v + 7)], 0, close=True, fill=True)
        b.s.ink(BLACK)
    b.s.line(x1, v, m - half, v, THIN)
    b.s.line(m + half, v, x2, v, THIN)
    b.end(x1, v, 180)
    b.end(x2, v, 0)
    know(b, 0, say, b.write(m, v, say), points=((0, y), (long, y)), tips=[(x1, v), (x2, v)])


@drawer("neighbour")
def neighbour(b, say="", wide=24):
    """A part with its size, and the part beside it in thin lines with two short dashes."""
    b.place(-30, 0)
    b.block(0, 0, wide, 9)
    dims(b, (0, 0), (wide, 0), -26, say)
    b.shape((-6, 9), (wide + 6, 9), (wide + 6, 17), (-6, 17), width=THIN, dash="14 2 2 2 2 2")
    b.ring(wide - 4, 4.5, 11, centre=False, width=THIN, dash=DASH)


# Traps
@drawer("pictorial")
def pictorial(b, say="", fill=False):
    """A view with its size, and in the corner a small pictorial view without any."""
    b.place(-88, -14)
    b.block(0, 0, 28, 12)
    dims(b, (0, 0), (28, 0), -24, say)
    b.place(66, 22)
    c, i = math.cos(math.radians(30)), 0.5
    on = lambda x, y, z: ((x - y) * c, (x + y) * i + z)
    faces = (((0, 0, 0), (14, 0, 0), (14, 0, 6), (0, 0, 6)), ((0, 0, 0), (0, 8, 0), (0, 8, 6), (0, 0, 6)), ((0, 0, 6), (14, 0, 6), (14, 8, 6), (0, 8, 6)))
    for face, shade in zip(faces, (0.75, 0.55, 0.9)):
        if fill:
            b.s.ink((shade, shade, shade))
            b.s.path([b.on(on(*p)) for p in face], 0, close=True, fill=True)
            b.s.ink(BLACK)
        else:
            b.shape(*(on(*p) for p in face), width=0.9)


@drawer("title")
def title(b, wide=0, say=""):
    """A bar with its length, if it has one, over a title block: rows after `//`, cells after `;`."""
    rows = say.split(" // ")
    if wide:
        b.place(-wide / 2 * b.k, 34)
        b.block(0, 0, wide, 26 / b.k)
        dims(b, (0, 0), (wide, 0), -22, rows.pop(0))
    cells = [r.split(" ; ") for r in rows]
    n = max(map(len, cells))
    x1, y1, x2, _ = b.frame
    size = 190 / n
    grid(b, (x1 + x2) / 2 - 95, y1 + 10 + 13 * len(cells), [size] * n, [c + [""] * (n - len(c)) for c in cells], size=6.5, kind="title block")


@drawer("signs")
def signs(b, wide, say=""):
    """The sign of the projection, with its circles and centre lines, and a round logo in a title block, under a part."""
    b.place(-wide / 2 * b.k, 28)
    b.block(0, 0, wide, 12)
    dims(b, (0, 0), (wide, 0), -24, say)
    s, (x, y) = b.s, middle(b)
    y -= 50
    s.path([(x - 90, y - 18), (x + 90, y - 18), (x + 90, y + 18), (x - 90, y + 18)], 0.7, close=True)
    s.path([(x - 80, y - 11), (x - 50, y - 6), (x - 50, y + 6), (x - 80, y + 11)], 0.7, close=True)
    for r in (6, 11):
        s.ring(x - 28, y, r, 0.7)
    s.line(x - 86, y, x - 10, y, 0.35, CHAIN)
    s.line(x - 28, y - 15, x - 28, y + 15, 0.35, CHAIN)
    s.ring(x + 50, y, 14, 1.4)
    b.other(x + 50, y, "HX", "logo")


@drawer("page_of_a_book")
def page_of_a_book(b, say="", lines="THE SIZE IS SHOWN IN THE FIGURE. ; IT HOLDS FOR ALL 12 KINDS OF PARTS ; THAT ARE NAMED IN TABLE 3-1 ABOVE."):
    """Rows of text, and a small figure with its number under it."""
    b.place(-12 * b.k, -6)
    b.block(0, 0, 24, 7)
    dims(b, (0, 0), (24, 0), -20, say)
    for i, row in enumerate(lines.split(" ; ")):
        words(b, 0, 64 - 11 * i, row, "text", size=7)
    words(b, 0, -52, "FIGURE 3-2. A PLAIN BAR", "caption", size=8)
    words(b, 0, -66, "3.2.1 ALL PARTS SHALL BE CLEAN.", "text", size=7)


@drawer("assembly")
def assembly(b, wide, say=""):
    """Three parts with their numbers in circles, and one length over all."""
    b.place(-wide / 2 * b.k, -14)
    third = wide / 3
    for i in range(3):
        b.block(i * third, (0, 3, 1)[i], (i + 1) * third, (14, 11, 13)[i])
        x, y = b.on(((i + 0.5) * third, 9))
        b.s.line(x, y, x + 10, y + 44, THIN)
        b.end(x, y, 0, "dot")
        b.s.ring(x + 12, y + 53, 9, 0.7)
        b.other(x + 12, y + 53, str(i + 1), "item number")
    dims(b, (0, 0), (wide, 0), -26, say)


@drawer("words_at")
def words_at(b, say="", rows=False):
    """Leaders with words only; `rows`: one leader with a sentence in several rows."""
    b.k = MM
    b.place(-40, -30)
    b.block(-14, -8, 14, 8)
    some = say.split(" // ")
    if rows:
        x, y = b.on((8, 8))
        b.leader((x, y), (x + 14, y + 66), [[(r, None)] for r in some], shoulder=4)
        return
    for i, text in enumerate(some):
        x, y = b.on(((-9, 2, 11)[i], (4, 8, 0)[i]))
        up = (96 - y + b.on((0, 0))[1], 60, 34)[i]
        b.leader((x, y), (x + 20, y + up), [[(text, None)]], shoulder=4)


@drawer("listed")
def listed(b, wide=0, say="", at="middle"):
    """Rows of text under a part, as notes or a list; a table when the cells stand between `;`. The size of the part comes first."""
    rows = say.split(" // ")
    if wide:
        b.place(-wide / 2 * b.k, 36)
        b.block(0, 0, wide, 9)
        dims(b, (0, 0), (wide, 0), -22, rows.pop(0))
    if " ; " in rows[0]:
        cells = [r.split(" ; ") for r in rows]
        n = len(cells[0])
        x1, _, x2, _ = b.frame
        top = middle(b)[1] + (4 if wide else 50)
        grid(b, (x1 + x2) / 2 - 95, top, [190 / n] * n, cells, size=7)
        return
    for i, row in enumerate(rows):
        words(b, -98 if at == "left" else 0, (-50 if wide else 40) - 14 * i, row, size=8, at=at)


@drawer("sheets_on_a_page")
def sheets_on_a_page(b, *wides, say="", names=False):
    """Four small sheets on one page, each with its own frame and its own part; `names`: four parts on one sheet, each with its name."""
    said = say.split(" // ")
    x, y = middle(b)
    for i, (w, text) in enumerate(zip(wides, said)):
        u, v = x - 106 + 107 * (i % 2), y - 4 - 75 * (i // 2)
        if names:
            with letters(b, 6):
                b.other(u + 52, v + 6, f"PART {i + 1}  SCALE 1:1", "caption")
        else:
            b.s.path([(u, v), (u + 104, v), (u + 104, v + 72), (u, v + 72)], 1.0, close=True)
        with letters(b, 8):
            b.x, b.y = u + 52 - w / 2 * b.k, v + 38
            b.block(0, 0, w, 8)
            dims(b, (0, 0), (w, 0), -20, text, i)


@drawer("ruler")
def ruler(b, say="", step=10):
    """A bar with numbers in even steps under a plate without a size."""
    b.place(-15 * b.k, 10)
    b.block(0, 0, 30, 14)
    x, y = b.on((0, 0))
    y -= 40
    marks = say.split(" // ")
    for i, text in enumerate(marks):
        u = x + i * step * b.k
        b.s.line(u, y, u, y + 6, THIN)
        b.other(u, y + 14, text, "bar scale")
    b.s.line(x, y, x + (len(marks) - 1) * step * b.k, y, THIN)


@drawer("keep_free")
def keep_free(b, wide, say="", words_at_="face"):
    """A hatched square inside the outline that means `keep clear`, or a window with a word in it."""
    size, text = say.split(" // ")
    b.place(-wide / 2 * b.k - 10, -4)
    b.block(0, 0, wide, 20)
    dims(b, (0, 0), (wide, 0), -26, size)
    inner = (wide / 2 - 7, 5), (wide / 2 + 7, 5), (wide / 2 + 7, 15), (wide / 2 - 7, 15)
    if words_at_ == "inside":
        b.shape(*inner)
        x, y = b.on((wide / 2, 10))
        b.other(x, y, text, "word at a place")
        return
    b.shape(*inner, width=THIN)
    b.hatch(*inner)
    x, y = b.on((wide / 2 + 4, 13))
    b.leader((x, y), (x + 14, y + 38), [[(text, None)]], shoulder=4)


@drawer("cutting")
def cutting(b, d, say="", form="bent"):
    """A round flange with a cutting line that bends in its middle, or that has steps, with a letter at each end."""
    b.place(-6, -4)
    b.ring(0, 0, d)
    b.ring(0, 0, d * 0.35, centre=False)
    long = d / 2 + 5
    ends = [(-long, 0), (long * math.cos(math.radians(60)), long * math.sin(math.radians(60)))] if form == "bent" else [(-long, 4), (long, -4)]
    points = [ends[0], (0, 0), ends[1]] if form == "bent" else [ends[0], (0, 4), (0, -4), ends[1]]
    b.shape(*points, close=False, width=1.0, dash="14 2 2 2 2 2")
    text, *size = say.split(" // ")
    for i, p in enumerate(ends):
        x, y = b.on(p)
        way = 90 if i == 0 or form != "bent" else 150
        t = math.radians(way)
        b.s.line(x, y, x + 14 * math.cos(t), y + 14 * math.sin(t), 1.0)
        b.end(x + 20 * math.cos(t), y + 20 * math.sin(t), way)
        b.other(x + (-10 if i == 0 else 10), y + 6, text, "section letter")
    if len(size) > 1:
        words(b, -58, 62, size[1])
    if size:
        x, y = b.on((d / 2 * math.cos(math.radians(-40)), d / 2 * math.sin(math.radians(-40))))
        note(b, (x, y), (x + 22, y - 20), size[0], b.circle(0, 0, d), shoulder=5)
