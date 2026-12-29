"""The sheets of causes.py (#301) without any reader: the same bytes each time, no view upon another thing, and each cause is what it says.
python3 tests/sheets/test_causes.py. Original code."""

import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from causes import CAUSES, CUT, sheet  # noqa: E402
from paper import apart  # noqa: E402

SEEDS = range(3)


def in_line(a, b, off=1.0):
    return any(abs(a[k] - b[k]) < off and abs(a[k + 2] - b[k + 2]) < off for k in (0, 1))


class Causes(unittest.TestCase):
    def test_the_same_seed_gives_the_same_bytes(self):
        for cause in CAUSES:
            self.assertEqual(sheet(cause, 1)[0].pdf(), sheet(cause, 1)[0].pdf(), cause)

    def test_nothing_stands_upon_another_thing(self):
        for cause in CAUSES:
            for seed in SEEDS:
                s = sheet(cause, seed)[0]
                boxes = [v["box"] for v in s.labels["views"]] + [o["box"] for o in s.labels["others"] if o["kind"] == "table"]
                for i, a in enumerate(boxes):
                    self.assertGreaterEqual(min(a), 0, (cause, seed))
                    self.assertTrue(a[2] <= s.width and a[3] <= s.height, (cause, seed))
                    self.assertTrue(all(apart(a, b) for b in boxes[i + 1:]), (cause, seed))

    def test_which_views_are_in_line(self):
        for cause in CAUSES:
            for seed in SEEDS:
                front, *others = [v["box"] for v in sheet(cause, seed)[0].labels["views"]]
                all_in_line = all(in_line(front, b) for b in others)
                self.assertEqual(all_in_line, cause in ("table", "one-width", "broken"), (cause, seed))

    def test_the_slot_has_its_sizes_only_at_the_detail(self):
        s, truth = sheet("detail", 0)
        self.assertAlmostEqual(truth["volume_mm3"], 100 * 40 * 30 - 6 * 5 * 30)
        at = {one["value"]: one["view"] for one in s.labels["sizes"]}
        self.assertEqual((at[6], at[5]), (2, 2))

    def test_a_broken_view_is_shorter_than_its_size_says(self):
        s, truth = sheet("broken", 0)
        left, _, right, _ = s.labels["views"][0]["box"]
        self.assertEqual(max(one["value"] for one in s.labels["sizes"]), truth["box_mm"][0])
        self.assertAlmostEqual((right - left - 10) / s.labels["points_per_unit"], truth["box_mm"][0] - (CUT[1] - CUT[0]), 2)


if __name__ == "__main__":
    unittest.main()
