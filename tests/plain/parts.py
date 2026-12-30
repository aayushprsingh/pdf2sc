"""The simple parts that a person at home draws (#301), as data: what each view shows, which sizes a sheet has to give, and the
true part by school arithmetic: volume, box, middle of mass and holes, in mm from the lower left front corner. A part is made in
its own unit with numbers as people choose them, and each hole can have another unit. All parts are made up. Original code, no
packages.

A view is a list of things in mm, from its lower left corner: ("line", x1, y1, x2, y2, how), ("circle", x, y, r, how),
("arc", x, y, r, start, end). `how`: "edge", "hidden" or "centre". The top view has the front edge below, and the view from the
right has it on the left: third angle, as most home drawings are laid out.
"""

import math

INCH = 25.4
# Numbers as people choose them, in inches and in mm.
LONG = {"inch": (1, 1.5, 2, 2.5, 3), "mm": (25, 30, 40, 50, 60, 80)}
HIGH = {"inch": (1, 1.5, 2), "mm": (20, 25, 30, 40, 50)}
THICK = {"inch": (0.125, 0.1875, 0.25, 0.375, 0.5), "mm": (3, 4, 5, 6, 8, 10)}
HOLE = {"inch": (0.125, 0.1875, 0.25, 0.3125, 0.375), "mm": (3, 4, 5, 6, 8)}
# A thread and its tap drill in mm, as plugin/src/build/thread_table.rs has them from the two public charts and the standard that
# docs/decisions/62-tap-drill.md names. The numbers are written here again: the truth shares no code with what it judges.
THREADS = {"inch": (("1/4-20", 0.2010 * INCH), ("10-32", 0.1590 * INCH), ("5/16-18", 0.2570 * INCH)),
           "mm": (("M6", 5.0), ("M5", 4.2), ("M8", 6.8))}
BY = {"inch": INCH, "mm": 1.0}


def truth(box, pieces, holes):
    """`pieces`: (volume, middle) of each body; what is cut away has a volume below zero. `holes`: (from, to, diameter)."""
    volume = sum(v for v, _ in pieces)
    mass = [sum(v * m[k] for v, m in pieces) / volume for k in range(3)]
    return {"volume_mm3": round(volume, 6), "box_mm": [round(n, 6) for n in box], "center_of_mass_mm": [round(n, 6) for n in mass],
            "holes_mm": [{"from": [round(n, 6) for n in a], "to": [round(n, 6) for n in b], "diameter": round(d, 6)} for a, b, d in holes]}


def box(w, h, how="edge"):
    return [("line", 0, 0, w, 0, how), ("line", w, 0, w, h, how), ("line", w, h, 0, h, how), ("line", 0, h, 0, 0, how)]


def cross(x, y, r):
    """The centre lines of a round."""
    far = r + 2.5
    return [("line", x - far, y, x + far, y, "centre"), ("line", x, y - far, x, y + far, "centre")]


class Part:
    """`sizes`: what a sheet gives. `places`: the sizes that say where something is, which a sheet can leave out when `even`."""

    def __init__(self, kind, unit):
        self.kind, self.unit, self.k = kind, unit, BY[unit]
        self.views, self.sizes, self.callouts, self.even, self.thick, self.can, self.name = {}, [], [], False, None, (1, 2, 3), kind.upper()

    def size(self, view, a, b, n, role="size", unit=None, round_=False, away=1):
        """A length between two points of a view, `n` in its own unit. `round_`: it is a diameter seen from the side."""
        self.sizes.append({"view": view, "a": a, "b": b, "n": n, "role": role, "unit": unit or self.unit, "round": round_, "away": away})

    def callout(self, view, at, r, n, kind="hole", unit=None, count=1, **more):
        """A text at a leader that points at the round (at, r); `n` is what it says, in its unit."""
        self.callouts.append({"view": view, "at": at, "r": r, "n": n, "kind": kind, "unit": unit or self.unit, "count": count, **more})


def flat(part, w, h, t, holes, outline=None, cut=()):
    """A flat part with the face w x h and t thick, in mm: its three views. `holes`: (x, z, radius, what is drawn for it)."""
    front = outline or box(w, h)
    top, right = box(w, t), box(t, h)
    for x, z, r in holes:
        front += [("circle", x, z, r, "edge")] + cross(x, z, r)
        top += [("line", x - r, 0, x - r, t, "hidden"), ("line", x + r, 0, x + r, t, "hidden"), ("line", x, -2.5, x, t + 2.5, "centre")]
        right += [("line", 0, z - r, t, z - r, "hidden"), ("line", 0, z + r, t, z + r, "hidden"), ("line", -2.5, z, t + 2.5, z, "centre")]
    part.views = {"front": front + list(cut), "top": top, "right": right}
    part.size("front", (0, 0), (w, 0), w / part.k)
    part.size("front", (0, 0), (0, h), h / part.k)
    part.size("right", (0, 0), (t, 0), t / part.k, role="thick")
    part.thick = t / part.k


def through(w, h, t, holes, more=()):
    """The truth of a plate w x h x t with round holes right through it, and what else is cut away."""
    pieces = [(w * h * t, (w / 2, t / 2, h / 2))] + [(-math.pi * r * r * t, (x, t / 2, z)) for x, z, r in holes] + list(more)
    return truth([w, t, h], pieces, [((x, 0, z), (x, t, z), 2 * r) for x, z, r in holes])


def sizes_of(luck, unit, hole_unit):
    """A plate w x h x t in mm and the diameter of its holes, with numbers of their units."""
    k, hk = BY[unit], BY[hole_unit]
    w, h, t = luck.pick(LONG[unit]) * k, luck.pick(HIGH[unit]) * k, luck.pick(THICK[unit]) * k
    d = luck.pick([n for n in HOLE[hole_unit] if n * hk <= min(w, h) / 3.2]) * hk
    return w, min(w, h), t, d


def places(part, holes, w, h):
    """Where the holes are, for each way: from the left or the lower edge to the first one ("edge"; "middle" when all of them are in
    the middle that way), and from the first one to the next ("between"). A sheet can leave out the first two when the part is even."""
    xs, zs = sorted({round(x, 6) for x, _, _ in holes}), sorted({round(z, 6) for _, z, _ in holes})
    for k, (all_, long) in enumerate(((xs, w), (zs, h))):
        at = (lambda n: (n, 0)) if k == 0 else (lambda n: (0, n))
        alone = len(all_) == 1 and abs(all_[0] - long / 2) < 1e-6
        part.size("front", at(0), at(all_[0]), all_[0] / part.k, role="middle" if alone else "edge", away=2)
        for a, b in zip(all_, all_[1:2]):
            part.size("front", at(a), at(b), (b - a) / part.k, role="between", away=3)


def plate(luck, unit, hole_unit, kind="plate"):
    """A plate with one hole in its middle, with two beside each other, or with four."""
    part = Part(kind, unit)
    w, h, t, d = sizes_of(luck, unit, hole_unit)
    r, edge = d / 2, max(d, min(w, h) / 4)
    edge = round(edge / part.k * (8 if unit == "inch" else 1)) / (8 if unit == "inch" else 1) * part.k
    holes = {"plate": [(w / 2, h / 2, r)], "two-holes": [(edge, h / 2, r), (w - edge, h / 2, r)],
             "four-holes": [(x, z, r) for z in (edge, h - edge) for x in (edge, w - edge)]}[kind]
    flat(part, w, h, t, holes)
    part.callout("front", holes[-1][:2], r, d / BY[hole_unit], unit=hole_unit, count=len(holes))
    places(part, holes, w, h)
    part.even, part.truth = True, through(w, h, t, holes)
    return part


def bar(luck, unit, hole_unit):
    """A bar with three to five holes along its middle, as far from each other, and even about the middle."""
    part = Part("bar", unit)
    k = part.k
    many, pitch = luck.pick((3, 4, 5)), luck.pick({"inch": (0.75, 1), "mm": (20, 25)}[unit]) * k
    h, t = luck.pick({"inch": (0.5, 0.75, 1), "mm": (12, 15, 20, 25)}[unit]) * k, luck.pick(THICK[unit]) * k
    edge = luck.pick({"inch": (0.375, 0.5), "mm": (10, 12)}[unit]) * k
    w = (many - 1) * pitch + 2 * edge
    d = luck.pick([n for n in HOLE[hole_unit] if n * BY[hole_unit] <= h / 2.4]) * BY[hole_unit]
    holes = [(edge + i * pitch, h / 2, d / 2) for i in range(many)]
    flat(part, w, h, t, holes)
    part.callout("front", holes[-1][:2], d / 2, d / BY[hole_unit], unit=hole_unit, count=many)
    places(part, holes, w, h)
    part.even, part.truth = True, through(w, h, t, holes)
    return part


def ring(luck, unit, hole_unit, kind):
    """A spacer, a washer or a disc: round, with its axis from front to back."""
    part = Part(kind, unit)
    k = part.k
    wide = luck.pick({"inch": (0.75, 1, 1.25, 1.5), "mm": (20, 25, 30, 40)}[unit]) * k
    long = {"spacer": luck.pick({"inch": (0.5, 0.75, 1), "mm": (10, 15, 20, 25)}[unit]), "washer": luck.pick({"inch": (0.0625, 0.125), "mm": (1.5, 2, 3)}[unit]),
            "disc": luck.pick(THICK[unit])}[kind] * k
    d = 0 if kind == "disc" else luck.pick([n for n in HOLE[hole_unit] if n * BY[hole_unit] <= wide / 2]) * BY[hole_unit]
    m, r = wide / 2, wide / 2
    side = box(long, wide) + [("line", -2.5, m, long + 2.5, m, "centre")]
    front = [("circle", m, m, r, "edge")] + cross(m, m, r)
    if d:
        front.append(("circle", m, m, d / 2, "edge"))
        side += [("line", 0, m - d / 2, long, m - d / 2, "hidden"), ("line", 0, m + d / 2, long, m + d / 2, "hidden")]
        part.callout("front", (m, m), d / 2, d / BY[hole_unit], unit=hole_unit, angle=125)
    part.views = {"front": front, "right": side, "top": [("line", y1, x1, y2, x2, how) for _, x1, y1, x2, y2, how in side]}
    part.callout("front", (m, m), r, wide / k, kind="outside", angle=35)
    part.size("right", (0, 0), (long, 0), long / k, role="thick")
    part.thick, part.can = long / k, ((1, 2) if kind != "spacer" else (2,))
    pieces = [(math.pi * r * r * long, (m, long / 2, m))] + ([(-math.pi * d * d / 4 * long, (m, long / 2, m))] if d else [])
    part.truth = truth([wide, long, wide], pieces, [((m, 0, m), (m, long, m), d)] if d else [])
    return part
