"""One view of a made-up part with its sizes on a sheet (#266): the outline, hidden lines, centre lines, dimensions and leaders, in the
look that a style chose. Each size is labelled with what it measures. The usual distances and forms are those that anybody
sees on the published sheets in tests/public. Original code, no packages.
"""

import math

from paper import CAP, CBORE, DEEP, DIA
from parts import Long
from solid import VIEWS, dot, view


def number(value, unit, look):
    """A number as a sheet of this unit has it: 12.5, .375 or 0.375."""
    if unit == "mm":
        return f"{value:g}"
    words = f"{value:.3f}"
    return words[1:] if value < 1 and look["lead"] == "." else words


class View:
    """`name`: front, above, right or left. `x`, `y`: where its lower left corner is on the page; `k`: points for one unit."""

    def __init__(self, s, part, name, asked, k):
        self.s, self.part, self.name, self.asked, self.k, self.look = s, part, name, asked, k, s.look
        self.lines, self.rounds = view(part, name)
        ends = [p for a, b, _ in self.lines for p in (a, b)] + [(c[0] + w * r, c[1] + w * r) for c, r, _ in self.rounds for w in (1, -1)]
        self.low = min(p[0] for p in ends), min(p[1] for p in ends)
        self.size = tuple(max(p[i] for p in ends) - self.low[i] for i in (0, 1))
        self.x = self.y = 0.0

    def on(self, p):
        """A point of the view on the page."""
        return self.x + (p[0] - self.low[0]) * self.k, self.y + (p[1] - self.low[1]) * self.k

    def flat(self, p):
        """A point of the part on the page."""
        _, right, up = VIEWS[self.name]
        return self.on((dot(p, right), dot(p, up)))

    def box(self):
        return self.x, self.y, self.x + self.size[0] * self.k, self.y + self.size[1] * self.k

    def draw(self):
        s, look = self.s, self.look
        s.labels["views"].append({"name": self.name, "seen_from": {"front": "the front", "above": "above"}.get(self.name, f"the {self.name}"), "box": s.box_down(self.box())})
        for looks in (False, True):
            s.ink(look["ink"] if looks else look["ink_hidden"])
            width, dash = (look["thick"], "") if looks else (look["thin"], look["dash"])
            for a, b, there in self.lines:
                if there == looks:
                    s.line(*self.on(a), *self.on(b), width, dash)
            for c, r, there in self.rounds:
                if there == looks:
                    s.ring(*self.on(c), r * self.k, width, dash)
        s.ink(look["ink_centre"])
        self.centres()
        s.ink(look["ink_sizes"])
        rows = {}
        for one in self.asked:
            if isinstance(one, Long):
                self.long(one)
                rows[one.side] = max(rows.get(one.side, -1), one.row)
        s.reaches(*(self.box()[:2], self.box()[2:]))
        ways = {"left": 0, "right": 0}
        for one in self.asked:
            if not isinstance(one, Long):
                self.round(one, rows.get("above", -1) + 1, ways[one.way])
                ways[one.way] += 1
        s.ink((0, 0, 0))

    def centres(self):
        """A cross over each round, and a line along each axis that is seen from the side."""
        s, thin, chain = self.s, self.look["thin"], self.look["chain"]
        eye, over = VIEWS[self.name][0], self.look["over"]
        crosses, axes = {}, set()
        for rod in [a for a in self.part.adds + self.part.cuts if hasattr(a, "axis")]:
            if abs(eye[rod.axis]) > 0.5:
                at = tuple(round(n, 3) for n in self.flat(rod.point(rod.a)))
                crosses[at] = max(crosses.get(at, 0), rod.d / 2 * self.k)
            else:
                axes.add((self.flat(rod.point(rod.a)), self.flat(rod.point(rod.b))))
        for (x, y), r in crosses.items():
            s.line(x - r - over, y, x + r + over, y, thin, chain)
            s.line(x, y - r - over, x, y + r + over, thin, chain)
        ways = {}
        for (x1, y1), (x2, y2) in axes:  # pieces of one axis are one line
            level = abs(y1 - y2) < 1e-6
            key = level, round(y1 if level else x1, 3)
            ways.setdefault(key, []).extend((x1, x2) if level else (y1, y2))
        for (level, at), ends in sorted(ways.items()):
            a, b = min(ends) - over, max(ends) + over
            s.line(*((a, at, b, at) if level else (at, a, at, b)), thin, chain)

    def start(self, p, at, way, level):
        """Where an extension line begins: at the corner, or for a middle at the end of its cross or at the edge of the view."""
        u, v = (p if level else p[::-1])
        for rod in self.part.cuts:
            if abs(VIEWS[self.name][0][rod.axis]) > 0.5 and math.dist(self.flat(rod.point(rod.a)), p) < 1e-6:
                box = self.box()
                edge = {"below": box[1], "above": box[3], "left": box[0], "right": box[2]}[at]
                return u, (v + way * (rod.d / 2 * self.k + self.look["over"]) if self.look["from_middle"] else edge + way * self.look["gap"])
        return u, v + way * self.look["gap"]

    def value(self, one):
        k = 0 if one.side in ("below", "above") else 1
        return round(abs(self.flat(one.a)[k] - self.flat(one.b)[k]) / self.k, 6)

    def words(self, one):
        return (DIA if one.round and one.sign else "") + number(self.value(one), self.part.unit, self.look)

    def long(self, one):
        """A dimension beside the view: two extension lines, a line with arrows, and the number."""
        s, look = self.s, self.look
        level = one.side in ("below", "above")
        turned = lambda u, v: (u, v) if level else (v, u)
        way = 1 if one.side in ("above", "right") else -1
        box = self.box()
        edge = {"below": box[1], "above": box[3], "left": box[0], "right": box[2]}[one.side]
        # Level numbers at lines that stand need more room between the lines.
        most = 0 if level or not (look["words"] == "gap" and look["upright"]) else max(s.wide(self.words(o)) for o in self.asked if isinstance(o, Long) and o.side == one.side)
        at = edge + way * (max(look["first"], most / 2 + 8) + one.row * max(look["step"], most + 5))
        p, q = sorted((self.flat(one.a), self.flat(one.b)), key=lambda p: p[0 if level else 1])
        a, b = (p[0], q[0]) if level else (p[1], q[1])
        value, words = self.value(one), self.words(one)
        for r in (p, q):
            u, v = self.start(r, one.side, way, level)
            s.line(*turned(u, v), *turned(u, at + way * look["over"]), look["thin"])
        size, long, thin = look["size"], s.wide(words), look["thin"]
        gap = look["words"] == "gap"
        lying = gap and (level or look["upright"])  # the words are level, else they run along the line
        takes = long if level or not lying else size
        room = b - a - (2 * look["arrow"] if look["arrows"] != "slash" else 0)
        ahead = 0 if level else 90
        if room >= takes + 5:
            ends = (a, ahead + 180), (b, ahead)
            m = (a + b) / 2
            if gap:
                s.line(*turned(a, at), *turned(m - takes / 2 - 3, at), thin)
                s.line(*turned(m + takes / 2 + 3, at), *turned(b, at), thin)
            else:
                s.line(*turned(a, at), *turned(b, at), thin)
        else:  # no room: the arrows come from outside, and the words stand behind the one that is farther from the middle
            ends = (a, ahead), (b, ahead + 180)
            middle = (box[0] + box[2]) / 2 if level else (box[1] + box[3]) / 2
            out = -1 if (a + b) / 2 < middle - 1 else 1
            tail = 2.2 * look["arrow"]
            here, there = (b, a) if out > 0 else (a, b)
            s.line(*turned(there, at), *turned(there - out * tail, at), thin)
            s.line(*turned(here, at), *turned(here + out * tail, at), thin)
            if not gap or look["arrows"] == "slash":
                s.line(*turned(a, at), *turned(b, at), thin)
            m = here + out * (tail + 3 + takes / 2)
        for u, angle in ends:
            s.tip(*turned(u, at), angle)
        off = 0 if gap or room < takes + 5 else CAP / 2 * size + 2.5  # from the line to the middle of the words
        if lying or level:
            x, y = turned(m, at)
            x, y, turn = x - long / 2, y + off - CAP / 2 * size, 0
        else:
            x, y, turn = at - off + CAP / 2 * size, m - long / 2, 90
        put = s.put(x, y, words, turn=turn)
        s.is_size(words, value, "diameter" if one.round else "length", put, {"points": [s.shown(*p), s.shown(*q)]}, [turned(a, at), turned(b, at)], turn=turn)

    def round(self, one, rows, nth):
        """A leader from the round to a place above the view, and its words there. `rows`: dimension lines above the view."""
        s, look, rod, unit = self.s, self.look, one.rod, self.part.unit
        box, size = self.box(), look["size"]
        shown = one.wide or rod
        (x, y), r = self.flat(rod.point(rod.a)), shown.d / 2 * self.k
        sign = 1 if one.way == "right" else -1
        lines = [[(f"{one.count}X " if one.count > 1 else "") + DIA + number(rod.d, unit, look) + (f" {look['through']}" if one.through else "")]]
        if one.wide:
            lines.append([f"{CBORE} {DIA}{number(one.wide.d, unit, look)}", f"{DEEP} {number(one.wide.b - one.wide.a, unit, look)}"])
        # The bend lies above the view, a little to the side of the round. A later one on the same side stands lower beside the view.
        up = box[3] + (look["first"] + (rows - 1) * look["step"] if rows else 0) + look["lift"] + (len(lines) - 1) * 1.5 * size
        bend = (x + sign * max(0.55 * (up - y), r * 0.8), up)
        if nth:
            bend = ((box[2] if sign > 0 else box[0]) + sign * look["first"] / 2, box[3] - r * 0.4)
        far = math.dist(bend, (x, y))
        way = (bend[0] - x) / far, (bend[1] - y) / far
        tip = x + r * way[0], y + r * way[1]
        end = bend[0] + sign * look["shoulder"], bend[1]
        s.line(*tip, *bend, look["thin"])
        s.line(*bend, *end, look["thin"])
        s.tip(*tip, math.degrees(math.atan2(-way[1], -way[0])))
        space = 0.5 * size
        long = max(sum(s.wide(w) for w in line) + space * (len(line) - 1) for line in lines)
        left = end[0] + 3 if sign > 0 else end[0] - 3 - long
        rounds = {"circle": [*s.shown(x, y), round(rod.d / 2 * self.k, 2)]}
        for i, line in enumerate(lines):
            u, v = left, end[1] - CAP / 2 * size - i * 1.5 * size
            for j, words in enumerate(line):
                put = s.put(u, v, words)
                u += s.wide(words) + space
                if i == 0:
                    s.is_size(words, rod.d, "diameter", put, rounds, count=one.count)
                else:
                    wider = {"circle": [*s.shown(x, y), round(one.wide.d / 2 * self.k, 2)]}
                    s.is_size(words, *((one.wide.d, "diameter") if j == 0 else (one.wide.b - one.wide.a, "depth")), put, wider)
