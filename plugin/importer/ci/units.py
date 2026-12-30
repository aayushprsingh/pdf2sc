"""Sheets of tests/unit in the importer: a part in the right unit, a number that says so when the drawing does not name its unit, and the
unit that a person chooses, which goes before what the sheet says. Used by test_import.py. Original code."""

import collections
import pathlib

from clicks import LIST
from only_end import without_unit

ROOT = pathlib.Path(__file__).resolve().parents[3]
MEASURE = ("inspect.measure", {})
MARK = "?? check this: "
INCH = 25.4
SHOP = "drawings/15-shop-sheet.pdf"
# Only the way in which their numbers are written says the unit.
GUESSED = {"one-sign", "inch-one-text-twice", "inch-weak-sign-at-its-scale"}


def volume_and_box(name, measured):
    """Its volume, and how wide, deep and high it stands."""
    assert len(measured["bodies"]) == 1, (name, measured)
    (body,) = measured["bodies"]
    return body["volume_mm3"], [b - a for a, b in zip(body["bbox"]["min"], body["bbox"]["max"])]


def near(a, b):
    return abs(a - b) <= 1e-6 * abs(b)


def unit_sheet(host, name, right):
    """A sheet of tests/unit that gives a part: in the right unit, and each number says so when the drawing does not name it."""
    reply, (measured, listed) = host.open(ROOT / "tests" / name, MEASURE, LIST)
    guess = pathlib.Path(name).stem in GUESSED
    first = "Built, but its unit is not named: it is taken as " if guess else "The part is built, but nobody has checked it yet."
    assert reply["loss_report"]["summary"].startswith(first), (name, reply)
    is_plate(name, measured, right, 1)
    mixed = name == "unit/inch-one-size-in-mm.pdf"  # that size and the lines name the unit (#301)
    likely = "/forms-" not in name and not mixed
    sizes = without_unit(name, listed, sure=not (likely or mixed))
    left = collections.Counter(round(n, 6) for n in right["sizes_mm"])
    left.subtract(round(p["value"], 6) for p in sizes)
    assert min(left.values()) >= 0, (name, +left, -left)
    for p in sizes:
        assert ("does not name its unit" in p["comment"] and p["comment"].startswith(MARK)) == likely, (name, p)
    rows = [i["title"] for i in reply["loss_report"]["items"] if i["code"] == "unit"]
    if mixed:
        assert rows == ["This drawing mixes inch and mm: 1 size was taken in mm"], (name, rows)
        rows = []
    assert len(rows) == likely and all(r.startswith("Guess: the unit is " if guess else "Check the unit: ") for r in rows), (name, rows)
    print(f"{name}: built with its volume and box, the unit {'guessed' if guess else 'likely' if likely else 'named'}", flush=True)


def is_plate(name, measured, right, times):
    got, box = volume_and_box(name, measured)
    assert near(got, right["volume_mm3"] * times**3), (name, got, right)
    assert all(near(a, b * times) for a, b in zip(sorted(box), sorted(right["box_mm"]))), (name, box, right)


def the_unit_is_chosen(host, truth):
    """What gives no part by itself gives the one of the chosen unit. A choice against the drawing is in the first line."""
    metric, thin = truth["mm-by-title"], truth["inch-by-fractions"]
    for name, unit, right, times, against in (
        ("one-sign", "Millimeters", metric, 1, False), ("one-sign", "Inches", metric, INCH, True),
        ("both-named", "Millimeters", metric, 1, True), ("both-named", "Inches", metric, INCH, True),
        ("inch-numbers-mm-lines", "Inches", thin, 1, True), ("no-sign", "Inches", None, 1, True),
        ("forms-fractions", "Inches", thin, 1, False), ("forms-fractions", "Millimeters", thin, 1 / INCH, True),
        ("mm-by-title-alone", "Inches", metric, INCH, True),
        ("inch-by-title-alone", "Millimeters", truth["inch-by-title-alone"], 1 / INCH, True),
    ):
        reply, (measured,) = host.open(ROOT / "tests/unit" / f"{name}.pdf", MEASURE, unit=unit)
        said = reply["loss_report"]["summary"]
        if right:
            is_plate(name, measured, right, times)
        assert len(measured["bodies"]) == 1 and ("You chose " in said) == against, (name, unit, said)
        told = any("You chose " in i["message"] for i in reply["loss_report"]["items"])
        assert told == (against or not name.startswith("forms-")), (name, unit, reply)
        print(f"unit/{name}, {unit}: {said}", flush=True)
    # The choice can be why there is no part.
    for name, unit in ((SHOP, "Millimeters"), ("unit/inch-one-size-in-mm.pdf", "Millimeters")):
        reply, (measured,) = host.open(ROOT / "tests" / name, MEASURE, unit=unit)
        said = reply["loss_report"]["summary"]
        assert not measured["bodies"] and said.startswith("There is no part yet") and " You chose " in said, (name, unit, reply)
        print(f"{name}, {unit}: {said}", flush=True)
