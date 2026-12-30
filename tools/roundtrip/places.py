"""True places from the read sizes (#8): each line and middle of the views gets its place along x, y or z only from the
numbers that were read, walking from one to the next. The scale of the paper is never used for a size. Original code."""

import math

from linework import NotBuilt, end_of, near, whole
from score import circle

AGREE = 0.004  # mm: two ways to one place may differ by this, from rounding on the sheet
# For each view: which axis runs along the paper's x and y, and its sign to the right and down.
RUNS = {"front": ((0, 1), (1, -1)), "above": ((0, 1), (2, 1)), "right": ((2, -1), (1, -1)), "left": ((2, 1), (1, -1)), "below": ((0, 1), (2, -1))}


def roles(views):
    """Gives each view its place in third-angle projection: above, below, left or right of the front view."""
    if len(views) == 1:
        views[0].role = "front"
        return views[0]
    same_x = lambda a, b: near(a.x0, b.x0, 1) and near(a.x1, b.x1, 1)
    same_y = lambda a, b: near(a.y0, b.y0, 1) and near(a.y1, b.y1, 1)
    fits = [v for v in views if all(v is w or same_x(v, w) or same_y(v, w) for w in views)]
    if len(views) > 2 and len(fits) > 1:  # all in one column or one row: the front view is the one in the middle
        fits = [v for v in fits if len({(w.x0 > v.x1, w.x1 < v.x0, w.y0 > v.y1, w.y1 < v.y0) for w in views if w is not v}) == len(views) - 1]
    if len(views) == 2 and fits:
        a, b = views
        front = (a if a.y0 > b.y0 else b) if same_x(a, b) else (a if a.x0 < b.x0 else b)
    elif len(fits) == 1:
        front = fits[0]
    else:
        raise NotBuilt("views that do not line up with one front view")
    front.role = "front"
    for w in views:
        if w is not front:
            w.role = ("above" if w.y1 < front.y0 else "below") if same_x(w, front) else ("right" if w.x0 > front.x1 else "left")
    if len({w.role for w in views}) < len(views):
        raise NotBuilt("two views on the same side")
    return front


def place_on(view, k, value):
    """(axis, how far from the lowest end of the part) of a place on the page along the paper's x (k = 0) or y (k = 1)."""
    axis, sign = RUNS[view.role][k]
    low = (view.x0 if sign > 0 else view.x1) if k == 0 else (view.y0 if sign > 0 else view.y1)
    return axis, (value - low) * sign


def depth_of(note):
    """The number in a note such as "x 9 DEEP"."""
    return float("".join(x for x in note["text"] if x.isdigit() or x == "."))


class Solver:
    """Places of the page in points along each axis, tied together by the sizes that were read."""

    def __init__(self, got, views):
        self.views = views
        self.zero = {}
        front = next(v for v in views if v.role == "front")
        self.start = {0: front.x0, 1: front.y1}
        self.marks = [[], [], []]  # per axis: places on the page, counted from the lowest end of the part
        self.steps = [[], [], []]
        self.sizes = [s for s in got["read"]["sizes"] if s["kind"] != "note" and s["value"] is not None and s["points"]]
        self.radii = []  # (view, arc, radius) of the arcs whose size was read
        self.used = []  # the sizes of rounds that belong to an arc of a view
        self.depths = [s for s in got["read"]["sizes"] if s["kind"] == "note" and s["about"] == "depth"]
        self._lengths()

    def on(self, view, k, value):
        """A place on the page along the paper's x (k = 0) or y (k = 1) of a view, counted along its axis."""
        return place_on(view, k, value)

    def mark(self, axis, value):
        for i, m in enumerate(self.marks[axis]):
            if near(m, value, 0.5):
                return i
        self.marks[axis].append(value)
        return len(self.marks[axis]) - 1

    def _lengths(self):
        for s in self.sizes:
            if s["kind"] != "length":
                continue
            p, q = s["points"]
            k = 0 if near(p[1], q[1], 0.3) else 1 if near(p[0], q[0], 0.3) else None
            if k is None:
                raise NotBuilt("a length that lies aslant")
            view = self._of(p, q, k)
            axis, a = self.on(view, k, p[k])
            _, b = self.on(view, k, q[k])
            self.steps[axis].append((self.mark(axis, a), self.mark(axis, b), s["value"] * (1 if b > a else -1)))

    def _of(self, p, q, k):
        """The view that a length belongs to: both of its ends stand at a line or a middle of it."""
        def lines_at(v, value):
            return any(near(a[k], b[k], 0.05) and near(a[k], value, 0.4) for a, b in v.lines + v.dashed + v.middles) or any(near(c["centre"][k], value, 0.4) for c in v.arcs) or any(near(e[k], value, 0.4) for a, b in v.lines for e in (a, b))
        away = lambda v: max(0, v.y0 - p[1], p[1] - v.y1) if k == 0 else max(0, v.x0 - p[0], p[0] - v.x1)
        fits = [v for v in self.views if lines_at(v, p[k]) and lines_at(v, q[k])]
        if not fits:
            raise NotBuilt("a length that belongs to no view")
        return min(fits, key=away)

    def touch(self, view, c, value):
        """A round that runs smoothly into a straight side: its middle lies one radius beside it."""
        ends = [end_of(c, 0), end_of(c, c["sweep"])]
        for a, b in view.lines:
            for k in (0, 1):
                if not near(a[k], b[k], 0.05) or not near(abs(a[k] - c["centre"][k]), c["radius"], 0.3):
                    continue
                if any(math.dist(e, p) < 0.8 for e in ends for p in (a, b)):
                    axis, side = self.on(view, k, a[k])
                    _, middle = self.on(view, k, c["centre"][k])
                    self.steps[axis].append((self.mark(axis, side), self.mark(axis, middle), value if middle > side else -value))

    def _middle_line(self):
        """Where no size runs along an axis, the part lies evenly about one middle, and that is the place to count from.
        A round with another middle still has no size then."""
        for v, c, _ in self.radii:
            for k in (0, 1):
                axis, value = self.on(v, k, c["centre"][k])
                if not self.marks[axis]:
                    self.mark(axis, value)

    def solve(self):
        self._middle_line()
        self.at = []
        for axis in range(3):
            marks, steps = self.marks[axis], self.steps[axis]
            at = {0: 0.0} if marks else {}
            grown = True
            while grown:
                grown = False
                for a, b, step in steps:
                    if a in at and b not in at:
                        at[b], grown = at[a] + step, True
                    elif b in at and a not in at:
                        at[a], grown = at[b] - step, True
                    elif a in at and abs(at[a] + step - at[b]) > AGREE:
                        raise NotBuilt("sizes that do not add up")
            self.at.append(at)

    def true(self, view, k, value):
        """(axis, true place) of a place on the page, or NotBuilt when no read size leads there."""
        axis, value = self.on(view, k, value)
        for i, m in enumerate(self.marks[axis]):
            if near(m, value, 0.5) and i in self.at[axis]:
                return axis, self.at[axis][i]
        for v, c, r in self.radii:  # the outermost point of a round: its middle and one radius
            for j in (0, 1):
                for sign in (1, -1):
                    turn = (math.pi / 2 * (j + (0 if sign > 0 else 2)) - c["from"]) % (2 * math.pi)
                    if RUNS[v.role][j][0] != axis or turn > c["sweep"] + 0.01 or not near(self.on(v, j, c["centre"][j] + sign * c["radius"])[1], value, 0.5):
                        continue
                    middle = self.on(v, j, c["centre"][j])[1]
                    for i, m in enumerate(self.marks[axis]):
                        if near(m, middle, 0.5) and i in self.at[axis]:
                            return axis, self.at[axis][i] + sign * RUNS[v.role][j][1] * r
        raise NotBuilt("a place without a size")

    def round_sizes(self, view):
        """The size of each circle and arc of a view: [(arc, radius, words, depth)], from the numbers that were read."""
        out, given, found = [], [], {}
        for s in self.sizes:
            if s["kind"] not in ("diameter", "radius"):
                continue
            c = circle(*s["points"]) if len(s["points"]) == 3 else None
            mine = c and min((a for a in view.arcs if math.dist(a["centre"], c[:2]) < 1 and near(a["radius"], c[2], 1)), key=lambda a: math.dist(a["centre"], c[:2]) + abs(a["radius"] - c[2]), default=None)  # the two rounds of a thin wall are both near
            if mine:
                self.used.append(id(s))
                deep = [d for d in self.depths if math.dist(d["at"], s["at"]) < 1]
                given.append((mine, s, depth_of(deep[0]) if deep else None))
        for a in view.arcs:
            fits = [g for g in given if near(g[0]["radius"], a["radius"], 0.12)]
            same = [g for g in fits if g[0] is a] or fits
            if not same:
                raise NotBuilt("a circle without a size" if whole(a) else "a round without a size")
            if len({(g[1]["value"], g[1]["words"], g[2]) for g in same}) > 1:
                raise NotBuilt("two sizes for one round")
            arc, s, depth = same[0]
            if arc is not a and s["count"] < 2 and math.dist(arc["centre"], a["centre"]) > 0.3:  # two arcs of one circle share it
                raise NotBuilt("a round without a size")
            like = (s["kind"], s["value"], s["words"], depth)
            spots = found.setdefault(like, [])  # [middle, how many arcs]: arcs of one circle are one round
            spot = next((p for p in spots if math.dist(a["centre"], p[0]) <= 0.3), None)
            if spot:
                spot[1] += 1
            else:
                spots.append([a["centre"], 1])
            out.append((a, s["value"] / (2 if s["kind"] == "diameter" else 1), s["words"], depth))
            self.radii.append((view, a, out[-1][1]))
        for like, spots in found.items():
            said = sum(g[1]["count"] for g in given if (g[1]["kind"], g[1]["value"], g[1]["words"], g[2]) == like)
            # 2X R can mean the two arcs of one circle: only a radius, and only when each middle has as many arcs
            by_arcs = like[0] == "radius" and len({n for _, n in spots}) == 1 and said == sum(n for _, n in spots)
            if said != len(spots) and not by_arcs:
                raise NotBuilt("a round size that counts more or fewer rounds than the view shows")
        return out

    def all_reached(self):
        """Every length has to lead to a place that the part goes by, or say once more how far two of them are apart."""
        if any(i not in at for steps, at in zip(self.steps, self.at) for a, b, _ in steps for i in (a, b)):
            raise NotBuilt("a size that no place of the part goes by")

    def all_used(self):
        """Every diameter and radius that was read has to belong to a round that is seen."""
        if any(s["kind"] in ("diameter", "radius") and id(s) not in self.used for s in self.sizes):
            raise NotBuilt("a diameter or radius of a round that only dashed lines show")
