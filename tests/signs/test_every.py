"""Checks of the tiny tests of all signs themselves (#311), without a reader: the cases, the judge and the list of what is known.
Usage: python3 tests/signs/test_every.py     Original code, no packages.
"""

import unittest

import every_cases
import every_judge
import red
import signs
from every_known import WHY
from every_sign import KNOWN
from test_finish import pdf, size
from test_signs import said as read


def case(sign, part="beside", door="pdf", **more):
    base = {"near": part == "beside", "sizes": (every_cases.BECOMES.get(sign, "40"),) if part == "beside" else ()}
    return every_cases.case(door, part, sign, "lines", "made up", **{**base, **more})


class Cases(unittest.TestCase):
    def test_each_name_stands_once_and_each_sign_is_tried(self):
        every = every_cases.every()
        self.assertEqual(len({c["name"] for c in every}), len(every))
        for name in signs.ways():
            mine = {(c["door"], c["part"]) for c in every if c["sign"] == name}
            self.assertLessEqual({(d, "alone") for d in ("pdf", "picture")}, mine, name)
            if name not in every_cases.NOT_BESIDE:
                self.assertLessEqual({(d, "beside") for d in ("pdf", "picture")}, mine, name)

    def test_what_a_sign_does_to_40_is_the_same_in_the_list(self):
        for name, row_ in signs.rows().items():
            if row_["family"] not in ("digit", "letter") and name not in (*every_cases.NOT_BESIDE, *every_cases.AROUND, "plus-over-minus"):
                self.assertEqual(name in every_cases.BECOMES, not row_["at_a_number"].startswith("no"), name)

    def test_look_alikes_both_ways_round(self):
        apart = {(c["sign"], c["other"]) for c in every_cases.every() if c["part"] == "unlike"}
        self.assertTrue(all((b, a) in apart for a, b in apart))
        self.assertLessEqual({("diameter", "Q"), ("countersink", "V"), ("circled-S", "5"), ("counterbore", "U"), ("point", "comma")} & apart, apart)
        self.assertIn(("countersink", "V"), apart)

    def test_each_characteristic_in_each_frame(self):
        for name in signs.CHARACTERISTICS:
            self.assertEqual(sum(c["part"] == "frame" and c["sign"] == name for c in every_cases.every()), 15, name)


class Judge(unittest.TestCase):
    def grade(self, c, said):
        return every_judge.JUDGES[c["door"]](c, said)[0]

    def test_a_sign_that_says_nothing_about_the_number(self):
        for said, want in ((pdf(size("40")), "right"), (pdf(size("40", "OddSign")), "unsure"), (pdf(size("740")), "wrong"), (pdf(), "wrong"), (pdf(left=[["±40", "a tolerance"]]), "wrong"),
                           (pdf(size("40"), size("5")), "wrong")):
            self.assertEqual(self.grade(case("circled-M"), said), want, said)

    def test_a_sign_that_changes_the_number(self):
        for name, text in (("depth", "↧40"), ("times", "40X"), ("double-prime", '40"'), ("point", ".40"), ("diameter", "Ø40")):
            self.assertEqual(self.grade(case(name), pdf(size("40"))), "wrong", name)
            self.assertEqual(self.grade(case(name), pdf(size("40", "OddSign"))), "unsure", name)
            self.assertEqual(self.grade(case(name), pdf(size(text))), "right", name)

    def test_numbers_in_a_frame_are_no_sizes(self):
        c = case("position", "frame", text="|@|Ø.010Ⓜ|A|", near=True, sizes=("40",))
        frame = [["Ø.010Ⓜ", "in a tolerance frame"], ["A", "in a tolerance frame"]]
        self.assertEqual(self.grade(c, pdf(size("40"), left=frame)), "right")
        self.assertEqual(self.grade(c, pdf(size("40"), size("Ø.010"), left=frame)), "wrong")
        self.assertEqual(self.grade(c, pdf(size("40", "Frame"), left=frame)), "unsure")
        self.assertEqual(self.grade(c, pdf(size("40"), size("Ø.010", "NotJoined"), left=frame)), "unsure")
        self.assertEqual(self.grade(c, pdf(size("40", "NotJoined"), size("Ø.010"), left=frame)), "wrong", "the mark of another size does not count")

    def test_a_usual_text(self):
        c = case("counterbore", "usual", text="@ Ø.50 ↧ .25", sizes=("⌴Ø.50", "↧.25"))
        self.assertEqual(self.grade(c, pdf(size("Ø.50", "NotJoined", words=["counterbore"]), size("↧.25"))), "right")
        self.assertEqual(self.grade(c, pdf(size("Ø.50"), size("↧.25"))), "wrong")
        self.assertEqual(self.grade(c, pdf(size("Ø.50", words=["counterbore"]), size(".25"))), "wrong")

    def test_pictures(self):
        for name, text, want in (("circled-M", "40 Ⓜ", "right"), ("circled-M", "40M", "wrong"), ("symmetry", "= 40", "right"), ("straightness", "- 40", "wrong"), ("countersink", "V40", "wrong"),
                                 ("square", "040", "wrong"), ("diameter", "Ø40", "right"), ("diameter", "40", "wrong"), ("word-UF", "40UF", "right")):
            self.assertEqual(self.grade(case(name, door="picture"), read(text)), want, (name, text))
        c = case("point", "usual", "picture", text="@250", sizes=(".250",))
        for text, want in ((".250", "right"), ("250", "wrong"), (",250", "wrong")):
            self.assertEqual(self.grade(c, read(text)), want, text)


class Known(unittest.TestCase):
    def test_each_fault_has_a_cause_and_a_test(self):
        names = {c["name"] for c in every_cases.every()}
        self.assertTrue(all(file.read_text(encoding="utf-8").count("\n") <= 400 for file in KNOWN.glob("*.json")))
        for cause, group in red.read_list(KNOWN).items():
            self.assertEqual(group["says"], WHY[cause])
            self.assertLessEqual({f"{sign}, {rest}" for sign, some in group["tests"].items() for rest in some}, names)


if __name__ == "__main__":
    unittest.main()
