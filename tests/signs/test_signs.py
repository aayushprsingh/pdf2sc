"""Checks of the sign tests themselves (#301), without a reader and without the net: the list against the strokes, the hand, the judge.
Usage: python3 tests/signs/test_signs.py     Original code, no packages.
"""

import json
import unittest

import answers
import cases
import hand
import paint
import signs

NOT_DRAWN = {"weld-fold", "weld-toes"}  # their source is named, but no words say what they look like


def said(*texts, doubts=0, **more):
    return {"rows": [{"text": t, "doubts": doubts, "notes": 0, "stroke": False, "up": False, "at": [30 * i, 0], **more} for i, t in enumerate(texts)]}


class List(unittest.TestCase):
    def test_each_sign_has_a_row_and_strokes(self):
        self.assertEqual(set(signs.rows()) - NOT_DRAWN, set(signs.ways()))
        for name, row in signs.rows().items():
            self.assertTrue(all(row.values()), name)
            self.assertIn(row["read_today"], ("yes", "partly", "no", "not tried"), name)
            self.assertIn(row["reader_must"], ("understand", "no size"), name)
            self.assertIn(row["at_a_number"].split(":")[0], ("no", "before", "after", "around", "over", "under", "between"), name)

    def test_the_ways_to_write_a_sign_differ(self):
        for name, ways in signs.ways().items():
            self.assertGreaterEqual(len(ways), 4, name)
            made = [signs.strokes(name, i) for i in range(len(ways))]
            if name != "radius":  # its ways are those of R
                self.assertEqual(len(set(made)), len(made), name)

    def test_an_answer_for_each_sign_that_the_reader_must_understand(self):
        drawings = {"break-line", "thread-outside", "thread-inside", "first-angle", "third-angle", "half-drawn", "flat-face", "centre-hole"}
        for name, row in signs.rows().items():
            if name not in NOT_DRAWN | drawings:
                self.assertEqual(signs.says(name) is not None, row["reader_must"] == "understand", name)


class Hand(unittest.TestCase):
    def test_the_same_seed_gives_the_same_picture(self):
        for trouble in hand.TROUBLES:
            a, b, c = (hand.picture("R", 1, trouble, seed) for seed in (3, 3, 4))
            self.assertEqual(a, b, trouble)
            self.assertNotEqual(a["grey"], c["grey"], trouble)

    def test_no_sign_touches_the_edge_of_its_picture(self):
        for name in signs.ways():
            p = hand.picture(name, 0, "drafting pen", 1)
            edge = p["grey"][:p["w"]] + p["grey"][-p["w"]:] + p["grey"][::p["w"]] + p["grey"][p["w"] - 1::p["w"]]
            self.assertGreater(min(edge), 200, name)

    def test_a_quarter_turn_is_read_from_below(self):
        # Level: ink at the left. On its side, read from below: ink at the foot.
        self.assertEqual(paint.quarter(3, 1, bytes([0, 1, 2])), (1, 3, bytes([2, 1, 0])))


class Judge(unittest.TestCase):
    def of(self, name, answer, **more):
        return answers.of_picture(cases.of("letters", name, "hand", **more), answer)[0]

    def test_letters(self):
        self.assertEqual(self.of("7", said("7")), "right")
        self.assertEqual(self.of("7", said("1")), "wrong")
        self.assertEqual(self.of("7", said("1", doubts=1)), "unsure")
        self.assertEqual(self.of("7", said("\ufffd")), "unsure")
        self.assertEqual(self.of("7", said()), "none")
        self.assertEqual(self.of("O", said("0")), "right")  # alone nobody can tell
        self.assertEqual(self.of("6", said("9")), "wrong")
        self.assertEqual(self.of("6", said("9"), trouble="turned", turned=True), "right")

    def test_a_number_with_its_sign_is_strict(self):
        c = cases.of("words", "Ø10", "hand", text="Ø10")
        for text, grade in (("Ø10", "right"), ("⌀ 10", "right"), ("Ø1O", "wrong"), ("10", "wrong"), ("010", "wrong")):
            self.assertEqual(answers.of_picture(c, said(text))[0], grade, text)

    def test_what_is_no_size(self):
        self.assertEqual(self.of("weld-V", said()), "right")
        self.assertEqual(self.of("weld-V", said("V")), "right")
        self.assertEqual(self.of("weld-V", said("11")), "wrong")
        self.assertEqual(self.of("balloon", said("2"), way=1), "right")
        self.assertEqual(self.of("break-line", said()), "none")  # the reader must understand it

    def test_what_nobody_can_read(self):
        self.assertEqual(self.of("fraction-bar", said(), trouble="too thick"), "right")
        self.assertEqual(self.of("fraction-bar", said("8"), trouble="too thick"), "wrong")

    def test_symbols(self):
        for name, got, grade in (("position", "⌖", "right"), ("position", "?", "unsure"), ("position", "◎", "wrong"), ("diameter", "?", "right"), ("diameter", "○", "wrong")):
            self.assertEqual(answers.of_symbol(cases.of("symbol", name, "hand"), {"symbol": got})[0], grade)

    def test_a_sign_at_a_number(self):
        def grade(name, text="25", words=(), doubts=()):
            size = {"text": text, "words": words, "doubts": [[d, ""] for d in doubts]}
            return answers.of_shape(cases.of("beside", name, "hand", number="25"), {"sizes": [size], "notes": [], "left": []})[0]
        self.assertEqual(grade("diameter", "Ø25"), "right")
        self.assertEqual(grade("diameter"), "wrong")  # lost in silence
        self.assertEqual(grade("diameter", doubts=["OddSign"]), "unsure")
        self.assertEqual(grade("counterbore", words=["counterbore"]), "right")
        self.assertEqual(grade("counterbore", "Ø25", words=["counterbore"]), "right")  # its number is a diameter
        self.assertEqual(grade("counterbore", "Ø25"), "wrong")
        self.assertEqual(grade("diameter", "Ø25", words=["counterbore"]), "wrong")
        self.assertEqual(grade("spherical-diameter", "Ø25"), "wrong")
        self.assertEqual(grade("surface-any"), "right")
        self.assertEqual(grade("surface-any", words=["countersink"]), "wrong")
        # A depth is a note, and its mark counts too.
        for doubts, wanted in (([], "right"), ([["ByShape", ""]], "unsure")):
            said = {"sizes": [], "notes": [{"text": "↧25", "doubts": doubts}], "left": []}
            self.assertEqual(answers.of_shape(cases.of("filled", "depth", "plain", number="25"), said)[0], wanted)


class Known(unittest.TestCase):
    def test_each_row_has_a_reason(self):
        for file in ("known.json", "known-large.json", "known-share.json"):
            got = json.loads((signs.HERE / file).read_text(encoding="utf-8"))
            for key, row in got["known"].items():
                self.assertIn(row["why"], got["why"], key)
                self.assertEqual(len(row["is"]), 4, key)
                self.assertIn(key.split("/")[0], answers.JUDGES, key)
                if file == "known.json":  # the small set names each case that is not right
                    self.assertEqual([sum(grade == g for grade in row["cases"].values()) for g in answers.GRADES[1:]], row["is"][1:], key)

    def test_the_share_is_a_part_of_all_and_no_more_than_its_list_says(self):
        large, share = (json.loads((signs.HERE / file).read_text(encoding="utf-8"))["known"] for file in ("known-large.json", "known-share.json"))
        for key, row in share.items():
            self.assertTrue(all(a <= b for a, b in zip(row["is"][1:], large[key]["is"][1:])), key)


if __name__ == "__main__":
    unittest.main()
