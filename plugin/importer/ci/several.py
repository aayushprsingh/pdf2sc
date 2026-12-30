"""Sheets of tests/assembly in the importer (#293): one sign of several parts gives the part with a question at each size, and a sheet with
one part gives it without. Those that give no part are in samples.json. And the sheet as full as a
real one (#288). Used by test_import.py. Original code."""

import json
import math
import pathlib
import subprocess
import sys

from clicks import LIST
from only_end import without_unit
from units import MARK, MEASURE, near, volume_and_box

ROOT = pathlib.Path(__file__).resolve().parents[3]
FOLDER = ROOT / "tests/assembly"
ASKS = "Guess: it is one part. Does the sheet show several?"


def as_drawn(scratch):
    """The sheets are those that their script draws."""
    subprocess.run([sys.executable, "-I", str(FOLDER / "make.py"), str(scratch / "assembly")], check=True)
    for path in (scratch / "assembly").iterdir():
        assert path.read_bytes() == (FOLDER / path.name).read_bytes(), f"{path.name} is not what make.py draws"


def one_part(host, name):
    """A sheet that gives a part."""
    path = ROOT / "tests" / name
    right = json.loads((FOLDER / "truth.json").read_text(encoding="utf-8"))[path.stem]
    reply, (measured, listed) = host.open(path, MEASURE, LIST)
    got, box = volume_and_box(name, measured)
    assert near(got, right["volume_mm3"]), (name, got, right)
    assert all(near(a, b) for a, b in zip(sorted(box), sorted(right["box_mm"]))), (name, box, right)
    report, asks = reply["loss_report"], right["is"] == "marked"
    marks = [p["comment"].startswith(MARK) for p in without_unit(name, listed)]
    assert marks and set(marks) == {asks}, (name, listed)
    assert any(i["title"] == ASKS for i in report["items"]) == asks, (name, report)
    assert report["summary"].startswith("Built as one part, but " if asks else "The part is built, "), (name, report)
    print(f"{name}: built with its volume and box, {'and each size asks' if asks else 'without a question'}", flush=True)


def full_sheet(host, name):
    """A base of 420 x 90 x 20 with 14 ribs, 14 wide, every other one 45 and 60 high, and two rows of 14 holes (tests/sheets/full.py)."""
    reply, (measured, listed) = host.open(ROOT / "tests" / name, MEASURE, LIST)
    right = 90 * (420 * 20 + 14 * 7 * (25 + 40)) - 14 * 20 * math.pi / 4 * (6**2 + 9**2)
    got, box = volume_and_box(name, measured)
    assert near(got, right), (name, got, right)
    assert all(near(a, b) for a, b in zip(sorted(box), (60, 90, 420))), (name, box)
    assert any(p["comment"].startswith(MARK) for p in without_unit(name, listed)), (name, reply["loss_report"])
    print(f"{name}: built with its volume and box, and it asks", flush=True)
