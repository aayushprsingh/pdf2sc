"""Checks of the finish tests themselves (#311), without a reader: the cases, the judge and the list of what is known.
Usage: python3 tests/signs/test_finish.py     Original code, no packages.
"""

import json
import types
import unittest

import finish
import finish_cases
import finish_judge
import finish_page
import signs
from finish_known import WHY


def size(text, *doubts, words=()):
    return {"text": text, "words": words, "doubts": [[d, ""] for d in doubts]}


def pdf(*sizes, left=()):
    return {"sizes": sizes, "notes": [], "left": left}


def row(*texts, doubts=0):
    return {"rows": [{"text": t, "doubts": doubts, "notes": 0} for t in texts]}


def case(door, sign, part="sign", **more):
    return finish_cases.case(door, part, sign, "lines", "made up", **more)


class Cases(unittest.TestCase):
    def test_each_name_stands_once_and_each_door_sees_each_sign(self):
        every = finish_cases.every()
        self.assertEqual(len({c["name"] for c in every}), len(every))
        for sign in finish_cases.SIGNS:
            self.assertEqual({(c["door"], c["near"]) for c in every if c["sign"] == sign and c["part"] == "sign"}, {(d, n) for d in ("pdf", "picture") for n in (True, False)})

    def test_the_three_added_shapes_are_not_in_the_list_of_signs(self):
        added = {line.strip() for line in (signs.HERE / "finish.txt").read_text(encoding="utf-8").splitlines() if not line.startswith((" ", "#"))}
        self.assertEqual(added, {"tick", "square-root", "weld-arrow"})
        self.assertFalse(added & set(signs.rows()))

    def test_a_drawn_sign_does_not_reach_the_number(self):
        for sign in finish_cases.SIGNS:
            self.assertGreaterEqual(finish_cases.GAPS.get(sign, 0.6), 0.25)
            for way in range(3):
                self.assertGreater(finish_page.ends(finish_page.shapes_of(sign, way))[1], 0)


class Judge(unittest.TestCase):
    def of(self, c, said):
        grade, _, extra = finish_judge.JUDGES[c["door"]](c, said)
        return grade, finish_judge.is_misread(c, extra)

    def test_the_text_is_a_finish_and_40_stays_40(self):
        c = case("pdf", "surface-any", "text", text="Ra 3.2", near=True)
        finish_ = ["Ra 3.2", finish_judge.FINISH]
        for said, grade in ((pdf(size("40"), left=[finish_]), "right"), (pdf(size("40", "Where"), left=[finish_]), "unsure"), (pdf(size("40"), left=[["Ra 3.2", "a note"]]), "none"),
                            (pdf(size("40"), size("3.2")), "wrong"), (pdf(size("40"), size("3.2", "NotJoined")), "unsure"), (pdf(left=[finish_]), "wrong"), (pdf(size("40")), "none")):
            self.assertEqual(self.of(c, said)[0], grade, said)

    def test_a_sign_adds_nothing_to_40(self):
        c = case("pdf", "surface-any", near=True)
        for said, want in ((pdf(size("40")), ("right", False)), (pdf(size("740")), ("wrong", True)), (pdf(size("V40", "Unread")), ("unsure", True)),
                           (pdf(size("40", words=["countersink"])), ("wrong", False)), (pdf(size("40"), left=[["V", "a note"]]), ("wrong", True))):
            self.assertEqual(self.of(c, said), want, said)
        self.assertEqual(self.of(case("pdf", "countersink", near=True), pdf(size("40", words=["countersink"])))[0], "right")
        self.assertEqual(self.of(case("pdf", "countersink", near=True), pdf(size("40")))[0], "wrong")

    def test_a_refusal_is_never_right(self):
        self.assertEqual(self.of(case("pdf", "tick"), {"refused": "no lines"})[0], "none")

    def test_pictures(self):
        c = case("picture", "tick", near=True)
        for said, want in ((row("40"), ("right", False)), (row("V40"), ("wrong", True)), (row("740", doubts=1), ("unsure", True)), (row("4O"), ("wrong", False)), (row(), ("none", False))):
            self.assertEqual(self.of(c, said), want, said)
        self.assertEqual(self.of(case("picture", "V", near=True), row("40", "V")), ("right", False))
        self.assertEqual(self.of(case("picture", "V", near=True), row("V40"))[0], "wrong")
        self.assertEqual(self.of(case("picture", "surface-any", "text", text="63 RMS"), row("63RMS"))[0], "right")


class Known(unittest.TestCase):
    def test_each_fault_has_a_cause_and_a_test(self):
        names = {c["name"] for c in finish_cases.every()}
        for cause, group in json.loads(finish.KNOWN.read_text(encoding="utf-8")).items():
            self.assertEqual(group["says"], WHY[cause])
            self.assertLessEqual(set(group["tests"]), names)
            self.assertNotEqual(cause, "no cause yet")

    def test_each_change_is_told_with_what_was_read_what_is_right_and_its_command(self):
        known = {"letters": {"says": "", "tests": {"a": ["wrong", "x"], "b": ["wrong", "y"], "d": ["unsure", "v"], "gone": ["unsure", "w"]}}}
        now = {"letters": {"says": "", "tests": {"a": ["unsure", "x"], "c": ["wrong", "z"], "d": ["wrong", "v"]}}}
        results = [({"name": name}, grade, read, "") for name, (grade, read) in {**now["letters"]["tests"], "b": ("right", "40")}.items()]
        kit = types.SimpleNamespace(right=lambda c: f"what is right at {c['name']}")
        told = finish.compared(now, known, results, kit, lambda name: f"run --case {name}")
        self.assertEqual([block.split(":")[0] for block in told], ["BETTER", "NEW FAULT", "CHANGED", "BETTER", "NO SUCH TEST any more"])
        self.assertEqual(told[1].splitlines(), ["NEW FAULT: c", "    read:  z: WRONG without a mark (letters)", "    right: what is right at c", "    known: right, in no list", "    again: run --case c"])
        self.assertIn("--write, that takes it off the list", told[0])
        self.assertIn("--write, that takes it off the list", told[3])
        self.assertNotIn("--write", told[2])
        self.assertEqual(finish.compared(known, known, [({"name": n}, *is_now, "") for n, is_now in known["letters"]["tests"].items()], kit, str), [])


if __name__ == "__main__":
    unittest.main()
