"""Does the judge of slices 10 and 10b see a wrong part, and a part that is wrong without a mark? Is the damage the same each time, and
are the keys of the Rust tests those that the sheets give today? python3 slices/10-features/sheets/test_judge.py

The part of the tests is reckoned by hand: a block 60 x 40 x 20 mm with a hole of 10 mm through it at (20, 15). Original code, no packages.
"""

import copy
import json
import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import damage  # noqa: E402
import judge  # noqa: E402
import key  # noqa: E402
import trace  # noqa: E402

CUT = math.pi / 4 * 10**2 * 20
LEFT = 60 * 40 * 20 - CUT
TRUTH = {"box_mm": [60.0, 40.0, 20.0], "volume_mm3": LEFT,
         "center_of_mass_mm": [(48000 * 30 - CUT * 20) / LEFT, (48000 * 20 - CUT * 15) / LEFT, 10.0],
         "holes_mm": [{"diameter": 10.0, "from": [20.0, 15.0, 0.0], "to": [20.0, 15.0, 20.0]}]}
MARK = [{"by": "features", "what": "a doubt"}]


def found(at=(20.0, 15.0), ends=(0.0, 20.0), marks=(), deep_marks=()):
    hole = {"shape": {"is": "round", "diameter": 10.0}, "role": {"is": "hole"}, "axis": 2, "at": list(at), "doubts": list(marks)}
    return {"body": {"long": [60.0, 40.0, 20.0], "turned": None}, "features": [hole],
            "depths": [{"feature": 0, "from": ends[0], "to": ends[1], "doubts": list(deep_marks)}],
            "rest": {"doubts": [], "lines": [], "readings": [], "unread": []}}


class Judge(unittest.TestCase):
    def test_the_part_itself_is_right(self):
        self.assertEqual(judge.judge(found(), TRUTH), {"features": "right", "depth": "right", "part": "right"})

    def test_a_part_that_stands_another_way_is_right(self):
        # Turned a quarter around z: x becomes y, and y becomes 60 - x.
        turned = found()
        turned["body"]["long"] = [40.0, 60.0, 20.0]
        turned["features"][0]["at"] = [15.0, 40.0]
        self.assertEqual(judge.judge(turned, TRUTH)["part"], "right")

    def test_a_hole_at_another_place_is_wrong(self):
        self.assertEqual(judge.judge(found(at=(21.0, 15.0)), TRUTH)["part"], "WRONG WITHOUT A MARK")
        self.assertEqual(judge.judge(found(at=(21.0, 15.0), marks=MARK), TRUTH)["part"], "wrong, marked")

    def test_a_depth_that_is_wrong_shows_in_its_own_line(self):
        got = judge.judge(found(ends=(0.0, 12.0)), TRUTH)
        self.assertEqual((got["features"], got["depth"], got["part"]), ("right", "WRONG WITHOUT A MARK", "WRONG WITHOUT A MARK"))
        marked = judge.judge(found(ends=(0.0, 12.0), deep_marks=MARK), TRUTH)
        self.assertEqual((marked["depth"], marked["part"]), ("wrong, marked", "wrong, marked"))

    def test_an_open_depth_is_a_question_when_it_says_why(self):
        self.assertEqual(judge.judge(found(ends=(None, None), deep_marks=MARK), TRUTH)["part"], "asked")
        self.assertEqual(judge.judge(found(ends=(None, None)), TRUTH)["part"], "WRONG WITHOUT A MARK")

    def test_a_view_that_was_not_read_is_a_question(self):
        got = found()
        got["rest"].update(unread=[1], doubts=MARK)
        self.assertEqual(judge.judge(got, TRUTH)["part"], "asked")

    def test_a_sheet_that_must_ask_is_wrong_when_it_is_right_in_silence(self):
        must = {**TRUTH, "must_ask": "one length has two numbers"}
        self.assertEqual(judge.judge(found(), must)["part"], "WRONG WITHOUT A MARK")
        self.assertEqual(judge.judge(found(marks=MARK), must)["part"], "right, marked")

    def test_no_answer_without_a_reason_is_the_worst(self):
        self.assertEqual(judge.judge({"failed": "why"}, TRUTH)["part"], "WRONG WITHOUT A MARK")

    def test_a_hole_and_its_counterbore_are_one_hole_with_two_pieces(self):
        bore = math.pi / 4 * (16**2 - 10**2) * 6
        left = LEFT - bore
        truth = {**TRUTH, "volume_mm3": left,
                 "center_of_mass_mm": [(48000 * 30 - CUT * 20 - bore * 20) / left, (48000 * 20 - CUT * 15 - bore * 15) / left,
                                       (48000 * 10 - CUT * 10 - bore * 17) / left],
                 "holes_mm": [{"diameter": 10.0, "from": [20.0, 15.0, 0.0], "to": [20.0, 15.0, 14.0]},
                              {"diameter": 16.0, "from": [20.0, 15.0, 14.0], "to": [20.0, 15.0, 20.0]}]}
        got = found()
        got["features"].append({"shape": {"is": "round", "diameter": 16.0}, "role": {"is": "counterbore", "of": 0}, "axis": 2,
                                "at": [20.0, 15.0], "doubts": []})
        got["depths"].append({"feature": 1, "from": 14.0, "to": 20.0, "doubts": []})
        self.assertEqual(judge.judge(got, truth), {"features": "right", "depth": "right", "part": "right"})
        got["depths"][1]["from"] = 15.0
        self.assertEqual(judge.judge(got, truth)["depth"], "WRONG WITHOUT A MARK")


class Damage(unittest.TestCase):
    GOOD = {"readings": [{"value": 10.0}, {"value": None}, {"value": 4.0}], "ties": [{"reading": 0}, {"reading": 2}],
            "views": [{"area": [10, 10, 50, 40], "part": 0, "in_line": [], "doubts": []}],
            "settled": {"scales": [1.0], "doubts": {"scales": [[]]}}}

    def test_it_is_the_same_each_time_and_leaves_the_key_as_it_was(self):
        before = copy.deepcopy(self.GOOD)
        self.assertEqual(damage.each(self.GOOD, "a/b/0"), damage.each(self.GOOD, "a/b/0"))
        self.assertEqual(self.GOOD, before)

    def test_each_way_changes_one_thing(self):
        ways = dict(damage.each(self.GOOD, "a/b/0"))
        self.assertEqual(len(ways), 6)
        values = [r["value"] for r in ways["wrong size 1"]["readings"]]
        self.assertEqual(sum(a != b["value"] for a, b in zip(values, self.GOOD["readings"])), 1)
        self.assertEqual(len(ways["missing size 1"]["ties"]), 1)
        self.assertEqual(len(ways["view too many, alone"]["views"]), 2)
        self.assertEqual(ways["view too many, in line"]["views"][0]["in_line"], [1])


class Keys(unittest.TestCase):
    def test_the_keys_of_the_rust_tests_are_those_of_today(self):
        make = trace.maker(HERE.parents[2] / "tests/sheets")
        for part in ("block", "bracket", "plate"):
            page, labels, truth = trace.traced(make, part, "tidy", 0)
            now = key.key(page, labels, truth, make.PARTS[part]())
            kept = json.loads((HERE.parent / f"tests/keys/{part}.json").read_text(encoding="utf-8"))
            self.assertEqual(json.loads(json.dumps(now)), kept, part)


if __name__ == "__main__":
    unittest.main()
