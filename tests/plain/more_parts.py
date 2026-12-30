"""More simple parts (#301): a block with a tapped hole, plates with rounded corners, with a slot and with a counterbored hole, an
L bracket and a pin with a step; and the list of all of them. Original code, no packages.
"""

import math

from parts import BY, HOLE, LONG, THICK, THREADS, Part, bar, box, cross, flat, places, plate, ring, sizes_of, through, truth


def tapped(luck, unit, hole_unit):
    """A block with a thread right through its middle. The part has the hole of the tap drill."""
    part = Part("tapped", unit)
    k = part.k
    name, drill = luck.pick(THREADS[hole_unit])
    w = luck.pick({"inch": (1, 1.5, 2), "mm": (25, 30, 40, 50)}[unit]) * k
    h, t = min(w, luck.pick({"inch": (1, 1.5), "mm": (25, 30, 40)}[unit]) * k), luck.pick({"inch": (0.5, 0.75, 1), "mm": (12, 15, 20)}[unit]) * k
    holes = [(w / 2, h / 2, drill / 2)]
    flat(part, w, h, t, holes)
    part.callout("front", holes[0][:2], drill / 2, name, kind="thread", unit=hole_unit)
    places(part, holes, w, h)
    part.even, part.truth, part.name = True, through(w, h, t, holes), "BLOCK"
    return part


def rounded(luck, unit, hole_unit):
    """A plate with four rounded corners and a hole in its middle."""
    part = Part("rounded", unit)
    w, h, t, d = sizes_of(luck, unit, hole_unit)
    r = luck.pick({"inch": (0.125, 0.25), "mm": (3, 5, 6)}[unit]) * part.k
    outline = [("line", r, 0, w - r, 0, "edge"), ("line", w, r, w, h - r, "edge"), ("line", w - r, h, r, h, "edge"), ("line", 0, h - r, 0, r, "edge"),
               ("arc", w - r, r, r, 270, 360), ("arc", w - r, h - r, r, 0, 90), ("arc", r, h - r, r, 90, 180), ("arc", r, r, r, 180, 270)]
    holes = [(w / 2, h / 2, d / 2)]
    flat(part, w, h, t, holes, outline)
    part.callout("front", holes[0][:2], d / 2, d / BY[hole_unit], unit=hole_unit)
    part.callout("front", (w - r, h - r), r, r / part.k, kind="radius", count=4, angle=45)
    places(part, holes, w, h)
    lost = -(4 - math.pi) * r * r * t
    part.even, part.truth, part.name = True, through(w, h, t, holes, [(lost, (w / 2, t / 2, h / 2))]), "PLATE"
    return part


def slot(luck, unit, _):
    """A plate with a slot along its middle: two half rounds and two straight sides."""
    part = Part("slot", unit)
    k = part.k
    w, h, t = luck.pick(LONG[unit][2:]) * k, luck.pick({"inch": (1, 1.5), "mm": (25, 30, 40)}[unit]) * k, luck.pick(THICK[unit]) * k
    wide, long = luck.pick({"inch": (0.25, 0.375), "mm": (6, 8, 10)}[unit]) * k, luck.pick({"inch": (0.5, 0.75, 1), "mm": (12, 15, 20)}[unit]) * k
    m, r, a, b = h / 2, wide / 2, w / 2 - long / 2, w / 2 + long / 2
    cut = [("line", a, m - r, b, m - r, "edge"), ("line", a, m + r, b, m + r, "edge"), ("arc", b, m, r, -90, 90), ("arc", a, m, r, 90, 270),
           ("line", a - r - 2.5, m, b + r + 2.5, m, "centre")]
    flat(part, w, h, t, [], cut=cut)
    part.views["top"] += [("line", x, 0, x, t, "hidden") for x in (a - r, b + r)]
    part.views["right"] += [("line", 0, z, t, z, "hidden") for z in (m - r, m + r)]
    part.size("front", (a, m - r), (a, m + r), wide / k, role="slot", away=-1)
    part.size("front", (a, m + r), (b, m + r), long / k, role="slot", away=-1)
    part.size("front", (0, 0), (a, 0), a / k, role="edge", away=2)
    part.size("front", (0, 0), (0, m), m / k, role="middle", away=2)
    lost = -(long * wide + math.pi * r * r) * t
    part.even, part.truth, part.name = True, through(w, h, t, [], [(lost, (w / 2, t / 2, m))]), "PLATE"
    return part


def cbore(luck, unit, hole_unit):
    """A plate with a counterbored hole in its middle; the wide end is at the front."""
    part = Part("cbore", unit)
    k, hk = part.k, BY[hole_unit]
    w, t = luck.pick(LONG[unit][1:]) * k, luck.pick({"inch": (0.375, 0.5), "mm": (10, 12)}[unit]) * k
    h = min(w, luck.pick({"inch": (1.5, 2), "mm": (30, 40, 50)}[unit]) * k)
    d = luck.pick({"inch": (0.1875, 0.25), "mm": (5, 6)}[hole_unit]) * hk
    wide, deep = {0.1875: 0.375, 0.25: 0.4375, 5: 9, 6: 11}[round(d / hk, 4)] * hk, {"inch": 0.25, "mm": 6}[hole_unit] * hk
    x, z, r, big = w / 2, h / 2, d / 2, wide / 2
    flat(part, w, h, t, [(x, z, r)])
    part.views["front"].append(("circle", x, z, big, "edge"))
    part.views["top"] += [("line", x + s * big, 0, x + s * big, deep, "hidden") for s in (-1, 1)] + [("line", x - big, deep, x + big, deep, "hidden")]
    part.views["right"] += [("line", 0, z + s * big, deep, z + s * big, "hidden") for s in (-1, 1)] + [("line", deep, z - big, deep, z + big, "hidden")]
    part.callout("front", (x, z), big, d / hk, kind="cbore", unit=hole_unit, wide=wide / hk, deep=deep / hk, inner=r)
    places(part, [(x, z, r)], w, h)
    ring_ = (-math.pi * (big * big - r * r) * deep, (x, deep / 2, z))
    part.even, part.truth, part.name, part.can = True, through(w, h, t, [(x, z, r)], [ring_]), "PLATE", (2, 3)
    return part


def bracket(luck, unit, hole_unit):
    """An L bracket: a base and an upright as thick, and a hole through the base, in the middle of its free piece."""
    part = Part("bracket", unit)
    k = part.k
    w, h = luck.pick({"inch": (1.5, 2, 2.5), "mm": (40, 50, 60)}[unit]) * k, luck.pick({"inch": (1, 1.5, 2), "mm": (25, 30, 40)}[unit]) * k
    t, deep = luck.pick({"inch": (0.125, 0.1875, 0.25), "mm": (3, 4, 5, 6)}[unit]) * k, luck.pick({"inch": (1, 1.5), "mm": (25, 30, 40)}[unit]) * k
    d = luck.pick([n for n in HOLE[hole_unit] if n * BY[hole_unit] <= min(w - t, deep) / 3]) * BY[hole_unit]
    x, y, r = (w + t) / 2, deep / 2, d / 2
    part.views = {
        "front": [("line", 0, 0, w, 0, "edge"), ("line", w, 0, w, t, "edge"), ("line", w, t, t, t, "edge"), ("line", t, t, t, h, "edge"), ("line", t, h, 0, h, "edge"),
                  ("line", 0, h, 0, 0, "edge"), ("line", x - r, 0, x - r, t, "hidden"), ("line", x + r, 0, x + r, t, "hidden"), ("line", x, -2.5, x, t + 2.5, "centre")],
        "top": box(w, deep) + [("line", t, 0, t, deep, "edge"), ("circle", x, y, r, "edge")] + cross(x, y, r),
        "right": box(deep, h) + [("line", 0, t, deep, t, "edge"), ("line", y - r, 0, y - r, t, "hidden"), ("line", y + r, 0, y + r, t, "hidden"),
                                 ("line", y, -2.5, y, t + 2.5, "centre")]}
    part.size("front", (0, 0), (w, 0), w / k)
    part.size("front", (0, 0), (0, h), h / k)
    part.size("front", (0, h), (t, h), t / k, away=-1)
    part.size("front", (w, 0), (w, t), t / k, away=-1)
    part.size("top", (w, 0), (w, deep), deep / k, away=-1)
    part.size("top", (x, 0), (w, 0), (w - x) / k, role="edge", away=-1)
    part.size("top", (0, 0), (0, y), y / k, role="middle")
    part.callout("top", (x, y), r, d / BY[hole_unit], unit=hole_unit)
    pieces = [(w * t * deep, (w / 2, deep / 2, t / 2)), (t * (h - t) * deep, (t / 2, deep / 2, (h + t) / 2)), (-math.pi * r * r * t, (x, y, t / 2))]
    part.even, part.can, part.truth = True, (2, 3), truth([w, deep, h], pieces, [((x, y, 0), (x, y, t), d)])
    return part


def pin(luck, unit, _):
    """A pin with a step: a thick piece and a thin one on one axis, which lies from left to right."""
    part = Part("pin", unit)
    k = part.k
    d1, l1 = luck.pick({"inch": (0.5, 0.625, 0.75), "mm": (12, 16, 20)}[unit]) * k, luck.pick({"inch": (0.75, 1, 1.5), "mm": (20, 25, 30)}[unit]) * k
    d2, l2 = luck.pick({"inch": (0.25, 0.375), "mm": (6, 8, 10)}[unit]) * k, luck.pick({"inch": (0.5, 0.75, 1), "mm": (12, 15, 20)}[unit]) * k
    m, long, low, high = d1 / 2, l1 + l2, (d1 - d2) / 2, (d1 + d2) / 2
    side = box(l1, d1) + [("line", l1, low, long, low, "edge"), ("line", long, low, long, high, "edge"), ("line", long, high, l1, high, "edge"),
                          ("line", -2.5, m, long + 2.5, m, "centre")]
    part.views = {"front": side, "right": [("circle", m, m, d1 / 2, "edge"), ("circle", m, m, d2 / 2, "edge")] + cross(m, m, d1 / 2)}
    part.size("front", (0, 0), (0, d1), d1 / k, round_=True)
    part.size("front", (long, low), (long, high), d2 / k, round_=True, away=-1)
    part.size("front", (0, 0), (long, 0), long / k)
    part.size("front", (l1, 0), (long, 0), l2 / k, away=2)
    pieces = [(math.pi * d1 * d1 / 4 * l1, (l1 / 2, m, m)), (math.pi * d2 * d2 / 4 * l2, (l1 + l2 / 2, m, m))]
    part.can, part.truth = (1, 2), truth([long, d1, d1], pieces, [])
    return part


# A new part goes to the end: its place here is a part of the seed of its sheets.
PARTS = {
    "plate": lambda luck, u, hu: plate(luck, u, hu, "plate"), "two-holes": lambda luck, u, hu: plate(luck, u, hu, "two-holes"),
    "four-holes": lambda luck, u, hu: plate(luck, u, hu, "four-holes"), "spacer": lambda luck, u, hu: ring(luck, u, hu, "spacer"),
    "washer": lambda luck, u, hu: ring(luck, u, hu, "washer"), "disc": lambda luck, u, hu: ring(luck, u, hu, "disc"), "bar": bar, "bracket": bracket,
    "tapped": tapped, "pin": pin, "rounded": rounded, "slot": slot, "cbore": cbore,
}
