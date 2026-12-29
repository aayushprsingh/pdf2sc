"""Judges what the tool of slices 6 to 8 says about a made-up sheet against the labels of that sheet (#314).

A tie is at its right place when its place is the own dimension line of the size, between the right two edges, or its own round. Then
it is `right` when the slice is sure, and `right, marked` when it has a doubt. Without a place it is `asked`. At another place it is
`wrong, marked`, or, when the slice is sure of it, `WRONG`: wrong without a mark, which may never be.

Shares no code with the crate that it judges. Original code, plane geometry, no packages.
"""

import math

SMALL = 1.0  # points: two places that are one
ASIDE = 3.0  # points: how far beside its dimension line a tip may be found
OF_A_HOLE = ("depth", "thread", "angle")  # what a note says of a hole and is no size in the plane
STATES = ("right", "right, marked", "asked", "wrong, marked", "WRONG")


def read(text):
    """What the tool printed: its places, ties, scales and the places without a number."""
    out = {"places": {}, "ties": {}, "scales": {}, "bare": [], "proven": True}
    for line in text.splitlines():
        w = line.split()
        if w[0] == "place":
            place = {"view": None if w[3] == "-" else int(w[3]), "way": w[4], "tips": [float(n) for n in w[6:10]]}
            if "round" in w:
                place["round"] = [float(n) for n in w[w.index("round") + 1:][:3]]
            out["places"][int(w[1])] = place
        elif w[0] == "tie":
            out["ties"][int(w[1])] = {
                "place": None if w[3] == "-" else int(w[3]), "sure": w[4] == "sure", "margin": w[6], "fits": w[10],
                "others": [] if w[12] == "-" else [None if o == "-" else int(o) for o in w[12].split(",")],
                "doubts": [] if w[14] == "-" else w[14].split(",")}
        elif w[0] == "scale":
            out["scales"][int(w[1])] = {"points": None if w[3] == "-" else float(w[3]), "sure": w[4] == "sure", "doubts": [] if w[8] == "-" else w[8].split(",")}
        elif w[0] == "bare":
            out["bare"].append(int(w[1]))
        elif w[0] == "proven":
            out["proven"] = w[1] == "yes"
    return out


def is_at(true, place):
    """Is this place what the size measures? `true`: the size in the labels. None: the labels do not say where it is."""
    measures = true.get("measures") or {}
    if "circle" in measures:
        x, y, r = measures["circle"]
        got = place.get("round")
        if true["kind"] in OF_A_HOLE:
            # No size in the plane: the question is which hole it belongs to. A round about the same middle, or a tip in the hole.
            return math.dist(got[:2], (x, y)) <= SMALL if got else math.dist(place["tips"][:2], (x, y)) <= r + SMALL
        if not got and true.get("line") and place["way"] != "leader":
            # A round that is measured between two thin lines beside it, as a length is: the place is its dimension line.
            return all(min(math.dist(tip, end) for end in true["line"]) <= SMALL for tip in (place["tips"][:2], place["tips"][2:]))
        return bool(got) and math.dist(got[:2], (x, y)) <= SMALL and abs(got[2] - r) <= SMALL
    if true.get("line") and len(measures.get("points") or ()) == 2:
        if "round" in place or place["way"] == "leader":
            return False
        a, b = true["line"]
        far = math.dist(a, b)
        if far < 1e-6:
            return None
        u = ((b[0] - a[0]) / far, (b[1] - a[1]) / far)
        along = lambda p: (p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1]
        aside = lambda p: abs((p[0] - a[0]) * u[1] - (p[1] - a[1]) * u[0])
        tips = [place["tips"][:2], place["tips"][2:]]
        ends = sorted(along(p) for p in tips)
        # The line of the labels goes from tip to tip; what is measured lies at the same places along it.
        meant = sorted(along(p) for p in measures["points"])
        same = all(abs(m - n) <= SMALL for m, n in zip(ends, (0.0, far))) or all(abs(m - n) <= SMALL for m, n in zip(ends, meant))
        return same and all(aside(p) <= ASIDE for p in tips)
    return None


def state(true, tie, places):
    """One of STATES for a size, or None when the labels do not say where it is and the slice gives it no place."""
    place = places.get(tie["place"]) if tie["place"] is not None else None
    if place is None:
        return "asked" if tie["doubts"] else "WRONG"  # no place and no word about it
    right = is_at(true, place)
    if right is None:  # an angle, a note at a point: the labels have no line for it
        return "right, marked" if not tie["sure"] else None
    if right:
        return "right" if tie["sure"] else "right, marked"
    return "wrong, marked" if not tie["sure"] else "WRONG"


def scale_state(true_points, scale):
    """The scale of a view against the labels: right, right and marked, asked (none given), wrong and marked, or WRONG."""
    if scale["points"] is None:
        return "asked"
    right = abs(scale["points"] / true_points - 1) < 0.01
    if right:
        return "right" if scale["sure"] else "right, marked"
    return "wrong, marked" if not scale["sure"] else "WRONG"


def table(rows):
    wide = [max(len(str(r[i])) for r in rows) for i in range(len(rows[0]))]
    return "\n".join("  ".join(str(c).rjust(w) if i else str(c).ljust(w) for i, (c, w) in enumerate(zip(r, wide))).rstrip() for r in rows)
