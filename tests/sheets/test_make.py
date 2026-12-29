"""Are the made-up sheets (#266) what they say? python3 tests/sheets/test_make.py

The truth of each part is compared with school arithmetic written down here, and with many rays through the part. Each label is
compared with the sheet: its words stand there, its value is the distance on the paper, and no words lie on others. Nothing here
opens a sheet with the reader: plugin/importer/ci/test_styles.py does. Original code, no packages.
"""

import json
import math
import os
import pathlib
import re
import struct
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import font  # noqa: E402
import letters  # noqa: E402
import make  # noqa: E402
import solid  # noqa: E402
from paper import apart  # noqa: E402

SEEDS = range(int(os.environ.get("SEEDS", "6")))
ROUND = math.pi / 4
# (volume, box) in the unit of the part, by hand.
BY_HAND = {
    "washer": (ROUND * (34**2 - 13**2) * 4, (34, 4, 34)),
    "bushing": (ROUND * (1.875**2 * 0.25 + 1.25**2 * 1.75 - 0.75**2 * 2), (2, 1.875, 1.875)),
    "pin": (ROUND * (24**2 * 18 + 16**2 * 30 + 10**2 * 14), (62, 24, 24)),
    "plate": ((4.5 * 2.75 - ROUND * (4 * 0.281**2 + 0.875**2)) * 0.375, (4.5, 0.375, 2.75)),
    "bracket": ((60 * 8 + 37 * 8) * 40 - ROUND * (2 * 7**2 + 11**2) * 8, (60, 40, 45)),
    "block": (3 * 2 * 1.25 - ROUND * (0.406**2 * 0.875 + 0.688**2 * 0.375), (3, 2, 1.25)),
    "post": (ROUND * (40**2 * 11 + 23**2 * 41 + 15**2 * 15 - 6**2 * 67), (40, 40, 67)),
}


def by_rays(part, steps=240):
    """The volume and the middle, from rays through the part from the front."""
    wide, _, high = part.box()[1]
    whole = [0.0] * 4
    for i in range(steps):
        for j in range(steps):
            x, z = (i + 0.5) / steps * wide, (j + 0.5) / steps * high
            for bodies, sign in ((part.adds, 1), (part.cuts, -1)):
                for body in bodies:
                    for a, b in solid.pieces(body, (x, 0, z), (0, 1, 0)):
                        for k, n in enumerate((1, x, (a + b) / 2, z)):
                            whole[k] += sign * (b - a) * n
    return whole[0] * wide * high / steps**2, [n / whole[0] for n in whole[1:]]


class Parts(unittest.TestCase):
    def test_truth(self):
        self.assertEqual(set(BY_HAND), set(make.PARTS), "each part has its row above")
        for name, (volume, box) in BY_HAND.items():
            part = make.PARTS[name]()
            truth, mm = part.truth(), 25.4 if part.unit == "inch" else 1
            with self.subTest(name):
                self.assertAlmostEqual(truth["volume_mm3"] / (volume * mm**3), 1, 9)
                for a, b in zip(truth["box_mm"], box):
                    self.assertAlmostEqual(a, b * mm, 9)
                about, middle = by_rays(part)
                self.assertAlmostEqual(about / volume, 1, delta=0.01)
                for a, b in zip(truth["center_of_mass_mm"], middle):
                    self.assertAlmostEqual(a / mm, b, delta=0.01 * max(box))

    def test_a_shoulder_is_seen_and_a_bore_is_hidden(self):
        lines, _ = solid.view(make.PARTS["bushing"](), "front")
        middle = 1.875 / 2
        looks = {(a, b): seen for a, b, seen in lines}
        self.assertTrue(looks[(0.25, 0.0), (0.25, 1.875)])
        self.assertFalse(looks[(0.0, middle - 0.375), (2.0, middle - 0.375)])

    def test_the_bracket_from_both_sides(self):
        """The foot is in front of the wall from the right, and behind it from the left."""
        for name, seen in (("right", True), ("left", False)):
            lines, _ = solid.view(make.PARTS["bracket"](), name)
            top = [look for a, b, look in lines if a[1] == b[1] == 8]
            self.assertEqual(top, [seen], name)


class Sheets(unittest.TestCase):
    def each(self, look, seeds=SEEDS):
        for style in make.STYLES:
            for part in make.PARTS:
                for seed in seeds:
                    with self.subTest(f"{part}/{style}/{seed}"):
                        look(*make.sheet(part, style, seed))

    def test_same_bytes(self):
        """Also in another run of Python, which orders its sets in another way."""
        with tempfile.TemporaryDirectory() as folder:
            folders = [pathlib.Path(folder) / n for n in ("1", "2")]
            for out in folders:
                for style in make.STYLES:
                    for part in ("bracket", "bushing"):
                        subprocess.run([sys.executable, str(HERE / "make.py"), part, style, "--seed", "7", "--out", str(out)], check=True,
                                       stdout=subprocess.DEVNULL, env={**os.environ, "PYTHONHASHSEED": out.name})
            first, second = ({p.name: p.read_bytes() for p in out.iterdir()} for out in folders)
            self.assertEqual(first, second)
            self.assertEqual(len(first), 6 * len(make.STYLES))
        self.assertNotEqual(make.sheet("pin", "tidy", 1)[0].pdf(), make.sheet("pin", "tidy", 2)[0].pdf())

    def test_labels(self):
        def look(s, _):
            labels = json.loads(make.in_lines(s.labels))
            self.assertEqual(labels, json.loads(json.dumps(s.labels)), "the file with one line for each says the same")
            self.values(labels)
            self.places(labels)
            self.words(s, labels)
        self.each(look)

    def values(self, labels):
        """A number is the distance of its points on the paper, or its round is as large."""
        k = labels["points_per_unit"]
        for one in labels["sizes"]:
            if one["kind"] == "depth":
                continue
            measures = one["measures"]
            if "circle" in measures:
                self.assertAlmostEqual(2 * measures["circle"][2] / k, one["value"], delta=0.03 / k, msg=one)
            else:
                way = [abs(a - b) / k for a, b in zip(*one["line"])]
                self.assertAlmostEqual(max(way), one["value"], delta=0.03 / k, msg=one)
                points = [abs(a - b) / k for a, b in zip(*measures["points"])]
                self.assertTrue(any(abs(n - one["value"]) < 0.03 / k for n in points), one)
            said = re.search(r"(\d*\.?\d+)(?: THRU.*)?$", one["text"])
            self.assertAlmostEqual(float(said[1]), one["value"], 9, one)

    def places(self, labels):
        """All is on the page, no words lie on others, and what is no view is beside the views."""
        wide, high = labels["page"]["width"], labels["page"]["height"]
        views, sizes = ([one["box"] for one in labels[k]] for k in ("views", "sizes"))
        others = [one for one in labels["others"] if one["kind"] != "frame"]
        for box in views + sizes + [one["box"] for one in others]:
            self.assertTrue(0 <= box[0] < box[2] <= wide and 0 <= box[1] < box[3] <= high, box)
        for i, a in enumerate(sizes):
            for b in sizes[i + 1:] + [one["box"] for one in others]:
                self.assertTrue(apart(a, b), (a, b))
        for i, a in enumerate(views):
            for b in views[i + 1:] + [one["box"] for one in others]:
                self.assertTrue(apart(a, b), (a, b))

    def words(self, s, labels):
        """Each piece of text in the PDF stands in a label; and where letters are no text, there is ink at each size."""
        drawn = "\n".join(s.out)
        found = [re.sub(r"\\(.)", r"\1", t) for t in re.findall(r"\(((?:[^()\\]|\\.)*)\) Tj", drawn)]
        letter = {font.code(c): c for c in [" ", *letters.ALL]}
        found += ["".join(letter[int(t[i:i + 4], 16)] for i in range(0, len(t), 4)) for t in re.findall(r"<([0-9A-F]+)> Tj", drawn)]
        said = json.dumps([labels["sizes"], labels["others"]], ensure_ascii=False)
        for words in found:
            self.assertIn(words, said)
        if s.letters in ("helvetica", "font"):
            self.assertGreater(len(found), len(labels["sizes"]))
            return
        inked = [s.shown(float(x), float(y)) for x, y in re.findall(r"(-?[\d.]+) (-?[\d.]+) [ml]\b", drawn)]
        for one in labels["sizes"]:
            a, b, c, d = one["box"]
            self.assertGreaterEqual(sum(a <= x <= c and b <= y <= d for x, y in inked), 2 * len(one["text"].replace(" ", "")), one)

    def test_the_font(self):
        """Its tables have the sums that they say, and with its table of letters each letter leads to its shape."""
        for own_table in (True, False):
            data, wide = font.font(0.5, 0.09, own_table)
            self.assertEqual(font.total(data), 0xB1B0AFBA)
            rows = [struct.unpack(">4sIII", data[12 + 16 * i:28 + 16 * i]) for i in range(struct.unpack(">H", data[4:6])[0])]
            tables = {name.decode(): data[at:at + long] for name, _, at, long in rows}
            for name, said, at, long in rows:
                if name != b"head":  # it holds the sum of the whole
                    self.assertEqual(font.total(data[at:at + long]), said, name)
            self.assertEqual("cmap" in tables, own_table)
            self.assertEqual(len(tables["hmtx"]), 4 * len(wide))
            self.assertEqual(struct.unpack(">I", tables["loca"][-4:])[0], len(tables["glyf"]))

    def test_the_pdf_can_be_read(self):
        """The table of the file leads to each object, and the page has its size."""
        def look(s, _):
            data = s.pdf()
            at = int(re.search(rb"startxref\n(\d+)", data)[1])
            for i, place in enumerate(re.findall(rb"(\d{10}) 00000 n", data[at:]), 1):
                self.assertTrue(data[int(place):].startswith(b"%d 0 obj" % i))
        self.each(look, [3])


if __name__ == "__main__":
    unittest.main()
