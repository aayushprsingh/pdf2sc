#!/usr/bin/env python3
"""Tests of small views, of a side that no view shows, and of lines and sizes that nothing goes by (#78): each is used or a
question, and never left out without a word. Needs solidcraft-cli, and pdf.js for the way through a PDF. Original code.
Usage: python3 tools/roundtrip/test_small_views.py"""

import copy
import math
import pathlib
import tempfile
import unittest
from concurrent.futures import ThreadPoolExecutor

import own_parts
import small_parts
from cad import run
from left_over import no_line_beyond, no_open_side, no_other_view
from linework import NotBuilt, outer_loop, views_of
from own_parts import box, hole
from places import roles
from rebuild import build, without_marks
from roundtrip import built, draw_one, ideal, read
from test_another import SCALE, sheet
from test_whole import HAVE, PAGE


def asked(page):
    """What the builder asks about the lines of this sheet, or None."""
    try:
        views = [without_marks(v) for v in views_of(page)]
        no_other_view(page, views)
        roles(views)
        no_open_side(views, {id(v): outer_loop(v) for v in views})
        no_line_beyond(page, views, False)
    except NotBuilt as why:
        return str(why)
    return None


def lines_of(points):
    return [(a, b, False) for a, b in zip(points, points[1:] + points[:1])]


@unittest.skipUnless(HAVE and (PAGE / "reader.bin").is_file(), "needs solidcraft-cli and the built page, see README.md")
class Bars(unittest.TestCase):
    def state(self, commands, change=lambda got: None):
        with tempfile.TemporaryDirectory() as folder:
            folder = pathlib.Path(folder)
            step = folder / "part.step"
            run([*commands, ("file.export_step", {"path": str(step)})])
            drawn = draw_one(step, None, folder, True)
            self.assertEqual(drawn["state"], "drawn", drawn.get("why"))
            got = ideal(read(folder / f"{drawn['number']}.pdf", PAGE), drawn["sheet"])
            change(got)
            out = built(got, step, drawn)
            return out["state"], out.get("why")

    def test_a_small_end_view_is_built_as_it_is(self):
        for shape in small_parts.SHAPES:
            for w, long in ((2, 80), (6, 300)):
                with self.subTest(shape, w=w, long=long):
                    self.assertEqual(self.state(small_parts.bar(shape, w, long))[0], "same")

    def test_without_its_end_view_a_bar_is_a_question(self):
        def drop(got):
            views = views_of(got)
            end = min(views, key=lambda v: v.x1 - v.x0)
            is_end = lambda p: end.x0 - 1 < p[0] < end.x1 + 1 and end.y0 - 1 < p[1] < end.y1 + 1
            for group in got["drawn"]:
                group["lines"] = [x for x in group["lines"] if not is_end(x[0])]

        for shape in ("triangle", "square"):
            for w in (2, 12):
                with self.subTest(shape, w=w):
                    change = drop if shape == "triangle" else lambda got: None  # a square bar gets two views anyway
                    self.assertEqual(self.state(small_parts.bar(shape, w, 80), change), ("not built", "a side that no view shows"))


BLOCK = box(0, 0, 0, 60, 40, 30)
PARTS = {
    "a block": [BLOCK],
    "a hole down": [BLOCK, hole(20, 15, 0, 8, 30)],
    "a hole from the front": [BLOCK, hole(20, 0, 12, 8, 40, "Y")],
    "a blind hole": [BLOCK, hole(20, 15, 18, 8, 12)],
    "two blind holes": [BLOCK, hole(15, 15, 22, 6, 8), hole(40, 25, 0, 6, 8)],
    "a counterbore": [BLOCK, hole(20, 15, 0, 6, 30), hole(20, 15, 20, 12, 10)],
    "a step": [BLOCK, box(35, 0, 18, 25, 40, 12, "cut")],
    "a step at the back": [BLOCK, box(35, 25, 0, 25, 15, 30, "cut")],
    "a channel": [BLOCK, box(20, 0, 10, 20, 40, 20, "cut")],
    "two pieces": [BLOCK, box(35, 0, 18, 25, 40, 12, "cut"), box(35, 30, 0, 25, 10, 18, "cut")],
    "a piece with a hole": [BLOCK, box(35, 0, 18, 25, 40, 12, "cut"), box(35, 30, 0, 25, 10, 18, "cut"), hole(48, 15, 0, 6, 18)],
    "a window": [BLOCK, box(15, 10, 0, 20, 18, 30, "cut")],
    "a slot": [BLOCK, *own_parts.slot(20, 35, 18, 8, 30)],
    "cut corners": [BLOCK, own_parts.bevels(own_parts.corners(60, 40, 30), 7)],
    "round corners": [BLOCK, own_parts.rounds(own_parts.corners(60, 40, 30), 7)],
}


def slanted(edge, x0, x1, bow):
    """Cuts all that lies behind a slanted or a hollow round face from edge to edge of the block, along x from x0 to x1."""
    y, z = (0 if edge & 1 else 40), (0 if edge & 2 else 30)
    a, b, far = [40 - y, z], [y, 30 - z], [y, z]
    side = [("sketch.line", {"points": [a, b], "infer": False})]
    if bow:
        middle = [far[0] + (20 - far[0]) * 0.6, far[1] + (15 - far[1]) * 0.6]
        side = [("sketch.arc.three_point", {"start": a, "through": middle, "end": b})]
    edges = [("sketch.line", {"points": [p, q], "infer": False}) for p, q in ((b, far), (far, a))]
    return [("sketch.create", {"plane": "YZ", "name": "Cut"}), *side, *edges, ("sketch.finish", {}),
            ("solid.extrude", {"sketch": "Cut", "profiles": "all", "start_offset": x0, "distance": x1 - x0, "operation": "cut"})]


def drawing(page):
    """The lines of a sheet, so that two of them can be compared: places on them, 1 point from each other."""
    out = {True: set(), False: set()}
    for group in page["drawn"]:
        for a, b, dash in group["lines"]:
            n = max(1, round(math.dist(a, b)))
            out[dash] |= {(round(a[0] + (b[0] - a[0]) * i / n), round(a[1] + (b[1] - a[1]) * i / n)) for i in range(n + 1)}
        for c in group["arcs"]:
            n = max(1, round(c["radius"] * c["sweep"]))
            at = [c["from"] + c["sweep"] * i / n for i in range(n + 1)]
            out[c["dash"]] |= {(round(c["centre"][0] + c["radius"] * math.cos(t)), round(c["centre"][1] + c["radius"] * math.sin(t))) for t in at}
    return out


def alike(one, other):
    """Do both have their lines at the same places? A hidden line under a seen one shows nothing."""
    beside = lambda p, all_: any((p[0] + i, p[1] + k) in all_ for i in (-1, 0, 1) for k in (-1, 0, 1))
    for a, b in ((one, other), (other, one)):
        if not all(beside(p, b[False]) for p in a[False]) or not all(beside(p, b[True] | b[False]) for p in a[True]):
            return False
    return True


@unittest.skipUnless(HAVE, "needs solidcraft-cli")
class Sides(unittest.TestCase):
    def test_what_a_slanted_side_would_not_change_is_a_question(self):
        """Each part from the front and from above, and once more with a face from edge to edge cut along the whole part or one
        piece of it. When both have the same drawing, the builder has to ask. It asks once more than it would have to: a hole that
        a view shows dashed is no reason for it."""
        with ThreadPoolExecutor(4) as pool:
            pages = dict(zip(PARTS, pool.map(sheet, PARTS.values())))
            ranges = [(0, 60), (0, 35), (35, 60)]
            jobs = [(name, edge, reach, bow) for name in PARTS for edge in range(4) for reach in ranges for bow in (False, True)]
            cut = pool.map(lambda j: sheet([*PARTS[j[0]], *slanted(j[1], *j[2], j[3])]), jobs)
            found = {name: [] for name in PARTS}
            for job, page in zip(jobs, cut):
                if alike(drawing(pages[job[0]]), drawing(page)):
                    found[job[0]].append(job[1:])
        self.assertTrue(found["a block"], "the test itself: a block and a three-cornered bar are alike")
        for name, others in found.items():
            with self.subTest(name, others=others):
                self.assertEqual(asked(pages[name]), "a side that no view shows" if others or name == "two blind holes" else None)

    def test_the_third_view_answers_it(self):
        self.assertIsNone(asked(sheet([BLOCK], ("front", "above", "right"))))


@unittest.skipUnless(HAVE, "needs solidcraft-cli")
class Lines(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.page = sheet(PARTS["a hole down"])

    def with_lines(self, width=1.4, lines=(), arcs=(), chain=False):
        page = copy.deepcopy(self.page)
        page["drawn"].append({"width": width, "chain": chain, "lines": list(lines), "arcs": list(arcs)})
        if width == 1.4:  # the outlines are one group
            more = page["drawn"].pop()
            page["drawn"][0]["lines"] += more["lines"]
            page["drawn"][0]["arcs"] += more["arcs"]
        return page

    def test_what_stands_beside_the_views(self):
        self.assertIsNone(asked(self.page))
        ring = {"centre": (900, 200), "radius": 6, "from": 0.0, "sweep": 2 * math.pi, "dash": False}
        roof = lines_of([(900, 200), (912, 200), (900, 212)])
        for arcs, lines in (([ring], []), ([], roof)):
            self.assertEqual(asked(self.with_lines(lines=lines, arcs=arcs)), "a small shape that lines up with no view")
        self.assertIsNone(asked(self.with_lines(lines=roof[:2])), "an arrow has loose ends")
        self.assertIsNone(asked(self.with_lines(lines=[((595, 10), (595, 40), False)])), "a centering mark")
        self.assertEqual(asked(self.with_lines(lines=lines_of([(20, 700), (1170, 700), (1170, 740), (20, 740)]))), "a shape as wide as the page")

    def test_a_view_in_another_kind_of_line(self):
        high = 40 * SCALE / 2
        end = lines_of([(500, 400 - high), (560, 400 + high), (500, 400 + high)])
        self.assertEqual(asked(self.with_lines(0.5, end)), "a view in another kind of line")
        self.assertIsNone(asked(self.with_lines(0.5, lines_of([(500, 300), (560, 330), (500, 330)]))), "in line with nothing")

    def test_an_edge_inside_of_such_a_view_does_not_hide_it(self):
        high = 40 * SCALE / 2
        low, top, step = 400 + high, 400 - high, 400 + high / 4
        end = lines_of([(500, low), (500, top), (530, top), (530, step), (560, step), (560, low)])
        rib = [((510, step), (510, top), False), ((510, top), (530, top), False), ((530, top), (530, step), False), *lines_of([(500, step), (560, step), (560, low), (500, low)])]
        asks = "a view in another kind of line"
        self.assertEqual(asked(self.with_lines(0.5, [*end, ((530, step), (500, step), False)])), asks, "an edge from its corner")
        self.assertEqual(asked(self.with_lines(0.5, [*end, ((530, step), (515, step), False)])), asks, "an edge with a loose end")
        self.assertEqual(asked(self.with_lines(0.5, rib)), asks, "a rib on the middle of a longer side")
        two = self.with_lines(0.5, end[:3])
        two["drawn"].append({"width": 0.7, "chain": False, "lines": end[3:], "arcs": []})
        self.assertEqual(asked(two), asks, "in two widths")
        self.assertIsNone(asked(self.with_lines(0.5, end[:5])), "not closed")

    def test_a_size_with_outlined_arrows_is_no_view(self):
        """A dimension line over the whole height of a view between two closed arrows, from tip to tip and from base to base."""
        low, top = 400 + 40 * SCALE / 2, 400 - 40 * SCALE / 2
        arrows = [*lines_of([(560, top), (558, top + 10), (562, top + 10)]), *lines_of([(560, low), (558, low - 10), (562, low - 10)])]
        for a, b in ((top, low), (top + 10, low - 10)):
            size = [*arrows, ((560, a), (560, b), False)]
            self.assertIsNone(asked(self.with_lines(0.5, size)))
        end = lines_of([(500, low), (500, top), (530, top), (530, 400), (545, 400), (545, low)])
        self.assertEqual(asked(self.with_lines(0.5, [*size, *end, ((530, 400), (500, 400), False)])), "a view in another kind of line", "a view beside it")

    def test_a_view_that_the_lines_of_its_size_touch_is_seen(self):
        """Extension lines that begin at its corners and end at the dimension line, below, above and beside it."""
        low, top = 400 + 40 * SCALE / 2, 400 - 40 * SCALE / 2
        end = lines_of([(500, low), (500, top), (530, top), (530, 400), (545, 400), (545, low)])
        size = lambda a, b, off: [(a, (a[0] + off[0], a[1] + off[1]), False), (b, (b[0] + off[0], b[1] + off[1]), False), ((a[0] + off[0], a[1] + off[1]), (b[0] + off[0], b[1] + off[1]), False)]
        below, above, beside = size((500, low), (545, low), (0, 20)), size((500, top), (530, top), (0, -20)), size((545, 400), (545, low), (20, 0))
        for more in (below, above, beside, [*below, *above, *beside]):
            self.assertEqual(asked(self.with_lines(0.5, [*end, *more])), "a view in another kind of line")
        self.assertIsNone(asked(self.with_lines(0.5, below)), "the size alone")
        outer, inner = (lines_of([(d, d), (1190 - d, d), (1190 - d, 842 - d), (d, 842 - d)]) for d in (10, 24))
        marks = [((10, y), (24, y), False) for y in (top, low)]
        self.assertIsNone(asked(self.with_lines(0.5, [*outer, *inner, *marks])), "a frame with two marks in line with a view")

    def test_lines_that_go_on_beyond_a_view(self):
        top = 150 - 30 * SCALE / 2
        across = lambda x: [((x, top - 10), (x, top + 40), True)]
        self.assertEqual(asked(self.with_lines(0.7, across(330))), "a dashed line that goes on beyond its view")
        self.assertEqual(asked(self.with_lines(0.7, across(330), chain=True)), "a middle line where no round is")
        self.assertIsNone(asked(self.with_lines(0.7, across(300 + (20 - 30) * SCALE), chain=True)), "the middle of the hole")


class Sizes(unittest.TestCase):
    """A shaft of 60 x 20 from its side, 5 points for a mm."""

    def shaft(self, *more, notes=()):
        spots = [(200, 250), (500, 250), (500, 350), (200, 350)]
        size = lambda kind, value, points, words="": {"kind": kind, "about": None, "value": value, "count": 1, "words": words, "points": points, "at": points[0]}
        sizes = [size("length", 60, [(200, 380), (500, 380)]), size("diameter", 20, [(400, 300), (350, 350), (300, 300)]), *(size(*m) for m in more)]
        sizes += [{"kind": "note", "about": "depth", "text": text, "value": None, "points": [(400, 300)], "at": (400, 300)} for text in notes]
        return {"page": {"width": 1190, "height": 842}, "read": {"state": "read", "sizes": sizes}, "projection": "third",
                "drawn": [{"width": 1.4, "lines": lines_of(spots), "arcs": []}]}

    def test_each_size_of_a_turned_part_is_used_or_a_question(self):
        self.assertEqual(build(self.shaft())[0], "turned part")
        with self.assertRaisesRegex(NotBuilt, "off the middle"):
            build(self.shaft(("diameter", 4, [(610, 200), (600, 210), (590, 200)])))
        with self.assertRaisesRegex(NotBuilt, "a depth that no hole"):
            build(self.shaft(notes=["x 9 DEEP"]))
        with self.assertRaisesRegex(NotBuilt, "THRU"):
            build(self.shaft(("diameter", 20, [(400, 300), (350, 350), (300, 300)], "THRU")))

    def test_the_depth_of_a_bore_is_its_length(self):
        """A section of 38 x 44 with a bore of 20 that is 14 deep, and one of 10 in its floor down to 30, from the left or the right."""
        def bored(turned, text, wide):
            x = lambda mm: 390 - 5 * mm if turned else 200 + 5 * mm
            level = lambda a, b, r: [((x(a), 300 + 5 * r), (x(b), 300 + 5 * r), False), ((x(a), 300 - 5 * r), (x(b), 300 - 5 * r), False)]
            across = lambda a, r: ((x(a), 300 - 5 * r), (x(a), 300 + 5 * r), False)
            edges = [*level(0, 38, 22), *level(0, 14, 10), *level(14, 30, 5), across(0, 22), across(38, 22), across(14, 10), across(30, 5)]
            size = lambda kind, value, points: {"kind": kind, "about": None, "value": value, "count": 1, "words": "", "points": points, "at": points[0]}
            round_ = lambda mm: [(300 + 2.5 * mm, 300), (300, 300 + 2.5 * mm), (300 - 2.5 * mm, 300)]
            page = self.shaft()
            page["drawn"] = [{"width": 1.4, "lines": edges, "arcs": []}, {"width": 0.5, "lines": [((240, 205), (260, 225), False)], "arcs": []}]
            page["read"]["sizes"] = [size("length", mm, [(x(0), 440), (x(mm), 440)]) for mm in (38, 14, 30)] + [size("diameter", mm, round_(mm)) for mm in (44, 20, 10)]
            page["read"]["sizes"].append({"kind": "note", "about": "depth", "text": text, "value": None, "points": round_(wide)[:1], "at": round_(wide)[0]})
            return build(page)[0]

        for turned in (False, True):
            for text, wide in (("x 14 DEEP", 20), ("x 30 DEEP", 10)):
                self.assertEqual(bored(turned, text, wide), "turned part")
            for text, wide in (("x 9 DEEP", 20), ("x 30 DEEP", 20), ("x 14 DEEP", 10), ("x 24 DEEP", 20), ("x 16 DEEP", 10), ("x 38 DEEP", 44)):
                with self.subTest(text, wide=wide), self.assertRaisesRegex(NotBuilt, "a depth that no hole"):
                    bored(turned, text, wide)


if __name__ == "__main__":
    unittest.main()
