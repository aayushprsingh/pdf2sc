"""Does the judge of the tolerance sheets (#301) see a wrong answer? python3 tests/charts/tolerances/test_score.py

A made-up reader answers each box of each sheet as it should; then one thing is made wrong. It needs no cargo. Original code, no packages.
"""

import copy
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import draw  # noqa: E402
import run  # noqa: E402
import score  # noqa: E402


def corners(area):
    x0, y0, x1, y1 = area
    return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]


def answer(box):
    """What a perfect reader says about one size."""
    at, source = corners(box["area"]), box["source"]
    if source == "thread":
        return None, {"about": "thread", "text": box["words"], "count": box["count"], "corners": at, "marked": False, "doubts": []}
    value = box["value"] if box["value"] is not None else box["upper"]
    limits = {"upper": None, "lower": None}
    if source not in ("max", "min") and box["upper"] is not None:
        limits = {"upper": box["upper"] - value, "lower": box["lower"] - value}
    comes = "none" if source in ("max", "min") else source
    size = {"kind": box["kind"], "text": box["says"], "value": value, "words": [source.upper()], "count": box["count"], "corners": at,
            "marked": bool(box.get("asks")), "doubts": [], "holds": {"from": comes, "fit": box.get("fit"), "by": box.get("table", ""), **limits}}
    note = {"about": "depth", "text": box["depth"][1], "count": 1, "corners": at, "marked": False, "doubts": []} if "depth" in box else None
    return size, note


def perfect(known):
    said = [answer(b) for b in known["boxes"]]
    standard = next((b["table"] for b in known["boxes"] if b.get("table")), None)
    return {"unit": known["unit"], "sizes": [s for s, _ in said if s], "notes": [n for _, n in said if n], "loose": [], "left": [],
            "general": {"standard": standard, "questions": [], "angles": []}}


def sheet(name):
    known = next(draw.draw(s)[1] for s in draw.SHEETS if s.name.split("-")[0] == name)
    return known, perfect(known)


def states(known, found):
    return {box["id"]: state for box, state, _, _ in score.sheet(known, found)}


class Judge(unittest.TestCase):
    def changed(self, name, i, **new):
        """The state of box number `i` of a sheet when its size says something else."""
        known, found = sheet(name)
        size = found["sizes"][i]
        size["holds"] |= new.pop("holds", {})
        size |= new
        got = states(known, found)
        box = known["boxes"][i]["id"]
        self.assertEqual({s for b, s in got.items() if b != box}, {"right"}, "a neighbour has changed too")
        return got[box]

    def test_each_right_answer_is_right(self):
        for s in draw.SHEETS:
            known = draw.draw(s)[1]
            for box, state, text, _ in score.sheet(known, perfect(known)):
                self.assertEqual(state, "marked" if box.get("asks") else "right", f"{s.name}/{box['id']}: {text}")

    def test_a_wrong_answer_without_a_question_is_wrong(self):
        for holds in ({"upper": 0.004}, {"lower": 0.005}, {"upper": None, "lower": None, "from": "none"}, {"from": "note"}):
            self.assertEqual(self.changed("a1", 0, holds=holds), "wrong", holds)
        for new in ({"value": 1.6}, {"kind": "diameter"}, {"count": 2}, {"value": None}):
            self.assertEqual(self.changed("a1", 0, **new), "wrong", new)

    def test_with_a_question_it_is_asked_and_a_right_one_is_marked(self):
        self.assertEqual(self.changed("a1", 0, value=1.6, marked=True), "asked")
        self.assertEqual(self.changed("a1", 0, marked=True), "marked")

    def test_another_unit_is_wrong(self):
        known, found = sheet("a1")
        found["unit"] = "mm"
        self.assertEqual(set(states(known, found).values()), {"wrong"})

    def test_a_missed_size(self):
        known, found = sheet("a1")
        del found["sizes"][0]
        got = states(known, found)
        self.assertEqual((got.pop("A"), set(got.values())), ("missed", {"right"}))

    def test_a_size_that_nobody_has_drawn(self):
        for marked, state in ((False, "other"), (True, "asked")):
            known, found = sheet("k1")
            more = copy.deepcopy(found["sizes"][0])
            x0, _, _, y1 = known["boxes"][0]["place"]
            more |= {"value": 2026, "marked": marked, "corners": corners((x0 + 5, y1 - 20, x0 + 25, y1 - 10))}
            found["sizes"].append(more)
            self.assertEqual(states(known, found)["A"], state)

    def test_a_standard_that_nobody_names_is_not_right(self):
        known, found = sheet("e09")
        found["general"]["standard"] = None
        self.assertEqual(states(known, found)["A"], "wrong")
        found["general"]["questions"] = [{"text": "GENERAL TOLERANCES", "why": "no value"}]
        self.assertEqual(states(known, found)["A"], "asked")

    def test_a_thread_keeps_its_class(self):
        known, found = sheet("h1")
        found["notes"][0]["text"] = found["notes"][0]["text"].replace("2B", "3B")
        self.assertEqual(states(known, found)["A"], "wrong")

    def test_a_refused_sheet_is_missed(self):
        known, _ = sheet("a1")
        self.assertEqual(set(states(known, {"refused": "too large"}).values()), {"missed"})

    def test_the_sheets(self):
        names = [s.name.split("-")[0] for s in draw.SHEETS]
        self.assertEqual(len(names), len(set(names)))
        self.assertEqual({s.family for s in draw.SHEETS}, set(run.FAMILIES))
        for s in draw.SHEETS:
            for look in range(draw.LOOKS):
                pdf, known = draw.draw(s, look)
                self.assertEqual(pdf, draw.draw(s, look)[0], "the same sheet, drawn twice, is not the same")
                for b in known["boxes"]:
                    if b["upper"] is not None and b["lower"] is not None:
                        self.assertLess(b["lower"], b["upper"], f"{s.name}/{b['id']}")
                    p, a = b["place"], b["area"]
                    self.assertTrue(p[0] <= a[0] and p[1] <= a[1] and a[2] <= p[2] and a[3] <= p[3], f"{s.name}/{b['id']} in look {look} leaves its place")


class Known(unittest.TestCase):
    KNOWN = {"reasons": {"x": "why"}, "boxes": {"a1/A": ["asked", "x"]}, "looks": {"2": {"a1/A": ["missed", "x"]}}}

    def got(self, look, state):
        return {(look, "a1/A"): ({"says": "1"}, state, "", [], {})}

    def test_worse_and_better_are_seen(self):
        for look, state, way in ((0, "asked", None), (0, "wrong", "worse"), (0, "right", "better"), (1, "asked", None), (2, "missed", None), (2, "asked", "better")):
            self.assertEqual([w for w, _ in run.differences(self.got(look, state), self.KNOWN)], [way] if way else [], (look, state))

    def test_each_row_needs_a_reason(self):
        self.assertEqual(run.problems(self.KNOWN), [])
        self.assertEqual(len(run.problems({**self.KNOWN, "reasons": {}})), 2)


if __name__ == "__main__":
    unittest.main()
