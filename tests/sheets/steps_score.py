"""How well the importer did each step of a sheet by itself (#266), against the labels of make.py: the texts, the views, which size stands at
which line, the outlines and the outer size. Shares no code with the reader or the builder. Places are points of the page from the
top left corner, y down. Original code, plane geometry, no packages.
"""

import math
import re

STEPS = ("file", "text", "views", "ties", "outline", "outer size", "part")
SMALL = 1.0  # points: two places that are one
SAME = 1e-6  # numbers that are one
PASSED = ("right", "marked", "asked")


def share(a, b):
    """How much of two boxes together both have."""
    both = math.prod(max(0, min(a[k + 2], b[k + 2]) - max(a[k], b[k])) for k in (0, 1))
    size = lambda c: (c[2] - c[0]) * (c[3] - c[1])
    return both / max(size(a) + size(b) - both, 1e-9)


def holds(box, p, by=0.0):
    return box[0] - by <= p[0] <= box[2] + by and box[1] - by <= p[1] <= box[3] + by


def circle(points):
    """The middle and the radius of the circle through three points."""
    (ax, ay), (bx, by), (cx, cy) = points
    d = 2 * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by))
    if abs(d) < 1e-9:
        return None
    a, b, c = ax * ax + ay * ay, bx * bx + by * by, cx * cx + cy * cy
    x, y = (a * (by - cy) + b * (cy - ay) + c * (ay - by)) / d, (a * (cx - bx) + b * (ax - cx) + c * (bx - ax)) / d
    return x, y, math.dist((x, y), (ax, ay))


# 1. Text

def number_in(text):
    found = re.search(r"\d*\.?\d+", text)
    return float(found[0]) if found else None


def texts(labels, read):
    """For each size of the sheet what the reader has for it: its number in `read`, and whether it is right. And what is none."""
    left, out = dict(enumerate(read["sizes"])), []
    for true in labels["sizes"]:
        one = {"kind": true["kind"], "text": true["text"], "read": None}
        if true["kind"] == "depth":  # the reader has a depth as a note at its hole
            group = [t["box"] for t in labels["sizes"] if t["measures"] == true["measures"]]
            near = [n for n in read["notes"] if n["about"] == "depth" and any(holds(b, n["at"], 3) for b in group)]
            one["is"] = "right" if any(number_in(n["text"]) == true["value"] for n in near) else "wrong" if near else "missed"
        else:
            mine = [i for i, s in left.items() if holds(true["box"], s["at"], 3)]
            if not mine:
                one["is"] = "missed"
            else:
                one["read"] = i = min(mine, key=lambda i: left[i]["kind"] != true["kind"])
                got = left.pop(i)
                same = got["value"] == true["value"] or None not in (got["value"], true["value"]) and abs(got["value"] - true["value"]) < SAME
                # TYP says that there are more, and not how many.
                count = got["count"] == true["count"] or "TYP" in true["text"]
                one["is"] = "right" if same and got["kind"] == true["kind"] and count else "wrong"
                one["why"] = [w for w, ok in (("value", same), ("kind", got["kind"] == true["kind"]), ("count", count)) if not ok]
        out.append(one)
    return out, [i for i, s in left.items() if s["value"] is not None]


# 2. Views

def views(labels, found):
    """For each view of the sheet the number of the one that was found for it, and whether it is seen from the right side. And what is none."""
    left, out = dict(enumerate(found)), []
    for i, true in enumerate(labels["views"]):
        if "of" in true:  # a detail shows a place again
            continue
        best = max(left, key=lambda k: share(true["box"], left[k]["box"]), default=None)
        if best is None or share(true["box"], left[best]["box"]) < 0.8:
            out.append({"view": i, "found": None, "side": False})
        else:
            out.append({"view": i, "found": best, "side": left.pop(best)["role"] == true["name"]})
    return out, sorted(left)


# 3. Ties

def ends_of(got, k):
    """From where to where the found line of a size goes along the page's x or y (`k`), and where it lies the other way."""
    points = got["points"]
    if len(points) == 2:
        return sorted(p[k] for p in points), [p[1 - k] for p in points]
    round_ = circle(points) if len(points) == 3 else None
    return round_ and ([round_[k] - round_[2], round_[k] + round_[2]], [round_[1 - k]])


def is_tied(true, got, box):
    """Does the size stand at its own dimension line, and that at the right two edges? Or at its own round?"""
    if true["line"] is None:
        round_ = circle(got["points"]) if len(got["points"]) == 3 else None
        return bool(round_) and all(abs(a - b) <= SMALL for a, b in zip(round_, true["measures"]["circle"]))
    (a, b), (p, q) = true["line"], true["measures"]["points"]
    k = 0 if abs(a[1] - b[1]) < 0.01 else 1
    found = ends_of(got, k)
    if not found or any(abs(m - n) > SMALL for m, n in zip(found[0], sorted((p[k], q[k])))):
        return False
    # Two views in line have the same places one way: the line has to lie between its own view and its dimension line.
    across = [a[1 - k], box[1 - k], box[3 - k]]
    return all(min(across) - 3 <= n <= max(across) + 3 for n in found[1])


def ties(labels, read, names):
    """right, wrong (at another line), marked (the same, but it asks), none (at no line), or unread, for each size with a line or a round."""
    out = []
    for true, name in zip(labels["sizes"], names):
        if true["kind"] == "depth":
            out.append("depth")
        elif name["read"] is None:
            out.append("unread")
        else:
            got = read["sizes"][name["read"]]
            if not got["points"]:
                out.append("none")
            elif is_tied(true, got, labels["views"][true["view"]]["box"]):
                out.append("right")
            else:
                out.append("marked" if got["doubts"] or got["fits"] is False else "wrong")
    return out


# 4. Outline

def on_line(x, y, u, v, step=2.0):
    n = max(2, math.ceil(math.dist((x, y), (u, v)) / step) + 1)
    return [(x + (u - x) * i / (n - 1), y + (v - y) * i / (n - 1)) for i in range(n)]


def on_arc(x, y, r, start, sweep, step=2.0):
    n = max(9, math.ceil(r * abs(sweep) / step) + 1)
    return [(x + r * math.cos(start + sweep * i / (n - 1)), y + r * math.sin(start + sweep * i / (n - 1))) for i in range(n)]


def beside_all(points, lines, arcs, by=0.8):
    """Those of the points that lie on none of these lines and arcs."""
    def on(p):
        for x, y, u, v in lines:
            wide = (u - x) ** 2 + (v - y) ** 2
            t = min(1, max(0, ((p[0] - x) * (u - x) + (p[1] - y) * (v - y)) / wide)) if wide else 0
            if math.dist(p, (x + t * (u - x), y + t * (v - y))) <= by:
                return True
        for x, y, r, start, sweep in arcs:
            if abs(math.dist(p, (x, y)) - r) <= by:
                turn = math.atan2(p[1] - y, p[0] - x)
                slip = by / max(r, 1)
                if (turn - start + slip) % (2 * math.pi) <= abs(sweep) + 2 * slip:
                    return True
        return False
    return [p for p in points if not on(p)]


def true_lines(labels, box):
    """The outline that was drawn in this box: lines, and arcs clockwise as the page is seen."""
    lines = [n for n in labels["outline"]["lines"] if holds(box, n[:2], 0.5) and holds(box, n[2:], 0.5)]
    rad = math.radians
    arcs = [(x, y, r, -rad(end), rad(end - start)) for x, y, r, start, end in labels["outline"]["rings"] if holds(box, (x, y), 0.5)]
    return lines, arcs


def outline(labels, box, found):
    """What the found outline lacks and what it has too much, as shares of its length, and whether each whole round is there."""
    lines, arcs = true_lines(labels, box)
    points = [p for n in lines for p in on_line(*n)] + [p for c in arcs for p in on_arc(*c)]
    got = [p for n in found["lines"] for p in on_line(*n)] + [p for c in found["arcs"] for p in on_arc(*c)]
    whole = [c for c in arcs if c[4] > 2 * math.pi - 0.02]
    rounds = [c for c in found["arcs"] if c[4] > 2 * math.pi - 0.02]
    lost = [c for c in whole if not any(math.dist(c[:2], d[:2]) <= SMALL and abs(c[2] - d[2]) <= SMALL for d in rounds)]
    lacks = len(beside_all(points, found["lines"], found["arcs"])) / max(len(points), 1)
    more = len(beside_all(got, lines, arcs)) / max(len(got), 1)
    return {"lacks": round(lacks, 3), "more": round(more, 3), "rounds": len(whole), "lost_rounds": len(lost),
            "right": lacks <= 0.01 and more <= 0.01 and not lost}


# All of a sheet

def score(labels, truth, got, state):
    """The score of each step, and the first one that fails. `got`: what steps.rs says of the sheet; `state`: what came of the part."""
    out = {"state": state, "open": "refused" not in got}
    read = got.get("read") or {"sizes": [], "notes": []}
    found = got.get("views") or []
    out["texts"], out["invented"] = texts(labels, read)
    out["views"], out["false"] = views(labels, found)
    out["ties"] = ties(labels, read, out["texts"])
    out["outlines"] = [outline(labels, labels["views"][v["view"]]["box"], found[v["found"]]) if v["found"] is not None else None for v in out["views"]]
    box = got.get("part", {}).get("box")
    long = sorted(b - a for a, b in zip(*box)) if box else None
    out["outer"] = bool(long and "box_mm" in truth) and all(abs(a - b) < 0.01 for a, b in zip(long, sorted(truth["box_mm"])))
    out["passed"] = {
        "file": out["open"], "text": all(t["is"] == "right" for t in out["texts"]) and not out["invented"],
        "views": all(v["found"] is not None and v["side"] for v in out["views"]) and not out["false"],
        "ties": all(t in ("right", "depth") for t in out["ties"]), "outline": all(o and o["right"] for o in out["outlines"]),
        # Without a part nobody can say how large it is: then the step that fails is the part.
        "outer size": out["outer"] or not box, "part": state in PASSED}
    # The first one of a sheet whose part did not come out: on the others a slip did no harm.
    out["first"] = None if state in PASSED else next(s for s in STEPS if not out["passed"][s])
    return out


def rates(scores):
    """How much of each step is right, over these sheets: each a (right, of) pair."""
    count = lambda pick: sum(pick(s) for s in scores)
    texts_ = [t for s in scores for t in s["texts"]]
    ties_ = [t for s in scores for t in s["ties"] if t != "depth"]
    outlines = [o for s in scores for o in s["outlines"]]
    n = len(scores)
    return {
        "text: sizes read right": (sum(t["is"] == "right" for t in texts_), len(texts_)),
        "text: invented sizes": (count(lambda s: len(s["invented"])), n),
        "views found": (count(lambda s: sum(v["found"] is not None for v in s["views"])), len(outlines)),
        "views from the right side": (count(lambda s: sum(v["side"] for v in s["views"])), len(outlines)),
        "views that are none": (count(lambda s: len(s["false"])), n),
        "ties right": (ties_.count("right"), len(ties_)),
        "ties right, of the sizes read": (ties_.count("right"), len(ties_) - ties_.count("unread")),
        "ties wrong, and it asks": (ties_.count("marked"), len(ties_)),
        "ties wrong, and nothing says so": (ties_.count("wrong"), len(ties_)),
        "outlines right": (sum(bool(o and o["right"]) for o in outlines), len(outlines)),
        "rounds found": (sum(o["rounds"] - o["lost_rounds"] for o in outlines if o), sum(o["rounds"] for o in outlines if o)),
        "outer size right": (count(lambda s: s["outer"]), n),
        "parts right": (count(lambda s: s["state"] in PASSED), n),
        "parts wrong": (count(lambda s: s["state"].startswith("wrong")), n)}
