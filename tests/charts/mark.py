"""Helpers for the ways of ways*.py (#301): a size takes its value from the line of the table, and is drawn as long as it says. Original code, no
packages.
"""

import contextlib
import math

from hand import THIN
from table import parts_of


def told(b, i=0):
    """(value, kind, all else) of the answer number `i` of the case."""
    more = dict(b.case.answers[i])
    return more.pop("value", None), more.pop("kind"), more


def fits(value, a, b_, k_=1.0):
    """Is a size as long as it is drawn, along its line, level or upright?"""
    ways = math.dist(a, b_), abs(a[0] - b_[0]), abs(a[1] - b_[1])
    return min(abs(w / k_ - value) for w in ways) <= 0.02 * max(1, value)


def dims(b, p, q, off, say, i=0, nts=False, **how):
    """A size between two places. `nts`: it is drawn longer or shorter than it says, on purpose."""
    value, kind, more = told(b, i)
    if not nts and value is not None and not fits(value, p, q):
        raise ValueError(f"{b.case.name}: {say} is not as long as it is drawn")
    if nts:
        more["drawn"] = round(math.dist(p, q), 3)
    return b.dim(p, q, off, parts_of(say), value, **{"kind": kind, **more, **how})


def rig(b, p, q, off, arrows="in", way="aligned", gap=3, over=5, tail=20, form="fill", extend=(True, True), width=THIN, whole=True):
    """The lines and arrows of a size without its number; gives its two tips and its direction."""
    s, u, v = b.s, b.on(p), b.on(q)
    if way == "level":
        c, i = 1, 0
    elif way == "upright":
        c, i = 0, 1
    else:
        c, i = ((v[n] - u[n]) / math.dist(u, v) for n in (0, 1))
    n = -i, c
    high = lambda r: r[0] * n[0] + r[1] * n[1]
    level, sign = (max if off > 0 else min)(high(u), high(v)) + off, 1 if off > 0 else -1
    tips = []
    for r, drawn in zip((u, v), extend):
        up = level - high(r)
        to = lambda t: (r[0] + n[0] * t, r[1] + n[1] * t)  # noqa: B023
        tips.append(to(up))
        if drawn:
            s.line(*to(gap * sign), *to(up + over * sign), width)
    angle = math.degrees(math.atan2(i, c))
    if whole:
        s.line(*tips[0], *tips[1], width)
    for (x, y), side in zip(tips, (-1, 1)):
        b.end(x, y, angle + (0 if (side < 0) == (arrows == "out") else 180), form)
        if arrows == "out":
            s.line(x, y, x + side * tail * c, y + side * tail * i, width)
    return tips, (c, i)


def know(b, i, words, box, points=None, circle=None, tips=None, turn=0, **more):
    """Labels what was written as the answer number `i`. `points` are places of the shape, `tips` are points of the page."""
    value, kind, rest = told(b, i)
    measures = {"points": [b.s.shown(*b.on(p)) for p in points]} if points else b.circle(*circle) if circle else {}
    count = rest.pop("count", 1)
    b.know(parts_of(words), box, value, kind, measures, tips and [b.s.shown(*t) for t in tips], turn, count, **rest, **more)


def note_rows(b, say, measures, first=0):
    """`Ø6 THRU // !SEE NOTE 2 // ⌴ Ø10 ~ ↧ 3`: rows, and pieces of a row. Each piece is the next answer of the case; one with a ! is only words."""
    rows, i = [], first
    for row in say.split(" // "):
        out = []
        for piece in row.split(" ~ "):
            if piece.startswith("!"):
                out.append((parts_of(piece[1:]), None))
                continue
            value, kind, more = told(b, i)
            its = measures[min(i - first, len(measures) - 1)] if isinstance(measures, list) else measures
            out.append((parts_of(piece), {"value": value, "kind": kind, "measures": its or {}, **more}))
            i += 1
        rows.append(out)
    return rows


def note(b, tip, bend, say, measures=None, first=0, **how):
    """A leader with rows of words; `tip` and `bend` are points of the page."""
    b.leader(tip, bend, note_rows(b, say, measures, first), **how)


def ray(b, p, d, angle, out):
    """(tip, bend) of a leader to a round whose middle is the place `p`."""
    (x, y), r, t = b.on(p), d / 2 * b.k, math.radians(angle)
    spot = lambda q: (x + q * math.cos(t), y + q * math.sin(t))
    return spot(r), spot(r + out)


def clear(b, say, edge, d, angle, out):
    """How long a leader has to be so that all of its rows stand above the edge of the part, `edge` points over the middle of the round."""
    if angle <= 0:
        return out
    return max(out, (edge + (say.count(" // ") * 1.55 + 1) * b.s.size) / math.sin(math.radians(angle)) - d / 2 * b.k)


def its_rounds(b, x, y, *some):
    """What each answer of the case measures: the round with its diameter, else the first round."""
    some = [r for r in some if r]
    close = lambda r, a: a.get("value") and abs(r - a["value"]) <= 0.02 * r
    return [b.circle(x, y, next((r for r in some if close(r, a)), min(some[:2]))) for a in b.case.answers]


@contextlib.contextmanager
def letters(b, size=None, font=None):
    """Other letters for a while."""
    s = b.s
    before = s.size, s.font
    s.size, s.font = size or s.size, font or s.font
    try:
        yield
    finally:
        s.size, s.font = before


def grid(b, x, top, wide, cells, row=13, size=7, kind="table"):
    """A table from its upper left corner, in points of the page; gives the box of each cell. An empty cell has no words."""
    s, out = b.s, []
    with letters(b, size):
        for i, some in enumerate(cells):
            u, boxes = x, []
            for w, words in zip(wide, some):
                if words:
                    b.other(u + w / 2, top - (i + 0.5) * row, words, kind)
                boxes.append((u, top - (i + 1) * row, u + w, top - i * row))
                u += w
            out.append(boxes)
    for i in range(len(cells) + 1):
        s.line(x, top - i * row, x + sum(wide), top - i * row, THIN)
    for i in range(len(wide) + 1):
        u = x + sum(wide[:i])
        s.line(u, top, u, top - len(cells) * row, THIN)
    return out


def words(b, x, y, text, kind="note", size=None, at="middle", turn=0):
    """Words that are no size, (x, y) points from the middle of the box."""
    x1, y1, x2, y2 = b.frame
    with letters(b, size):
        return b.other((x1 + x2) / 2 + x, (y1 + y2) / 2 - 6 + y, parts_of(text), kind, at=at, turn=turn)


def middle(b):
    x1, y1, x2, y2 = b.frame
    return (x1 + x2) / 2, (y1 + y2) / 2 - 6


def zigzag(b, *points, width=THIN):
    """A line with one zigzag in the middle of it, as a break line has."""
    (x, y), (u, v) = points
    long = math.dist((x, y), (u, v))
    c, i = (u - x) / long, (v - y) / long
    on = lambda t, w: (x + c * t - i * w, y + i * t + c * w)
    b.s.path([(x, y), on(long / 2 - 4, 0), on(long / 2 - 1.5, 6), on(long / 2 + 1.5, -6), on(long / 2 + 4, 0), (u, v)], width)
