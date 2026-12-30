#!/usr/bin/env python3
"""Made-up parts whose lines lie on the lines of something else (#8). Each once came out as another part without a word, or
could. Being refused is right for them, and so is the same part; another part is not. The whole way of a part, from the
sizes as they were set. Needs solidcraft-cli and pdf.js. Original code.
Usage: python3 tools/roundtrip/test_evidence.py"""

import json
import pathlib
import tempfile
import unittest

import aligned_parts
import sort
import test_smooth
from cad import run
from journal import checksum, work
from own_parts import box, hole, rod
from roundtrip import built, draw_one, ideal, read
from tables import tables
from test_whole import HAVE, PAGE, REPO

BLOCK = [box(0, 0, 0, 100, 60, 20), hole(0, 25, 5, 4, 100, "X"), hole(35, 0, 14, 4, 60, "Y"), hole(60, 45, 0, 4, 20)]
POSTS = [box(0, 0, 20, 20, 20, 25, "join"), box(80, 40, 20, 20, 20, 25, "join"), box(80, 0, 20, 20, 20, 25, "join")]
UNDER = [box(0, 0, 0, 80, 60, 30), box(20, 15, 0, 40, 30, 12, "cut")]
ACROSS = hole(0, 52, 12, 4, 80, "X")
STEPPED = [box(0, 0, 0, 100, 60, 40), box(80, 0, 20, 20, 60, 20, "cut")]
THREE = [hole(0, 7, 5, 4, 100, "X"), hole(90, 0, 14, 4, 60, "Y"), hole(95, 45, 0, 4, 20)]
COLLARS = [rod(0, 0, 0, 40, 20, "new", "X"), rod(20, 0, 0, 30, 30, "join", "X"), rod(50, 0, 0, 40, 20, "join", "X")]


@unittest.skipUnless(HAVE and (PAGE / "reader.bin").is_file(), "needs solidcraft-cli and the built page, see README.md")
class Evidence(unittest.TestCase):
    state = test_smooth.Smooth.state

    def refused(self, **parts):
        for name, commands in parts.items():
            with self.subTest(name):
                self.assertEqual(self.state(commands), "not built")

    def test_four_posts_for_two(self):
        self.refused(two=[BLOCK[0], *POSTS[:2], *BLOCK[1:]], three=[BLOCK[0], *POSTS, *BLOCK[1:]])

    def test_two_posts_on_a_sheet_with_two_views(self):
        """No size needs the third view, so the sheet does not have it. Two posts and four then have the same lines."""
        self.refused(posts=aligned_parts.part(10101))

    def test_a_pocket_beside_a_window(self):
        """The window's lines run from end to end where the pocket's side is, and the step has the height of its floor."""
        self.refused(pocket=[*STEPPED, box(10, 15, 0, 20, 30, 40, "cut"), box(45, 15, 20, 20, 30, 20, "cut"), *THREE])

    def test_a_hidden_pocket_below_blind_holes(self):
        """Its sides lie at the middles of the holes, but no middle line runs there."""
        at = lambda *spots: [*UNDER, *(hole(x, y, 22, 5, 8) for x, y in spots), ACROSS]
        self.refused(on_the_corners=at((20, 15), (60, 15), (20, 45), (60, 45)), beside=at((20, 8), (60, 8), (8, 15), (8, 45)))

    def test_a_slot_that_a_turned_part_hides(self):
        """Seen from the front the shaft is whole: only hidden lines and the other half tell of the slot."""
        self.refused(behind=[*COLLARS, box(25, -3, -20, 20, 6, 10, "cut")], below=[*COLLARS, box(25, -20, -3, 20, 10, 6, "cut")])

    def test_a_pocket_whose_lines_are_all_those_of_windows(self):
        """Two windows on one diagonal, a pocket on the other: each side of the pocket is also the side of a window."""
        windows = [box(10, 10, 0, 20, 15, 40, "cut"), box(60, 35, 0, 20, 15, 40, "cut")]
        self.refused(pocket=[box(0, 0, 0, 100, 60, 40), *windows, box(10, 35, 20, 20, 15, 20, "cut")])

    def test_a_count_that_is_not_that_of_the_view(self):
        """Read as 2x instead of 3x: which of the holes has the size of its own is not known."""
        plate = [box(0, 0, 0, 90, 40, 8), *(hole(x, 20, 0, 6, 8) for x in (15, 40, 70))]
        with tempfile.TemporaryDirectory() as folder:
            folder = pathlib.Path(folder)
            step = folder / "part.step"
            run([*plate, ("file.export_step", {"path": str(step)})])
            drawn = draw_one(step, None, folder, True)
            got = ideal(read(folder / f"{drawn['number']}.pdf", PAGE), drawn["sheet"])
            self.assertEqual(built(got, step, drawn)["state"], "same")
            next(s for s in got["read"]["sizes"] if s["count"] == 3)["count"] = 2
            self.assertIn("counts more or fewer", built(got, step, drawn)["why"])

    def test_two_arcs_of_one_circle_are_one_round(self):
        """A round eye with an arm on both sides: the size of its outside stands there once."""
        eye = [rod(0, 0, 0, 40, 10), box(-50, -8, 0, 100, 16, 10, "join"), hole(0, 0, 0, 16, 10)]
        self.assertEqual(self.state(eye), "same")

    def test_windows_that_are_windows(self):
        plate = box(0, 0, 0, 100, 60, 20)
        self.assertEqual(self.state([plate, box(10, 10, 0, 20, 15, 20, "cut")]), "same", "one")
        self.assertEqual(self.state([plate, box(10, 10, 0, 20, 15, 20, "cut"), box(60, 10, 0, 20, 15, 20, "cut")]), "same", "two in a row share two of their sides")


def fine(n):
    return {"state": "fine", "n": n}


class Results(unittest.TestCase):
    def test_a_journal_of_other_programs_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            file = pathlib.Path(folder) / "j.jsonl"
            old, new = checksum([], "old reader"), checksum([], "new reader")
            work({"a": (1,)}, fine, file, 1, old)
            self.assertEqual(work({"a": (5,), "b": (2,)}, fine, file, 1, old)["a"]["n"], 1, "the same programs go on")
            before = file.read_bytes()
            with self.assertRaisesRegex(SystemExit, "other programs"):
                work({"a": (5,)}, fine, file, 1, new)
            self.assertEqual(file.read_bytes(), before)
            file.write_text('{"state": "fine", "n": 1, "key": "a"}\n', encoding="utf-8")
            with self.assertRaisesRegex(SystemExit, "other programs"):
                work({"a": (5,)}, fine, file, 1, new)  # a journal from before that rule

    def test_sorted_is_refused_in_the_repository(self):
        with tempfile.TemporaryDirectory() as parts, self.assertRaisesRegex(SystemExit, "outside of the repository"):
            sort.sort(parts, sort.REPO / "docs/sorted")
        self.assertFalse((sort.REPO / "docs/sorted").exists())

    def test_a_sheet_that_was_not_read_counts(self):
        read = {"sizes": 2, "right": 2, "not_joined": 0, "wrong": 0, "joined_wrongly": 0, "missed": 0, "invented": 0, "sure_but_wrong": 0, "faults": [], "scale": "agree"}
        good = {"state": "drawn", "sheet": {"sizes": [{}, {}]}, "read": read, "built": {"state": "same", "kind": "plate"}}
        late = {"state": "drawn", "sheet": {"sizes": [{}, {}]}, "read": None, "why": "not finished within three minutes"}
        text = tables({"a": good, "b": late}, {"a": "f", "b": "g"}, causes_too=False)
        self.assertIn("| 4 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 1 of 2 (50.0 %) |", text)
        self.assertIn("joined: 50.0 %. Sheets that were not read: 1, their 2 sizes count as missed.", text)
        self.assertIn("each family counted once: 50.0 %", text)

    def test_the_equal_of_a_part_that_was_seen_is_seen(self):
        first = json.loads(sort.SEEN.read_text(encoding="utf-8"))["parts"][0]["path"]
        records = {f"{i}": {"simple": True, "family": "f", "sha": f"{i}", "shape": [6, i, i]} for i in range(200)}
        away = sort.aside_of(records)
        equal = next(iter(away))
        records[first] = {"simple": False, "family": "f", "sha": "x", "shape": records[equal]["shape"]}
        self.assertEqual(set(away) - set(sort.aside_of(records)), {equal})


if __name__ == "__main__":
    unittest.main()
