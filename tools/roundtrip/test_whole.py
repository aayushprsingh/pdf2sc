#!/usr/bin/env python3
"""Tests of the round trip as a whole (#8): sorting, families, the parts set aside, the journal, sheets with gaps, the
builder and the comparison. Those that make parts need solidcraft-cli; with ROUNDTRIP_ALL=1, as in CI, a missing one is an
error and not a skipped test. Original code.
Usage: python3 tools/roundtrip/test_whole.py"""

import copy
import json
import os
import pathlib
import shutil
import tempfile
import unittest
from unittest.mock import patch

import own_parts
from bodies import compare, same_holes
from cad import CadError, Late, limit, nameless, run
from family import aside
from journal import lines, work
from roundtrip import LATE, alone, built, draw_one, ideal, name_of, read, round_trip
from sort import look
from tables import tables

HAVE = bool(shutil.which("solidcraft-cli"))
REPO = pathlib.Path(__file__).resolve().parents[2]
PAGE = pathlib.Path(os.environ.get("PAGE") or REPO / "target/web-page")
if os.environ.get("ROUNDTRIP_ALL") and not (HAVE and (PAGE / "reader.bin").is_file()):
    raise SystemExit("solidcraft-cli or the built page is missing")
PLAIN = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]


def twice(n):
    if n == 3:
        raise ValueError("no")
    return {"state": "done", "n": 2 * n}


class Alone(unittest.TestCase):
    def test_a_run_goes_on_where_it_stopped(self):
        with tempfile.TemporaryDirectory() as folder:
            file = pathlib.Path(folder) / "j.jsonl"
            first = work({"a": (1,), "bad": (3,)}, twice, file, 1)
            self.assertEqual((first["a"]["n"], first["bad"]["state"]), (2, "our fault"))
            with file.open("a") as out:
                out.write('{"state": "done", "n": 9, "ke')  # stopped in the middle of a line
            again = work({"a": (50,), "b": (2,)}, twice, file, 1)
            self.assertEqual((again["a"]["n"], again["b"]["n"]), (2, 4), "a is not done again")
            self.assertEqual(set(lines(file)), {"a", "b", "bad"})

    def test_what_is_set_aside(self):
        records = {f"big{i}": {"family": "f", "sha": f"{i}"} for i in range(500)}
        records |= {f"s{i}-{k}": {"family": f"g{i}", "sha": f"{i}{k}"} for i in range(300) for k in range(2)}
        away = aside(records, seen={"big1", "s7-0"})
        self.assertTrue(70 < sum(v == "size" for v in away.values()) < 130)
        self.assertTrue(90 < sum(v == "shape" for v in away.values()) < 150)
        self.assertEqual(away, aside(dict(reversed(records.items())), seen={"big1", "s7-0"}), "the order does not count")
        for i in range(300):
            self.assertEqual(f"s{i}-0" in away, f"s{i}-1" in away, "a small family is never cut")
        self.assertFalse({"big1", "s7-0", "s7-1"} & set(away))

    def test_time_is_over(self):
        with self.assertRaises(Late), limit(0.2):
            while True:
                pass

    def test_timed_out_part_is_an_error_not_a_smaller_green_table(self):
        # Exercise the real collector, including a timeout kept in a journal.
        for timed in ({"why": LATE}, {"built": {"why": LATE}}, {"ideal": {"why": LATE}}):
            record = {"number": "part-17", "state": "drawn", **timed}
            with self.subTest(timed=timed), tempfile.TemporaryDirectory() as folder:
                with patch("roundtrip.checksum", return_value="sum"), patch("roundtrip.found", return_value="cli"), patch("roundtrip.work", side_effect=[{"key": record}, {}]):
                    with self.assertRaisesRegex(Late, "part-17.*three minutes"):
                        round_trip({}, pathlib.Path(folder), folder)

    def test_a_real_refusal_is_still_counted(self):
        record = {"number": "part-18", "state": "left out", "why": "a place without a size"}
        with tempfile.TemporaryDirectory() as folder:
            with patch("roundtrip.checksum", return_value="sum"), patch("roundtrip.found", return_value="cli"), patch("roundtrip.work", side_effect=[{"key": record}, {}]):
                self.assertEqual(round_trip({}, pathlib.Path(folder), folder), {"key": record})

    def test_three_minutes_are_allowed_to_each_operation(self):
        from cad import SECONDS, left
        self.assertEqual(SECONDS, 180)
        with limit():
            self.assertGreater(left(), 179)

    def test_no_name_in_an_error(self):
        text = nameless("error: /some/where/SECRET one.step: cannot read SECRET one.step", pathlib.Path("/some/where/SECRET one.step"))
        self.assertNotIn("SECRET", text)
        self.assertNotIn("where", nameless("cannot open /some/where/else.step"))

    def test_a_hole_needs_its_partner(self):
        hole = lambda x, d=6.0: (d, 12.0, True, [x, 20.0, 0.0], [0.0, 0.0, 1.0])
        self.assertTrue(same_holes([hole(30), hole(60)], [hole(60), hole(30)], 0.002))
        self.assertFalse(same_holes([hole(30)], [hole(31)], 0.002))
        self.assertFalse(same_holes([hole(30)], [hole(30, 6.1)], 0.002))
        self.assertFalse(same_holes([hole(30)], [hole(30), hole(30)], 0.002))

    def test_families_count_once_and_only_whole(self):
        part = lambda right: {"state": "drawn", "read": {"sizes": 2, "right": right, "not_joined": 2 - right, "wrong": 0, "joined_wrongly": 0, "missed": 0, "invented": 0, "sure_but_wrong": 0, "faults": [], "scale": "agree"}, "built": {"state": "same", "kind": "plate"}}
        text = tables({"a": part(2), "b": part(1), "c": part(2)}, {"a": "f", "b": "f", "c": "g"})
        self.assertIn("| every size read right | 1 | 1 | 0 |", text)
        self.assertIn("each family counted once: 87.5 %", text)


@unittest.skipUnless(HAVE, "needs solidcraft-cli")
class WithSolidCraft(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)

    def part(self, name, commands):
        file = self.folder / f"{name}.step"
        run([*commands, ("file.export_step", {"path": str(file)})])
        return file

    def test_one_shape_in_two_sizes_is_one_family(self):
        profile = lambda *boxes: [own_parts.box(*b, "join" if i else "new") for i, b in enumerate(boxes)]
        shapes = {
            "L": (profile((0, 0, 0, 50, 90, 6), (0, 0, 6, 6, 90, 40)), profile((0, 0, 0, 80, 20, 9), (0, 0, 9, 9, 20, 70))),
            "T": (profile((0, 0, 0, 50, 90, 6), (20, 0, 6, 6, 90, 40)), profile((0, 0, 0, 80, 20, 9), (30, 0, 9, 9, 20, 70))),
            "Z": (profile((0, 0, 0, 50, 90, 6), (44, 0, 6, 6, 90, 40), (50, 0, 40, 30, 90, 6)), profile((0, 0, 0, 80, 20, 9), (71, 0, 9, 9, 20, 70), (80, 0, 70, 40, 20, 9))),
            "U": (own_parts.PARTS["channel"](0), own_parts.PARTS["channel"](1)),
        }
        signs = {}
        for name, both in shapes.items():
            found = [look(self.part(f"{name}{i}", c)) for i, c in enumerate(both)]
            self.assertTrue(all(r["simple"] for r in found))
            self.assertEqual(found[0]["family"], found[1]["family"], name)
            signs[name] = found[0]["family"]
        self.assertEqual(len(set(signs.values())), len(signs), "L, T, Z and U are four shapes")

    def test_a_small_fault_in_a_large_plate(self):
        good = own_parts.plate(240, 135, 12) + [own_parts.hole(30, 30, 0, 6, 12)]
        step = self.part("plate", good)
        self.assertTrue(compare(step, PLAIN, good, own_parts.NAME)["same"])
        moved = copy.deepcopy(good)
        moved[-1][1]["base"][0] += 1
        self.assertFalse(compare(step, PLAIN, moved, own_parts.NAME)["same"], "a hole 1 mm off")
        self.assertFalse(compare(step, PLAIN, [*good, own_parts.box(0, 0, 0, 2, 2, 12, "cut")], own_parts.NAME)["same"], "a small notch")

    @unittest.skipUnless((PAGE / "reader.bin").is_file(), "needs the built page, see README.md")
    def test_from_the_step_file_to_the_built_part(self):
        """With the lines that read.mjs finds in the PDF. The sizes are given as they were set, so that a fault of the
        page's reader does not fail this test: that is what the round trip measures."""
        for name in ("plate-slot", "shaft-steps", "bracket-angle"):
            with self.subTest(name):
                step = self.part(name, own_parts.PARTS[name](0))
                drawn = draw_one(step, None, self.folder, True)
                self.assertEqual(drawn["state"], "drawn", drawn.get("why"))
                got = read(self.folder / f"{drawn['number']}.pdf", PAGE)
                self.assertGreater(len(got["read"]["sizes"]), 3)
                got = ideal(got, drawn["sheet"])
                self.assertEqual(built(got, step, drawn)["state"], "same")
                got["read"]["sizes"].pop(0)
                self.assertEqual(built(got, step, drawn)["state"], "not built", "a size is missing")

    def test_a_part_that_cannot_be_sized_in_full(self):
        ball = [own_parts.box(0, 0, 0, 60, 40, 10), ("solid.sphere", {"center": [30, 20, 10], "diameter": 20, "operation": "join"})]
        step = self.part("ball", ball)
        self.assertEqual(draw_one(step, None, self.folder, True)["state"], "left out")
        loose = draw_one(step, None, self.folder, False)
        self.assertEqual(loose["state"], "drawn", loose.get("why"))
        self.assertIn("free, ball or ring faces", loose["gaps"])
        self.assertTrue({"60", "40"} <= {s["text"] for s in loose["sheet"]["sizes"]})
        self.assertTrue((self.folder / f"{name_of(step)}.pdf").exists())

    def test_each_body_by_itself(self):
        step = self.part("two", [own_parts.box(0, 0, 0, 30, 20, 10), ("solid.box", {"corner": [50, 0, 0], "length": 8, "width": 9, "height": 7, "operation": "new", "body_name": "Other"})])
        volumes = [run([("inspect.measure", {})], start=alone(step, k, self.folder / "bodies"))[0]["bodies"][0]["volume_mm3"] for k in (0, 1)]
        self.assertEqual(sorted(round(v) for v in volumes), [504, 6000])

    def test_a_broken_file(self):
        bad = self.folder / "SECRETNAME one.step"
        bad.write_text("ISO-10303-21; broken", encoding="utf-8")
        record = look(bad)
        self.assertFalse(record["simple"])
        self.assertNotIn("SECRETNAME", json.dumps(record))
        with self.assertRaises(CadError) as caught:
            run([("inspect.measure", {})], start=bad)
        self.assertNotIn("SECRETNAME", str(caught.exception))


if __name__ == "__main__":
    unittest.main()
