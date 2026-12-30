"""The small parts of the tolerance sheets (#301), each with the one size that it is there for, drawn as long as the size says: a block, a
shaft, a disc, a corner, a wedge, a plate with holes. A shape gets the middle of its place and gives the boxes of its words.
Original code, no packages.
"""

import math

from words import lay, write  # first: it adds the small letters
from paper import CAP, around

FIRST = 27  # from the part to its dimension line


def outline(s, points, close=True):
    s.path(points, s.look["thick"], close=close)


def block(s, x1, y1, x2, y2):
    outline(s, [(x1, y1), (x2, y1), (x2, y2), (x1, y2)])


def cross(s, x, y, r):
    for a in ((x - r - 5, y, x + r + 5, y), (x, y - r - 5, x, y + r + 5)):
        s.line(*a, s.look["thin"], s.look["chain"])


def high_of(box):
    return box[3] - box[1]


def wide_of(box):
    return box[2] - box[0]


def level(s, a, b, edge, at, said):
    """A dimension over a part: from a to b, the upper edge of the part at `edge`, its line at `at`."""
    look, thin = s.look, s.look["thin"]
    for x in (a, b):
        s.line(x, edge + look["gap"], x, at + look["over"], thin)
    box = lay(s, said)[2]
    long, high = wide_of(box), high_of(box)
    head = 0 if look["arrows"] == "slash" else 2 * look["arrow"]
    gap = look["words"] == "gap"
    if b - a >= long + head + 8:
        middle = (a + b) / 2
        s.tip(a, at, 180)
        s.tip(b, at, 0)
        if gap:
            s.line(a, at, middle - long / 2 - 3, at, thin)
            s.line(middle + long / 2 + 3, at, b, at, thin)
            return write(s, said, middle - long / 2, at - high / 2)
        s.line(a, at, b, at, thin)
        # With the number over the line, its tolerance stands under the line.
        low = at - high / 2 if said[0] == "under" else at + 3
        return write(s, said, middle - long / 2, low)
    # No room: the arrows come from outside, and the words stand behind the right one.
    tail = 2.2 * look["arrow"]
    s.tip(a, at, 0)
    s.tip(b, at, 180)
    s.line(a - tail, at, a, at, thin)
    s.line(b, at, b + tail, at, thin)
    if not gap or look["arrows"] == "slash":
        s.line(a, at, b, at, thin)
    return write(s, said, b + tail + 3, at - high / 2)


def standing(s, a, b, edge, at, said):
    """A dimension to the right of a part: from a up to b, the words level in its line, or beside it when there is no room."""
    look, thin = s.look, s.look["thin"]
    for y in (a, b):
        s.line(edge + look["gap"], y, at + look["over"], y, thin)
    box = lay(s, said)[2]
    long, high = wide_of(box), high_of(box)
    head = 0 if look["arrows"] == "slash" else 2 * look["arrow"]
    s.tip(at, a, 270)
    s.tip(at, b, 90)
    middle = (a + b) / 2
    if not look["upright"] and b - a >= long + head:  # the words run along the line
        s.line(at, a, at, b, thin)
        return write(s, said, at - 3, middle - long / 2, turn=90)
    if b - a >= high + head + 8:
        s.line(at, a, at, middle - high / 2 - 3, thin)
        s.line(at, middle + high / 2 + 3, at, b, thin)
        return write(s, said, max(at - long / 2, edge + 8), middle - high / 2)
    s.line(at, a, at, b, thin)
    return write(s, said, at + 5, middle - high / 2)


def leader(s, x, y, r, said, angle=48, reach=20):
    """An arrow at a round from outside, and the words at the end of its line."""
    look, a = s.look, math.radians(angle)
    way = 1 if math.cos(a) > 0 else -1
    tip = x + r * math.cos(a), y + r * math.sin(a)
    bend = tip[0] + reach * math.cos(a), tip[1] + reach * math.sin(a)
    end = bend[0] + way * 12, bend[1]
    s.line(*tip, *bend, look["thin"])
    s.line(*bend, *end, look["thin"])
    s.tip(*tip, angle + 180)
    pieces, _, box = lay(s, said)
    x = end[0] + 3 if way > 0 else end[0] - 3 - wide_of(box)
    # The line points at the middle of the first row, or of the two limits.
    first = (box[1] + box[3]) / 2 if said[0] in ("limits", "under") else max(p[2] for p in pieces if p[3] == 1) + CAP / 2 * look["size"]
    return write(s, said, x, end[1] - (first - box[1]))


# The parts. `v`: how long the size is, in points; (x, y): the middle of the place; `w`: how wide the place is.
def bar(s, x, y, w, v, said):
    a = x - v / 2 if v > 0.42 * w else x - 0.36 * w
    block(s, a, y - 30, a + v, y - 6)
    return level(s, a, a + v, y - 6, y - 6 + FIRST, said)


def post(s, x, y, w, v, said):
    long = 0.24 * w
    a = x - 0.33 * w
    block(s, a, y - v / 2 - 3, a + long, y + v / 2 - 3)
    return standing(s, y - v / 2 - 3, y + v / 2 - 3, a + long, a + long + 34, said)


def shaft(s, x, y, w, v, said):
    """A round bar from the side, with its axis."""
    long, a = 0.3 * w, x - 0.4 * w
    block(s, a, y - v / 2 - 3, a + long, y + v / 2 - 3)
    s.line(a - 6, y - 3, a + long + 6, y - 3, s.look["thin"], s.look["chain"])
    return standing(s, y - v / 2 - 3, y + v / 2 - 3, a + long, a + long + 36, said)


def disc(s, x, y, w, v, said):
    x, y = x - 0.4 * w + v / 2 + 4, y - 8
    s.ring(x, y, v / 2, s.look["thick"])
    cross(s, x, y, v / 2)
    return leader(s, x, y, v / 2, said)


def hole(s, x, y, w, v, said):
    """A plate from above with one hole."""
    a, half = x - 0.42 * w, max(23, v / 2 + 7)
    block(s, a, y - half - 8, a + 2.4 * half, y + half - 8)
    x, y = a + 1.2 * half, y - 8
    s.ring(x, y, v / 2, s.look["thick"])
    cross(s, x, y, v / 2)
    return leader(s, x, y, v / 2, said, reach=half - v / 2 + 20)


def tapped(s, x, y, w, v, said):
    """The same with a thread: three quarters of a thin round about the hole."""
    a, half = x - 0.44 * w, max(23, v / 2 + 7)
    block(s, a, y - half - 8, a + 2.4 * half, y + half - 8)
    x, y = a + 1.2 * half, y - 8
    s.ring(x, y, 0.42 * v, s.look["thick"])
    s.ring(x, y, v / 2, s.look["thin"], start=100, end=370)
    cross(s, x, y, v / 2)
    return leader(s, x, y, v / 2, said, reach=half - v / 2 + 20)


def stud(s, x, y, w, v, said):
    """The end of a bar with a thread: three quarters of a thin round inside of the outline."""
    x, y = x - 0.4 * w + v / 2 + 4, y - 8
    s.ring(x, y, v / 2, s.look["thick"])
    s.ring(x, y, 0.42 * v, s.look["thin"], start=100, end=370)
    cross(s, x, y, v / 2)
    return leader(s, x, y, v / 2, said)


def taps(s, x, y, w, v, said):
    return holes(s, x, y, w, v, said, thread=True)


def holes(s, x, y, w, v, said, thread=False):
    """A plate with four holes; the words are at one of them."""
    a, long, high = x - 0.44 * w, 0.36 * w, 56
    block(s, a, y - 38, a + long, y - 38 + high)
    at = [(a + i, y - 38 + j) for i in (15, long - 15) for j in (14, high - 14)]
    for u, r in at:
        s.ring(u, r, (0.4 if thread else 0.5) * v, s.look["thick"])
        if thread:
            s.ring(u, r, v / 2, s.look["thin"], start=100, end=370)
        cross(s, u, r, v / 2 - 2)
    return leader(s, *at[3], v / 2, said, reach=30)


def corner(s, x, y, w, v, said):
    """A plate with one round corner."""
    a, b, c, d = x - 0.42 * w, y - 38, x - 0.42 * w + 0.3 * w, y + 12
    outline(s, [(c, d - v), (c, b), (a, b), (a, d), (c - v, d)], close=False)
    s.ring(c - v, d - v, v, s.look["thick"], start=0, end=90)
    return leader(s, c - v, d - v, v, said, angle=45, reach=22)


def bevel(s, x, y, w, v, said):
    """A block with one corner cut off at 45 degrees."""
    a, b, c, d = x - 0.42 * w, y - 38, x - 0.42 * w + 0.3 * w, y + 12
    outline(s, [(a, b), (c, b), (c, d - v), (c - v, d), (a, d)])
    return leader(s, c - v / 2, d - v / 2, 0, said, angle=45, reach=26)


def wedge(s, x, y, w, v, said):
    """A plate with an angle at its lower left corner; `v` in degrees."""
    a, b, long = x - 0.42 * w, y - 40, 0.36 * w
    turn = math.radians(v)
    side = min(long / math.cos(turn), 64 / math.sin(turn))
    top = a + side * math.cos(turn), b + side * math.sin(turn)
    outline(s, [(a, b), (a + long, b), (a + long, top[1]), top] if top[0] < a + long - 1 else [(a, b), (a + long, b), top])
    # Its round line stands outside of the plate, between the lower edge and the slanted one made longer.
    r = max(side + 14, math.hypot(long, top[1] - b) + 10)
    thin = s.look["thin"]
    s.line(a + long + 3, b, a + r + 5, b, thin)
    s.line(a + (side + 3) * math.cos(turn), b + (side + 3) * math.sin(turn), a + (r + 5) * math.cos(turn), b + (r + 5) * math.sin(turn), thin)
    s.arc(a, b, r, 0, v, round(thin, 2))
    lean = math.degrees(s.look["arrow"] / 2 / r)
    s.tip(a + r, b, -90 + lean)
    s.tip(a + r * math.cos(turn), b + r * math.sin(turn), v + 90 - lean)
    m = turn / 2
    box = lay(s, said)[2]
    return write(s, said, a + (r + 7) * math.cos(m), b + (r + 7) * math.sin(m) - high_of(box) / 2)


def chain(s, x, y, w, some):
    """Steps in one row; `some`: (how long, words) of each. Gives a list of boxes for each."""
    whole = sum(v for v, _ in some)
    a = x - whole / 2
    points, at, high = [(a, y - 34)], a, y - 6
    for i, (v, _) in enumerate(some):
        top = high - 7 * (i % 2)
        points += [(at, top), (at + v, top)]
        at += v
    outline(s, [*points, (at, y - 34)])
    out, at = [], a
    for v, said in some:
        out.append(level(s, at, at + v, high, high + FIRST, said))
        at += v
    return out


SHAPES = {"bar": bar, "post": post, "shaft": shaft, "disc": disc, "hole": hole, "tapped": tapped, "taps": taps, "stud": stud, "holes": holes, "corner": corner, "bevel": bevel, "wedge": wedge}
NAMES = {"bar": "BLOCK", "post": "BLOCK", "shaft": "SHAFT", "disc": "DISC", "hole": "PLATE", "tapped": "PLATE", "taps": "PLATE", "stud": "STUD", "holes": "PLATE", "corner": "PLATE", "bevel": "BLOCK",
         "wedge": "WEDGE", "chain": "STEPS"}


def whole(boxes):
    return around(*boxes)
