"""Checks of the text fuzz itself (#309, #310, #311), without a reader: the list of texts, the sheets, the seeds, the judge and what is known.
Usage: python3 tests/signs/test_text.py     Original code, no packages. The first run downloads the fonts.
"""

import json
import unittest

import fuzz
import red
import text_fuzz
import text_judge
import text_page
import text_rows
from text_judge import ASKED, MARKED, RIGHT, UNKNOWN, WRONG


def row(text, doubts=0):
    return {"text": text, "doubts": doubts, "notes": 0}


def size(kind="length", value=None, tolerance=None, count=1, hints=(), **more):
    limits = tolerance and {"upper": tolerance[0], "lower": tolerance[1]}
    return {"kind": kind, "about": None, "text": more.pop("text", ""), "value": value, "tolerance": limits, "count": count, "reference": False, "basic": False, "words": None, "hints": list(hints), **more}


def said(rows=(), sizes=(), unit=None, left=()):
    return {"rows": [row(r) if isinstance(r, str) else r for r in rows], "sizes": list(sizes), "unit": unit, "left": list(left)}


class Texts(unittest.TestCase):
    def test_enough_texts_of_every_kind_each_once(self):
        every = text_rows.every()
        self.assertGreaterEqual(len(every), 150)
        self.assertEqual(len({r["text"] for r in every}), len(every))
        for kind in text_rows.kinds():
            self.assertGreaterEqual(sum(r["kind"] == kind for r in every), 3, kind)
        for r in every:
            self.assertEqual(r["facts"] is None, r["means"] == "?", r["text"])
            self.assertTrue(r["facts"] or r["answer"] in ("asked", "ignored"), r["text"])

    def test_meanings_are_read(self):
        fact, = text_rows.facts_of("dia 0.25 x4 through tol 0.002 -0.001")
        self.assertEqual((fact["kind"], fact["value"], fact["count"], fact["flags"], fact["tolerance"]), ("diameter", 0.25, 4, {"through"}, (0.002, -0.001)))
        self.assertEqual(len(text_rows.facts_of("dia 0.266 through + cbore dia 0.438 deep 0.25")), 2)
        with self.assertRaises(ValueError):
            text_rows.facts_of("dia 0.25 purple")

    def test_pieces_and_how_it_is_shown(self):
        self.assertEqual(text_rows.pieces("12{7/8}"), ["12", "7", "8"])
        self.assertEqual(text_rows.pieces(".500 // over +.005 // under -.000"), [".500", "+.005", "-.000"])
        self.assertEqual(text_rows.shown("12{7/8}"), "12 7/8")


class Sheets(unittest.TestCase):
    def test_every_text_can_be_set_in_every_face(self):
        for face in text_page.FACES:
            for r in text_rows.every():
                contours, left, _, right, _ = text_page.text_shapes(face, r["text"])
                self.assertTrue(contours and right > left, (face, r["text"]))

    def test_the_text_and_the_other_one_are_on_different_sides(self):
        for way in text_page.WAYS:
            p = text_page.sheet("cad", "40", 2.5, way, "below", 30)
            a, b, d = p["apart"]
            dark = [(i % p["w"] / p["w"], i // p["w"] / p["h"]) for i, v in enumerate(p["grey"]) if v < 100]
            sides = [a * x + b * y + d for x, y in dark]
            self.assertGreater(max(sides), 1.5, way)
            self.assertLess(min(sides), -1.5, way)
            self.assertFalse([s for s in sides if -0.8 < s < 0.6], way)  # nothing stands between them


class Seeds(unittest.TestCase):
    def test_a_seed_gives_the_same_picture_each_time(self):
        for seed in (3, 777):
            c, steps = text_fuzz.subject(seed), fuzz.chain(seed)
            first = text_fuzz.picture(c, seed, steps)
            text_fuzz.clean.cache_clear()
            self.assertEqual(first, text_fuzz.picture(text_fuzz.subject(seed), seed, steps))

    def test_all_has_each_text_in_each_face(self):
        pairs = {(c["text"], c["face"]) for c in map(text_fuzz.subject, text_fuzz.ALL)}
        capitals = {(r["text"], f) for r in text_rows.every() for f in text_page.faces.CAD if r["kind"] == "fit" and text_fuzz.SMALL_LETTERS & set(r["text"])}
        self.assertEqual({(r["text"], f) for r in text_rows.every() for f in text_page.FACES} - capitals, pairs)

    def test_the_fixed_seeds_have_every_kind_of_text(self):
        self.assertEqual({text_fuzz.subject(seed)["kind"] for seed in text_fuzz.FIXED}, set(text_rows.kinds()))


class OtherText(unittest.TestCase):
    def test_what_is_said_of_the_other_text_is_no_mark(self):
        ours, other = {**row("4"), "at": [0.5, 0.2]}, {**row("SECT1ON"), "at": [0.5, 0.8]}
        one = {**size(value=4.0, hints=["Other words stand beside it: SECT1ON", "A 4 here is not clear."], words="SECT1ON", text="4"), "at": [0.5, 0.2]}
        found = text_fuzz.on_its_side({**said(), "rows": [ours, other], "sizes": [one], "left": [["SECT1ON", "note", [0.5, 0.8]], ["?", "strange", [0.5, 0.1]]]}, (0, -10, 5))
        self.assertEqual([r["text"] for r in found["rows"]], ["4"])
        self.assertEqual((found["sizes"][0]["hints"], found["sizes"][0]["words"]), (["A 4 here is not clear."], ""))
        torque = {**size(value=25.0, hints=["Other words stand beside it: TORQUE ... NM"], words="TORQUE ... NM", text="25"), "at": [0.5, 0.2]}
        whole = text_fuzz.on_its_side({**said(), "rows": [{**row("N"), "at": [0.5, 0.8]}], "sizes": [torque]}, (0, -10, 5))["sizes"][0]
        self.assertEqual((whole["hints"], whole["words"]), (torque["hints"], "TORQUE ... NM"))
        self.assertEqual(found["left"], [["?", "strange"]])


class Letters(unittest.TestCase):
    def test_grades(self):
        c = text_rows.by_text(".250")
        for rows, want in (([".250"], RIGHT), ([row(".250", 1)], ASKED), ([], UNKNOWN), ([".25\ufffd"], UNKNOWN), ([row("250", 1)], MARKED), (["250"], WRONG), ([".2", "50"], RIGHT)):
            self.assertEqual(text_judge.of_letters(c, said(rows))[0], want, rows)

    def test_the_order_of_the_rows_does_not_count(self):
        self.assertEqual(text_judge.of_letters(text_rows.by_text(".500 // over +.005 // under -.000"), said(["+.005", "-.000", ".500"]))[0], RIGHT)
        self.assertEqual(text_judge.of_letters(text_rows.by_text("12{7/8}"), said(["7", "8", "12"]))[0], RIGHT)

    def test_a_small_letter_counts_only_in_a_fit(self):
        self.assertEqual(text_judge.of_letters(text_rows.by_text("Ø20 h6"), said(["Ø20 H6"]))[0], WRONG)
        self.assertEqual(text_judge.of_letters(text_rows.by_text("7 x Ø9"), said(["7 X Ø9"]))[0], RIGHT)


class Sizes(unittest.TestCase):
    def grade(self, text, *sizes, **more):
        return text_judge.of_size(text_rows.by_text(text), said([], sizes, **more))[0]

    def test_a_plain_size(self):
        self.assertEqual(self.grade(".250", size(value=0.25)), RIGHT)
        self.assertEqual(self.grade(".250", size(value=0.25, hints=["The scale is not known, so nothing checks this number."])), RIGHT)
        self.assertEqual(self.grade(".250", size(value=0.25, hints=["A 5 here is not clear."])), ASKED)
        self.assertEqual(self.grade(".250", size(value=250, hints=["A 5 here is not clear."])), MARKED)
        self.assertEqual(self.grade(".250", size(value=250, hints=["The scale is not known, so nothing checks this number."])), WRONG)
        self.assertEqual(self.grade(".250", size(value=None)), UNKNOWN)
        self.assertEqual(self.grade(".250"), UNKNOWN)

    def test_kind_count_tolerance_and_unit_count_too(self):
        self.assertEqual(self.grade("Ø.500", size(value=0.5)), WRONG)
        self.assertEqual(self.grade("2X .500", size(value=0.5)), WRONG)
        self.assertEqual(self.grade(".500 ±.005", size(value=0.5)), WRONG)
        self.assertEqual(self.grade(".500 ±.005", size(value=0.5, tolerance=(0.005, -0.005))), RIGHT)
        self.assertEqual(self.grade("25 mm", size(value=25), unit="mm"), RIGHT)
        self.assertEqual(self.grade("25 mm", size(value=25), unit="inch"), WRONG)

    def test_a_doubt_that_names_the_other_size_is_a_mark_of_both(self):
        near = "2 stands near it, and is in the list by itself, but not certain. Does it belong to this one?"
        self.assertEqual(self.grade("2 3/16", size(value=2.0, text="2"), size(value=0.1875, text="3/16", hints=[near])), MARKED)
        self.assertEqual(self.grade("2 3/16", size(value=2.0, text="2"), size(value=0.1875, text="3/16", hints=["A 3 here is not clear."])), WRONG)

    def test_the_box_of_a_basic_size_changes_nothing_that_is_built(self):
        self.assertEqual(self.grade("[[40]]", size(value=40.0)), RIGHT)

    def test_two_sizes_from_one_text_are_wrong(self):
        self.assertEqual(self.grade(".250", size(value=0.25), size(value=50)), WRONG)

    def test_what_stands_in_a_note(self):
        depth = size("note", text="X .75 DEEP", about="depth")
        self.assertEqual(self.grade("Ø.250 X .75 DEEP", size("diameter", 0.25), depth), RIGHT)
        self.assertEqual(self.grade("Ø.250 X .75 DEEP", size("diameter", 0.25)), WRONG)
        self.assertEqual(self.grade("M6X1", size("note", text="M6X1", about="thread")), RIGHT)
        self.assertEqual(self.grade("M6X1", size("note", text="M8X1", about="thread")), WRONG)

    def test_where_no_size_is(self):
        self.assertEqual(self.grade("Ra 3.2"), RIGHT)
        self.assertEqual(self.grade("Ra 3.2", size(value=3.2)), WRONG)
        self.assertEqual(self.grade("2'-6\"", size(value=2.0)), WRONG)
        self.assertEqual(self.grade("2'-6\"", size(value=None)), RIGHT)

    def test_where_a_question_has_to_come(self):
        doubt = ["Something stands close to this number that the page could not read."]
        self.assertEqual(self.grade("2'-6\"", size(value=2.0, hints=doubt)), RIGHT)
        self.assertEqual(self.grade("2'-6\"", size(value=8.0, hints=doubt)), MARKED)
        self.assertEqual(self.grade("2'-6\""), UNKNOWN)


class Causes(unittest.TestCase):
    def test_causes(self):
        for text, rows, want in (
                (".250", ["250"], "point-lost"), ("40", ["4.0"], "point-invented"), (".500 +.005 -.000", [".500 +.005 .000"], "sign-lost"), (".500 ±.005", [".500 .005"], "sign-lost"),
                ("40", ["401"], "line-as-letter"), ("118", ["-118"], "line-as-letter"), ("79", ["19"], "digit-changed"), ("Ø12", ["012"], "sign-as-digit"), (".501 // below .499", [".501.499"], "texts-joined"),
                ("118", ["11", "8"], "text-cut"), ("40", ["40"], "meaning"), ("25.4", ["Sl|["], "unlike")):
            self.assertEqual(text_judge.cause(text_rows.by_text(text), said(rows)), want, (text, rows))

    def test_the_fewest_changes(self):
        self.assertEqual(text_judge.changes(".250", "250"), [(".", "")])
        self.assertEqual(text_judge.changes("79", "19"), [("7", "1")])
        self.assertEqual(text_judge.numbers("1 1/2 X .75"), [1.5, 0.75])


class Known(unittest.TestCase):
    def test_the_lists_are_of_their_seeds_and_causes(self):
        for name, seeds in (("fixed", text_fuzz.FIXED), ("all", text_fuzz.ALL)):
            for key, group in red.read_list(text_fuzz.KNOWN[name]).items():
                self.assertEqual((group["slice"], group["says"]), text_judge.CAUSES[key])
                for seed, (what, _, least, _, _) in group["tests"].items():
                    self.assertIn(int(seed), seeds)
                    self.assertEqual(text_fuzz.subject(int(seed))["name"], what)
                    whole = dict(fuzz.chain(int(seed)))
                    self.assertTrue(all(s <= whole[kind] for kind, s in fuzz.parsed(least)[1]), least)


if __name__ == "__main__":
    unittest.main()
