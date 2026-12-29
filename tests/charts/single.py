"""Draws the cases of the table (#301): each as a small PDF of its own with nothing beside it, and the large sheets from the same lines, on which each
case has a numbered box. Original code, no packages.
"""

import dataclasses
import functools
import pathlib
import sys

import families
from families import ACROSS, APART, BOX, DOWN, FAMILIES, HEIGHT, WIDTH
from hand import Box
from ink import INCH_K, MM, Ink, book
from paper import CAP
from table import cases, parts_of, settings, write_answer, write_limits
from texts import bar
from title import MARGIN

sys.path.append(str(pathlib.Path(__file__).resolve().parent / "tolerances"))
FONT = "Arimo"  # the typeface of all cases that do not try one
ROOM = 20  # white around a case that stands alone
DRAWERS = {}  # the ways to draw that a line of the table can name: ways.py and its neighbours put them here
FULL = ACROSS * DOWN  # so many cases stand on one large sheet
FOR_THE_PAGE = {"std-untoleranced-basic"}  # its note is about each size of its page, so it stands on no page with other cases


def drawer(name):
    def keep(draw):
        DRAWERS[name] = draw
        return draw
    return keep


@functools.lru_cache(maxsize=None)
def table():
    """All cases by family, with all that can draw them."""
    families.load()
    import ways  # noqa: F401, PLC0415
    return cases()


def points(unit):
    return INCH_K if unit == "inch" else MM


@functools.lru_cache(maxsize=None)
def boxes():
    return {f"{f.name}: {name}": draw for f in FAMILIES.values() for name, draw in f.boxes}


def draw_in(b, case):
    """Draws a case in its box. What the drawing labels as sizes has to be what the line of the table says."""
    word, rest = case.how
    table()  # so that all that can draw is there
    before, font = len(b.s.labels["sizes"]), b.s.font
    size = b.s.size
    if word == "box":  # a shape that is written as a function of a family
        boxes()[rest](b)
    else:
        plain, named, words = settings(rest)
        b.s.font, high = named.pop("font", font), named.pop("letters", None)  # settings of each way: the typeface, and how high a capital is, in mm
        b.s.size = round(high * MM / CAP, 3) if high else size
        DRAWERS[word](b, *plain, say=words, **named)
    b.s.font, b.s.size = font, size
    drawn = " ; ".join(write_answer(size) for size in b.s.labels["sizes"][before:]) or "none"
    if drawn != case.answer:
        raise ValueError(f"{case.name}: the table says \"{case.answer}\", and the drawing shows \"{drawn}\"")


def about(s, made, unit):
    """What the labels say of the whole page."""
    return {"format": "pdf2sc chart, 1", "made": made, "unit": unit, "scale": "1:1", "points_per_unit": round(points(unit), 6),
            "page": {"width": s.width, "height": s.height, "unit": "point", "from": "top left"}}


def alone(case, font=FONT, form="text"):
    """(the PDF, its labels) of one case."""
    if case.how[0] == "tolerance":
        return of_tolerances(case)
    if case.how[0] == "row":
        s = text_alone(case, font, form)
    else:
        s = Ink(round(BOX[0] + 2 * ROOM), round(BOX[1] + 2 * ROOM), font, form)
        draw_in(Box(s, 1, case.shows, ROOM, ROOM, *BOX, points(case.unit), alone=True, case=case), case)
    s.labels |= {**about(s, {"case": case.name, "family": case.family, "font": font, "form": form}, case.unit), "answer": case.answer}
    return book([s.page(case.name)]), s.labels


def text_alone(case, font, form):
    """One row of words. A page without any line is refused as empty, and on one without a dimension the reader takes no plain number for a size, and
    rightly so. So a small bar with its length stands far below, as on the large sheet; nothing is asked about it."""
    parts = parts_of(case.how[1].partition(": ")[2])
    s = Ink(100, 200, font, form)
    s.width = max(260, round(s.long(parts)) + 80)
    bar(s)
    box = s.write(40, 150, parts)
    s.labels["texts"] = [{"number": 1, "family": case.shows, "parts": parts, "means": case.answers[0], "box": s.box_down(box), "turn": 0}]
    return s


# The sizes of the tolerance sheets
@functools.lru_cache(maxsize=None)
def tolerance_sheets():
    import draw  # noqa: PLC0415  (tests/charts/tolerances/draw.py)
    return {sheet.name.split("-")[0]: sheet for sheet in draw.SHEETS}


def its_box(case):
    """(the sheet, the box, its number) for `tolerance j1/J`, or `j3/C2` in a chain."""
    name, _, number = case.how[1].partition("/")
    sheet = tolerance_sheets()[name]
    return sheet, sheet.boxes["ABCDEFGHIJKL".index(number[0])], number


def of_tolerances(case):
    """One box of a tolerance sheet. Its title block names the unit, and has the general tolerance where the case is about that."""
    import draw  # noqa: PLC0415
    sheet, box, number = its_box(case)
    if len(number) > 1:  # one size of a chain
        long, words, truth = box.parts[int(number[1]) - 1]
        box = dataclasses.replace(box, shape="bar", parts=[(long, words, truth)])
    pdf, known = draw.draw(dataclasses.replace(sheet, boxes=[box], columns=1))
    if (drawn := write_limits(known["boxes"][0])) != case.answer:
        raise ValueError(f"{case.name}: the table says \"{case.answer}\", and the sheet shows \"{drawn}\"")
    return pdf, {**known, "made": {"case": case.name, "family": case.family}, "answer": case.answer}


# The large sheets
def sheets(some):
    """[the cases of one large sheet]: twenty of one unit on each, in the order of the table."""
    some = [c for c in some if c.name not in FOR_THE_PAGE]
    out = []
    for unit in dict.fromkeys(c.unit for c in some):
        mine = [c for c in some if c.unit == unit]
        out += [mine[i:i + FULL] for i in range(0, len(mine), FULL)]
    return out


def together(some, name, number, font=FONT):
    """The large sheet with these cases."""
    s = Ink(WIDTH, HEIGHT, font)
    s.titled(name, number, "INCHES" if some[0].unit == "inch" else "MILLIMETERS")
    for i, case in enumerate(some):
        x, y = MARGIN + APART + i % ACROSS * (BOX[0] + APART), HEIGHT - MARGIN - (i // ACROSS + 1) * (BOX[1] + APART)
        draw_in(Box(s, i + 1, case.name, x, y, *BOX, points(case.unit), case=case), case)
    s.labels |= about(s, {"family": name, "sheet": number, "font": font, "form": "text"}, some[0].unit)
    return s
