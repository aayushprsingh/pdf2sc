"""Tests the maker of the home drawings (#301): python3 tests/plain/test_make.py
The truth of a part is checked against numbers that are worked out here by hand, the same seed gives the same bytes, and the family
is as large and as mixed as its README says. Original code."""

import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import make  # noqa: E402
from more_parts import PARTS  # noqa: E402

INCH = 25.4


def close(a, b):
    return abs(a - b) <= 1e-6 * max(1.0, abs(b))


def truths():
    """Each sheet's truth; its PDF is made too, so a part that cannot be drawn fails here."""
    out = {}
    for part, seed in make.names():
        pdf, truth = make.sheet(part, seed)
        assert pdf.startswith(b"%PDF-") and len(pdf) > 500, (part, seed)
        out[make.name_of(part, seed)] = truth
    return out


def by_hand(all_):
    # A plate with one hole: the box less a cylinder, and the hole in the middle of the face.
    for name, t in all_.items():
        w, thick, h = t["box_mm"]
        if t["part"] == "plate":
            (hole,) = t["holes_mm"]
            assert close(t["volume_mm3"], w * thick * h - math.pi * hole["diameter"] ** 2 / 4 * thick), name
            assert close(hole["from"][0], w / 2) and close(hole["from"][2], h / 2) and close(hole["to"][1], thick), name
            assert all(close(a, b) for a, b in zip(t["center_of_mass_mm"], (w / 2, thick / 2, h / 2))), name
        if t["part"] == "disc":
            assert close(w, h) and not t["holes_mm"] and close(t["volume_mm3"], math.pi * w * w / 4 * thick), name
        if t["part"] == "four-holes":
            assert len(t["holes_mm"]) == 4 and close(sum(x["from"][0] for x in t["holes_mm"]), 2 * w), name
        if t["part"] == "pin":
            assert t["volume_mm3"] < math.pi * thick * thick / 4 * w and not t["holes_mm"], name
    # The owner's example by its numbers: 1 x 1 x 1/4 inch with a hole of 6 mm is 3917.224 mm3.
    assert close(INCH * INCH * INCH / 4 - math.pi * 9 * INCH / 4, 3917.22398)
    # The tap drills are those of plugin/src/build/thread_table.rs, written again in parts.py.
    for name, t in all_.items():
        if t["part"] == "tapped":
            assert round(t["holes_mm"][0]["diameter"], 4) in (5.1054, 4.0386, 6.5278, 5.0, 4.2, 6.8), name


def mixed(all_):
    assert len(PARTS) >= 12 and len(all_) >= 200, (len(PARTS), len(all_))
    for key, least in (("units", 5), ("views", 3), ("part", 12)):
        assert len({t[key] for t in all_.values()}) >= least, key
    said = " | ".join(" ".join(t["texts"] + t["notes"]) for t in all_.values())
    for words in ("HOLE", "DRILL", "THRU", "THK", "THICK", "PLATE", "DIA", "SCALE", '"', "mm", " mm", "M6", "1/4-20", "1/4", ".25", "0.25", "\u00d8"):
        assert words in said, words
    left = {what for t in all_.values() for what in t["leaves_out"]}
    assert left >= {"place", "depth", "unit", "thickness"}, left


def same_bytes():
    for part, seed in (("plate", 0), ("cbore", 7), ("pin", 15)):
        assert make.sheet(part, seed)[0] == make.sheet(part, seed)[0], (part, seed)
    assert make.sheet("plate", 0)[0] != make.sheet("plate", 1)[0]


if __name__ == "__main__":
    family = truths()
    by_hand(family)
    mixed(family)
    same_bytes()
    print(f"{len(family)} home drawings of {len(PARTS)} parts: the truth is right by hand, and a seed gives the same sheet again")
