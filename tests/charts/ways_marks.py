"""What happens to a sheet after it is drawn (#301): stamps, marks and corrections of a user, a page that is turned, cut off or dirty, letters in another
typeface than was meant. All names, numbers and shapes are made up. Original code, no packages.
"""

import math
import random

from hand import THIN
from mark import dims, know, letters, middle, rig, words, zigzag
from single import DRAWERS, drawer

PALE = (0.8, 0.8, 0.8)


@drawer("stamped")
def stamped(b, wide, say="", mark="COPY", line="Downloaded 2031-04-05"):
    """A large pale word across the drawing, and a line of the day under it."""
    b.place(-wide / 2 * b.k, 0)
    b.s.ink(PALE)
    words(b, 0, 0, mark, "stamp", size=44, turn=30)
    b.s.ink((0.0, 0.0, 0.0))
    b.block(0, 0, wide, 13)
    dims(b, (0, 0), (wide, 0), -26, say)
    words(b, 0, -76, line, "stamp", size=6.5)


@drawer("film")
def film(b, wide, say=""):
    """The black edge of a film with three round holes at the left of a drawing."""
    s, (x1, y1, x2, y2) = b.s, b.frame
    luck = random.Random(7)
    edge = [(x1 + 12 + luck.uniform(-2, 2), y1 + (y2 - y1) * i / 14) for i in range(15)]
    s.path([(x1, y1), *edge, (x1, y2)], 0, close=True, fill=True)
    for i in (0.2, 0.5, 0.8):
        y = y1 + (y2 - y1) * i
        s.path([(x1 + 27 + 6 * math.cos(math.radians(t)), y + 6 * math.sin(math.radians(t))) for t in range(0, 360, 15)], 0, close=True, fill=True)
    b.place(-wide / 2 * b.k + 16, 0)
    b.block(0, 0, wide, 13)
    dims(b, (0, 0), (wide, 0), -26, say)


@drawer("revised")
def revised(b, wide, say=""):
    """A size with the letter of a change in a small circle beside it, and a row of a day along the side of the sheet."""
    size, change = say.split(" // ")
    b.place(-wide / 2 * b.k - 10, 0)
    b.block(0, 0, wide, 13)
    dims(b, (0, 0), (wide, 0), -26, size)
    x, y = b.on((wide / 2, 0))
    x, y = x + 28, y - 16
    b.s.ring(x, y, 5.5, THIN)
    with letters(b, 7):
        b.other(x, y, "B", "revision")
    words(b, 98, 6, change, "revision", size=7, turn=90)


@drawer("upside_down")
def upside_down(b, wide, say=""):
    """The number of the drawing twice: as it should stand, and upside down in the upper corner."""
    size, number = say.split(" // ")
    b.place(-wide / 2 * b.k, -10)
    b.block(0, 0, wide, 13)
    dims(b, (0, 0), (wide, 0), -26, size)
    words(b, 58, -72, number, "drawing number")
    words(b, -58, 62, number, "drawing number", turn=180)


@drawer("struck")
def struck(b, wide, say=""):
    """A number with a line through it, and the new one beside it by hand. The part is as long as the new one says."""
    old, new = say.split(" // ")
    b.place(-wide / 2 * b.k, 0)
    b.block(0, 0, wide, 13)
    tips, _ = rig(b, (0, 0), (wide, 0), -30)
    m, y = (tips[0][0] + tips[1][0]) / 2, tips[0][1] + 8
    box = b.other(m - 18, y, old, "struck out")
    b.s.line(box[0] - 2, y - 2, box[2] + 2, y + 2, 1.0)
    with letters(b, font="Architects Daughter"):
        know(b, 0, new, b.write(m + 20, y + 1, new), points=((0, 0), (wide, 0)), tips=tips)


@drawer("turned")
def turned(b, how, *plain, angle=90, say="", **named):
    """Any other way of drawing, turned as a whole: as a page that was put in on its side. `turned bar 40 angle=90 say=40`."""
    s, labels = b.s, b.s.labels
    before, sizes, others = len(s.out), len(labels["sizes"]), len(labels["others"])
    DRAWERS[how](b, *plain, say=say, **named)
    drawn = s.out[before:]
    x, y = middle(b)
    c, i = round(math.cos(math.radians(angle))), round(math.sin(math.radians(angle)))
    s.out[before:] = [f"q {c} {i} {-i} {c} {x - c * x + i * y:.3f} {y - i * x - c * y:.3f} cm", *drawn, "Q"]
    high = s.height
    y = high - y  # the labels count from the top

    def on(p):
        u, v = p[0] - x, -(p[1] - y)
        return [round(x + c * u - i * v, 2), round(y - (i * u + c * v), 2)]

    def around(box):
        some = [on((box[p], box[q])) for p in (0, 2) for q in (1, 3)]
        return [min(p[0] for p in some), min(p[1] for p in some), max(p[0] for p in some), max(p[1] for p in some)]
    for one in labels["sizes"][sizes:] + labels["others"][others:]:
        one["box"] = around(one["box"])
        if "kind" in one and "value" in one:
            one["turn"] = one.get("turn", 0) + angle
            one["line"] = one.get("line") and [on(p) for p in one["line"]]
            has = one.get("measures") or {}
            if "points" in has:
                has["points"] = [on(p) for p in has["points"]]
            elif "circle" in has:
                has["circle"] = [*on(has["circle"][:2]), has["circle"][2]]


@drawer("flagged")
def flagged(b, wide, say=""):
    """The number of a note in a hexagon at the view, and the note with the same hexagon."""
    size, number, text = say.split(" // ")
    b.place(-wide / 2 * b.k - 14, 18)
    b.block(0, 0, wide, 13)
    dims(b, (0, 0), (wide, 0), -24, size)
    x, y = b.on((wide, 9))
    b.s.line(x, y, x + 22, y + 14, THIN)
    b.end(x, y, 212)
    for u, v in ((x + 32, y + 18), (b.frame[0] + 24, b.frame[1] + 22)):
        b.s.path([(u + 10 * math.cos(math.radians(60 * i)), v + 10 * math.sin(math.radians(60 * i))) for i in range(6)], 0.7, close=True)
        b.other(u, v, number, "flag note")
    b.other(b.frame[0] + 40, b.frame[1] + 22, text, "note", at="left")


@drawer("dirty")
def dirty(b, wide, say="", spots=40, seed=3):
    """Dots and a scratch over a part with its size, and one dot right before the number."""
    b.place(-wide / 2 * b.k, 0)
    b.block(0, 0, wide, 13)
    dims(b, (0, 0), (wide, 0), -26, say)
    x1, y1, x2, y2 = b.frame
    luck = random.Random(seed)
    box = b.s.labels["sizes"][-1]["box"]
    some = [(luck.uniform(x1 + 5, x2 - 5), luck.uniform(y1 + 5, y2 - 5), luck.uniform(0.3, 0.85)) for _ in range(int(spots))]
    keep = lambda p: not (box[0] - 1 < p[0] < box[2] + 1 and box[1] - 1 < b.s.height - p[1] < box[3] + 1)
    for x, y, r in [p for p in some if keep(p)] + [(box[0] - 2.4, b.s.height - (box[1] + box[3]) / 2 - 3, 0.7)]:
        b.s.path([(x + r * math.cos(math.radians(t)), y + r * math.sin(math.radians(t))) for t in range(0, 360, 45)], 0, close=True, fill=True)
    b.s.line(x1 + 20, y2 - 22, x2 - 30, y1 + 40, 0.2)


@drawer("three_letters")
def three_letters(b, wide, say=""):
    """The size, the note and the title each in a typeface of its own, the title twice as high."""
    size, text, name = say.split(" // ")
    b.place(-wide / 2 * b.k, 4)
    b.block(0, 0, wide, 13)
    dims(b, (0, 0), (wide, 0), -26, size)
    with letters(b, 8, "Old Standard"):
        b.other(*(middle(b)[0], middle(b)[1] - 46), text, "note")
    with letters(b, 2 * b.s.size, "Stardos Stencil"):
        b.other(middle(b)[0], middle(b)[1] - 68, name, "title")


@drawer("pushed")
def pushed(b, d, far=0.85, say=""):
    """The letters stand closer together, or farther apart, than their typeface says, as when a program puts in another typeface."""
    b.place(-46, -26)
    b.block(-14, -9, 14, 9)
    b.ring(0, 0, d)
    t = math.radians(55)
    x, y = b.on((d / 2 * math.cos(t), d / 2 * math.sin(t)))
    u, v = x + 40, y + 48
    b.s.path([(x, y), (u, v), (u + 5, v)], THIN)
    b.end(x, y, 180 + math.degrees(math.atan2(v - y, u - x)))
    start = u = u + 9
    boxes = []
    for c in say:
        boxes.append(b.write(u, v, c, at="left"))
        u += b.s.wide(c) * far
    know(b, 0, say, (start, boxes[0][1], u, boxes[0][3]), circle=(0, 0, d))


@drawer("broken_off")
def broken_off(b, say=""):
    """The drawing goes on beyond the edge of the page: only its left part is there, with a size that is cut off."""
    b.place(-30, 0)
    b.shape((30, 13), (0, 13), (0, 0), (30, 0), close=False)
    zigzag(b, b.on((30, -2)), b.on((30, 15)))
    dims(b, (0, 0), (14, 0), -26, say)
    b.ring(14, 6.5, 5)


@drawer("checked")
def checked(b, wide, say=""):
    """A size in a long frame with round ends, still between its arrows."""
    b.place(-wide / 2 * b.k, 0)
    b.block(0, 0, wide, 13)
    tips, _ = rig(b, (0, 0), (wide, 0), -30, whole=False)
    (x1, y), (x2, _) = tips
    m, half, r = (x1 + x2) / 2, b.s.long(say) / 2 + 3, 7
    b.s.line(x1, y, m - half - r, y, THIN)
    b.s.line(m + half + r, y, x2, y, THIN)
    for side in (-1, 1):
        b.s.line(m - half, y + side * r, m + half, y + side * r, THIN)
        b.s.ring(m + side * half, y, r, THIN, "", -90 if side > 0 else 90, 90 if side > 0 else 270)
    know(b, 0, say, b.write(m, y, say), points=((0, 0), (wide, 0)), tips=tips)
