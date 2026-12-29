"""The key of a made-up sheet (#317): the true answer of each slice before slice 10, in the words of the seam types of the crate
`sheet`, as one JSON value for the examples of the slices. Slice 1 is the true page (trace.py); slices 4 to 8 are the labels of the
sheet; slice 9 is the box of the truth. Original code, no packages.

What the labels cannot say stands here as a rule:
- A view is in line with the front view when it has a name of a straight view; a detail is in line with none.
- A length of the body is said when one size of the sheet runs from one end of a view to the other; else it is open, and the
  outline has a doubt for it. A sheet that lacks an outer size has no true body without a question. A size in a detail says a
  length of the body when it runs the same way and has its value: a detail shows a window, not the whole view.
"""

INCH = 25.4
STRAIGHT = ("front", "right", "left", "above", "below")
SORTS = {"length": "length", "diameter": "diameter", "radius": "radius", "depth": "depth", "angle": "angle", "thread": "thread",
         "chamfer": "chamfer"}


def form_of(part):
    """turned, flat or prismatic, from what the part is made of."""
    rods = [a for a in part.adds if hasattr(a, "axis") and hasattr(a, "d")]
    if len(rods) == len(part.adds) and len({r.axis for r in rods}) == 1:
        return "turned", rods[0].axis
    flat = len(part.adds) == 1 and len(getattr(part.adds[0], "corners", ())) == 4 and len(part.views) == 2
    return ("flat" if flat else "prismatic"), None


def spans_whole(labels, view, level):
    """Does a size run from one end of this view to the other, level or upright?"""
    box = labels["views"][view]["box"]
    low, high = (box[0], box[2]) if level else (box[1], box[3])
    for size in labels["sizes"]:
        points = size.get("measures", {}).get("points")
        if size.get("view") == view and points and size.get("value") is not None and not size.get("letter"):
            ends = sorted(p[0 if level else 1] for p in points)
            if abs(ends[0] - low) < 0.6 and abs(ends[1] - high) < 0.6:
                return True
        circle = size.get("measures", {}).get("circle")
        if size.get("view") == view and circle and size.get("value") is not None and abs(2 * circle[2] - (high - low)) < 1.2:
            return True
    return False


def body_of(labels, truth, part):
    """Slice 9: the form and the three lengths; a length that no size says is open."""
    form, axis = form_of(part)
    # A sheet with a table for three parts has no one box in its truth: the part as it is drawn has one.
    box = truth.get("box_mm") or part.truth()["box_mm"]
    # Which edge of the truth each view shows level and upright.
    shows = {"front": (0, 2), "above": (0, 1), "below": (0, 1), "right": (1, 2), "left": (1, 2)}
    said = [False, False, False]
    for n, view in enumerate(labels["views"]):
        if view["name"] in shows and not view.get("broken"):
            level, upright = shows[view["name"]]
            said[level] |= spans_whole(labels, n, True)
            said[upright] |= spans_whole(labels, n, False)
        if view["name"] == "detail" and view.get("of") in shows:
            for size in labels["sizes"]:
                points = size.get("measures", {}).get("points")
                if size.get("view") == n and points and size.get("value") is not None:
                    level = abs(points[0][0] - points[1][0]) >= abs(points[0][1] - points[1][1])
                    axis_ = shows[view["of"]][0 if level else 1]
                    said[axis_] |= abs(size["value"] * (INCH if labels["unit"] == "inch" else 1) - box[axis_]) < 1e-6
    order = [0, 1, 2]
    if form == "turned":
        order = [axis] + [a for a in (0, 1, 2) if a != axis]
        across = said[order[1]] or said[order[2]]
        said[order[1]] = said[order[2]] = across
    open_ = [{"by": "outline", "what": "no size says this length"}]
    return {"form": form, "long": [box[a] if said[a] else None for a in order],
            "doubts": {"form": [], "long": [[] if said[a] else open_ for a in order]}}


def key(page, labels, truth, part):
    """The true answers of slices 1 to 9 for one sheet."""
    views, scales = [], []
    per_unit = labels["points_per_unit"]
    straight = [n for n, v in enumerate(labels["views"]) if v["name"] in STRAIGHT]
    front = next((n for n in straight if labels["views"][n]["name"] == "front"), None)
    for n, view in enumerate(labels["views"]):
        in_line = [] if n not in straight else straight if n == front else [front] if front is not None else []
        views.append({"area": view["box"], "part": 0, "in_line": [m for m in in_line if m != n], "doubts": []})
        scales.append(1 / (per_unit * view.get("times", 1)))
    readings, spans, ties = [], [], []
    for n, size in enumerate(labels["sizes"]):
        letter = size.get("letter")
        text = size["text"]
        readings.append({
            "run": n, "sort": SORTS.get(size["kind"], "other"), "text": text, "value": None if letter else size.get("value"),
            "count": size.get("count", 1), "counted": size.get("count", 1) > 1, "reference": bool(size.get("reference")),
            "unit": None, "holds": {"named": text} if letter else "here", "doubts": []})
        measures = size.get("measures") or {}
        if "circle" in measures:
            x, y, r = measures["circle"]
            spans.append({"view": size.get("view"), "from": [x, y], "to": [x, y], "shows": {"round": [x, y, r]}, "doubts": []})
        elif "points" in measures:
            a, b = measures["points"]
            spans.append({"view": size.get("view"), "from": a, "to": b, "shows": "length", "doubts": []})
        else:
            ties.append({"reading": n, "span": None, "stands": True, "fits": None, "doubts": []})
            continue
        ties.append({"reading": n, "span": len(spans) - 1, "stands": True, "fits": not size.get("broken"), "doubts": []})
    return {
        "drawn": {"lines": page["lines"], "arcs": page["arcs"]},
        "views": views, "fit": [labels["projection"]],
        "readings": readings, "spans": spans, "ties": ties,
        "settled": {"unit": labels["unit"], "projection": labels["projection"], "scales": scales,
                    "doubts": {"unit": [], "projection": [], "scales": [[] for _ in scales]}},
        "body": body_of(labels, truth, part),
    }
