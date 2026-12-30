"""Draws one unit sheet (#301, skill 3): an easy part, a flat plate or a turned sleeve, with a number for each of its sizes, and only
the signs of its unit that sheets.py asks for. Paper, letters, views and title blocks are those of tests/sheets. Original code, no packages.
"""

import pathlib
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2] / "sheets"))
from drawn import View  # noqa: E402
from make import moved, placed  # noqa: E402
from paper import DIA, Paper, around, pen  # noqa: E402
from parts import Bar, Long, Part, Rod, Round  # noqa: E402
from styles import Luck, looks  # noqa: E402
from title import MARGIN, Title, frame, notes  # noqa: E402

THREAD = "\x01"  # before the words of a thread or a drill: no sign for a diameter stands there
UNDER = "\n"  # what is behind it stands under the dimension line
LIMITS = "\t"  # two limits, small, one above the other, behind the number
PAPERS = {"mm": ((842, 595), (1191, 842)), "inch": ((792, 612), (1224, 792))}
SCALES = {"mm": ((20, "20:1"), (10, "10:1"), (5, "5:1"), (2, "2:1"), (1, "1:1"), (0.5, "1:2"), (0.2, "1:5")), "inch": ((2, "2:1"), (1, "1:1"), (0.5, "1:2"), (0.25, "1:4"), (0.125, "1:8"))}
SMALLER = 0.94  # "fit to page": the lines then have no usual scale in any unit


class UnitPaper(Paper):
    """A paper that also writes a thread at a leader, two numbers above each other, and two limits."""

    def split(self, words):
        words = words.replace(DIA + THREAD, "").replace(THREAD, "")
        # What stands behind a hole, THRU, belongs to its first number and not to what is small or below.
        found = re.search(" THRU.*", words) if UNDER in words or LIMITS in words else None
        words, tail = (words[:found.start()], found[0]) if found else (words, "")
        first, _, under = words.partition(UNDER)
        first, *limits = first.split(LIMITS)
        return (first, limits, under, tail) if limits else (first + tail, limits, under, "")

    def wide(self, words, size=None):
        size = size or self.size
        first, limits, under, tail = self.split(words)
        return max(super().wide(first, size) + self.small(limits, size) + super().wide(tail, size), super().wide(under, size))

    def small(self, limits, size):
        """How much room the limits need."""
        return 2 + max(super(UnitPaper, self).wide(w, 0.75 * size) for w in limits) if limits else 0

    def put(self, x, y, words, size=None, turn=0):
        size = size or self.size
        first, limits, under, tail = self.split(words)
        up = (0, 1) if not turn else (-1, 0)
        along = (1, 0) if not turn else (0, 1)
        long, own = self.wide(words, size), lambda w: super(UnitPaper, self).wide(w, size)

        def at(right, high):
            return x + right * along[0] + high * up[0], y + right * along[1] + high * up[1]
        shift = (long - own(first)) / 2 if under else 0
        boxes = [super().put(*at(shift, 0), first, size, turn)]
        for words, high in zip(limits, (0.5, -0.36)):
            boxes.append(super().put(*at(own(first) + 2, high * size), words, 0.75 * size, turn))
        if tail:
            boxes.append(super().put(*at(own(first) + self.small(limits, size), 0), tail, size, turn))
        if under:
            boxes.append(super().put(*at((long - own(under)) / 2, -1.5 * size), under, size, turn))
        return around(*boxes)

    def is_size(self, words, value, *rest, **more):
        super().is_size(re.sub(f"{DIA}{THREAD}|{THREAD}", "", words), value, *rest, **more)


def plate(unit, v, say):
    """`v`: long, wide, thick, the hole, how far it is from the edges, the bore. `say`: the words for a size by its name."""
    long, wide, thick, hole, edge, bore = v
    holes = [Rod(1, (x, z), hole, 0, thick) for z in (edge, wide - edge) for x in (edge, long - edge)]
    middle = Rod(1, (long / 2, wide / 2), bore, 0, thick)
    one = lambda name, value, *where: Long(*where, letter=say(name, value))
    return Part("COVER PLATE", unit, "STEEL", ("front", "side"), (Bar(((0, 0), (long, 0), (long, wide), (0, wide)), thick),), (*holes, middle), (
        one("edge", edge, "front", (0, 0, 0), (edge, 0, edge), "below"),
        one("pitch", long - 2 * edge, "front", (edge, 0, edge), (long - edge, 0, edge), "below"),
        one("long", long, "front", (0, 0, 0), (long, 0, 0), "below", 1),
        one("rise", wide - 2 * edge, "front", (edge, 0, edge), (edge, 0, wide - edge), "left"),
        one("wide", wide, "front", (0, 0, 0), (0, 0, wide), "left", 1),
        one("thick", thick, "side", (0, 0, 0), (0, thick, 0), "below"),
        Round("front", holes[3], "right", count=4, through=True, letter=say("hole", hole)),
        Round("front", middle, "left", through=True, letter=say("bore", bore)))), \
        [edge, long - 2 * edge, long, wide - 2 * edge, wide, thick, hole, bore]


def sleeve(unit, v, say):
    """`v`: three diameters, how long the first two are, the whole length, the bore."""
    a, b, c, first, second, long, bore = v
    r = a / 2
    adds = Rod(0, (r, r), a, 0, first), Rod(0, (r, r), b, first, first + second), Rod(0, (r, r), c, first + second, long)
    hole = Rod(0, (r, r), bore, 0, long)
    one = lambda name, value, *where, **more: Long(*where, letter=say(name, value), **more)
    return Part("STEPPED SLEEVE", unit, "STEEL", ("front", "side"), adds, (hole,), (
        one("edge", first, "front", (0, 0, 0), (first, 0, r - b / 2), "below"),
        one("pitch", second, "front", (first, 0, r - b / 2), (first + second, 0, r - c / 2), "below"),
        one("long", long, "front", (0, 0, 0), (long, 0, r - c / 2), "below", 1),
        one("wide", a, "front", (0, 0, 0), (0, 0, a), "left", round=True),
        one("thick", c, "front", (long, 0, r - c / 2), (long, 0, r + c / 2), "right", round=True),
        one("rise", b, "front", (first + second, 0, r - b / 2), (first + second, 0, r + b / 2), "right", 1, round=True),
        Round("side", hole, "right", through=True, letter=say("bore", bore)))), [first, second, long, a, c, b, bore]


def block(part, rows, luck, scale):
    said = [("TITLE", part.title), ("DWG NO", f"{luck.pick('ABCDEFGH')}{int(luck.between(1000, 9999))}"), ("REV", luck.pick("ABCD")),
            ("MATERIAL", part.material), *([("SCALE", scale)] if scale else []), *rows, ("PROJECTION", "THIRD ANGLE"), ("DRAWN", "BY A SCRIPT"),
            ("DATE", f"2026-{int(luck.between(1, 12)):02d}-{int(luck.between(1, 28)):02d}"), ("SHEET", "1 OF 1")]
    return said


def attempt(part, look, words, paper, scale, one):
    times, name = scale
    k = times * (one.lines or (pen.MM if part.unit == "mm" else pen.INCH))
    luck, scratch, s = Luck(f"{words}/sheet"), UnitPaper(*paper, look), UnitPaper(*paper, look)
    asked = {n: [o for o in part.sizes if o.view == v] for n, v in (("front", "front"), ("right", "side"))}
    views = {n: View(scratch, part, n, asked[n], k) for n in asked}
    reach = {}
    for n, v in views.items():
        v.draw()
        reach[n] = scratch.reach
    at = placed(list(views), reach, look["space"], "third")
    whole = around(*(moved(reach[n], *at[n]) for n in views))
    title = Title(look, block(part, one.rows, luck, (one.scale_said or name) if one.scale else None), s.width)
    lines = 12 * (len(one.notes) + 1) + 6 if one.notes else 0
    low = MARGIN + (title.high + lines if title.form == "strip" else max(title.high, lines)) + 10
    room = s.width - 2 * MARGIN - 16 - (whole[2] - whole[0]), s.height - MARGIN - 8 - low - (whole[3] - whole[1])
    if min(room) < 0:
        return None
    x, y = MARGIN + 8 + room[0] / 2 - whole[0], low + room[1] / 2 - whole[1]
    frame(s, look)
    title.draw(s, s.width - MARGIN, MARGIN)
    if one.notes:
        notes(s, one.notes, MARGIN + 10, MARGIN + 8 + (title.high if title.form == "strip" else 0))
    for n, v in views.items():
        v.s, v.x, v.y = s, at[n][0] + x, at[n][1] + y
        v.draw()
    s.printed = 1.0 if one.true_size else SMALLER
    return s


def draw(one):
    """(the sheet, its sizes in mm) for one row of sheets.py."""
    luck = Luck(one.name)
    look = {**looks("no-unit", luck), "signs": "text", "letters": "helvetica"}
    if one.under:  # the second number has its place under an unbroken line
        look.update(words="above", upright=False, step=max(look["step"], 44), first=36)
    if one.stacked:
        look["step"] = max(look["step"], 26)
    part, sizes = {"plate": plate, "sleeve": sleeve}[one.shape](one.unit, one.values, one.say)
    for paper in PAPERS[one.paper or one.unit]:
        for scale in SCALES[one.unit]:
            if s := attempt(part, look, one.name, paper, scale, one):
                return s, [round(n * (25.4 if one.unit == "inch" else 1), 4) for n in sizes]
    raise ValueError(f"{one.name}: no paper has room for it")

