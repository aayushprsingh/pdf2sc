"""Does the built part look like its drawing (#8)? The part is drawn once more, in the views of the sheet, and every line
of the one has to lie on a line of the other over its whole length: seen on seen, hidden on hidden, a middle line along
its own round. And both ends of every size that was read have to be there, that far apart. So a part that is another one
ends with NotBuilt, which names what is left over or missing. It gets only what read.mjs found and what was built from
it, never the STEP file. The page's points are used to compare, never for a size. Plane geometry of our own. Original code."""

import math

from cad import run
from linework import NotBuilt, near, views_of, whole
from places import AGREE, RUNS, place_on, roles
from rebuild import turned_view, without_marks
from score import circle
from shape import VIEWS

NEAR = 0.7  # points: two lines at one place
STEP = 1.5  # points from one place that is looked at to the next
ENDS = 1.2  # points at both ends of a line that are not looked at
BEYOND = 7  # points that a middle line goes on past its round: 2 mm on our sheets
SHARE = 0.4  # of its radius: some programs draw it longer at a large round
UNLIKE = "the built part does not look like the drawing"
CALLED = {"front": "the front view", "above": "the view from above", "below": "the view from below", "left": "the view from the left", "right": "the view from the right"}


class Lines:
    """Straight and round lines of one view, in points of the page."""

    def __init__(self, lines=(), arcs=()):
        self.lines, self.arcs = [(a, b) for a, b in lines if math.dist(a, b) > 0.05], list(arcs)

    def has(self, p):
        return any(beside(p, a, b) < NEAR for a, b in self.lines) or any(abs(math.dist(p, c["centre"]) - c["radius"]) < NEAR and on_arc(p, c) for c in self.arcs)

    def places(self):
        """Places on all lines, one every STEP, but none near an end."""
        for a, b in self.lines:
            for t in steps(math.dist(a, b)):
                yield (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
        for c in self.arcs:
            for t in steps(c["radius"] * c["sweep"]):
                at = c["from"] + c["sweep"] * t
                yield (c["centre"][0] + c["radius"] * math.cos(at), c["centre"][1] + c["radius"] * math.sin(at))


def steps(long):
    """Shares of a line of this length: its middle, or places between its ends."""
    if long <= 2 * ENDS + STEP:
        return [0.5]
    n = math.ceil((long - 2 * ENDS) / STEP)
    return [(ENDS + (long - 2 * ENDS) * i / n) / long for i in range(n + 1)]


def beside(p, a, b):
    """How far a point is from a straight line with two ends."""
    long = math.dist(a, b)
    t = min(1, max(0, ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / long ** 2))
    return math.dist(p, (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t))


def on_arc(p, c):
    if whole(c):
        return True
    slack = NEAR / c["radius"]
    return (math.atan2(p[1] - c["centre"][1], p[0] - c["centre"][0]) - c["from"] + slack) % (2 * math.pi) < c["sweep"] + 2 * slack


def drawn(got, view):
    """(seen, hidden, middle lines) of a view of the sheet."""
    inside = lambda p: view.x0 - 1 < p[0] < view.x1 + 1 and view.y0 - 1 < p[1] < view.y1 + 1
    hidden, middles = Lines(), Lines()
    for group in got["drawn"]:
        into = middles if group.get("chain") else hidden
        into.lines += [(a, b) for a, b, dash in group["lines"] if dash and inside(a) and inside(b) and math.dist(a, b) > 0.05]
        into.arcs += [c for c in group["arcs"] if c["dash"] and inside(c["centre"])]
    return Lines(view.lines, view.arcs), hidden, middles


class Built:
    """The lines of one view of the built part, in points of the page."""

    def __init__(self, shot, view, scale):
        (x0, y0), (x1, y1) = shot["boundary_mm"]["min"], shot["boundary_mm"]["max"]
        self.middle, self.at, self.scale = ((x0 + x1) / 2, (y0 + y1) / 2), ((view.x0 + view.x1) / 2, (view.y0 + view.y1) / 2), scale
        self.view = view
        self.seen, self.hidden = Lines(), Lines()
        # Where a round runs into a side without a bend. A sheet may leave such a line out.
        self.smooth, self.smooth_hidden = Lines(), Lines()
        self.places = [set(), set()]  # mm along the paper's x and y: where a line ends, or a round has its middle or its side
        self.rounds = []  # (middle in mm, radius in mm)
        for line in shot["lines"]:
            for piece in line["pieces"]:
                sees, bends = piece["visibility"] == "visible", not line["source"].get("tangent")
                into = (self.seen if sees else self.hidden) if bends else (self.smooth if sees else self.smooth_hidden)
                for step in piece["path"]:
                    self._add(step, into)

    def place(self, p):
        return (self.at[0] + (p[0] - self.middle[0]) * self.scale, self.at[1] - (p[1] - self.middle[1]) * self.scale)

    def _add(self, step, into):
        if step["type"] == "line":
            a, b = self.place(step["a"]), self.place(step["b"])
            into.lines += [(a, b)] if math.dist(a, b) > 0.05 else []
            for k in (0, 1):
                self.places[k] |= {step["a"][k], step["b"][k]}
            return
        # The page's y goes down, so the way round changes.
        centre, r, low = step["center"], step["radius"], min(step["start"], step["start"] + step["sweep"])
        into.arcs.append({"centre": self.place(centre), "radius": r * self.scale, "from": -low - abs(step["sweep"]), "sweep": abs(step["sweep"])})
        self.rounds.append((centre, r))
        for k in (0, 1):
            self.places[k] |= {centre[k] - r, centre[k], centre[k] + r}

    def any(self, p):
        return any(lines.has(p) for lines in (self.seen, self.hidden, self.smooth, self.smooth_hidden))

    def apart(self, k, ends, value):
        """Are there two places along the paper's k, at these ends of a size, that are as far apart as it says?"""
        spots = [[v for v in self.places[k] if near(self.place((v, v))[k], e, 0.9)] for e in ends]
        return any(abs(abs(a - b) - value) <= 1.5 * AGREE for a in spots[0] for b in spots[1])

    def round(self, c, radius):
        """Is there a round at this circle of the page (x, y, radius) with this radius in mm?"""
        return any(math.dist(self.place(o), c[:2]) < 1.5 and abs(r - radius) <= AGREE for o, r in self.rounds)


def shots_of(commands, views, cut):
    """What SolidCraft shows of the built part in each view. `cut`: the front view is a section through the middle."""
    unit = lambda axis, sign: [float(sign) if k == axis else 0.0 for k in range(3)]
    ask = lambda v: ("drawing.view.snapshot", {"view": {"direction": unit(VIEWS[v.role][2][0], -VIEWS[v.role][2][1]), "up": unit(*VIEWS[v.role][1])}, "scale": "1:1", "visual_style": "visible_hidden", "tangent_edges": "show"})
    first, rest = [v for v in views if v.role == "front"], [v for v in views if v.role != "front"]
    steps = [ask(v) for v in rest]
    if cut:  # the half that lies towards the eye is taken away
        far = 10 + 2 * max(abs(x) for name, p in commands if name == "sketch.line" for q in p["points"] for x in q)
        steps.append(("solid.box", {"corner": [-far, -far, 0.0], "length": 2 * far, "width": 2 * far, "height": far, "operation": "cut"}))
    steps += [ask(v) for v in first]
    got = run([*commands, *steps])[len(commands):]
    shots = [*got[:len(rest)], got[-1]]
    return [next(s for w, s in zip(rest + first, shots) if w is v) for v in views]


def look_again(got, kind, commands):
    """NotBuilt when the part that these commands build does not look like the views of the sheet."""
    views = [without_marks(v) for v in views_of(got)]
    side = turned_view(views) if kind == "turned part" else None
    if side:
        for v in views:
            v.role = "front" if v is side else "left" if v.x1 < side.x0 else "right"
    else:
        roles(views)
    sheet = [drawn(got, v) for v in views]
    cut = side is not None and hatched(got, side)
    shots = shots_of(commands, views, cut)
    sizes = [(p, m) for v, shot in zip(views, shots) for p, m in zip(v.size, (b - a for a, b in zip(shot["boundary_mm"]["min"], shot["boundary_mm"]["max"])))]
    scale = max(p for p, _ in sizes) / max(m for _, m in sizes)
    if any(not near(p, m * scale, 1.5) for p, m in sizes):
        raise NotBuilt(f"{UNLIKE}: a view is larger or smaller")
    built = [Built(shot, v, scale) for v, shot in zip(views, shots)]
    # The sheet of a turned part may have no hidden lines at all: each diameter has its size in the side view.
    bare = side is not None and not any(hidden.lines or hidden.arcs for _, hidden, _ in sheet)
    for part, (seen, hidden, middles) in zip(built, sheet):
        where = CALLED[part.view.role]
        if not all(part.seen.has(p) or part.smooth.has(p) for p in seen.places()):
            raise NotBuilt(f"{UNLIKE}: {where} has a line that the part does not have")
        if not all(seen.has(p) for p in part.seen.places()):
            raise NotBuilt(f"{UNLIKE}: {where} lacks a line of the part")
        if not all(part.hidden.has(p) or part.smooth_hidden.has(p) for p in hidden.places()):
            raise NotBuilt(f"{UNLIKE}: {where} has a hidden line that the part does not have")
        if not bare and not (cut and part.view is side) and not all(hidden.has(p) for p in part.hidden.places()):
            raise NotBuilt(f"{UNLIKE}: {where} lacks a hidden line of the part")
        if not all(on_middle(line, part, built, side) for line in middles.lines) or not all(pitch(c, part) for c in middles.arcs):
            raise NotBuilt(f"{UNLIKE}: {where} has a middle line where the part has no round")
    sized(got, built, side)


def hatched(got, side):
    """Has the side view of a turned part the slanted lines of a section?"""
    inside = lambda p: side.x0 - 1 < p[0] < side.x1 + 1 and side.y0 - 1 < p[1] < side.y1 + 1
    own = {(tuple(a), tuple(b)) for a, b in side.lines}
    return any(not dash and near(abs(a[0] - b[0]), abs(a[1] - b[1]), 0.1) and math.dist(a, b) > 0.7 and inside(a) and inside(b) and (tuple(a), tuple(b)) not in own
               for group in got["drawn"] for a, b, dash in group["lines"])


def sized(got, built, side):
    """Both ends of each length that was read are places of the built part, that far apart; each diameter is one of its
    rounds. Two places that look like one on paper are told apart by this."""
    for s in got["read"]["sizes"]:
        if s["kind"] == "note" or s["value"] is None or not s["points"]:
            continue
        if s["kind"] == "length":
            p, q = s["points"]
            k = 0 if near(p[1], q[1], 0.3) else 1
            fits = any(part.apart(k, (p[k], q[k]), s["value"]) for part in built)
        elif side:
            continue  # turned() has already asked for a line of the side view at each diameter
        else:
            c, r = circle(*s["points"]) if len(s["points"]) == 3 else None, s["value"] / (2 if s["kind"] == "diameter" else 1)
            fits = c and any(part.round(c, r) for part in built)
        if not fits:
            raise NotBuilt(f"{UNLIKE}: a size that the part does not have")


def pitch(c, part):
    """Is this the middle line that runs through the middles of three holes or more?"""
    spots = {(round(o[0], 2), round(o[1], 2)) for o, _ in part.rounds}
    return sum(near(math.dist(c["centre"], part.place(o)), c["radius"]) for o in spots) >= 3


def on_middle(line, part, built, side):
    """Does the middle line belong to a round of the built part, and end where that ends? Either it goes through the
    middle of a circle, or it runs between the two sides of a round that another view shows as a circle."""
    a, b = line
    long = math.dist(a, b)
    across = lambda c: abs((c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])) / long
    ends = (a, b)
    for c, r in part.rounds:
        c = part.place(c)
        if across(c) < NEAR and all(math.dist(p, c) < r * part.scale + max(BEYOND, SHARE * r * part.scale) for p in ends):
            return True
    if part.view is side and near(a[1], b[1], 0.1) and near(a[1], (side.y0 + side.y1) / 2):
        return True
    k = 0 if near(a[0], b[0], 0.05) else 1 if near(a[1], b[1], 0.05) else None
    if k is None:
        return False
    axis, at = place_on(part.view, k, a[k])
    along = RUNS[part.view.role][1 - k][0]
    walls = set()
    for other in built:
        if VIEWS[other.view.role][2][0] == along:
            j = next(j for j in (0, 1) if RUNS[other.view.role][j][0] == axis)
            walls |= {round(r * part.scale, 2) for c, r in other.rounds if near(place_on(other.view, j, other.place(c)[j])[1], at)}
    shift = lambda p, off, on: (p[0] + off, p[1] + on) if k == 0 else (p[0] + on, p[1] + off)
    beside_wall = lambda p, r: any(part.any(shift(p, s * r, on)) for s in (1, -1) for on in range(-BEYOND, BEYOND + 1))
    return any(all(beside_wall(p, r) for p in Lines([line]).places()) for r in walls)
