"""One size of a sheet contradicts the others (#301), for test_import.py: the step plate of tests/made with one wrong number in its row.
SolidCraft builds the plate of school arithmetic without that size, and the name, the first rows and the marks say so. With "Stop and
tell me" there is no part, and neither when it is not plain which size is wrong. Original code."""

from asked import STOP
from by_edges import STEP_PLATE
from clicks import LIST
from only_end import without_unit
from sheets import module
from units import MARK, MEASURE, near, volume_and_box

SHEET = "made/not-adding-up.pdf"
# The row from end to end and the whole length, by their names in tests/made/make.py.
WHOLE = "whole length"  # it stands between the two views that both are as long
ROW = {"first hole": 25, "between the holes": 55, "last hole to the end": 40, WHOLE: 120}
WIDE = 60  # the width of the plate, by tests/made/make.py
APART = "No part: some of its sizes do not add up."
# Two sizes are off, or no other size says the same.
OPEN = {
    "two of the row": ({"first hole": 28, "last hole to the end": 44}, None),
    "the row and the whole": ({"between the holes": 58, "whole length": 126}, None),
    "a row that is not full": ({"first hole": 28}, "between the holes"),
    "a place that one size gives": ({"height of the holes": 33}, None),
    "a side that one size gives": ({"width": 66}, None),
}


def wrong_ones():
    """(the name of the size, the number that is right, the wrong one), each a tenth larger or two smaller."""
    for name, right in ROW.items():
        yield name, right, right + right // 10
        yield name, right, right - 2


def where(right):
    return "across views 1 and 2" if right == ROW[WHOLE] else "across view 1"


def is_marked(name, reply, measured, listed, tree, right, wrong):
    """The right part, and everything that says which size was left out."""
    volume, box = STEP_PLATE[:2]
    got, its = volume_and_box(name, measured)
    assert near(got, volume) and all(near(a, b) for a, b in zip(its, box)), (name, got, its)
    title, report = tree["components"][0]["name"], reply["loss_report"]
    assert title.startswith("CHECK: "), (name, title)
    line = f"Built, but {wrong} mm was left out, because it contradicts the other sizes. It stands {where(right)}, and they say {right} mm there."
    assert report["summary"].startswith(line), (name, report["summary"])
    rows = [i["title"] for i in report["items"]]
    first = [f"One size contradicts the others and was left out: {wrong} mm", f"It stands {where(right)}, and the others say {right} mm there"]
    assert rows[:2] == first, (name, rows)
    sizes = without_unit(name, listed)
    marked = {round(p["value"], 6) for p in sizes if p["comment"].startswith(MARK) and f"{wrong} mm, {where(right)}, contradicts" in p["comment"]}
    assert marked == set(ROW.values()) - {right}, (name, marked)
    # The wrong number is no size of the part. The plate is as wide as one of the wrong numbers: that one size stays.
    assert sum(near(p["value"], wrong) for p in sizes) == (wrong == WIDE), (name, sizes)


def stops(host, name, path, options, first="No part: "):
    reply, (measured,) = host.open(path, MEASURE, **options)
    rows = [i["title"] for i in reply["loss_report"]["items"]]
    assert not measured["bodies"] and rows[0].startswith(first), (name, options, rows)


def left_out(host, path, right, wrong, name):
    reply, (measured, listed, tree) = host.open(path, MEASURE, LIST, ("component.list", {}))
    is_marked(name, reply, measured, listed, tree, right, wrong)
    stops(host, name, path, STOP, APART)
    print(f"{name}: {wrong} for {right} is left out and named first, and a question with Stop", flush=True)


def one_size_is_off(host, scratch):
    draw = module("tests/made/make.py").draw
    for name, right, wrong in wrong_ones():
        path = scratch / f"off-{right}-{wrong}.pdf"
        path.write_bytes(draw(wrong={name: wrong}).pdf())
        left_out(host, path, right, wrong, f"the step plate, {name}")
    for i, (name, (wrong, lacks)) in enumerate(OPEN.items()):
        path = scratch / f"open-{i}.pdf"
        path.write_bytes(draw(leave_out=lacks, wrong=wrong).pdf())
        for options in ({}, STOP):
            stops(host, name, path, options)
        print(f"the step plate, {name}: no part, whatever is chosen", flush=True)
