"""Checks of the scanner fuzz itself (#311), without a reader: the seeds, the damages, the judge and the list of what is known.
Usage: python3 tests/signs/test_fuzz.py     Original code, no packages.
"""

import json
import random
import unittest

import damage
import every_cases
import fuzz
import fuzz_look
import fuzz_table
from test_signs import said as read


def number(text):
    return every_cases.case("picture", "number", "", "lines", "made up", text=text, sizes=(text,))


def sign(name, part="beside", **more):
    return every_cases.case("picture", part, name, "lines", "made up", **{"near": part == "beside", "sizes": ("40",) if part == "beside" else (), **more})


class Seeds(unittest.TestCase):
    def test_a_seed_gives_the_same_picture_each_time(self):
        for seed in (1, 77, 48213):
            c, steps = fuzz.subject(seed), fuzz.chain(seed)
            self.assertEqual(fuzz.picture(c, seed, steps), fuzz.picture(fuzz.subject(seed), seed, fuzz.chain(seed)), seed)
        self.assertNotEqual(fuzz.picture(number("40"), 1, (("specks", 0.5),))["grey"], fuzz.picture(number("40"), 2, (("specks", 0.5),))["grey"])

    def test_a_name_gives_its_case_back(self):
        for seed in range(1, 200):
            steps = fuzz.chain(seed)
            self.assertTrue(1 <= len(steps) <= 4)
            self.assertEqual(fuzz.parsed(fuzz.title(seed, steps)), (seed, steps))
            self.assertEqual(fuzz.parsed(str(seed)), (seed, steps))
        self.assertEqual(fuzz.parsed("7[]"), (7, ()))

    def test_the_fixed_seeds_have_all_kinds_and_both_sorts(self):
        self.assertEqual({kind for seed in fuzz.FIXED for kind, _ in fuzz.chain(seed)}, set(damage.KINDS))
        parts = {fuzz.subject(seed)["part"] for seed in fuzz.FIXED}
        self.assertEqual(parts, {"number", "alone", "beside", "usual"})


class Damages(unittest.TestCase):
    def test_each_kind_changes_the_picture_and_leaves_it_whole(self):
        clean = fuzz.clean(sign("diameter", sizes=("Ø40",)))
        for kind, (_, act, limit) in damage.KINDS.items():
            for s in (0.05, 1.0):
                p = act(clean, s, random.Random(3))
                self.assertEqual(len(p["grey"]), p["w"] * p["h"], kind)
                self.assertGreater(p["cap"], 0, kind)
            self.assertNotEqual((p["w"], p["grey"]), (clean["w"], clean["grey"]), kind)
            self.assertGreater(limit, 0)

    def test_steps_to_a_smaller_damage_only_go_down(self):
        steps = (("fold", 0.5), ("jpeg", 0.05))
        for less in fuzz.smaller(steps):
            self.assertLess(sum(s for _, s in less), sum(s for _, s in steps))
            self.assertTrue(all(s > 0 for _, s in less))


class Judge(unittest.TestCase):
    def test_numbers(self):
        for text, said, want in ((".250", ".250", "right"), (".250", "250", "wrong"), ("12,5", "12.5", "right"), ("12,5", "125", "wrong"), ("40", "4", "wrong"), ("40", "", "unsure")):
            self.assertEqual(fuzz.judged(number(text), read(said))[0], want, (text, said))

    def test_not_known_is_right_only_when_nobody_can_read_it(self):
        self.assertEqual(fuzz.judged(number("40"), read(""), True)[0], "unsure")
        self.assertEqual(fuzz.judged(number("40"), read(""), False)[0], "right")
        self.assertEqual(fuzz.judged(number("40"), read("10"), False)[0], "wrong")  # a fault at every strength

    def test_a_sign_with_letters_alone(self):
        for name, said, want in (("criterion-LS", "LS", "right"), ("criterion-LS", "(LS)", "right"), ("criterion-LS", "S", "wrong"), ("criterion-GG", "CD)", "wrong"), ("circled-N", "Q", "wrong"),
                                 ("circled-N", "", "unsure"), ("old-datum", "-A-", "right"), ("weld-flat", "", "right"), ("word-UF", "UF", "right")):
            self.assertEqual(fuzz.judged(sign(name, "alone"), read(said))[0], want, (name, said))

    def test_a_person_loses_small_parts_first(self):
        steps = (("fold", 0.5), ("jpeg", 0.5))
        self.assertEqual(fuzz.load(sign("point"), steps), 1.5 * fuzz.load(sign("diameter"), steps))
        self.assertEqual(fuzz.load(sign("diameter"), ()), 0)

    def test_causes(self):
        for c, shown, want in ((number(".250"), "250", "point-lost"), (number("125"), "[25", "number-changed"), (sign("circled-M"), "40·M4", "as-character"), (sign("cylindricity"), "A·40", "as-character"),
                               (sign("arc-length", sizes=("⌒40",)), "40", "sign-lost"), (sign("K"), "TK·40", "as-other-sign"),
                               (sign("weld-convex", "usual", text=".25 @"), "25", "point-lost"), (sign("weld-convex", "usual", text=".25 @"), ".2", "number-changed")):
            self.assertEqual(fuzz.cause(c, shown), want, (c["sign"], c["text"], shown))


class Lists(unittest.TestCase):
    def test_what_is_known_is_of_the_fixed_seeds(self):
        for key, group in json.loads(fuzz.KNOWN.read_text(encoding="utf-8")).items():
            self.assertEqual(group["says"], fuzz.WHY[key])
            for seed, (name, least, then, _) in group["tests"].items():
                self.assertIn(int(seed), fuzz.FIXED)
                self.assertEqual(fuzz.subject(int(seed))["name"], name)
                self.assertEqual(fuzz.cause(fuzz.subject(int(seed)), then), key, seed)
                whole = dict(fuzz.chain(int(seed)))
                self.assertTrue(all(s <= whole[kind] for kind, s in fuzz.parsed(least)[1]), least)

    def test_the_table_and_the_books_have_every_sign(self):
        every = fuzz_table.cases()
        self.assertLessEqual({*fuzz.signs.ways(), *fuzz.NUMBERS}, set(every))
        for name in every:
            self.assertEqual(len({steps[0][0] for steps in fuzz_look.damages(name)}), 8)


if __name__ == "__main__":
    unittest.main()
