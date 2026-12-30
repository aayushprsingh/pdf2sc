"""Draws a simple part as a person at home does (#301): one, two or three views, the sizes written as the sheet's look says, a
hole named in words, and what such a sheet often leaves out. The PDF is written by the pen of tests/drawings, without packages.
Original code.
"""

import importlib.util
import math
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("pen", HERE.parent / "drawings/pen.py")
pen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pen)

MM = pen.MM
DIA, CBORE, DEEP = "\u00d8", "\u2334", "\u21a7"
WIDTH = {"edge": (1.0, ""), "hidden": (0.5, "5 2.5"), "centre": (0.3, "12 3 3 3")}
FIRST, NEXT = 30, 24  # points from a view to its first dimension line, and to the next one
PITCH = {"M5": "0.8", "M6": "1", "M8": "1.25"}  # the coarse pitches, as docs/decisions/62-tap-drill.md has them
# How people write a hole, a thread, a counterbore, a radius and an outside diameter. {d} is the number with its unit.
HOLES = ("{o}{d}", "{o}{d} THRU", "{d} DIA", "{d} DIA THRU", "{d} HOLE", "DRILL {d} THRU", "{d} DRILL", "{d} DRILL THRU", "{o}{d} THRU ALL", "{d} THRU")
COUNTS = ("{n}X {c}", "{c} {n} PLCS", "{c} - {n} HOLES", "({n}) {c}", "{c} {n} PLACES")
THREADS = ("{t}", "{t} THRU", "TAP {t} THRU", "{t} TAP", "{t} TAP THRU")
CBORES = (f"{DIA}{{d}} THRU C'BORE {DIA}{{w}} X {{z}} DEEP", "{d} DRILL THRU, {w} CBORE {z} DEEP", f"{DIA}{{d}} THRU {CBORE}{DIA}{{w}} {DEEP}{{z}}")
RADII = ("R{d}", "R{d} TYP", "4X R{d}", "R{d} 4 PLCS", "{d} R")
OUTSIDE = ("{o}{d}", "{d} DIA", "{d} OD", "OD {d}")
THICK = ("{d} THK", "THICK {d}", "{d} THICK", "THICKNESS {d}", "{d} PLATE", "MATL {d} ALUM", "{d} STOCK", "THK {d}")


class Paper(pen.Sheet):
    """`closed`: each line is a closed path, as some drawing programs write it."""

    def __init__(self, look):
        super().__init__(842, 595, unit=1.0, arrows=look["arrows"], words=look["words"], size=look["size"])
        self.closed = look["closed"]

    def line(self, x1, y1, x2, y2, width=0.35, dash=""):
        if not self.closed:
            return super().line(x1, y1, x2, y2, width, dash)
        self.out.append(f"{width} w [{dash}] 0 d {x1:.3f} {y1:.3f} m {x2:.3f} {y2:.3f} l h S")


def fraction(n):
    whole, part = divmod(round(n * 64), 64)
    low = math.gcd(part, 64)
    rest = f"{part // low}/{64 // low}" if part else ""
    return f"{whole} {rest}".strip() if whole else rest or "0"


def number(n, unit, look, marked=True):
    """A number as the sheet writes it, with the sign of its unit where the look puts one."""
    if unit == "mm":
        said = f"{n:.2f}".rstrip("0").rstrip(".")
    elif look["form"] == "fraction" and abs(n * 64 - round(n * 64)) < 1e-6:
        said = fraction(n)
    elif look["form"] == "three" and abs(n * 1000 - round(n * 1000)) < 1e-6:
        said = f"{n:.3f}"
    else:
        said = f"{n:.5f}".rstrip("0").rstrip(".")  # .65625 in full: the truth is the number that the sheet says
    if unit == "inch" and look["form"] in ("point", "three") and said.startswith("0."):
        said = said[1:]
    said += look["marks"][unit] if marked and look["marks"][unit] else ""
    if look["both"] and unit == "inch":
        said += f" [{n * 25.4:.2f}]".replace(".00]", "]")
    return said


def extent(view):
    """How wide and high a view is, by its edges."""
    xs, ys = [], []
    for kind, *n in view:
        if kind == "line" and n[4] == "edge":
            xs += [n[0], n[2]]
            ys += [n[1], n[3]]
        elif kind == "circle" and n[3] == "edge":
            xs += [n[0] - n[2], n[0] + n[2]]
            ys += [n[1] - n[2], n[1] + n[2]]
    return max(xs), max(ys)


def show(sheet, view, look):
    for kind, *n in view:
        if kind == "line" and (n[4] == "edge" or look[n[4]]):
            width, dash = WIDTH[n[4]]
            sheet.line(*sheet.at(n[0], n[1]), *sheet.at(n[2], n[3]), width, dash)
        elif kind == "circle":
            sheet.arc(*sheet.at(n[0], n[1]), n[2] * sheet.unit)
        elif kind == "arc":
            sheet.arc(*sheet.at(n[0], n[1]), n[2] * sheet.unit, n[3], n[4])


def measure(sheet, size, words, wide, high):
    """A size outside of its view: below or left of it, `away` lines far; above or right when that is below zero."""
    a, b = sorted((size["a"], size["b"]))
    far = FIRST + NEXT * (abs(size["away"]) - 1)
    level, s = a[1] == b[1], sheet.unit
    if level:
        off = -(a[1] * s + far) if size["away"] > 0 else (high - a[1]) * s + far
    else:
        off = a[0] * s + far if size["away"] > 0 else -((wide - a[0]) * s + far)
    long = math.dist(a, b) * s
    sheet.across(a, b, off, words, size["n"], narrow=long < sheet.wide(words) + 26)


def callout(part, c, look):
    """The words at a leader."""
    d, o = number(c["n"], c["unit"], look) if c["kind"] != "thread" else c["n"], DIA if look["sign"] else ""
    if c["kind"] == "thread":
        name = d + ("x" + PITCH[d] if look["pitch"] and d in PITCH else "")
        words = look.pick(THREADS).format(t=name)
    elif c["kind"] == "cbore":
        words = look.pick(CBORES).format(d=d, w=number(c["wide"], c["unit"], look), z=number(c["deep"], c["unit"], look))
    elif c["kind"] == "radius":
        words = look.pick(RADII).format(d=d)
    elif c["kind"] == "outside":
        words = look.pick(OUTSIDE).format(d=d, o=DIA)
    else:
        words = look.pick(HOLES).format(d=d, o=o)
        if not o and words == d:
            words = f"{d} HOLE"  # a bare number at a round says too little, also to a person
    if c["count"] > 1 and c["kind"] != "radius":
        # "4X 4 HOLE" can be read in two ways by a person too.
        words = look.pick(COUNTS).format(n=c["count"], c=f"{d} DIA" if words.endswith("HOLE") else words)
    return words


def draw(part, look):
    """(the sheet, what it says and what it leaves out)"""
    sheet, says = Paper(look), {"views": look["views"], "texts": []}
    names = ["front"] + {1: [], 2: [look["second"]], 3: ["top", "right"]}[look["views"]]
    wide, high = extent(part.views["front"])
    s = MM * look["scale"]
    gap = 100
    origin = {"front": (165, 175), "top": (165, 175 + high * s + gap), "right": (165 + wide * s + 120, 175)}
    if look["frame"]:
        for a in ((24, 24, 818, 24), (818, 24, 818, 571), (818, 571, 24, 571), (24, 571, 24, 24)):
            sheet.line(*a, 0.8)
    thick_at = "right" if "right" in names else "top" if "top" in names else None
    left_out = set()
    for name in names:
        sheet.view(*origin[name], s)
        show(sheet, part.views[name], look)
    for size in part.sizes:
        view, role = size["view"], size["role"]
        if role == "thick" and view not in names:
            if thick_at is None:
                continue
            # The same thickness in the view from above: up and down at its right side.
            t = size["b"][0]
            w = extent(part.views["top"])[0]
            size = dict(size, view="top", a=(w, 0), b=(w, t), away=-1)
            view = "top"
        if view not in names:
            continue
        if look["even"] and role in ("edge", "middle") and part.even:
            left_out.add("place")
            continue
        sheet.view(*origin[view], s)
        words = (DIA if size["round"] else "") + number(size["n"], size["unit"], look)
        measure(sheet, size, words, *extent(part.views[view]))
        says["texts"].append(words)
    shown = [c for c in part.callouts if c["view"] in names]
    for i, c in enumerate(shown):
        sheet.view(*origin[c["view"]], s)
        words = callout(part, c, look)
        angle = c.get("angle", 50)
        top = origin[c["view"]][1] + extent(part.views[c["view"]])[1] * s
        tip = sheet.at(*c["at"])[1] + c["r"] * s * math.sin(math.radians(angle))
        drop = (top + 20 + 18 * i - tip) / math.sin(math.radians(angle))
        sheet.leader(*c["at"], c["r"], angle, 12 if angle < 90 else -12, words, c["n"] if c["kind"] != "thread" else None, drop=max(drop, 12))
        says["texts"].append(words)
        through = "THRU" in words or look["hidden"] and look["views"] > 1
        if c["kind"] in ("hole", "thread", "cbore") and not through:
            left_out.add("depth")
    notes = list(look["notes"])
    if look["views"] == 1 and part.thick is not None and look.chance(0.85):
        notes.insert(0, look.pick(THICK).format(d=number(part.thick, part.unit, look)))
    elif look["views"] == 1 and part.kind != "pin":
        left_out.add("thickness")  # nothing says it: such a sheet has to be asked about
    if look["title"]:
        notes += [part.name, look["title"]]
    for i, words in enumerate(notes):
        sheet.text(560, 40 + 14 * (len(notes) - 1 - i), words, 10)
    says["notes"], says["leaves_out"] = notes, sorted(left_out | set(look["no"]))
    return sheet, says
