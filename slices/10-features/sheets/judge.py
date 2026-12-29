"""Are the features that slices 10 and 10b found those of the sheet (#317, #318)? What came out is made into a part by school
arithmetic (a box or a round bar, less each thing that is cut out) and compared with the truth of the made-up sheet: the volume, the
box, the middle of mass and each hole with its two ends. The part may stand another way, but not be the mirror image. Shares no
code with the slices. That a part is tried in its 24 ways of standing is the idea of tests/sheets/judge.py. Original code, no packages.
"""

import itertools
import math

NEAR = 0.02  # mm: how far a place, a diameter or an end may be off
VOLUME = 1e-4  # of the volume
STATES = ("right", "right, marked", "asked", "wrong, marked", "WRONG WITHOUT A MARK")


def turns():
    """The 24 ways to set a part down, each as (which axis each number comes from, its sign). A mirror is none of them."""
    for order in itertools.permutations(range(3)):
        swaps = sum(order[i] > order[j] for i, j in ((0, 1), (0, 2), (1, 2)))
        for signs in itertools.product((1, -1), repeat=3):
            if signs[0] * signs[1] * signs[2] == (-1) ** swaps:
                yield order, signs


def point(axis, at, along):
    """A place of the part from where it is along an axis and in the two other edges, the lower one first."""
    p = list(at)
    p.insert(axis, along)
    return p


def disc_in_box(middle, r, low, high):
    """(area, middle) of the piece of a disc that lies in a box, by thin strips."""
    steps, area, mx, my = 4000, 0.0, 0.0, 0.0
    a, b = max(low[0], middle[0] - r), min(high[0], middle[0] + r)
    for i in range(steps):
        x = a + (b - a) * (i + 0.5) / steps
        half = math.sqrt(max(0.0, r * r - (x - middle[0]) ** 2))
        y1, y2 = max(low[1], middle[1] - half), min(high[1], middle[1] + half)
        if y2 > y1:
            piece = (y2 - y1) * (b - a) / steps
            area, mx, my = area + piece, mx + piece * x, my + piece * (y1 + y2) / 2
    return (area, (mx / area, my / area)) if area else (0.0, tuple(middle))


def stacks(rounds):
    """Rounds around one line are one hole: for each stretch along the line the widest of them. Gives (axis, at, diameter, from, to)."""
    lines, out = {}, []
    for axis, at, d, a, b in rounds:
        lines.setdefault((axis, round(at[0], 3), round(at[1], 3)), []).append((d, a, b, at))
    for (axis, *_), some in lines.items():
        ends = sorted({e for _, a, b, _ in some for e in (a, b)})
        pieces = []
        for a, b in zip(ends, ends[1:]):
            wide = [d for d, low, high, _ in some if low <= a + 1e-9 and high >= b - 1e-9]
            if wide and b - a > 1e-9:
                if pieces and abs(pieces[-1][0] - max(wide)) < 1e-9 and abs(pieces[-1][2] - a) < 1e-9:
                    pieces[-1][2] = b
                else:
                    pieces.append([max(wide), a, b])
        out += [(axis, some[0][3], d, a, b) for d, a, b in pieces]
    return out


def part_of(found, joined=True):
    """What came out as a part: (box, volume, middle of mass, holes), or None when a depth is open. `joined`: rounds around one
    line are one hole with a piece for each diameter, as the truth has them; else each round is a hole by itself."""
    long, turned = found["body"]["long"], found["body"]["turned"]
    depth = {d["feature"]: d for d in found["depths"]}
    if turned is None:
        volume, middle = long[0] * long[1] * long[2], [n / 2 for n in long]
    else:
        across = [a for a in range(3) if a != turned]
        volume, middle = math.pi / 4 * long[across[0]] ** 2 * long[turned], [n / 2 for n in long]
    cuts, rounds, rings = [], [], []  # a cut is (volume, middle)
    for n, f in enumerate(found["features"]):
        ends, shape, axis = depth[n], f["shape"], f["axis"]
        if ends["from"] is None or ends["to"] is None:
            return None
        a, b = ends["from"], ends["to"]
        plane = [k for k in range(3) if k != axis]
        if shape["is"] == "round" and f["role"]["is"] == "groove":
            area, at = disc_in_box(f["at"], shape["diameter"] / 2, [0, 0], [long[plane[0]], long[plane[1]]])
            cuts.append((area * (b - a), point(axis, at, (a + b) / 2)))
        elif shape["is"] == "round":
            rounds.append((axis, f["at"], shape["diameter"], a, b))
        elif shape["is"] == "slot":
            area = math.pi / 4 * shape["wide"] ** 2 + (shape["long"] - shape["wide"]) * shape["wide"]
            cuts.append((area * (b - a), point(axis, f["at"], (a + b) / 2)))
        elif shape["is"] == "step":
            (u1, v1), (u2, v2) = shape["low"], shape["high"]
            cuts.append(((u2 - u1) * (v2 - v1) * (b - a), point(axis, [(u1 + u2) / 2, (v1 + v2) / 2], (a + b) / 2)))
        elif shape["is"] == "ring":
            rings.append((shape["diameter"], shape["from"], shape["to"]))
    if rings and turned is not None:
        ends, whole = sorted({e for _, a, b in rings for e in (a, b)}), long[[a for a in range(3) if a != turned][0]]
        for a, b in zip(ends, ends[1:]):
            left = min((d for d, low, high in rings if low <= a + 1e-9 and high >= b - 1e-9), default=whole)
            cuts.append((math.pi / 4 * (whole**2 - left**2) * (b - a), point(turned, [middle[k] for k in range(3) if k != turned], (a + b) / 2)))
    holes = stacks(rounds) if joined else rounds
    cuts += [(math.pi / 4 * d * d * (b - a), point(axis, at, (a + b) / 2)) for axis, at, d, a, b in holes]
    left = volume - sum(v for v, _ in cuts)
    mass = [(volume * middle[k] - sum(v * m[k] for v, m in cuts)) / left for k in range(3)] if left > 0 else middle
    return {"box": long, "volume": left, "mass": mass,
            "holes": [(d, point(axis, at, a), point(axis, at, b)) for axis, at, d, a, b in holes]}


def close(a, b, off=NEAR):
    return all(abs(x - y) <= off for x, y in zip(a, b))


def same_hole(one, other, with_ends):
    (d1, a1, b1), (d2, a2, b2) = one, other
    if abs(d1 - d2) > NEAR:
        return False
    if with_ends:
        return (close(a1, a2) and close(b1, b2)) or (close(a1, b2) and close(b1, a2))
    # On one line: the middle of the other lies on the line through the two ends of this one.
    way = [q - p for p, q in zip(a1, b1)]
    long = math.sqrt(sum(n * n for n in way)) or 1
    m = [(p + q) / 2 - s for p, q, s in zip(a2, b2, a1)]
    share = sum(x * w for x, w in zip(m, way)) / long**2
    return close([x - share * w for x, w in zip(m, way)], (0, 0, 0))


def agree(part, truth, with_ends=True, with_mass=True):
    """Is it the part of the truth, in one of the 24 ways to stand?"""
    for order, signs in turns():
        box = [truth["box_mm"][k] for k in order]
        turn = lambda p: [s * p[k] + (0 if s > 0 else truth["box_mm"][k]) for k, s in zip(order, signs)]
        if not close(box, part["box"]):
            continue
        if with_mass and (abs(part["volume"] - truth["volume_mm3"]) > VOLUME * truth["volume_mm3"] or not close(turn(truth["center_of_mass_mm"]), part["mass"])):
            continue
        right = [(h["diameter"], turn(h["from"]), turn(h["to"])) for h in truth["holes_mm"]]
        if all(any(same_hole(r, f, with_ends) for f in part["holes"]) for r in right) and all(any(same_hole(r, f, with_ends) for r in right) for f in part["holes"]):
            return True
    return False


def through_all(found):
    """What came out with each round going through all of the body: for the line of the features alone, where depth has no say."""
    long = found["body"]["long"]
    depths = [{**d, "from": 0.0, "to": long[found["features"][d["feature"]]["axis"]]} for d in found["depths"]]
    return {**found, "depths": depths}


def marks(found, which):
    """The doubts of the features and of the rest (10), of the depths (10b), or of all."""
    out = []
    if which in ("features", "all"):
        out += [d for f in found.get("features", []) for d in f["doubts"]] + found.get("rest", {}).get("doubts", [])
    if which in ("depth", "all"):
        out += [d for one in found.get("depths", []) for d in one["doubts"]]
    return out


def state(right, marked, asked, must_ask):
    """One of STATES. A sheet that must not give a part without a question is wrong when it is right in silence: that was a guess."""
    if asked:
        return "asked" if marked else "WRONG WITHOUT A MARK"
    if must_ask and not marked:
        return "WRONG WITHOUT A MARK"
    if right:
        return "right, marked" if marked else "right"
    return "wrong, marked" if marked else "WRONG WITHOUT A MARK"


def judge(found, truth):
    """{"features": state, "depth": state, "part": state} for one sheet."""
    must_ask = bool(truth.get("must_ask"))
    if "failed" in found or found.get("body") is None:
        lost = "asked" if marks(found, "all") else "WRONG WITHOUT A MARK"
        return {"features": lost, "depth": lost, "part": lost}
    if "volume_mm3" not in truth:  # no one right part: each answer has to say that it is in doubt
        said = "asked" if marks(found, "all") else "WRONG WITHOUT A MARK"
        return {"features": said, "depth": said, "part": said}
    whole = part_of(found)
    # A view that could not be read leaves the features open: the slice says that it does not have them all, which is a question.
    if found.get("rest", {}).get("unread"):
        said = "asked" if marks(found, "features") else "WRONG WITHOUT A MARK"
        return {"features": said, "depth": "-", "part": said}
    open_depth = whole is None
    # The features alone: each hole on its line with its diameter, whatever its depth. Steps, slots and rings have no entry of
    # their own in the truth: they count in the part, by its volume and its middle of mass.
    where = agree(part_of(through_all(found), joined=False), truth, with_ends=False, with_mass=False)
    # The depth alone: each hole from its one end to its other, where the features are right. Else it has no line: "-".
    deep = not open_depth and agree(whole, truth, with_mass=False)
    part = not open_depth and agree(whole, truth)
    return {
        "features": state(where, bool(marks(found, "features")), False, must_ask),
        "depth": state(deep, bool(marks(found, "depth")), open_depth, False) if where else "-",
        "part": state(part, bool(marks(found, "all")), open_depth, must_ask),
    }
