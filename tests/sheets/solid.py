"""How a part of parts.py looks from any side: its edges, which of them something hides, and what a ray meets first. The views and
the pictures of a sheet both come from here, so they can not tell of two different parts. School geometry: a ray runs through
a body in pieces, and what is cut away takes pieces out. Original code, no packages.
"""

import math

from parts import Rod

TINY = 1e-6
# Where the eye stands, and what of a point goes to the right and up in the view.
VIEWS = {
    "front": ((0, -1, 0), (1, 0, 0), (0, 0, 1)),
    "right": ((1, 0, 0), (0, 1, 0), (0, 0, 1)),
    "left": ((-1, 0, 0), (0, -1, 0), (0, 0, 1)),
    "above": ((0, 0, 1), (1, 0, 0), (0, 1, 0)),
}


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]


def unit(a):
    long = math.sqrt(dot(a, a))
    return a[0] / long, a[1] / long, a[2] / long


def go(p, way, t):
    return p[0] + way[0] * t, p[1] + way[1] * t, p[2] + way[2] * t


def slab(p, way, low, high):
    """From where to where a ray runs between two planes, for one of its three numbers."""
    if abs(way) < 1e-12:
        return (-math.inf, math.inf) if low < p < high else None
    a, b = (low - p) / way, (high - p) / way
    return (a, b) if a < b else (b, a)


def pieces(body, p, way):
    """The pieces of a ray that run inside of a body: (from, to)."""
    if isinstance(body, Rod):
        k = body.axis
        between = slab(p[k], way[k], body.a, body.b)
        i, j = [n for n in (0, 1, 2) if n != k]
        u, v, r = p[i] - body.at[0], p[j] - body.at[1], body.d / 2
        a, b, c = way[i]**2 + way[j]**2, u * way[i] + v * way[j], u * u + v * v - r * r
        if a < 1e-12:
            inside = (-math.inf, math.inf) if c < 0 else None
        else:
            root = b * b - a * c
            inside = ((-b - math.sqrt(root)) / a, (-b + math.sqrt(root)) / a) if root > 0 else None
        found = [inside] if inside else []
    else:
        between = slab(p[1], way[1], 0, body.deep)
        corners = body.corners
        sides = list(zip(corners, corners[1:] + corners[:1]))
        if abs(way[0]) + abs(way[2]) < 1e-12:
            within = sum((b > p[2]) != (d > p[2]) and p[0] < a + (p[2] - b) / (d - b) * (c - a) for (a, b), (c, d) in sides) % 2
            found = [(-math.inf, math.inf)] if within else []
        else:
            # How far each corner lies beside the ray; a side that changes its sign is crossed.
            hits = []
            for (a, b), (c, d) in sides:
                e, f = ((x - p[0]) * way[2] - (z - p[2]) * way[0] for x, z in ((a, b), (c, d)))
                if (e > 0) != (f > 0):
                    share = e / (e - f)
                    x, z = a + share * (c - a), b + share * (d - b)
                    hits.append((x - p[0]) / way[0] if abs(way[0]) > abs(way[2]) else (z - p[2]) / way[2])
            hits.sort()
            found = list(zip(hits[::2], hits[1::2]))
    if not between:
        return []
    cut = [(max(a, between[0]), min(b, between[1])) for a, b in found]
    return [(a, b) for a, b in cut if b - a > TINY]


def meets(part, p, way, after=TINY):
    """How far a ray runs until it is inside of the part, or none."""
    adds = [q for body in part.adds for q in pieces(body, p, way)]
    if not adds:
        return None
    cuts = [q for body in part.cuts for q in pieces(body, p, way)]
    ends = sorted({after, *(max(n, after) for q in adds + cuts for n in q if n < math.inf)})
    for a, b in zip(ends, ends[1:]):
        t = (a + b) / 2
        if b - a > TINY and any(u < t < v for u, v in adds) and not any(u < t < v for u, v in cuts):
            return a
    return None


def edges(part, eye):
    """The edges as lines (two points) and rings (middle, axis, radius), and where a round turns away from the eye."""
    lines, rings = [], []
    for body in part.adds + part.cuts:
        if isinstance(body, Rod):
            rings += [(body.point(n), body.axis, body.d / 2) for n in (body.a, body.b)]
            axis = tuple(float(k == body.axis) for k in range(3))
            side = cross(axis, eye)
            if dot(side, side) > 1e-9:
                side = unit(side)
                for r in (body.d / 2, -body.d / 2):
                    lines.append((go(body.point(body.a), side, r), go(body.point(body.b), side, r)))
        else:
            corners = body.corners
            for (a, b), (c, d) in zip(corners, corners[1:] + corners[:1]):
                lines += [((a, 0, b), (c, 0, d)), ((a, body.deep, b), (c, body.deep, d)), ((a, 0, b), (a, body.deep, b))]
    return lines, rings


def seen(part, p, along, eye, near):
    """Does the eye see an edge at p? Its rays start a hair (`near`) to both sides of it."""
    side = unit(cross(along, eye))
    return any(meets(part, go(p, side, n), eye, near) is None for n in (near, -near))


def span(part):
    return max(part.box()[1])


def view(part, name):
    """The lines and rounds of a view as they are drawn: ((x, y), (x, y), seen) and ((x, y), radius, seen)."""
    eye, right, up = VIEWS[name]
    flat = lambda p: (dot(p, right), dot(p, up))
    near = span(part) * 1e-5
    lines, rings = edges(part, eye)
    rounds, flats, lines = {}, [], [(a, b, 0.0) for a, b in lines]
    for middle, axis, r in rings:
        if abs(eye[axis]) < 0.5:
            way = cross(tuple(float(k == axis) for k in range(3)), eye)
            lines.append((go(middle, way, -r), go(middle, way, r), r))  # a round from its side
            continue
        looks = set()
        for turn in (37, 143, 217, 323):
            a = math.radians(turn)
            out = tuple(math.cos(a) * u + math.sin(a) * v for u, v in zip(right, up))
            looks.add(seen(part, go(middle, out, r), cross(out, eye), eye, near))
        assert len(looks) == 1, "a round that is hidden in part is not drawn yet"
        key = tuple(round(n, 6) for n in (*flat(middle), r))
        rounds[key] = rounds.get(key, False) or looks.pop()
    for a, b, r in lines:
        p, q = flat(a), flat(b)
        if math.dist(p, q) > near:
            flats.append((p, q, a, b, r))
    drawn = {}
    for p, q, a, b, r in flats:
        cuts = sorted({0.0, 1.0, *(t for other in flats for t in crossings(p, q, *other[:2]))})
        for s, t in zip(cuts, cuts[1:]):
            if t - s < 1e-6:
                continue
            on = lambda n: tuple(round(u + n * (v - u), 6) + 0.0 for u, v in zip(p, q))
            m = (s + t) / 2
            middle, along = tuple(u + m * (v - u) for u, v in zip(a, b)), tuple(v - u for u, v in zip(a, b))
            bulge = 2 * r * math.sqrt(m * (1 - m))  # the half of a round that is nearer to the eye, and the other one
            looks = any(seen(part, go(middle, eye, n), along, eye, near) for n in {bulge, -bulge})
            key = tuple(sorted((on(s), on(t))))
            drawn[key] = drawn.get(key, False) or looks
    return joined(drawn), [((x, y), r, looks) for (x, y, r), looks in rounds.items()]


def crossings(p, q, a, b):
    """Where on p-q the line a-b crosses it, or ends on it: shares of its length."""
    way, other = (q[0] - p[0], q[1] - p[1]), (b[0] - a[0], b[1] - a[1])
    long = way[0]**2 + way[1]**2
    turn = way[0] * other[1] - way[1] * other[0]
    if abs(turn) > 1e-9:
        t = ((a[0] - p[0]) * other[1] - (a[1] - p[1]) * other[0]) / turn
        return [t] if 1e-6 < t < 1 - 1e-6 else []
    if abs((a[0] - p[0]) * way[1] - (a[1] - p[1]) * way[0]) > 1e-6 * math.sqrt(long):
        return []
    shares = [((x - p[0]) * way[0] + (y - p[1]) * way[1]) / long for x, y in (a, b)]
    return [t for t in shares if 1e-6 < t < 1 - 1e-6]


def joined(drawn):
    """Pieces that go on straight, in the same look, are one line, as a CAD program writes them."""
    left, out = dict(drawn), []
    for key in sorted(drawn):
        if key not in left:
            continue
        looks = left.pop(key)
        a, b = key
        way = (b[0] - a[0], b[1] - a[1])
        found = True
        while found:
            found = False
            for (c, d), other in list(left.items()):
                straight = abs(way[0] * (d[1] - c[1]) - way[1] * (d[0] - c[0])) < 1e-6
                if other == looks and straight and (c == b or d == a):
                    a, b = (a, d) if c == b else (c, b)
                    del left[c, d]
                    found = True
        out.append((a, b, looks))
    return out


def slanted(part, eye, steps=36):
    """The edges that an eye beside the part sees, as short lines on a plane across its look, for a picture; and the plane's two ways."""
    eye = unit(eye)
    right = unit(cross((0, 0, 1), eye))
    up = cross(eye, right)
    near = span(part) * 1e-4
    lines, rings = edges(part, eye)
    # Each second point is only for the look: the middle of an arc, not of its chord, which lies inside of the part.
    runs = [[tuple(u + i / steps / 2 * (v - u) for u, v in zip(a, b)) for i in range(2 * steps + 1)] for a, b in lines]
    for middle, axis, r in rings:
        i, j = [n for n in range(3) if n != axis]
        ring = []
        for n in range(4 * steps + 1):
            p, a = list(middle), math.pi * n / steps / 2
            p[i] += r * math.cos(a)
            p[j] += r * math.sin(a)
            ring.append(tuple(p))
        runs.append(ring)
    out = []
    for run in runs:
        now = []
        for a, middle, b in zip(run[::2], run[1::2], run[2::2]):
            if seen(part, middle, tuple(v - u for u, v in zip(a, b)), eye, near):
                now = now or [a]
                now.append(b)
            elif now:
                out.append(now)
                now = []
        if now:
            out.append(now)
    return [[(dot(p, right), dot(p, up)) for p in run] for run in out], right, up


def facing(part, p):
    """The way out of the part at a point of its skin."""
    best = None
    for bodies, sign in ((part.adds, 1), (part.cuts, -1)):
        for body in bodies:
            if isinstance(body, Rod):
                i, j = [n for n in range(3) if n != body.axis]
                u, v = p[i] - body.at[0], p[j] - body.at[1]
                far = math.hypot(u, v) or 1
                out = [0.0] * 3
                out[i], out[j] = u / far, v / far
                walls = [(abs(far - body.d / 2), tuple(out), body.a - TINY < p[body.axis] < body.b + TINY)]
                walls += [(abs(p[body.axis] - n), tuple(float(k == body.axis) * w for k in range(3)), far < body.d / 2 + TINY) for n, w in ((body.a, -1), (body.b, 1))]
            else:
                walls = [(abs(p[1]), (0, -1, 0), True), (abs(p[1] - body.deep), (0, 1, 0), True)]
                for (a, b), (c, d) in zip(body.corners, body.corners[1:] + body.corners[:1]):
                    long = math.hypot(c - a, d - b)
                    out = ((d - b) / long, 0, (a - c) / long)
                    along = ((p[0] - a) * (c - a) + (p[2] - b) * (d - b)) / long**2
                    walls.append((abs((p[0] - a) * out[0] + (p[2] - b) * out[2]), out, -TINY < along < 1 + TINY))
            for off, out, there in walls:
                if there and (best is None or off < best[0] - TINY):
                    best = off, tuple(sign * n for n in out)
    return best[1]
