"""Are the made-up sheets that look old (#266) by hand, worn, and still to be read? python3 tests/sheets/test_old.py

No sign is written like the next one, and all signs stay in the box of their label. On an old scan the ink of each size that the truth needs is
still there, on the dots that the labels lead to; the one that is lost is gone. What else each sheet has to say is in test_make.py.
Original code, no packages.
"""

import concurrent.futures
import math
import pathlib
import re
import sys
import unittest
import unittest.mock

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import aged  # noqa: E402
import make  # noqa: E402
import raster  # noqa: E402
import script  # noqa: E402
import wording  # noqa: E402
from styles import Luck  # noqa: E402

OLD = [name for name, style in make.STYLES.items() if style.get("picture") == "old"]


def scanned(what):
    """What the labels, the truth and the picture say of a sheet; and for each size how much of its ink is left, and how much ink is there that is not its own."""
    part, style, seed = what
    s, truth = make.sheet(part, style, seed)
    words = "/".join(map(str, what)) + "/picture"
    data, end, said = aged.old(s, words, Luck(words))
    wide, high = said["width"], said["height"]
    start = data.index(b"stream\n", data.index(b"/Image")) + 7
    if b"/Indexed" in data:
        table = data[data.index(b"255 <") + 5:]
        light = [0.299 * int(table[6 * i:6 * i + 2], 16) + 0.587 * int(table[6 * i + 2:6 * i + 4], 16) + 0.114 * int(table[6 * i + 4:6 * i + 6], 16) for i in range(256)]
        at = lambda x, y: light[data[start + y * wide + x]]
    else:
        long = -(-wide // 8)
        at = lambda x, y: 255 * (data[start + y * long + x // 8] >> (7 - x % 8) & 1)
    on = aged.Place(s, said["dots_per_inch"] / 72, wide, high, Luck("any"))
    on.matrix, on.bend = said["matrix"], said["bend"]
    clean = aged.paint(raster.Picture(wide, high, on, 1.0), s.out, on, s.height, said["dots_per_inch"] / 72).ink
    blue, found = "blue" in said["troubles"], []
    for one in s.labels["sizes"]:
        x1, y1, x2, y2 = aged.around(one["box"], on, wide, high)
        spots = [(clean[y][x], at(x, y)) for y in range(y1, y2) for x in range(x1, x2)]
        ink, paper = [n for c, n in spots if c > 150], sorted(n for c, n in spots if c == 0)
        middle = paper[len(paper) // 2]
        there = (lambda n: n > middle + 40) if blue else (lambda n: n < middle - 40)
        found.append((one, sum(map(there, ink)) / len(ink), sum(map(there, paper)) / len(paper)))
    return what, s.labels, truth, said, found, (end, len(data))


class ByHand(unittest.TestCase):
    def test_no_line_runs_through_a_number(self):
        """The bracket has two sizes in one row, and the arrows of the short one would come from outside, through the number of the other."""
        plain, seen = make.Paper.line, []
        with unittest.mock.patch.object(make.Paper, "line", lambda s, *a, **k: seen.append((s, a[:4])) or plain(s, *a, **k)):
            for style in ("written", "inked", "crossed"):
                for seed in range(6):
                    seen.clear()
                    s, _ = make.sheet("bracket", style, seed)
                    lines = [(*s.shown(*a[:2]), *s.shown(*a[2:])) for by, a in seen if by is s]
                    self.assertGreater(len(lines), 20)
                    for one in s.labels["sizes"]:
                        x1, y1, x2, y2 = one["box"]
                        u, v = (x2 - x1) / 4, (y2 - y1) / 4
                        for a, b, c, d in lines:
                            on = [(a + (c - a) * t / 60, b + (d - b) * t / 60) for t in range(61)]
                            self.assertFalse(any(x1 + u < x < x2 - u and y1 + v < y < y2 - v for x, y in on), (style, seed, one["text"]))

    def test_no_sign_is_like_the_next(self):
        for hand in range(12):
            for c in script.SHAPES:
                luck = Luck(f"{hand}/{c}")
                some = {str(script.sign(c, script.person(hand), 0.1, luck)) for _ in range(12)}
                self.assertEqual(len(some), 12, c)

    def test_each_digit_has_several_shapes(self):
        for c in "0123456789":
            self.assertGreaterEqual(len(script.SHAPES[c]), 3, c)

    def test_words_stay_in_their_box(self):
        for hand in range(40):
            for words in ("2 3/4\" DIA.", ".406 DRILL", "0'-4 1/2\"", "14 R", "C'BORE 11/16", "SECTION A-A"):
                wide, (low, high) = script.wide(words, hand), script.reach(words, hand)
                for stroke in script.write(words, hand, 0.1, Luck(f"{hand}/{words}")):
                    for x, y, w in stroke:
                        self.assertTrue(-0.2 < x < wide + 0.2 and low - 0.1 < y < high + 0.12, (hand, words, x, y, wide))
                        self.assertTrue(0.01 < w < 0.3, (words, w))

    def test_fractions(self):
        look = {"marks": "inch", "fractions": True, "zeros": False}
        sure = type("Sure", (), {"chance": type("Never", (), {"random": lambda self: 0.0})()})()
        said = lambda value, **more: wording.number(value, "inch", {**look, **more}, sure)
        self.assertEqual([said(n) for n in (2.75, 0.375, 3.0, 0.406, 1 / 64)], ['2 3/4"', '3/8"', '3"', '.406"', '1/64"'])
        self.assertEqual(said(4.5, marks="feet"), "0'-4 1/2\"")
        self.assertEqual([said(n, fractions=False, marks="") for n in (2.75, 0.5, 3.0)], ["2.75", ".5", "3"])
        self.assertEqual(said(0.5, fractions=False, marks="", zeros=True), ".500")
        self.assertEqual(wording.number(6.6, "mm", look, sure), "6.6")

    def test_what_was_changed(self):
        """The new number is the one of the part; the old one stands beside it, and the truth and the notes name both."""
        for part in make.SINGLE:
            for seed in range(6):
                s, truth = make.sheet(part, "crossed", seed)
                plain = make.PARTS[part]().truth()
                self.assertEqual({k: v for k, v in truth.items() if k != "changed"}, plain, "the part is the one with the new sizes")
                gone = {(one["crossed"]["value"], one["value"]) for one in s.labels["sizes"] if "crossed" in one}
                self.assertEqual(gone, {(one["was"], one["is"]) for one in truth["changed"]}, (part, seed))
                marks = sorted(one["text"] for one in s.labels["others"] if one.get("form") == "revision")
                self.assertEqual(marks, [one["mark"] for one in truth["changed"]])
                notes = next(one["text"] for one in s.labels["others"] if one["kind"] == "notes")
                self.assertEqual(sum(" WAS " in row for row in notes), len(marks))

    def test_lines_by_hand_stay_near_their_place(self):
        """What a pen misses is a few points, never a size."""
        ends = lambda s: [tuple(map(float, p)) for p in re.findall(r"(-?[\d.]+) (-?[\d.]+) [ml]\b", "\n".join(s.out))]
        for part in ("bracket", "flange"):
            s, _ = make.sheet(part, "inked", 2)
            points = ends(s)
            for view in s.labels["views"]:
                x1, y1, x2, y2 = view["box"]
                for x, y in ((x1, y1), (x2, y2)):
                    near = min(abs(a - x) for a, _ in points), min(abs(s.height - b - y) for _, b in points)
                    self.assertLess(max(near), 1.5, (part, view))


class Scans(unittest.TestCase):
    def test_a_person_can_read_what_the_truth_needs(self):
        parts = list(make.SINGLE)
        jobs = [(parts[(i * 5 + j) % len(parts)], style, i) for j, style in enumerate(OLD) for i in range(4)]
        with concurrent.futures.ProcessPoolExecutor(3) as pool:
            for what, labels, truth, said, found, (end, long) in pool.map(scanned, jobs):
                with self.subTest("/".join(map(str, what))):
                    self.assertEqual(end, ".pdf")
                    self.assertLess(long, 6e6)
                    lost = [one for one, *_ in found if "lost" in one]
                    self.assertEqual(len(lost), 1 if what[1] == "unreadable" else 0)
                    self.assertEqual("must_ask" in truth, bool(lost), "a sheet that nobody can read has to ask, and no other")
                    for one, left, more in found:
                        if "lost" not in one:
                            self.assertGreater(left, 0.85, one)
                            self.assertLess(more, 0.2, one)
                    for one in said["damage"]:
                        if one["kind"] == "torn corner":
                            self.assertTrue(all(make.apart(one["box"], size["box"]) for size in labels["sizes"] + labels["views"]))

    def test_what_is_lost_is_gone(self):
        """A blot leaves no letter to see, a hole and rubbing leave no ink."""
        seen, seed = set(), 0
        while len(seen) < 3:
            self.assertLess(seed, 60)
            s, _ = make.sheet("plate", "unreadable", seed)
            words, seed = f"plate/unreadable/{seed}/picture", seed + 1
            if s.look["lost"] in seen:
                continue
            seen.add(s.look["lost"])
            dots, chance = 1.0, Luck(words)
            on = aged.Place(s, dots, s.width, s.height, chance)
            done = aged.paint(raster.Picture(s.width, s.height, on, 1.0), s.out, on, s.height, dots)
            one, hole = aged.lose(s, s.look["lost"], done, aged.wear.Dirt(s.width, s.height), on, dots, chance)
            x1, y1, x2, y2 = aged.around(one["box"], on, s.width, s.height)
            if hole:
                for y in range(y1 + 1, y2 - 1):
                    a, b = aged.wear.runs(hole, y + 0.5)[0]
                    self.assertTrue(a <= x1 + 1 and b >= x2 - 1, (one, y))
            else:
                ink = [n for y in range(y1 + 1, y2 - 1) for n in done.ink[y][x1 + 1:x2 - 1]]
                self.assertTrue(min(ink) > 200 if one["lost"] == "blot" else max(ink) == 0, one)

    def test_the_place_of_a_dot(self):
        """`matrix` and `bend` of the labels lead from a place to its dot, as README.md says."""
        s, _ = make.sheet("pin", "old-scan", 1)
        s.look["bent"] = 3
        on = aged.Place(s, 2.0, 2 * s.width, 2 * s.height, Luck("x"))
        (a, b, c, d, e, f), (u, v) = on.matrix, on.bend
        x, y = 100, 200
        p = x + u * math.sin(math.pi * y / s.height), y + v * math.sin(math.pi * x / s.width)
        self.assertEqual(on((x, y)), (a * p[0] + c * p[1] + e, b * p[0] + d * p[1] + f))
        middle = on((s.width / 2, s.height / 2))
        self.assertLess(math.dist(middle, (s.width, s.height)), 10)


if __name__ == "__main__":
    unittest.main()
