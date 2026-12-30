"""One numbered box of a dimension chart (#266): the hand that draws a simple shape in it and gives it a size in each way that drawings know.
Whatever is a size is labelled with its value and with what it measures, in the form of tests/sheets. Original code, no packages.
"""

import math

from ink import said
from paper import CAP

THICK, THIN = 1.4, 0.5
CHAIN, DASH = "10 2 2 2", "4 2"
STAGGER = (0, 6, -6, 3, -3)  # the boxes of a row stand a little higher or lower, or a reader takes the dimension lines of two of them for one


class Box:
    """(x, y): its lower left corner on the page. `k`: points for one unit of the drawing. Places of the shape are units from `place`."""

    def __init__(self, s, number, name, x, y, wide, high, k, alone=False, case=None):
        self.s, self.number, self.k, self.frame, self.case = s, number, k, (x, y, x + wide, y + high), case
        self.place()
        s.labels["views"].append({"name": name, "number": number, "seen_from": "the front", "box": s.box_down(self.frame)})
        if alone:  # a case by itself has nothing beside it: no frame, no number, no name
            return
        for ends in ((x, y, x + wide, y), (x, y + high, x + wide, y + high), (x, y, x, y + high), (x + wide, y, x + wide, y + high)):
            s.line(*ends, 0.35)
        s.ring(x + 13, y + high - 13, 7.5, 0.35)
        s.put(x + 13 - s.wide(str(number), 8) / 2, y + high - 13 - 0.36 * 8, str(number), 8)
        s.put(x + 26, y + high - 15.5, name.upper(), min(6, 6 * (wide - 32) / s.wide(name.upper(), 6)))

    def place(self, dx=0.0, dy=0.0):
        """Where the zero of the shape is, in points from the middle of the box."""
        x1, y1, x2, y2 = self.frame
        self.x, self.y = (x1 + x2) / 2 + dx, (y1 + y2) / 2 - 8 + dy + STAGGER[(self.number - 1) % len(STAGGER)]
        return self

    def on(self, p):
        return self.x + p[0] * self.k, self.y + p[1] * self.k

    # The shape
    def shape(self, *points, close=True, width=THICK, dash=""):
        some = [self.on(p) for p in points]
        for a, b in zip(some, some[1:] + some[:1] if close else some[1:]):
            self.s.line(*a, *b, width, dash)

    def block(self, x1, y1, x2, y2, **how):
        self.shape((x1, y1), (x2, y1), (x2, y2), (x1, y2), **how)

    def ring(self, x, y, d, centre=True, width=THICK, dash="", start=0, end=360):
        (u, v), r = self.on((x, y)), d / 2 * self.k
        self.s.ring(u, v, r, width, dash, start, end)
        if centre:
            self.cross(x, y, d)

    def cross(self, x, y, d=0.0, over=6):
        (u, v), r = self.on((x, y)), d / 2 * self.k + over
        self.s.line(u - r, v, u + r, v, 0.35, CHAIN if r > 14 else "")
        self.s.line(u, v - r, u, v + r, 0.35, CHAIN if r > 14 else "")

    def axis(self, a, b):
        self.s.line(*self.on(a), *self.on(b), 0.35, CHAIN)

    # The ends of a dimension line
    def end(self, x, y, angle, form="fill"):
        """What stands at the end (x, y) of a line that comes along `angle`."""
        s, a, long = self.s, math.radians(angle), self.s.look["arrow"]
        if form in ("fill", "open", "slash"):
            s.tip(x, y, angle, form)
        elif form == "closed":
            ends = [(x - long * math.cos(a + w), y - long * math.sin(a + w)) for w in (0.17, -0.17)]
            s.path([(x, y), *ends], THIN, close=True)
        elif form == "tick":  # thick and short, as on plans of houses
            b = a + math.radians(45)
            s.path([(x - 3.5 * math.cos(b), y - 3.5 * math.sin(b)), (x + 3.5 * math.cos(b), y + 3.5 * math.sin(b))], 1.8)
        elif form == "dot":
            s.path([(x + 1.8 * math.cos(math.radians(t)), y + 1.8 * math.sin(math.radians(t))) for t in range(0, 360, 20)], 0, close=True, fill=True)
        elif form == "origin":
            s.ring(x, y, 2.6, THIN)

    # Writing
    def write(self, x, y, parts, turn=0, at="middle"):
        """`at`: (x, y) is the middle, the left end or the right end of the words, at half of their height. Gives the box around them."""
        s, a = self.s, math.radians(turn)
        back = {"middle": 0.5, "left": 0, "right": 1}[at] * s.long(parts)
        down = CAP / 2 * s.size
        return s.write(x - back * math.cos(a) + down * math.sin(a), y - back * math.sin(a) - down * math.cos(a), parts, turn=turn)

    def know(self, parts, box, value, kind, measures, line=None, turn=0, count=1, **more):
        """Labels what was written as a size. `more`: tolerance, reference, basic, and what else a size can say.
        `line` and `measures` are places as the labels have them, from the top left corner."""
        self.s.is_size(said(parts), value, kind, box, measures, None, count, turn)
        self.s.labels["sizes"][-1].update(line=line, **more)

    def other(self, x, y, parts, kind, at="middle", turn=0):
        """Words that are no size."""
        box = self.write(x, y, parts, turn, at)
        self.s.is_other(kind, box, said(parts))
        return box

    # Dimensions
    def dim(self, a, b, off, parts, value, way="aligned", text="gap", arrows="in", ends=("fill", "fill"), turn=None, lean=0.0, extend=(True, True), out=1, slide=0.0,
            gap=3.0, over=5.0, below=None, shelf=(16, 20), kind="length", width=THIN, tail=20, **more):
        """A size between two points. `way`: along them, level or upright; `off`: how far its line stands from the farther one, in points, to the left of
        its direction when more than 0. `text`: in the gap of the line, over it, under it, outside behind the end `out`, or on a shelf with a line to it. `arrows`: in,
        out, or half (only the end b). `lean`: how far the extension lines slant, in degrees. `below`: more words on the other side of the line."""
        s, p, q = self.s, self.on(a), self.on(b)
        if way == "level":
            c, i = (1, 0) if q[0] >= p[0] else (-1, 0)
        elif way == "upright":
            c, i = (0, 1) if q[1] >= p[1] else (0, -1)
        else:
            far = math.dist(p, q)
            c, i = (q[0] - p[0]) / far, (q[1] - p[1]) / far
        n = -i, c
        high = lambda r: r[0] * n[0] + r[1] * n[1]
        edge = (max if off > 0 else min)(high(p), high(q))
        level, sign = edge + off, 1 if off > 0 else -1
        slant = math.tan(math.radians(lean))
        tips = []
        for r, drawn in zip((p, q), extend):
            up = level - high(r)
            to = lambda t: (r[0] + n[0] * t + c * t * slant, r[1] + n[1] * t + i * t * slant)
            tips.append(to(up))
            if drawn:
                s.line(*to(gap * sign), *to(up + over * sign), width)
        (x1, y1), (x2, y2) = tips
        angle, long = math.degrees(math.atan2(i, c)), math.dist(*tips)
        turn = (angle if -89 < angle <= 91 else angle + 180) if turn is None else turn
        lying = math.radians(turn - angle)
        takes = abs(s.long(parts) * math.cos(lying)) + abs(1.1 * s.size * math.sin(lying)) + 6
        middle = long / 2 + slide
        on = lambda t, v=0.0: (x1 + c * t + n[0] * v, y1 + i * t + n[1] * v)
        half = arrows == "half"
        if arrows == "out":
            s.line(*on(-tail), *on(0), width)
            s.line(*on(long), *on(long + tail), width)
            if text != "gap" and text != "between":
                s.line(*on(0), *on(long), width)
        elif text == "gap":
            if not half:
                s.line(*on(0), *on(middle - takes / 2), width)
            s.line(*on(middle + takes / 2), *on(long), width)
        else:
            s.line(*on(0), *on(long), width)
        if not half:
            self.end(x1, y1, angle + (0 if arrows == "out" else 180), ends[0])
        self.end(x2, y2, angle + (180 if arrows == "out" else 0), ends[1])
        upper = 1 if math.cos(lying) > 0 else -1  # the side of the line on which words stand "over" it
        clear = CAP / 2 * s.size + 3.2 + (0 if isinstance(parts, str) else 0.35 * s.size)
        if text in ("over", "under"):
            x, y = on(middle, clear * upper * (1 if text == "over" else -1))
            box = self.write(x, y, parts, turn)
        elif text == "outside":
            t = long + tail + takes / 2 if out > 0 else -tail - takes / 2
            box = self.write(*on(t), parts, turn)
        elif text == "shelf":
            x, y = on(middle)
            u, v = x + shelf[0], y + shelf[1]
            way_out = 1 if shelf[0] > 0 else -1
            s.line(x, y, u, v, width)
            s.line(u, v, u + 10 * way_out, v, width)
            box = self.write(u + 13 * way_out, v, parts, at="left" if way_out > 0 else "right")
        else:
            box = self.write(*on(middle), parts, turn)
        if below:
            self.write(*on(middle, -clear * upper), below, turn)
        self.know(parts if not below else f"{said(parts)} {below}", box, value, kind, {"points": [s.shown(*p), s.shown(*q)]}, [s.shown(x1, y1), s.shown(x2, y2)], turn, **more)
        return box

    def leader(self, tip, bend, rows, side=1, shoulder=10, form="fill", through=None):
        """An arrow to the place `tip`, in points of the page, from `bend`, and rows of words beside its level end. A row is a list of (words, label or none)."""
        s = self.s
        angle = math.degrees(math.atan2(tip[1] - bend[1], tip[0] - bend[0]))
        s.line(*(through or tip), *bend, THIN)
        s.line(*bend, bend[0] + side * shoulder, bend[1], THIN)
        self.end(*tip, angle, form)
        space = 0.5 * s.size
        most = max(sum(s.long(w) for w, _ in row) + space * (len(row) - 1) for row in rows)
        x = bend[0] + side * (shoulder + 3) - (0 if side > 0 else most)
        for i, row in enumerate(rows):
            u = x
            for parts, label in row:
                box = self.write(u, bend[1] - i * 1.55 * s.size, parts, at="left")
                u += s.long(parts) + space
                if label:
                    self.know(parts, box, **label)
                elif self.case:
                    self.s.is_other("note", box, said(parts))

    def at_round(self, x, y, d, angle, out, rows, side=1, inside=False, middle=False, **how):
        """A leader to a round: its arrow at the edge from outside or from inside, on the way to the middle; `middle`: the arrow stands at the middle."""
        (u, v), r, a = self.on((x, y)), d / 2 * self.k, math.radians(angle)
        spot = lambda t: (u + t * math.cos(a), v + t * math.sin(a))
        self.leader(spot(0 if middle else r), spot(r + out), rows, side, through=spot(0) if inside else None, **how)

    def circle(self, x, y, d):
        """The label of what a size measures: a round of the shape."""
        return {"circle": [*self.s.shown(*self.on((x, y))), round(d / 2 * self.k, 2)]}

    def angle(self, corner, r, start, end, parts, value, arrows="in", ends="fill", text="gap", sides=True, out=0.0, turn=0, slide=0.0, **more):
        """An angle at a corner of the shape between two directions, its round line r points away; `out`: how far the words stand beyond it."""
        s, (x, y) = self.s, self.on(corner)
        spot = lambda t, q=r: (x + q * math.cos(math.radians(t)), y + q * math.sin(math.radians(t)))
        lean = math.degrees(s.look["arrow"] / 2 / r)  # an arrow is straight, and its line is round
        if sides:
            for t in (start, end):
                s.line(*spot(t, 4), *spot(t, r + 7), THIN)
        middle = (start + end) / 2 + slide
        room = math.degrees((s.long(parts) / 2 + 5) / r) if text == "gap" else 0
        if arrows == "in":
            pieces = [(start, middle - room), (middle + room, end)] if room else [(start, end)]
            turns = (start - 90 + lean, end + 90 - lean)
        else:
            tail = math.degrees(20 / r)
            pieces, turns = [(start - tail, start), (end, end + tail)], (start + 90 - lean, end - 90 + lean)
        for a, b in pieces:
            if b > a:
                s.ring(x, y, r, THIN, "", a, b)
        for t, way in zip((start, end), turns):
            self.end(*spot(t), way, ends)
        box = self.write(*spot(middle, r + out), parts, turn)
        self.know(parts, box, value, "angle", {"points": [s.shown(x, y), s.shown(*spot(start)), s.shown(*spot(end))]}, None, turn, **more)

    def hatch(self, *points, step=6, turn=45):
        """Thin lines at one angle inside of a shape."""
        a = math.radians(turn)
        c, i = math.cos(a), math.sin(a)
        some = [(x * c + y * i, y * c - x * i) for x, y in map(self.on, points)]  # turned, so that the lines lie level
        level = min(v for _, v in some) + step / 2
        while level < max(v for _, v in some):
            hits = sorted(u + (level - v) / (q - v) * (p - u) for (u, v), (p, q) in zip(some, some[1:] + some[:1]) if min(v, q) <= level < max(v, q))
            for u, p in zip(hits[::2], hits[1::2]):
                if p - u > 1:
                    self.s.line(u * c - level * i, u * i + level * c, p * c - level * i, p * i + level * c, 0.3)
            level += step
