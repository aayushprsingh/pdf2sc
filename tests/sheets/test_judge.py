"""Does the judge of the made-up sheets (#266) see a wrong part? python3 tests/sheets/test_judge.py

Each part is handed to it as SolidCraft would measure it: as it is, set down another way, as its mirror image, and with one thing
wrong. Original code, no packages.
"""

import copy
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from judge import against, is_the_part, state, turns  # noqa: E402
from more_parts import PARTS  # noqa: E402


def measured(truth, turn=lambda p: list(p)):
    """What inspect.measure and inspect.holes say about this part when it is turned so. A counterbore is a field of its hole."""
    ends = [turn((0, 0, 0)), turn(truth["box_mm"])]
    body = {"volume_mm3": truth["volume_mm3"], "center_of_mass": turn(truth["center_of_mass_mm"]),
            "bbox": {"min": [min(n) for n in zip(*ends)], "max": [max(n) for n in zip(*ends)]}}
    holes = []
    for h in truth["holes_mm"]:
        a, b = turn(h["from"]), turn(h["to"])
        long = sum((y - x) ** 2 for x, y in zip(a, b)) ** 0.5
        holes.append({"center": b, "axis": [(x - y) / long for x, y in zip(a, b)], "diameter": h["diameter"]})
    return {"bodies": [body]}, {"holes": holes}


def mirrored(p):
    return [p[0], -p[1], p[2]]


class Judge(unittest.TestCase):
    def test_right(self):
        ways = list(turns())
        self.assertEqual(len(ways), 24)
        for name, part in PARTS.items():
            truth = part().truth()
            for turn in ways:
                self.assertTrue(is_the_part(*measured(truth, turn), truth), name)

    def test_mirror(self):
        """Only a part that is its own mirror image may pass."""
        for name, part in PARTS.items():
            truth = part().truth()
            self.assertEqual(is_the_part(*measured(truth, mirrored), truth), name not in ("bracket", "block", "step"), name)

    def test_one_thing_wrong(self):
        truth = PARTS["plate"]().truth()
        for change in (lambda b, h: b["bodies"][0].update(volume_mm3=truth["volume_mm3"] * 1.0001),
                       lambda b, h: b["bodies"].append(b["bodies"][0]),
                       lambda b, h: h["holes"].pop(),
                       lambda b, h: h["holes"][0].update(diameter=7.2),
                       lambda b, h: h["holes"][0]["center"].__setitem__(0, 20),
                       lambda b, h: h["holes"][0].update(axis=[1, 0, 0])):
            body, holes = copy.deepcopy(measured(truth))
            change(body, holes)
            self.assertFalse(is_the_part(body, holes, truth))

    def test_a_counterbore_in_its_hole(self):
        truth = PARTS["block"]().truth()
        body, holes = measured(truth)
        wide = holes["holes"].pop()
        holes["holes"][0].update(center=wide["center"], counterbore={"diameter": wide["diameter"], "depth": 9.525})
        self.assertTrue(is_the_part(body, holes, truth))
        holes["holes"][0]["counterbore"]["diameter"] += 0.1
        self.assertFalse(is_the_part(body, holes, truth))

    def test_states(self):
        truth = PARTS["bracket"]().truth()
        good, bad = measured(truth), measured(truth, mirrored)
        self.assertEqual([state(*good, truth, []), state(*good, truth, ["a"])], ["right", "marked"])
        self.assertEqual([state(*bad, truth, []), state(*bad, truth, ["a"])], ["wrong", "wrong, marked"])
        self.assertEqual(state(*good, truth, [], errors=["a feature failed"]), "wrong")
        self.assertEqual(state({"bodies": []}, {"holes": []}, truth, []), "question")

    def test_a_sheet_that_must_ask(self):
        truth = PARTS["plate"]().truth() | {"must_ask": "a size is missing"}
        good, bad = measured(truth), measured(truth | {"volume_mm3": 1})
        self.assertEqual([state({"bodies": []}, {"holes": []}, truth, []), state(*good, truth, ["a"])], ["asked", "asked"])
        self.assertEqual([state(*good, truth, []), state(*bad, truth, [])], ["wrong", "wrong"], "also the right part is a guess when nothing says so")
        self.assertEqual(state(*bad, truth, ["a"]), "wrong, marked")
        several = {"title": "X", "unit": "mm", "must_ask": "it shows several parts put together"}
        self.assertEqual([state(*good, several, marks) for marks in ([], ["a"])], ["wrong", "wrong, marked"])
        self.assertEqual([against(known, {"a/s": ("asked", "")}) for known in ({}, {"a/*": {"is": "question"}})], [[], []])
        self.assertIn("take it out", against({"a/s": {"is": "wrong, marked"}}, {"a/s": ("asked", "")})[0])

    def test_a_guessed_unit(self):
        """A sheet that names no unit is only right with a mark at the unit, whatever else is marked."""
        truth = PARTS["block"]().truth()
        self.assertEqual([state(*measured(truth), truth, marks, names_unit=False) for marks in ([], ["total_width"], ["drawing_unit"])], ["wrong", "wrong", "marked"])

    def test_the_list(self):
        def said(now, listed=None):
            return against({"a/s": {"is": listed, "why": "x"}} if listed else {}, {"a/s": (now, "")})
        self.assertEqual([said("right"), said("question", "question")], [[], []])
        self.assertIn("worse", said("question")[0])
        self.assertIn("take it out of tests/sheets/known.json", said("right", "question")[0])
        self.assertIn("change it in tests/sheets/known.json", said("marked", "question")[0])
        self.assertIn("WRONG", said("wrong")[0])
        self.assertEqual(len(said("wrong", "wrong")), 2, "an unmarked wrong part is never known")
        self.assertTrue(against({"b/s": {"is": "question"}}, {}))
        self.assertEqual(against({"b/s": {"is": "question"}}, {}, whole=False), [])

    def test_a_row_for_a_whole_part(self):
        """It goes last: a row of the sheet itself or of its style is nearer."""
        known = {"a/*": {"is": "question"}, "a/s": {"is": "marked"}, "*/t": {"is": "right"}}
        self.assertEqual(against(known, {"a/s": ("marked", ""), "a/t": ("right", ""), "a/u": ("question", ""), "b/u": ("right", "")}), [])
        self.assertIn("better", against(known, {"a/s": ("marked", ""), "a/t": ("right", ""), "a/u": ("right", "")})[0])

    def test_a_row_for_a_whole_style(self):
        """Each part is held to it by itself, and a row of its own goes before it."""
        known = {"*/s": {"is": "question"}, "b/s": {"is": "marked"}}
        self.assertEqual(against(known, {"a/s": ("question", ""), "b/s": ("marked", "")}), [])
        self.assertIn("a row of its own", against(known, {"a/s": ("right", ""), "b/s": ("marked", "")})[0])
        self.assertIn("no sheet", against(known, {"a/t": ("right", "")})[0])


if __name__ == "__main__":
    unittest.main()
