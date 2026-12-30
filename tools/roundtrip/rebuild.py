"""Builds simple parts from a read drawing (#8): plates and stepped blocks with holes and windows, and turned parts. It
gets only what read.mjs found in the PDF: the shape from the outlines, every size from the numbers that were read.
Anything else ends with NotBuilt and its reason. Third-angle projection. Original code."""

import math
from itertools import groupby

from corners import outline, spot
from explain import explained, hidden_too
from left_over import no_line_beyond, no_open_side, no_other_view
from linework import NotBuilt, View, near, outer_loop, views_of, whole
from places import RUNS, Solver, depth_of, roles
from score import circle
from shape import VIEWS
from windows import crossings, goes_through, windows_of

BODY = "Built"


class Script:
    """The commands for solidcraft-cli, one body after the other."""

    def __init__(self):
        self.steps, self.count = [], 0

    def sketch(self, curves):
        self.count += 1
        name = f"S{self.count}"
        self.steps.append(("sketch.create", {"plane": "XY", "name": name}))
        for kind, *c in curves:
            if kind == "line":
                self.steps.append(("sketch.line", {"points": [c[0], c[1]], "infer": False}))
            elif kind == "arc":
                self.steps.append(("sketch.arc.three_point", {"start": c[1], "through": middle_of(*c), "end": c[2]}))
            else:
                self.steps.append(("sketch.circle.center", {"center": c[0], "radius": c[1]}))
        self.steps.append(("sketch.finish", {}))
        return name

    def body(self, curves, low, high, view):
        """A body with this outline in the paper's directions of a view, from `low` to `high` along the way it looks."""
        name = f"{BODY}{self.count}"
        self.steps.append(("solid.extrude", {"sketch": self.sketch(curves), "profiles": "all", "distance": high - low, "operation": "new", "body_name": name}))
        rows = [[0.0] * 4 for _ in range(3)]
        for column, (axis, sign) in enumerate(VIEWS[view]):
            rows[axis][column] = float(sign)
        axis, sign = VIEWS[view][2]
        rows[axis][3] = sign * low
        self.steps.append(("solid.move", {"bodies": [name], "matrix": rows}))
        return name

    def combine(self, target, tool, how):
        self.steps.append(("solid.combine", {"target": target, "tools": [tool], "operation": how}))


def middle_of(centre, start, end, clockwise):
    """The middle of an arc. With it the arc meets both ends, also when rounded numbers put them a little off the round."""
    a, b = (math.atan2(p[1] - centre[1], p[0] - centre[0]) for p in (start, end))
    turn = (a - b if clockwise else b - a) % (2 * math.pi)
    at, r = a + turn / 2 * (-1 if clockwise else 1), (math.dist(start, centre) + math.dist(end, centre)) / 2
    return [centre[0] + r * math.cos(at), centre[1] + r * math.sin(at)]


def polygon(points):
    return [("line", list(p), list(q)) for p, q in zip(points, points[1:] + points[:1]) if math.dist(p, q) > 1e-6]


def build(got):
    """(kind, commands, name of the body) for what read.mjs gives, or NotBuilt."""
    if got.get("error") or got["read"]["state"] != "read":
        raise NotBuilt("the drawing was not read")
    if got["projection"] != "third":
        raise NotBuilt("the sheet does not name its projection")
    if got.get("more"):
        raise NotBuilt("too many kinds of lines on one sheet")
    views = [without_marks(v) for v in views_of(got)]
    no_other_view(got, views)
    side = turned_view(views)
    if side:
        return turned(got, side, [v for v in views if v is not side])
    return prism(got, views)


# --- turned parts


def without_marks(v):
    """An end view without the marks of a section line, which stand outside of its circle but may touch it."""
    c = max(v.arcs, key=lambda c: c["radius"], default=None)
    beyond = lambda x, y: abs(y - c["centre"][1]) > c["radius"] - 0.5 and abs(x - c["centre"][0]) < c["radius"]
    if c and whole(c) and v.lines and all(beyond(*a) and beyond(*b) and beyond((a[0] + b[0]) / 2, (a[1] + b[1]) / 2) for a, b in v.lines):
        clean = View([], v.arcs)
        clean.dashed, clean.middles = v.dashed, v.middles
        return clean
    return v


def turned_view(views):
    """The view of a turned part from its side: no arcs in it, and nothing but circles about one middle in the others."""
    flat = [v for v in views if not v.arcs]
    if len(flat) != 1 or len(views) > 3:
        return None
    for v in views:
        if v is flat[0]:
            continue
        middle = v.arcs[0]["centre"]
        if v.lines or not all(whole(c) and math.dist(c["centre"], middle) < 0.6 for c in v.arcs) or not near((v.y0 + v.y1) / 2, (flat[0].y0 + flat[0].y1) / 2, 1):
            return None
    return flat[0]


def turned(got, side, ends):
    middle = (side.y0 + side.y1) / 2
    side.role = "front"
    solver = Solver(got, [side])
    solver.solve()
    known = []
    for s in solver.sizes:
        if s["kind"] != "diameter":
            continue
        c = circle(*s["points"])
        if not c or not near(c[1], middle, 1):
            raise NotBuilt("a diameter off the middle of a turned part")
        known.append((c[2], s["value"] / 2))
    if not known:
        raise NotBuilt("no diameters, so it is no turned part" if not ends else "a diameter without a size")

    known.sort()
    if any(r > s + 1e-6 for (_, r), (_, s) in zip(known, known[1:])):
        raise NotBuilt("two diameters too close to tell apart")
    shown = set()

    def radius(on_page):
        best = min(known, key=lambda k: abs(k[0] - on_page))
        if not near(best[0], on_page, 0.6):
            raise NotBuilt("a diameter without a size")
        shown.add(best[1])
        return best[1]

    def along(a, b, place):
        """The true radius of a side at a true place: only its two ends have a size, a cone runs straight between them."""
        r, s = radius(middle - a[1]), radius(middle - b[1])
        x, y = (solver.true(side, 0, p[0])[1] for p in (a, b))
        return r if r == s else r + (s - r) * (place - x) / (y - x)

    hatch = [1 for group in got["drawn"] for a, b, dash in group["lines"] if not dash and near(abs(a[0] - b[0]), abs(a[1] - b[1]), 0.1) and math.dist(a, b) > 0.7
             and all(side.x0 - 1 < p[0] < side.x1 + 1 and side.y0 - 1 < p[1] < side.y1 + 1 for p in (a, b)) and [a, b] not in [list(x) for x in side.lines]]
    upper = [tuple(sorted((a, b))) for a, b in side.lines if min(a[1], b[1]) < middle - 0.5 and max(a[1], b[1]) < middle + 0.5]
    stops = []
    for a, b in side.lines:
        for p in (a, b):
            if not any(near(p[0], x) for x in stops):
                stops.append(p[0])
    stops.sort()
    outer, hollows, at_axis = [], [], []
    for low, high in zip(stops, stops[1:]):
        at = (low + high) / 2
        rims = []
        for a, b in upper:
            if a[0] < at < b[0]:
                rims.append((middle - (a[1] + (b[1] - a[1]) * (at - a[0]) / (b[0] - a[0])), a, b))
        rims.sort()
        if not rims:
            raise NotBuilt("a turned part with a gap in its outline")
        if len(rims) > 1 and not hatch:
            raise NotBuilt("a hollow without a hatched section")
        span = [solver.true(side, 0, x)[1] for x in (low, high)]
        rims = [[along(a, b, x) for x in span] for _, a, b in rims]
        outer += [(span[0], rims[-1][0]), (span[1], rims[-1][1])]
        # From the outside to the axis, material and hollow take turns.
        for i in range(len(rims) - 2, -1, -2):
            floor = rims[i - 1] if i else (0.0, 0.0)
            at_axis += [] if i else [low]
            hollows.append([(span[0], floor[0]), (span[0], rims[i][0]), (span[1], rims[i][1]), (span[1], floor[1])])
    if {r for _, r in known} - shown:
        raise NotBuilt("a diameter that the side view does not show")
    solver.all_reached()
    each_depth_is_a_bore(solver, hollows)
    open_ends = len(at_axis) == len(stops) - 1
    if any(s["words"] == "THRU" for s in solver.sizes) and not open_ends:
        raise NotBuilt("THRU at a turned part without a bore from end to end")
    for v in ends:
        v.role = "left" if v.x1 < side.x0 else "right"
    no_line_beyond(got, [side, *ends], bool(hatch))
    script = Script()
    contour = [(outer[0][0], 0.0), *outer, (outer[-1][0], 0.0)]
    for k, points in enumerate([contour, *hollows]):
        name = script.sketch(polygon(points))
        script.steps.append(("solid.revolve", {"sketch": name, "profiles": "all", "axis": "X", "operation": "cut" if k else "new", **({} if k else {"body_name": BODY})}))
    return "turned part", script.steps, BODY


def each_depth_is_a_bore(solver, hollows):
    """A depth has to be how far a bore goes from an end of the part where it is open. The part goes by the lengths."""
    side = solver.views[0]
    left, right = (solver.true(side, 0, x)[1] for x in (side.x0, side.x1))
    bore = [(h[1], h[2]) for h in hollows if h[0][1] == 0 and h[3][1] == 0]
    seen = []  # the bore from each end, as far as it hangs together: [(place, diameter)]
    for end, pieces in ((left, bore), (right, [(q, p) for p, q in reversed(bore)])):
        path, at = [], end
        for p, q in pieces:
            if not near(p[0], at, 1e-6):
                break
            path, at = path + [(p[0], 2 * p[1]), (q[0], 2 * q[1])], q[0]
        seen.append((end, path))

    def fits(d, wide):
        """From one of the ends, the first piece with this diameter."""
        first = [(end, next((list(g) for same, g in groupby(path, key=lambda p: near(p[1], wide, 1e-6)) if same), None)) for end, path in seen]
        return any(g and near(abs(g[-1][0] - end), depth_of(d), 1e-6) for end, g in first)

    for d in solver.depths:
        if not any(fits(d, s["value"]) for s in solver.sizes if s["kind"] == "diameter" and math.dist(s["at"], d["at"]) < 1):
            raise NotBuilt("a depth that no hole of the part has")


# --- plates and stepped blocks


def prism(got, views):
    front = roles(views)
    if len(views) < 2:
        raise NotBuilt("only one view")
    solver = Solver(got, views)
    rounds = {id(v): solver.round_sizes(v) for v in views}
    solver.all_used()
    for v in views:
        for arc, r, *_ in rounds[id(v)]:
            if not whole(arc):
                solver.touch(v, arc, r)
    solver.solve()
    loops = {id(v): outer_loop(v) for v in views}
    # Two posts seen from two sides look like four: only a view of the third direction says which places belong together.
    ways = lambda some: {VIEWS[v.role][2][0] for v in some}
    if len(ways(v for v in views if not is_box(loops[id(v)]))) > 1 and len(ways(views)) < 3:
        raise NotBuilt("two outlines, and no third view that says what belongs together")
    no_open_side(views, loops)
    script = Script()
    body = None
    stepped = 0
    for v in views:
        if v is not front and is_box(loops[id(v)]):
            continue
        low, high = reach(solver, views, v)
        name = script.body(outline(solver, v, loops[id(v)], rounds[id(v)]), low, high, v.role)
        if body:
            script.combine(body, name, "intersect")
        body = body or name
        stepped += v is not front
    floors, holes, deep = [], [], set()
    for v in views:
        loop = loops[id(v)]
        used = [loop] if isinstance(loop, dict) else [arc for _, arc, _ in loop if arc]
        windows = windows_of(v, loop)
        used += [arc for w in windows for arc in w.arcs]
        inside = [r for r in rounds[id(v)] if not any(r[0] is u for u in used)]
        explained(solver, views, loops, v, [line for w in windows for line in w.lines])
        for arc, r, words, depth in inside:
            if not whole(arc):
                raise NotBuilt("a round inside of a view that is no hole and no slot")
            low, high = bore(solver, views, loops, v, arc, words, depth)
            script.combine(body, script.body([("circle", spot(solver, v, arc["centre"]), r)], low, high, v.role), "cut")
            if depth is not None:
                floors.append((v, low))
                deep.add((r, depth))
        for w in windows:
            goes_through(solver, views, loops, v, w, windows)
            low, high = reach(solver, views, v)
            script.combine(body, script.body(outline(solver, v, w.loop, rounds[id(v)]), low - 1, high + 1, v.role), "cut")
            holes.append((v, [p for p, _, _ in w.loop]))
    hidden_too(solver, views, loops, [(*VIEWS[v.role][2], floor, reach(solver, views, v)) for v, floor in floors], holes)
    if any(depth is not None and (r, depth) not in deep for all_ in rounds.values() for _, r, _, depth in all_):
        raise NotBuilt("a depth that no hole of the part has")
    solver.all_reached()
    no_line_beyond(got, views, False)
    return "stepped block" if stepped or not is_box(loops[id(front)]) and not any(v.arcs for v in views) else "plate", script.steps, body


def is_box(loop):
    return not isinstance(loop, dict) and len(loop) == 4 and all(arc is None and min(abs(p[k] - loop[(i + 1) % 4][0][k]) for k in (0, 1)) < 0.1 for i, (p, arc, _) in enumerate(loop))


def reach(solver, views, view):
    """From where to where the part goes along the way that a view looks, counted towards the eye."""
    axis, sign = VIEWS[view.role][2]
    for w in views:
        for k in (0, 1):
            if RUNS[w.role][k][0] == axis:
                ends = [solver.true(w, k, e)[1] for e in ((w.x0, w.x1) if k == 0 else (w.y0, w.y1))]
                return sorted(sign * e for e in ends)
    raise NotBuilt("a direction that no view shows")


def walls(solver, views, loops, view, p):
    """For each other view that shows the depth under a point p: (view, which way of the paper, the crossings)."""
    deep = VIEWS[view.role][2][0]
    for w in views:
        for k in (0, 1):
            axis, sign = RUNS[w.role][k]
            if w is view or RUNS[w.role][1 - k][0] != deep:
                continue
            mine = next(j for j in (0, 1) if RUNS[view.role][j][0] == axis)
            _, along = solver.on(view, mine, p[mine])
            low = (w.x0 if sign > 0 else w.x1) if k == 0 else (w.y0 if sign > 0 else w.y1)
            yield w, 1 - k, crossings(loops[id(w)], k, low + sign * along), low + sign * along


def bore(solver, views, loops, view, arc, words, depth):
    """From where to where a hole goes, counted towards the eye."""
    if words and words != "THRU" or not words and depth is None:
        raise NotBuilt("a circle that is neither THRU nor has a depth")
    low, high = reach(solver, views, view)
    sign = VIEWS[view.role][2][1]
    tops = []
    for w, k, at, _ in walls(solver, views, loops, view, arc["centre"]):
        if len(at) > 2:
            raise NotBuilt("a hole through one wall or through more")
        if len(at) == 2:
            tops.append(max(sign * solver.true(w, k, e)[1] for e in at))
    if depth is None:
        return low - 1, high + 1
    top = min(tops, default=high)
    return top - depth, high + 1
