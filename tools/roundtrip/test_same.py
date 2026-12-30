#!/usr/bin/env python3
"""Tests of parts that once came out as another part without a word (#8): a wedge that no view showed from its side, a
bore with slanted sides, a cone that goes past a step, an angle with round corners, and sizes too near to each other.
Needs solidcraft-cli and pdf.js. Original code.
Usage: python3 tools/roundtrip/test_same.py"""

import unittest

import own_parts
import test_smooth
from linework import NotBuilt, View, outer_loop
from rebuild import Script, polygon
from score import joined
from test_smooth import solid
from test_whole import HAVE, PAGE


def turned(contour, *cuts):
    """A body turned about x from its half outline, and hollows cut out of it."""
    script = Script()
    for k, points in enumerate((contour, *cuts)):
        name = script.sketch(polygon([[float(v) for v in p] for p in points]))
        script.steps.append(("solid.revolve", {"sketch": name, "profiles": "all", "axis": "X", "operation": "cut" if k else "new", **({} if k else {"body_name": "Part"})}))
    return script.steps


@unittest.skipUnless(HAVE and (PAGE / "reader.bin").is_file(), "needs solidcraft-cli and the built page, see README.md")
class Same(unittest.TestCase):
    state = test_smooth.Smooth.state

    def test_a_wedge(self):
        three = polygon([[0.0, 0.0], [90.0, 0.0], [0.0, 52.0]])
        self.assertEqual(self.state(solid(three, 12)), "same", "seen from its side")
        self.assertEqual(self.state(solid(polygon([[0.0, 0.0], [30.0, 0.0], [0.0, 17.0]]), 200)), "same", "long, so that its large faces lie in front")

    def test_a_bore_with_slanted_sides(self):
        ring = [(0, 0), (0, 10), (32, 9), (32, 0)]
        self.assertEqual(self.state(turned(ring, [(0, 0), (0, 5), (32, 6.5), (32, 0)])), "same")

    def test_a_cone_that_goes_past_a_step(self):
        outside = [(0, 0), (0, 20), (15, 20), (15, 26), (40, 26), (40, 0)]
        self.assertEqual(self.state(turned(outside, [(0, 0), (0, 14), (30, 11), (30, 0)], [(30, 0), (30, 6), (40, 6), (40, 0)])), "same")

    def test_an_angle_with_round_corners(self):
        """It came out the same until two outlines needed a third view. Its sheet has only two, so it is refused now: a
        good part that is lost. With a third view on the sheet it would be the same again."""
        foot = [own_parts.box(0, 0, 0, 60, 50, 4), own_parts.box(56, 0, 4, 4, 50, 34, "join"), own_parts.rounds([[0, 0, 2], [0, 50, 2]], 6), own_parts.rounds([[56, 25, 4]], 3)]
        self.assertEqual(self.state(foot), "not built")


class Rules(unittest.TestCase):
    def test_the_walk_starts_on_a_round_corner_and_stays_outside(self):
        lines = [[(10, 0), (30, 0)], [(30, 0), (40, 0)], [(40, 0), (40, 50)], [(40, 50), (30, 50)], [(30, 50), (0, 50)], [(0, 50), (0, 10)], [(30, 0), (30, 50)]]
        arc = {"centre": (10, 10), "radius": 10, "from": -3.141592653589793, "sweep": 1.5707963267948966}
        self.assertEqual(max(p[0] for p, _, _ in outer_loop(View(lines, [arc]))), 40)

    def test_an_outline_smaller_than_its_view(self):
        square = lambda x, s: [[(x, 0), (x + s, 0)], [(x + s, 0), (x + s, s)], [(x + s, s), (x, s)], [(x, s), (x, 0)]]
        with self.assertRaises(NotBuilt):
            outer_loop(View(square(0, 20) + square(30, 40), []))

    def test_three_points_close_together_on_the_right_circle(self):
        size = {"kind": "radius", "circles": [[851.3, 1132.1, 112.5]], "tips": []}
        self.assertTrue(joined(size, {"points": [[943.8, 1196.0], [942.2, 1198.2], [940.5, 1200.5]]}))
        self.assertFalse(joined(size, {"points": [[944.8, 1197.0], [943.2, 1199.2], [941.5, 1201.5]]}))


if __name__ == "__main__":
    unittest.main()
