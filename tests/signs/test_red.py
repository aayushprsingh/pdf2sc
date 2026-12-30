"""Checks of what a red test says and of what --write may take (#311), without a reader: the red line, the gate for a new WRONG answer, the file of
causes by hand, the file of found seeds, and the lists that are folders.
Usage: python3 tests/signs/test_red.py     Original code, no packages.
"""

import contextlib
import io
import pathlib
import tempfile
import unittest

import answers
import cases
import fuzz
import red
import run
import text_fuzz

HAND = [("every", "depth, pdf as clean lines, beside 40", None, "sign.rs takes the arrow for a countersink"), ("large", "beside/depth", 12, "sign.rs takes the arrow for a countersink"),
        ("finish", "pdf: tick *, beside 40", None, "sign.rs takes two slanted lines for a countersink")]


def quiet(call, *given):
    """What a gate printed, and whether it ended the run."""
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        try:
            call(*given)
        except SystemExit as end:
            return out.getvalue(), str(end.code)
    return out.getvalue(), None


class Line(unittest.TestCase):
    def test_a_red_case_names_itself_what_was_read_what_is_right_and_its_command(self):
        command = red.again("every_sign.py", "target/web-page", "target/release/examples/sizes", "--case", "depth, pdf as clean lines, beside 40")
        self.assertEqual(command, "python3 tests/signs/every_sign.py target/web-page target/release/examples/sizes --case 'depth, pdf as clean lines, beside 40'")
        told = red.said("NEW FAULT", "depth, pdf as clean lines, beside 40", "⌵40 (size): WRONG without a mark", "the size ↧40, without a mark", command, "right, in no list")
        self.assertEqual(told.splitlines()[0], "NEW FAULT: depth, pdf as clean lines, beside 40")
        self.assertEqual([line.split(":")[0].strip() for line in told.splitlines()[1:]], ["read", "right", "known", "again"])

    def test_the_small_set_names_the_case_that_changed(self):
        c = cases.of("beside", "depth", "hand", 0, "plain", 3.5, number="25")
        key, title = "beside/depth", cases.title(c)
        known = {key: {"is": [0, 1, 0, 0], "why": "unknown-stroke", "cases": {title: "unsure"}}}
        self.assertEqual(run.by_case([(c, "unsure", "an unknown sign")], known, str), [])
        worse = run.by_case([(c, "wrong", "⌵")], known, lambda name: f"--case {name}")
        self.assertEqual(worse[0].splitlines()[:3], [f"CHANGED: {title}", "    read:  ⌵: WRONG without a mark", "    right: ↧ at the number 25, without a mark"])
        better = run.by_case([(c, "right", "↧")], known, str)
        self.assertTrue(better[0].startswith("BETTER") and "--write, that takes it off the list" in better[0])
        self.assertEqual(run.by_case([(c, "wrong", "⌵")], {}, str)[0].split(":")[0], "NEW FAULT")
        self.assertEqual(run.by_case([], known, str), [f"NO SUCH TEST any more: {title}: run with --write, that takes it off the list"])

    def test_a_large_set_names_the_row_and_some_of_its_cases(self):
        some = [cases.of("beside", "depth", "hand", way, "plain", 3.5, number="25") for way in range(2)]
        results = [(some[0], "unsure", "an unknown sign"), (some[1], "wrong", "⌵")]
        told = run.by_count(results, run.counted(results), {"beside/depth": {"is": [0, 2, 0, 0]}}, str)
        self.assertTrue(told[0].startswith("WORSE: beside/depth: right, marked, not read, WRONG are [0, 1, 0, 1], the list has [0, 2, 0, 0]"))
        self.assertTrue(told[1].startswith(f"one of them: {cases.title(some[1])}"), told[1])  # the WRONG one first
        self.assertEqual(run.by_count(results, run.counted(results), {"beside/depth": {"is": [0, 1, 0, 1]}}, str), [])
        self.assertTrue(run.by_count(results, run.counted(results), {"beside/depth": {"is": [0, 0, 0, 2]}}, str)[0].startswith("BETTER"))


class Gate(unittest.TestCase):
    def test_a_new_wrong_answer_needs_a_cause_by_hand(self):
        self.assertEqual(len(red.refused("every", [("depth, pdf by hand 1, beside 40", "⌵40", None)], HAND)), 1)
        self.assertEqual(red.refused("every", [("depth, pdf as clean lines, beside 40", "⌵40", None)], HAND), [])
        self.assertEqual(red.refused("finish", [("pdf: tick as clean lines, beside 40", "⌵40", None)], HAND), [])  # a star in the name
        self.assertEqual(len(red.refused("small", [("depth, pdf as clean lines, beside 40", "⌵40", None)], HAND)), 1)  # another set
        told = red.refused("fuzz", [("48213", "125", None)], HAND)[0]
        self.assertIn("WRONG WITHOUT A MARK, and new: 48213: read 125", told)
        self.assertIn("fuzz | 48213 | <the cause", told)

    def test_a_row_of_counts_may_have_as_many_as_the_line_says(self):
        self.assertEqual(red.refused("large", [("beside/depth", "12 WRONG answers", 12)], HAND), [])
        self.assertEqual(len(red.refused("large", [("beside/depth", "13 WRONG answers", 13)], HAND)), 1)
        self.assertEqual(len(red.refused("large", [("beside/times", "1 WRONG answers", 1)], HAND)), 1)

    def test_the_gate_ends_the_run_and_writes_nothing(self):
        said, end = quiet(red.gate, "every", [("a case that nobody named by hand", "⌵40", None)])
        self.assertIn("nothing was written", end)
        self.assertIn("--write does not take it alone", said)
        self.assertEqual(quiet(red.gate, "every", [])[1], None)
        self.assertIn("NO CAUSE", quiet(red.gate, "every", [], ["a fault without a cause"])[0])

    def test_what_is_new_and_wrong_in_each_run(self):
        c = cases.of("beside", "depth", "hand", 0, "plain", 3.5, number="25")
        title, results = cases.title(c), [(c, "wrong", "⌵")]
        now = run.counted(results)
        self.assertEqual(run.new_wrong(results, now, {}, True), [(title, "⌵", None)])
        self.assertEqual(run.new_wrong(results, now, {"beside/depth": {"is": [0, 0, 0, 1], "cases": {title: "wrong"}}}, True), [])
        self.assertEqual(run.new_wrong(results, now, {"beside/depth": {"is": [0, 1, 0, 0], "cases": {title: "unsure"}}}, True), [(title, "⌵", None)])
        self.assertEqual(run.new_wrong(results, now, {"beside/depth": {"is": [0, 0, 0, 1]}}, False), [])
        self.assertEqual(run.new_wrong(results, now, {}, False)[0][::2], ("beside/depth", 1))

    def test_the_files_by_hand_can_be_read(self):
        for of, name, most, cause in red.by_hand():
            self.assertIn(of, red.SETS)
            self.assertGreaterEqual(len(cause), red.SHORTEST)
        with tempfile.TemporaryDirectory() as place:
            file = pathlib.Path(place) / "by-hand.txt"
            for line in ("every | * | a cause that is long enough to count", "every | depth, pdf as clean lines | short", "all | depth, pdf as clean lines | a cause that is long enough"):
                file.write_text(f"# a comment\n{line}\n", encoding="utf-8")
                self.assertRaises(ValueError, red.by_hand, file)
            file.write_text("fuzz | 17 | a seed alone is the name of a case\ntext | 7 | and so it is in the set of the texts\n", encoding="utf-8")
            self.assertEqual([row[:2] for row in red.by_hand(file)], [("fuzz", "17"), ("text", "7")])
            file.write_text("fuzz | 48213 | abc1234\n\n# text | 7 | not this one\ntext | 119 | abc1234\nfuzz | 9 | abc1234\n", encoding="utf-8")
            self.assertEqual((red.found("fuzz", file), red.found("text", file)), ((48213, 9), (119,)))
        self.assertEqual(fuzz.FIXED[:600], tuple(range(1, 601)))
        self.assertEqual(set(fuzz.FIXED[600:]), set(red.found("fuzz")))
        self.assertLessEqual(set(red.found("text")), set(text_fuzz.FIXED))


class Lists(unittest.TestCase):
    def test_a_long_list_is_a_folder_with_one_file_for_each_cause_in_their_order(self):
        groups = {"zebra": '"zebra": {"says": "z", "tests": {"1": ["a"]}}', "apple": '"apple": {"says": "a", "tests": {}}'}
        with tempfile.TemporaryDirectory() as place:
            folder, file = pathlib.Path(place) / "known", pathlib.Path(place) / "known.json"
            (folder / "old").mkdir(parents=True)
            (folder / "00-gone.json").write_text("{}", encoding="utf-8")
            for where in (folder, file):
                red.write_list(where, groups)
                self.assertEqual(list(red.read_list(where)), ["zebra", "apple"])
            self.assertEqual(sorted(f.name for f in folder.glob("*.json")), ["01-zebra.json", "02-apple.json"])

    def test_no_list_is_longer_than_a_file_may_be(self):
        for file in (*red.HERE.glob("known*.json"), *red.HERE.glob("known*/*.json")):
            self.assertLessEqual(file.read_text(encoding="utf-8").count("\n"), 400, file.name)

    def test_what_is_right_is_said_for_each_door(self):
        for c in cases.small():
            self.assertTrue(answers.right(c), cases.title(c))


if __name__ == "__main__":
    unittest.main()
