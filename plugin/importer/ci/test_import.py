"""Drawings that SolidCraft opens with the importer, as a drop on its window does (#168), without a window:
python3 test_import.py <package folder> <empty folder> [solidcraft-cli]

Each part has to have the volume of school arithmetic (sheets.py, seats.py, tests/drawings/shop.py), the box, one body and no error, and to
stand as its front view does: wide along X, high along Z (#153). The first parameter names the unit (only_end.py). Each row of a report is short enough to be read whole (#188). Each
parameter has to be a size that was drawn, and to change the part; those that are marked "check this" are the ones that the report names. With one
wrong number on the sheet there is no part. What no size has is said in the report. A sheet that does not name its unit gives the
right part or none, and the choice of a unit goes before what the sheet says (tests/unit). Each other drawing of
tests/ has to show its views and sizes, no part, and the reason in tests/samples.json (no_part.py). Original code."""

import collections
import json
import math
import pathlib
import subprocess
import sys
import zipfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(ROOT / "plugin/ci"), str(ROOT / "tests/drawings"), str(ROOT / "tools/roundtrip"), str(HERE)]
import flat  # noqa: E402
import shop  # noqa: E402
from assumed import assumes  # noqa: E402
from clicks import LIST, Host  # noqa: E402
from no_part import is_refused  # noqa: E402
from only_end import goes_through, without_unit  # noqa: E402
from seats import SEATS  # noqa: E402
from sheets import SHEETS, example, module, one_view, overfull, with_a_wrong_number, with_an_unclear_size, with_more, with_nothing_more  # noqa: E402
from test_sheet import has_its_holes  # noqa: E402

MEASURE, HOLES = ("inspect.measure", {}), ("inspect.holes", {})
MARK = "check this: "
INCH = 25.4
SHOP = "drawings/15-shop-sheet.pdf"
# What stands in notes, in the unit of the sheet; the drill of the shop sheet is on no drawing and is the usual one.
DRILL = 0.089
IN_NOTES = {"block": [12], SHOP: [0.25, DRILL]}
SHOP_BOX = [n * INCH for n in (shop.WIDE, shop.DEEP, shop.TOP + shop.ROUND)]
ORIGINAL = "Original drawing (does not change)"  # plugin/src/mark.rs
ROW = 68  # letters that SolidCraft's report shows for sure (src/report.rs)


class Importer(Host):
    """An installed copy of the importer, in a folder of its own."""

    def __init__(self, cli, package, scratch):
        self.cli, self.scratch, self.n = cli, scratch, 0
        self.plugins = scratch / "plugins"
        self.plugins.mkdir(parents=True)
        plugin = scratch / "package" / package.name
        plugin.mkdir(parents=True)
        for name in ("pdf2sc-open.wasm", "plugin.json"):
            (plugin / name).write_bytes((package / name).read_bytes())
        zipped = scratch / "pdf2sc-open.zip"
        subprocess.run([sys.executable, "-m", "zipfile", "-c", str(zipped), str(plugin)], check=True)
        seen = self.exec("plugin.install", {"path": str(zipped), "dry_run": True})
        done = self.exec("plugin.install", {"path": str(zipped), "approval": seen["approval"], "archive": seen["archive"], "approve": {}})
        assert done["installed"] is True, done

    def open(self, path, *steps, **options):
        """(the reply of the import, those of the steps after it)"""
        ask = {"path": str(path)}
        if options:
            ask["options"] = options
        r, error = self.run(("file.import", ask), *steps)
        assert error is None, (path.name, error)
        rows = r[0]["loss_report"]["items"]
        assert all(0 < len(i["title"]) <= ROW and i["severity"] in ("dropped", "info") for i in rows), (path.name, rows)
        return r[0], r[1:]


def volume_and_box(name, measured):
    """Its volume, and how wide, deep and high it stands."""
    assert len(measured["bodies"]) == 1, (name, measured)
    (body,) = measured["bodies"]
    return body["volume_mm3"], [b - a for a, b in zip(body["bbox"]["min"], body["bbox"]["max"])]


def near(a, b):
    return abs(a - b) <= 1e-6 * abs(b)


def edges(host, path, body, *change):
    """Where each edge is, and how long: a hole that moves changes neither the volume nor the box."""
    _, replies = host.open(path, *change, ("model.edges", {"body": body}))
    assert not any(r.get("errors") for r in replies), (path.name, change, replies[0])
    return sorted([*e["mid"], e["length"]] for e in replies[-1]["edges"])


def are_drawn(name, sizes, drawn, unit):
    """Each parameter is one of the sizes that the script drew, and none stands there more often."""
    left = collections.Counter(round(n * unit, 6) for n in drawn + IN_NOTES.get(name, []))
    left.subtract(round(p["value"], 6) for p in sizes)
    assert min(left.values()) >= 0, (name, +left, -left)


def asked(report):
    """The parameters that the report has a question about."""
    return {i["message"].split(".")[0].removeprefix("In Parameters it is ") for i in report["items"] if i["code"] == "check"}


def is_built(host, name, path, volume, box, drawn, unit=1):
    reply, (measured, holes, listed) = host.open(path, MEASURE, HOLES, LIST)
    report = reply["loss_report"]
    assert not reply.get("errors"), (name, reply)
    assert report["summary"].startswith("The part is built, but nobody has checked it yet."), (name, report)
    got, its = volume_and_box(name, measured)
    assert near(got, volume), (name, got, volume)
    assert all(near(a, b) for a, b in zip(its, box)), (name, its, box)
    sizes = without_unit(name, listed, "mm" if unit == 1 else "inches", True)
    are_drawn(name, sizes, drawn, unit)
    (body,) = measured["bodies"]
    if name == SHOP:
        has_its_holes(holes, body, DRILL)
    if name == "plate":
        low = body["bbox"]["min"]
        places = sorted([*(round(h["center"][k] - low[k], 6) for k in (0, 2)), round(h["diameter"], 6)] for h in holes["holes"])
        assert places == sorted([x, y, example.HOLE] for x, y in example.HOLES), places
    before = edges(host, path, body["name"])
    marked = {p["name"] for p in sizes if p["comment"].startswith(MARK)}
    assert marked == asked(report), (name, report, marked)
    for p in sizes:
        change = ("parameters.change", {"name": p["name"], "expression": f"({p['expression']}) * 1.004"})
        after = edges(host, path, body["name"], change)
        moved = len(after) != len(before) or any(abs(a - b) > 1e-4 for x, y in zip(after, before) for a, b in zip(x, y))
        assert moved, f"{name}: {p['name']} changes nothing"
    print(f"{name}: built, {got:.3f} mm3 as by school arithmetic, {len(sizes)} sizes that change it, {len(marked)} to check", flush=True)
    return len(sizes)


def review_first(host, name, path, needed):
    """All sizes, and no part."""
    reply, (measured, listed) = host.open(path, MEASURE, LIST, then="Review first")
    sizes, said = without_unit(name, listed), reply["loss_report"]["summary"]
    assert not measured["bodies"] and len(sizes) >= needed, (name, sizes)
    assert f"with {len(sizes)} sizes in Parameters and no part." in said and " Next: check " in said, (name, said)
    print(f"{name}, review first: {len(sizes)} sizes and no part", flush=True)


def wrong_numbers(host, name, draw, scratch):
    """One number of the sheet is wrong, each in its turn: never a part."""
    count = 0
    for right, wrong, data in with_a_wrong_number(draw):
        path = scratch / f"{name}-{count}-{wrong}-for-{right}.pdf"
        path.write_bytes(data)
        reply, (measured,) = host.open(path, MEASURE)
        assert not measured["bodies"] and reply["loss_report"]["items"][0]["title"].startswith("No part: "), (path.name, reply)
        count += 1
    assert count > 4, (name, count)
    print(f"{name}: no part with a wrong number at any of {count} places", flush=True)


def says_what_is_not_used(host, scratch):
    """What stands on the sheet and is in no size: the report says it, with the part and without."""
    ways = (("Create the model", 1, "compare it with the drawing, which is hidden: press its eye under Canvases."), ("Review first", 0, "check each size against the sheet."))
    path = scratch / "nothing-more.pdf"
    path.write_bytes(with_nothing_more())
    for then, bodies, next_step in ways:
        reply, (measured,) = host.open(path, MEASURE, then=then)
        report = reply["loss_report"]
        assert len(measured["bodies"]) == bodies and not report["items"], (then, report)
        assert report["summary"].endswith(f"Next: {next_step}"), (then, report)
    for i, (code, words, in_review, data) in enumerate(with_more()):
        path = scratch / f"more-{i}.pdf"
        path.write_bytes(data)
        for then, bodies, _ in ways if in_review else ways[:1]:
            reply, (measured,) = host.open(path, MEASURE, then=then)
            report = reply["loss_report"]
            assert len(measured["bodies"]) == bodies, (path.name, then, report)
            assert any(i["code"] == code and words in i["title"] for i in report["items"]), (path.name, then, report)
            assert "Next: check the points below " in report["summary"], (path.name, then, report)
        print(f"the plate with more on it, {code}: said", flush=True)


def asks_on_a_full_sheet(host, scratch):
    """More notes than the report has rows: each doubtful size is asked about all the same, and the first line has their number."""
    count, data = overfull()
    path = scratch / "overfull.pdf"
    path.write_bytes(data)
    for then, bodies in (("Create the model", 1), ("Review first", 0)):
        reply, (measured, listed) = host.open(path, MEASURE, LIST, then=then)
        report, sizes = reply["loss_report"], without_unit(path.name, listed)
        marked = {p["name"] for p in sizes if p["comment"].startswith(MARK)}
        assert len(measured["bodies"]) == bodies and len(marked) == 2, (then, report["summary"], marked)
        assert marked == asked(report), (then, marked, asked(report))
        assert f" 2 of its {len(sizes)} sizes are doubtful: " in report["summary"], (then, report["summary"])
        named = sum("PAINT " in i["title"] for i in report["items"])
        assert any(i["title"].startswith(f"{count - named} more points") for i in report["items"]), (then, named)
    print(f"the plate with {count} notes: both doubtful sizes are asked about", flush=True)


def names_what_it_cannot_read(host, scratch):
    """No part for want of a size that stands on the sheet: it is named, and not called missing."""
    for i, (words, data) in enumerate(with_an_unclear_size()):
        path = scratch / f"unclear-{i}.pdf"
        path.write_bytes(data)
        reply, (measured,) = host.open(path, MEASURE)
        rows = [i["title"] for i in reply["loss_report"]["items"]]
        assert not measured["bodies"] and rows[0] == "No part: one size was not found on the drawing.", (words, rows)
        assert f'The size "{words}": it cannot be read for sure' in rows, (words, rows)
        print(f'the plate with "{words}": no part, and the size is named', flush=True)


def in_each_style(host, scratch):
    """The shop sheet as other programs would write it: the right part, or none."""
    (scratch / "styles").mkdir()
    subprocess.run([sys.executable, "-I", str(ROOT / "tests/drawings/make.py"), str(scratch / "styles"), "--styles"], check=True, stdout=subprocess.DEVNULL)
    sheets = sorted((scratch / "styles").rglob(pathlib.Path(SHOP).name))
    built = 0
    for path in sheets:
        style = path.parent.name
        _, (measured,) = host.open(path, MEASURE)
        if measured["bodies"]:
            got, box = volume_and_box(style, measured)
            assert near(got, shop.volume(DRILL) * INCH**3) and all(near(a, b) for a, b in zip(box, SHOP_BOX)), (style, got, box)
            built += 1
    assert built >= 17, (built, len(sheets))
    print(f"the shop sheet in {len(sheets)} styles: built {built} times, each time with its volume and box", flush=True)


def pictures(design):
    """Those of a saved design, each with the sum of its bytes (SolidCraft's docs/design-container.md, v0.75.0)."""
    with zipfile.ZipFile(design) as parts:
        found = json.loads(parts.read("document.json"))["canvases"]
        assert all(c["image_blob"] in parts.namelist() for c in found), design.name
    return found


def typed_answers(host, scratch):
    """A plate that is drawn from one side: what the person types into the form makes the part (#148, #188), and it follows."""
    path = ROOT / "tests/drawings/01-plate.pdf"
    face = 130 * 80 - math.pi / 4 * (32**2 + 4 * 9**2)
    for thick in (10, 9.525):
        typed = {"thickness": thick, "middle": True}
        reply, (measured, listed) = host.open(path, MEASURE, LIST, **typed)
        report = reply["loss_report"]
        got, box = volume_and_box("typed", measured)
        assert near(got, thick * face), (got, thick * face)
        assert all(near(a, b) for a, b in zip(sorted(box), sorted((130, 80, thick)))), box
        assert report["summary"].startswith("The part is built, but nobody has checked it yet."), report
        assert any("does it go through?" in i["title"] for i in report["items"]), report
        assert any(i["title"] == f"Thickness {thick} mm: you typed it, no size says it" for i in report["items"]), report
        (size,) = [p for p in listed["parameters"] if p["name"] == "thickness"]
        assert near(size["value"], thick), size
        # The part follows a size that is changed. The original with its mark is the same picture as before, and still hidden.
        saved = [scratch / f"plate-{thick}-{when}.sc" for when in ("before", "after")]
        before, after = (("file.save", {"path": str(p)}) for p in saved)
        change = ("parameters.change", {"name": "thickness", "expression": "12 mm"})
        _, (*_, changed) = host.open(path, before, change, after, MEASURE, **typed)
        assert near(volume_and_box("changed", changed)[0], 12 * face), changed
        first, second = map(pictures, saved)
        assert first == second and [(c["name"], c["visible"]) for c in second] == [(ORIGINAL, False)], [c["name"] for c in second]
    for options in ({}, {"middle": True}):
        reply, (measured,) = host.open(path, MEASURE, **options)
        assert not measured["bodies"] and "type its thickness." in reply["loss_report"]["summary"], (options, reply)
    print(f"the plate from one side: {10 * face:.3f} mm3 with 10 typed, and asked about when it is not", flush=True)


def depth_and_thickness(host, scratch):
    """A plate from one side whose hole has a depth: with one that is too large for the typed thickness there is no part."""
    for deep in (9, 10, 12):
        path = scratch / f"deep-{deep}.json"
        path.write_text(json.dumps(one_view(deep)), encoding="utf-8")
        reply, (measured,) = host.open(path, MEASURE, thickness=10)
        rows = [i["title"] for i in reply["loss_report"]["items"]]
        if deep > 10:
            assert not measured["bodies"] and rows[0] == "No part: one hole is deeper than the part is thick.", rows
            assert any("12 mm deep" in r and "10 mm thick" in r for r in rows), rows
            continue
        got, right = volume_and_box(path.name, measured)[0], 100 * 60 * 10 - math.pi / 4 * 10**2 * deep
        assert near(got, right), (deep, got, right)
        assert any("does it go through?" in r for r in rows) == (deep == 10), (deep, rows)
    print("the plate from one side with 10 typed: a hole 9 deep has a floor, 10 deep is asked about, 12 deep gives no part", flush=True)


def saved_sizes(host):
    """The old way: a file that the web page saved. Its volume as in src/tests.rs."""
    right = 64 * 48 * 14 - math.pi / 4 * (5.5**2 * 14 + 22**2 * 9)
    reply, (measured,) = host.open(ROOT / "format/examples/plate-with-lines.pdf2sc.json", MEASURE)
    got, box = volume_and_box("saved", measured)
    assert near(got, right) and all(near(a, b) for a, b in zip(box, (64, 14, 48))), (got, right, box)
    assert reply["loss_report"]["summary"].startswith("The part is built from the saved sizes."), reply
    print(f"the sizes that the web page saved: built, {got:.3f} mm3 as by school arithmetic", flush=True)


def saved_flat_plate(host, scratch):
    """A flat plate whose saved file has no thickness: it is asked, and the typed one makes the part."""
    path = scratch / "flat-without-thickness.json"
    path.write_text(json.dumps(flat.without("10")), encoding="utf-8")
    right, box = flat.by_hand(thickness=7)
    reply, (measured,) = host.open(path, MEASURE, thickness=7)
    got, its = volume_and_box(path.name, measured)
    assert near(got, right) and all(near(a, b) for a, b in zip(sorted(its), sorted(box))), (got, right, its, box)
    assert any(i["title"] == "Thickness 7 mm: you typed it, no size says it" for i in reply["loss_report"]["items"]), reply
    reply, (measured,) = host.open(path, MEASURE)
    assert not measured["bodies"] and "type its thickness" in reply["loss_report"]["summary"], reply
    print(f"a saved flat plate without its thickness: {got:.3f} mm3 with 7 typed, and asked about when it is not", flush=True)


def unit_sheet(host, name, right):
    """A sheet of tests/unit that gives a part: in the right unit, and each number says so when the drawing does not name it."""
    reply, (measured, listed) = host.open(ROOT / "tests" / name, MEASURE, LIST)
    assert reply["loss_report"]["summary"].startswith("The part is built, but nobody has checked it yet."), (name, reply)
    is_plate(name, measured, right, 1)
    likely = "/forms-" not in name
    sizes = without_unit(name, listed, sure=not likely)
    left = collections.Counter(round(n, 6) for n in right["sizes_mm"])
    left.subtract(round(p["value"], 6) for p in sizes)
    assert min(left.values()) >= 0, (name, +left, -left)
    for p in sizes:
        assert ("does not name its unit" in p["comment"] and p["comment"].startswith(MARK)) == likely, (name, p)
    rows = [i["title"] for i in reply["loss_report"]["items"] if i["code"] == "unit"]
    assert len(rows) == likely and all(r.startswith("Check the unit: ") for r in rows), (name, rows)
    print(f"{name}: built with its volume and box, the unit {'likely' if likely else 'named'}", flush=True)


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
    for name, unit in ((SHOP, "Millimeters"), ("unit/inch-one-size-in-mm.pdf", "Inches")):
        reply, (measured,) = host.open(ROOT / "tests" / name, MEASURE, unit=unit)
        said = reply["loss_report"]["summary"]
        assert not measured["bodies"] and said.startswith("There is no part yet") and " You chose " in said, (name, unit, reply)
        print(f"{name}, {unit}: {said}", flush=True)


def values(sizes):
    return [s["value"] for s in sizes if s.get("value")]


def main(package, scratch, cli="solidcraft-cli"):
    scratch = pathlib.Path(scratch).resolve()
    host = Importer(cli, pathlib.Path(package).resolve(), scratch / "host")
    for name, draw in (SHEETS | SEATS).items():
        sheet, volume, box = draw()
        path = scratch / f"{name}.pdf"
        path.write_bytes(sheet.pdf())
        review_first(host, name, path, is_built(host, name, path, volume, box, values(sheet.sizes)))
        wrong_numbers(host, name, draw, scratch)
    samples = json.loads((HERE.parent / "tests/samples.json").read_text(encoding="utf-8"))
    there = {p.relative_to(ROOT / "tests").as_posix() for p in (ROOT / "tests").rglob("*.pdf")}
    assert there == set(samples), there ^ set(samples)
    subprocess.run([sys.executable, "-I", str(ROOT / "tests/unit/make.py"), str(scratch / "unit")], check=True)
    for path in (scratch / "unit").iterdir():
        assert path.read_bytes() == (ROOT / "tests/unit" / path.name).read_bytes(), f"{path.name} is not what make.py draws"
    plates = json.loads((ROOT / "tests/unit/truth.json").read_text(encoding="utf-8"))
    for name, why in samples.items():
        if why is None and name.startswith("unit/"):
            unit_sheet(host, name, plates[pathlib.Path(name).stem])
        elif why is None:
            assert name == SHOP, f"{name}: its volume is not known here"
            path = ROOT / "tests" / name
            truth = json.loads((path.parent / "truth.json").read_text(encoding="utf-8"))[path.stem]
            review_first(host, name, path, is_built(host, name, path, shop.volume(DRILL) * INCH**3, SHOP_BOX, values(truth["sizes"]), INCH))
        else:
            is_refused(host, name, ROOT / "tests" / name, why, MEASURE, LIST)
    typed_answers(host, scratch)
    goes_through(host, scratch, MEASURE, LIST)
    assumes(host, scratch, MEASURE)
    depth_and_thickness(host, scratch)
    saved_sizes(host)
    saved_flat_plate(host, scratch)
    the_unit_is_chosen(host, plates)
    likely = module("tests/unit/make.py").SHEETS["mm-by-lines"][1]
    wrong_numbers(host, "mm-by-lines", lambda: (likely(),), scratch)
    says_what_is_not_used(host, scratch)
    asks_on_a_full_sheet(host, scratch)
    names_what_it_cannot_read(host, scratch)
    in_each_style(host, scratch)


if __name__ == "__main__":
    main(*sys.argv[1:])
