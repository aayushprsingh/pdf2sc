"""The true answer of slices 1 to 5 for a made-up sheet (#314), as the text that the tool of slices 6 to 8 reads.

The maker of the sheets (tests/sheets and tests/charts, on other branches until they are merged) draws each line with a pen that knows
its width and its dashes, and labels each size and each view. Here its pen is listened to: each line, round and small shape that it
draws is written down, but not the letters, which slices 2 to 4 have read. So the slice gets what is on the page, what the numbers say
and where the views are, and nothing of what it has to find: no dimension line, no end of a size, no scale.

Shares no code with the crate that it feeds. Original code, no packages.
"""

import math
import re

SMALL = 20.0  # points: a shape that is no longer is a mark, a longer one is lines
KINDS = {"length", "diameter", "radius", "depth", "angle", "thread", "chamfer"}


class Heard:
    """What the pen drew, in points from the top left corner of the page."""

    def __init__(self):
        self.rows, self.quiet = [], 0

    def pen(self, sheet, width, dash):
        if dash:
            return "chain" if len(dash.split()) >= 4 else "dashed"
        return "thick" if width >= 0.9 * sheet.look.get("thick", 1.4) else "thin"

    def line(self, sheet, x1, y1, x2, y2, width, dash):
        if not self.quiet:
            (a, b), (c, d) = sheet.shown(x1, y1), sheet.shown(x2, y2)
            self.rows.append(f"line {a:.3f} {b:.3f} {c:.3f} {d:.3f} {self.pen(sheet, width, dash)}")

    def ring(self, sheet, x, y, r, width, dash, start, end):
        if not self.quiet:
            a, b = sheet.shown(x, y)
            self.rows.append(f"round {a:.3f} {b:.3f} {r:.3f} {self.pen(sheet, width, dash)} {'whole' if end - start >= 360 else 'piece'}")

    def path(self, sheet, points, width, close, fill, dash):
        if self.quiet or len(points) < 2:
            return
        shown = [sheet.shown(x, y) for x, y in points]
        reach = max(math.dist(p, q) for p in shown for q in shown)
        if reach <= SMALL:
            flat = " ".join(f"{x:.3f} {y:.3f}" for x, y in shown)
            self.rows.append(f"shape {'closed' if close else 'open'} {'filled' if fill else 'stroked'} {flat}")
        elif not fill:  # a long bent line is its pieces; a painted face is no line
            for (a, b), (c, d) in zip(shown, shown[1:] + (shown[:1] if close else [])):
                self.rows.append(f"line {a:.3f} {b:.3f} {c:.3f} {d:.3f} {self.pen(sheet, width, dash)}")


def listen(paper_module, more=()):
    """Makes each sheet of the maker tell a `Heard` what it draws. `more`: classes that write letters in their own way. Gives the function
    that ends it."""
    paper = paper_module.Paper
    before = {(c, name): c.__dict__[name] for c in (paper, *more) for name in ("line", "path", "ring", "text", "__init__") if name in c.__dict__}

    def start(self, *args, **kwargs):
        self.heard = Heard()
        before[(paper, "__init__")](self, *args, **kwargs)

    def line(self, x1, y1, x2, y2, width=0.35, dash=""):
        self.heard.line(self, x1, y1, x2, y2, width, dash)
        self.heard.quiet += 1  # a dashed line may be drawn as strokes: they are the same line
        try:
            before[(paper, "line")](self, x1, y1, x2, y2, width, dash)
        finally:
            self.heard.quiet -= 1

    def path(self, points, width, close=False, fill=False, dash=""):
        self.heard.path(self, points, width, close, fill, dash)
        before[(paper, "path")](self, points, width, close, fill, dash)

    def ring(self, x, y, r, width, dash="", start=0, end=360):
        self.heard.ring(self, x, y, r, width, dash, start, end)
        self.heard.quiet += 1
        try:
            before[(paper, "ring")](self, x, y, r, width, dash, start, end)
        finally:
            self.heard.quiet -= 1

    def letters(of):
        def text(self, *args, **kwargs):
            self.heard.quiet += 1  # letters as strokes are letters, not lines
            try:
                return before[(of, "text")](self, *args, **kwargs)
            finally:
                self.heard.quiet -= 1
        return text

    paper.__init__, paper.line, paper.path, paper.ring = start, line, path, ring
    for c in (paper, *more):
        if (c, "text") in before:
            c.text = letters(c)

    def end():
        for (c, name), old in before.items():
            setattr(c, name, old)
    return end


def in_line(views):
    """For each view the views that stand in line with it: over each other with the same width, or side by side with the same height.
    A detail stands in no line."""
    def share(a, b, k):
        both = min(a[k + 2], b[k + 2]) - max(a[k], b[k])
        return both / max(1e-9, min(a[k + 2] - a[k], b[k + 2] - b[k]))

    out = [[] for _ in views]
    for i, v in enumerate(views):
        for j, w in enumerate(views):
            if i != j and "of" not in v and "of" not in w:
                a, b = v["box"], w["box"]
                if (share(a, b, 0) > 0.8 and share(a, b, 1) <= 0) or (share(a, b, 1) > 0.8 and share(a, b, 0) <= 0):
                    out[i].append(j)
    return out


def said(labels):
    """The scales that the title block names, as points for one unit: one for inches and one for mm, because it does not say which."""
    for other in labels["others"]:
        if other["kind"] == "title block":
            for row in other.get("text") or ():
                found = len(row) == 2 and row[0] == "SCALE" and re.fullmatch(r"(\d+(?:\.\d+)?):(\d+(?:\.\d+)?)", row[1])
                if found:
                    k = float(found[1]) / float(found[2])
                    return [72 * k, 72 * k / 25.4]
    return []


def numbers_of(labels):
    """The sizes that are numbers for this slice: their numbers in the labels. Words that are no size are none."""
    return [i for i, s in enumerate(labels["sizes"]) if s["kind"] != "none"]


def text_of(labels, heard, charts=False):
    """The sheet as the tool reads it."""
    rows = ["# pdf2sc ties, 1: the true answer of slices 1 to 5"]
    lines = [[] for _ in labels["views"]] if charts else in_line(labels["views"])
    for view, others in zip(labels["views"], lines):
        rows.append("view " + " ".join(f"{n:.3f}" for n in view["box"]) + " 0 " + " ".join(map(str, others)))
    rows += [f"said {k:.6f}" for k in said(labels)]
    rows += heard.rows
    for i in numbers_of(labels):
        s = labels["sizes"][i]
        value = "-" if s["value"] is None else repr(float(s["value"]))
        sort = s["kind"] if s["kind"] in KINDS else "other"
        box = " ".join(f"{n:.3f}" for n in s["box"])
        rows.append(f"number {box} {s['turn']:.3f} {sort} {value} {s.get('count') or 1} {' '.join(s['text'].split())}")
    return "\n".join(rows) + "\n"
