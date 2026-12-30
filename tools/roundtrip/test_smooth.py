#!/usr/bin/env python3
"""Tests of slanted lines that run into a round without a bend, of holes that lie behind each other and of windows (#8): from a made-up
part to its sheet, and with the lines of the PDF back to the same part. Needs solidcraft-cli and pdf.js. Original code.
Usage: python3 tools/roundtrip/test_smooth.py"""

import math
import pathlib
import tempfile
import unittest

import own_parts
from cad import CadError, run
from rebuild import Script
from roundtrip import built, draw_one, ideal, read
from test_whole import HAVE, PAGE


def touch(c, r, d, s, side):
    """The two points where a line touches both circles on one side. s = 0: a point instead of the second circle."""
    way = [b - a for a, b in zip(c, d)]
    long, gap = math.hypot(*way), r - s
    t = side * math.sqrt(long * long - gap * gap)
    n = [(gap * way[0] - t * way[1]) / long ** 2, (gap * way[1] + t * way[0]) / long ** 2]
    return [a + r * k for a, k in zip(c, n)], [a + s * k for a, k in zip(d, n)]


def solid(curves, high, holes=()):
    script = Script()
    name = script.body(curves, 0, high, "front")
    for x, y, d in holes:
        script.combine(name, script.body([("circle", [x, y], d / 2)], -1, high + 1, "front"), "cut")
    return script.steps


def lever(r, s, long, high):
    """Two round ends of different size with slanted sides that touch both."""
    c, d = [0.0, 0.0], [float(long), 0.0]
    (a, b), (e, f) = touch(c, r, d, s, 1), touch(c, r, d, s, -1)
    return solid([("line", b, a), ("arc", c, a, e, False), ("line", e, f), ("arc", d, f, b, False)], high, [(0, 0, r), (long, 0, s)])


def gusset(a, b, r, high):
    """A plate with a slanted side that touches a round corner and ends in a sharp one."""
    c = [float(r), b - r]
    p, q = touch(c, r, [float(a), 0.0], 0.0, 1)
    return solid([("line", [0.0, 0.0], q), ("line", q, p), ("arc", c, p, [0.0, c[1]], False), ("line", [0.0, c[1]], [0.0, 0.0])], high, [(r + 2, r + 2, 6)])


def bow(a, b, r, high):
    """A plate with one side that is a flat arc: its middle lies far below the plate."""
    c = [a / 2, b - math.sqrt(r * r - a * a / 4)]
    p, q = [0.0, float(b)], [float(a), float(b)]
    return solid([("line", [0.0, 0.0], [q[0], 0.0]), ("line", [q[0], 0.0], q), ("arc", c, q, p, False), ("line", p, [0.0, 0.0])], high)


def fork(a, b, h, wall, d):
    """Two walls on a floor with one hole through both."""
    return [own_parts.box(0, 0, 0, a, b, h), own_parts.box(wall, 0, wall, a - 2 * wall, b, h, "cut"), own_parts.hole(0, b / 2, h - d, d, a, "X")]


@unittest.skipUnless(HAVE and (PAGE / "reader.bin").is_file(), "needs solidcraft-cli and the built page, see README.md")
class Smooth(unittest.TestCase):
    def way(self, recipe, sizes, whole=True):
        """The texts on the sheet, when the part that is built from them is the same."""
        with tempfile.TemporaryDirectory() as folder:
            folder = pathlib.Path(folder)
            step = folder / "part.step"
            run([*recipe, ("file.export_step", {"path": str(step)})])
            drawn = draw_one(step, None, folder, True)
            self.assertEqual(drawn["state"], "drawn", drawn.get("why"))
            texts = sorted(s["text"] for s in drawn["sheet"]["sizes"])
            self.assertEqual(texts, sorted(sizes))
            if whole:
                got = ideal(read(folder / f"{drawn['number']}.pdf", PAGE), drawn["sheet"])
                out = built(got, step, drawn)
                self.assertEqual(out["state"], "same", out)

    def test_the_refused_step_is_named(self):
        for k in range(3):
            steps = [own_parts.box(0, 0, 0, 10, 10, 10) for _ in range(3)]
            steps[k] = ("drawing.open", {"drawing": "none"})
            with self.assertRaises(CadError) as caught:
                run(steps)
            self.assertEqual(caught.exception.step, k)

    def test_a_lever(self):
        self.way(lever(20, 11, 70, 8), ["Ø40", "R11", "70", "8", "Ø20 THRU", "Ø11 THRU"])

    def test_a_gusset(self):
        self.way(gusset(80, 50, 9, 6), ["80", "R9", "41", "6", "Ø6 THRU", "11", "11"])

    def test_a_window_only_when_it_goes_through(self):
        block = own_parts.box(0, 0, 0, 60, 40, 30)
        window = own_parts.box(8, 8, 0, 44, 24, 30, "cut")
        self.assertEqual(self.state([block, window]), "same")
        self.assertEqual(self.state([block, own_parts.box(8, 8, 1, 44, 24, 29, "cut")]), "not built", "a pocket with a thin floor")
        self.assertEqual(self.state([own_parts.box(0, 0, 0, 60, 40, 5), own_parts.box(8, 8, 5, 44, 24, 25, "join")]), "not built", "a pad")

    def state(self, recipe):
        with tempfile.TemporaryDirectory() as folder:
            folder = pathlib.Path(folder)
            step = folder / "part.step"
            run([*recipe, ("file.export_step", {"path": str(step)})])
            drawn = draw_one(step, None, folder, True)
            self.assertEqual(drawn["state"], "drawn", drawn.get("why"))
            return built(ideal(read(folder / f"{drawn['number']}.pdf", PAGE), drawn["sheet"]), step, drawn)["state"]

    def test_nothing_stands_off_the_paper(self):
        with tempfile.TemporaryDirectory() as folder:
            folder = pathlib.Path(folder)
            for r, far in ((300, True), (45, False)):  # the middle of the second one is 25 mm below the plate
                step = folder / f"bow-{r}.step"
                run([*bow(60, 20, r, 6), ("file.export_step", {"path": str(step)})])
                drawn = draw_one(step, None, folder, False)
                self.assertEqual("a middle far off the part" in drawn["gaps"], far)
                self.assertEqual(draw_one(step, None, folder, True)["state"], "left out" if far else "drawn")
                wide, high = (v * 72 / 25.4 for v in drawn["sheet"]["paper"])
                for s in drawn["sheet"]["sizes"]:
                    self.assertTrue(all(0 < x < wide and 0 < y < high for x, y in s["tips"] + s["box"]), s["text"])

    def test_one_hole_through_two_walls(self):
        self.way(fork(50, 40, 36, 6, 10), ["50", "6", "44", "6", "40", "36", "26", "20", "Ø10 THRU"], whole=False)


if __name__ == "__main__":
    unittest.main()
