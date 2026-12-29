"""For test_import.py and web/tests/make.mjs (#201): sheets on which a size is missing, and what else on them says that it may not
be assumed (docs/decisions/201-assumed.md). All of it stands there as a text, as a person reads it. By itself it writes the
sheets, and truth.json with the volume of each, or null when no part may come from it: python3 -I assumed.py <folder>. Original code."""

import json
import math
import pathlib
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from asked import STOP  # noqa: E402
from sheets import DIA, FRONT, SIDE, TOP, box, dashed, example, in_the_block, rod, sheet  # noqa: E402

HOLE = f"{DIA}7 THRU"


def equal(change=None, count=""):
    """The plate of web/example.py with four equal holes, of which one has its size. `count`: what stands before that size."""
    s = example.draw()
    in_the_block(f"4X {HOLE}", count + HOLE)(s)
    if change:
        change(s)
    return s


def beside(words):
    """A text of its own, a little away from the size of the hole."""
    def change(s):
        (at,) = [re.search(r"([\d.]+) ([\d.]+) Tm", o) for o in s.out if f"({HOLE}) Tj" in o]
        s.text(float(at[1]) - s.wide(words) - 0.8 * s.size, float(at[2]), words)
    return change


def at_another_hole(words):
    def change(s):
        s.view(*example.FRONT)
        s.leader(example.LONG - example.EDGE, example.EDGE, example.HOLE / 2, -60, 24, words, None, drop=88)
    return change


def middle(change=None, x=40):
    """80 x 40 x 10 with a hole of 12 that is drawn in the middle, or `x` from the left, and no text says where it is."""
    s = sheet("PLATE").view(150, 260)
    box(s, 80, 40)
    s.hole(x, 20, 12)
    s.leader(x, 20, 6, 60, 24, f"{DIA}12 THRU", 12, drop=60)
    s.across((0, 0), (80, 0), -34, "80", 80)
    s.across((0, 0), (0, 40), 34, "40", 40)
    s.view(560, 260)
    box(s, 10, 40)
    dashed(s, ((0, 14), (10, 14)), ((0, 26), (10, 26)))
    s.across((0, 0), (10, 0), -34, "10", 10)
    if change:
        change(s)
    return s


def corners(size="R5", drawn=5.05):
    """80 x 40 x 10 with two round corners of 5, of which one has its size; the other one is drawn a hair larger (#127)."""
    s = sheet("PLATE").view(*FRONT)
    s.edge([(80, 5), (80, 40), (0, 40), (0, 5)])
    s.edge([(5, 0), (75, 0)])
    s.arc(*s.at(5, 5), 5 * s.unit, 180, 270)
    s.arc(*s.at(75, 5), drawn * s.unit, 270, 360)
    s.leader(5, 5, 5, 225, -24, size, 5, kind="radius")
    s.across((0, 0), (80, 0), -60, "80", 80)
    s.across((0, 0), (0, 40), 40, "40", 40)
    s.view(*SIDE)
    box(s, 10, 40)
    s.across((0, 0), (10, 0), -34, "10", 10)
    s.view(*TOP)
    box(s, 80, 10)
    return s


def text(x, y, words):
    return lambda s: s.text(x, y, words)


EQUAL, MIDDLE = example.volume(), 80 * 40 * 10 - rod(12, 10)
CORNERS = 80 * 40 * 10 - 2 * (5 * 5 * 10 - rod(10, 10) / 4)
# The volume, or None: then something on the sheet speaks against what would be assumed.
SHEETS = {
    "equal": (EQUAL, lambda: equal()),
    "equal-once": (None, lambda: equal(count="1X ")),
    "equal-once-beside": (None, lambda: equal(beside("1X"))),
    "equal-unread": (None, lambda: equal(at_another_hole(f"{DIA}7.O"))),
    "equal-scale-none": (None, lambda: equal(in_the_block("1:1", "NONE"))),
    "corners": (CORNERS, lambda: corners()),
    "corners-once": (None, lambda: corners("1X R5")),
    "corners-of-two-sizes": (None, lambda: corners(drawn=5.2)),
    "middle": (MIDDLE, lambda: middle()),
    "middle-no-line": (None, lambda: middle(text(420, 480, "38"))),
    "measured": (MIDDLE, lambda: middle(x=30)),
    "measured-no-line": (None, lambda: middle(text(420, 480, "28"), x=30)),
    "middle-not-scaled": (None, lambda: middle(text(40, 80, "DRAWING NOT TO BE SCALED"))),
}

# What the report asks about each part, and how often.
ASKS = {"equal": ("is it for all 4 equal rounds?", 1), "corners": ("is it for all 2 equal rounds?", 1), "middle": ("is it in the middle?", 1), "measured": (" mm: measured from the ", 2)}


def assumes(host, scratch, measure):
    for name, (volume, draw) in SHEETS.items():
        path = scratch / f"assumed-{name}.pdf"
        path.write_bytes(draw().pdf())
        reply, (measured,) = host.open(path, measure, **STOP)
        bodies, rows = measured["bodies"], [i["title"] for i in reply["loss_report"]["items"]]
        if volume is None:
            assert not bodies and rows[0].startswith("No part: "), (name, rows)
            continue
        assert len(bodies) == 1 and math.isclose(bodies[0]["volume_mm3"], volume, rel_tol=1e-6), (name, bodies, volume, rows)
        ask, many = ASKS[name]
        assert len([r for r in rows if ask in r]) == many, (name, rows)
    good = [name for name, (volume, _) in SHEETS.items() if volume]
    print(f"a missing size is assumed on {len(good)} sheets, and a question on the other {len(SHEETS) - len(good)}", flush=True)


if __name__ == "__main__":
    out = pathlib.Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, (_, draw) in SHEETS.items():
        (out / f"{name}.pdf").write_bytes(draw().pdf())
    truth = {name: volume for name, (volume, _) in SHEETS.items()}
    (out / "truth.json").write_text(json.dumps(truth), encoding="utf-8")
