"""One ordinary shop sheet all the way: page, file, plugin, built part (#62): python3 test_sheet.py <package folder> <built page>
<pdf.min.mjs> <scratch folder>

The sheet is tests/drawings/15-shop-sheet.pdf, drawn by shop.py there, which also says the volume by school arithmetic. The
built part has to have that volume, the box and each hole at its place. What was assumed stands in the panel before and in
the result after; a changed drill changes the part; a real gap builds nothing. Original code."""

import copy
import json
import math
import pathlib
import re
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(ROOT / "plugin/ci"), str(ROOT / "tests/drawings")]
import make, pen, shop  # noqa: E401, E402
from clicks import LIST, MAKE, Host, by_name, opened, row, tick  # noqa: E402

BUILD, MEASURE, HOLES = ("build", {}), ("inspect.measure", {}), ("inspect.holes", {})
INCH = 25.4
DRILL = "thread_4_40_drill"
LISTED = 0.089  # what the note leaves open: #43 for #4-40, from the charts that thread_table.rs names


def the_one(reply, said):
    assert len(reply["bodies"]) == 1, said
    return reply["bodies"][0]


def is_the_part(body, drill, wide=shop.WIDE):
    box = [(b - a) / INCH for a, b in zip(body["bbox"]["min"], body["bbox"]["max"])]
    # It stands as the front view shows it: up is Z (#153).
    assert max(abs(a - b) for a, b in zip(box, (wide, shop.DEEP, shop.TOP + shop.ROUND))) < 1e-6, box
    volume, right = body["volume_mm3"] / INCH**3, shop.volume(drill)
    assert abs(volume - right) < 1e-6 * right, (volume, right)


def has_its_holes(reply, body, drill):
    """Each hole by its diameter and the place of its axis on the base, from the left end and from the front."""
    low = body["bbox"]["min"]
    found = []
    for h in reply["holes"]:
        assert abs(abs(h["axis"][2]) - 1) < 1e-9, h
        # The view from above has the front of the part at its lower edge, and the front is at the smaller y.
        found.append((round(h["diameter"] / INCH, 5), *(round((h["center"][k] - low[k]) / INCH, 5) for k in (0, 1))))
    middle = shop.WIDE / 2, shop.DEEP / 2
    right = [(drill, x, y) for x, y in shop.THREADS] + [(shop.BORE, *middle)]
    for one in right:
        assert found.count(one) == 1, (one, reply["holes"])
    # The wide end of the counterbore is a hole of its own or a field of the other one, as SolidCraft counts it.
    more = [f for f in found if f not in right]
    assert more in ([], [(shop.WIDER, *middle)]), (more, reply["holes"])
    return len(found)


def whole(host, file):
    r, error = host.run(opened(file), BUILD, MEASURE, HOLES, LIST, ("parameters.change", {"name": DRILL, "expression": ".0935 in"}), MEASURE, HOLES)
    assert error is None, error
    before, after = r[0]["part"]["text"], r[1]["status"]
    body = the_one(r[2], after)
    is_the_part(body, LISTED)
    n = has_its_holes(r[3], body, LISTED)
    for said in (before, after):
        for words in ("Assumed: ", "the drill of the thread #4-40", ".0890 in is the usual one", "TYP stands beside it"):
            assert words in said, (words, said)
    for words in ("for reference only", "lines of the sheet"):
        assert words in before, before
    drill = by_name(r[4])[DRILL]
    assert drill["expression"] == ".0890 in" and "the usual drill for #4-40, assumed" in drill["comment"], drill
    assert not r[5].get("errors"), r[5]
    body = the_one(r[6], after)
    is_the_part(body, 0.0935)
    has_its_holes(r[7], body, 0.0935)
    return n


def own_drill(host, file):
    """A drill that the person put into the design before the part is built stays, and the part gets it."""
    r, error = host.run(opened(file), MAKE, ("parameters.change", {"name": DRILL, "expression": ".0935 in"}), opened(file), BUILD, MEASURE, LIST)
    assert error is None, error
    note = next(d["id"] for d in file["dimensions"] if d["about"] == "thread")
    assert "You have another drill" in row(r[3], note)["remark"], row(r[3], note)
    is_the_part(the_one(r[5], r[4]["status"]), 0.0935)
    assert by_name(r[6])[DRILL]["expression"] == ".0935 in"


def without_a_place(host, file):
    """A round that nobody marked goes to the only one that it fits, and that is said."""
    file = copy.deepcopy(file)
    next(d for d in file["dimensions"] if d["value"] == shop.BORE)["points"] = []
    r, error = host.run(opened(file), BUILD, MEASURE)
    assert error is None, error
    assert "has no place on the drawing and belongs to the only round that it fits" in r[0]["part"]["text"], r[0]["part"]
    is_the_part(the_one(r[2], r[1]["status"]), LISTED)


def gaps(host, file):
    """What nobody can know is one question, and nothing is built."""
    def said(words, change):
        other = copy.deepcopy(file)
        change(other)
        r, error = host.run(opened(other), BUILD, MEASURE, LIST)
        assert error is None, (words, error)
        text = r[0]["part"]["text"]
        assert text.startswith("The part cannot be built: ") and words in text, (words, text)
        assert not r[2]["bodies"] and r[3]["count"] == 0, words

    def thread(text):
        return lambda f: next(d for d in f["dimensions"] if d["about"] == "thread").update(text=text)

    said("does not name its projection", lambda f: f["drawing"].update(projection=None))
    said("not in the table of tap drills", thread("4X #3-48 UNC-2B THRU"))
    said("not between the core and the outside of its thread", thread("4X #4-40 UNC-2B THRU, .0089 DRILL"))
    said("a thread with a depth that is not clear", thread("4X #4-40 UNC-2B THRU .25 DEEP"))
    said("a place without a size", lambda f: f.update(dimensions=[d for d in f["dimensions"] if d["text"] != ".62"]))


def another_hole(host, file):
    """The note of a larger thread at these holes is a question, also on a sheet without a scale: the longest size gives it. When
    the scale in the file is wrong and the person ticks the sizes that do not fit it, the look at the built part finds it."""
    file = copy.deepcopy(file)
    scale, file["drawing"]["scale"] = file["drawing"]["scale"], None
    note = next(d for d in file["dimensions"] if d["about"] == "thread")
    r, error = host.run(opened(file), BUILD, MEASURE)
    assert error is None, error
    is_the_part(the_one(r[2], r[1]["status"]), LISTED)
    note.update(text="4X 1/4-20 UNC-2B THRU")
    r, error = host.run(opened(file), BUILD, MEASURE)
    assert error is None, error
    assert "a thread that fits no group of equal holes" in r[0]["part"]["text"] and not r[2]["bodies"], r[0]["part"]
    file["drawing"]["scale"] = {**scale, "distance": scale["distance"] * 0.201 / LISTED}
    r, error = host.run(opened(file))
    assert error is None, error
    ticks = [tick(line["id"]) for line in r[0]["rows"] if line["take"] == "no"]
    r, error = host.run(opened(file), *ticks, BUILD)
    assert error is not None, r[-1]["status"]
    assert "Nothing was built" in error and "is drawn smaller than that thread has it" in error, error


def shown_through(host, file):
    """The note does not say THRU, and another view shows the walls of these holes from face to face (#128)."""
    file = copy.deepcopy(file)
    next(d for d in file["dimensions"] if d["about"] == "thread").update(text="4X #4-40 UNC-2B")
    r, error = host.run(opened(file), BUILD, MEASURE)
    assert error is None, error
    assert "goes through: the drawing does not say it" in r[0]["part"]["text"], r[0]["part"]
    is_the_part(the_one(r[2], r[1]["status"]), LISTED)


def typed_count(host, file):
    """A person types 4X into the text of the note, and the page keeps its count of one."""
    file = copy.deepcopy(file)
    next(d for d in file["dimensions"] if d["about"] == "thread").update(count=1)
    r, error = host.run(opened(file), BUILD, MEASURE)
    assert error is None, error
    assert "counts for 4 holes, because the text of its note says so" in r[0]["part"]["text"], r[0]["part"]
    is_the_part(the_one(r[2], r[1]["status"]), LISTED)


def strokes(n, grid):
    """The sheet as some programs write it: the slope, the round and the inner side of each rib are one path of straight strokes,
    `n` for the round, and all places lie on a grid (#89)."""
    ends = {(wall + way * shop.INNER, shop.TOP): None for wall, way in ((0, 1), (shop.WIDE, -1))}
    ends |= {(wall + way * shop.FOOT, shop.HIGH): (wall, way) for wall, way in ((0, 1), (shop.WIDE, -1))}

    class Sheet(pen.Sheet):
        def front(self, width):
            return (self.y0, width) == (150, 1.0) and self.x0 == 190

        def arc(self, x, y, r, start=0, end=360, width=1.0, dash="", force=None):
            if not (self.front(width) and r == shop.ROUND * 72):
                super().arc(x, y, r, start, end, width, dash, force)

        def edge(self, points, close=False, width=1.0, dash=""):
            if not self.front(width) or points[0] not in ends:
                return super().edge(points, close, width, dash)
            if ends[points[0]]:
                wall, way = ends[points[0]]
                turn = [math.radians(shop.slope()[2] * (1 - i / n)) for i in range(n + 1)]
                on = [(wall + way * (shop.INNER - shop.ROUND + shop.ROUND * math.cos(t)), shop.TOP + shop.ROUND * math.sin(t)) for t in turn]
                path = [self.at(*p) for p in (points[0], *on, (wall + way * shop.INNER, shop.HIGH))]
                self.out.append("1.0 w [] 0 d " + " ".join(f"{x:.3f} {y:.3f} {'l' if i else 'm'}" for i, (x, y) in enumerate(path)) + " S")

        def pdf(self):
            on = lambda m: f"{round(float(m[0]) / grid) * grid:.3f}"
            self.out = [o if o.startswith("BT") else re.sub(r"-?\d+\.\d{3}(?!\d)", on, o) for o in self.out]
            return super().pdf()
    return shop.draw(Sheet, make.title, (make.O, make.DEG, make.DOWN, make.CBORE)).pdf()


def in_strokes(host, page, pdfjs, scratch):
    """Nobody marks anything: the page finds the rounds, and the part has the same volume."""
    folder = scratch / "strokes"
    folder.mkdir()
    for n, grid in ((24, 0.12), (24, 0.24), (90, 0.12), (90, 0.24)):
        drawing = folder / f"{n}-{grid}.pdf"
        drawing.write_bytes(strokes(n, grid))
        subprocess.run(["node", str(HERE / "pagefile.mjs"), page, pdfjs, str(folder), str(drawing)], check=True, stdout=subprocess.DEVNULL)
        file = json.loads((folder / f"{n}-{grid}.pdf2sc.json").read_text(encoding="utf-8"))
        r, error = host.run(opened(file), BUILD, MEASURE)
        assert error is None and r[2]["bodies"], (n, grid, error, r[0]["part"])
        is_the_part(the_one(r[2], r[1]["status"]), LISTED)


def main(package, page, pdfjs, scratch):
    scratch = pathlib.Path(scratch).resolve()
    drawing = ROOT / "tests/drawings/15-shop-sheet.pdf"
    subprocess.run(["node", str(HERE / "pagefile.mjs"), page, pdfjs, str(scratch / "files"), str(drawing)], check=True, stdout=subprocess.DEVNULL)
    file = json.loads((scratch / "files/15-shop-sheet.pdf2sc.json").read_text(encoding="utf-8"))
    kept = json.loads((ROOT / "format/examples/shop-sheet.pdf2sc.json").read_text(encoding="utf-8"))
    assert file == kept, "format/examples/shop-sheet.pdf2sc.json has not what the page writes for the sheet: take it from pagefile.mjs, with one size in a line"
    (scratch / "host").mkdir()
    host = Host("solidcraft-cli", pathlib.Path(package).resolve(), scratch / "host")
    n = whole(host, file)
    print(f"the shop sheet: built, {shop.WIDE} x {shop.TOP + shop.ROUND} x {shop.DEEP} in, {shop.volume(LISTED):.6f} cubic inches, {n} holes at their places")
    for test in (own_drill, without_a_place, another_hole, shown_through, typed_count, gaps):
        test(host, file)
        print(f"{test.__name__}: ok", flush=True)
    in_strokes(host, page, pdfjs, scratch)
    print("in_strokes: ok", flush=True)


if __name__ == "__main__":
    assert math.isclose(shop.volume(0), shop.volume(LISTED) + 4 * math.pi / 4 * LISTED**2 * shop.HIGH)
    main(*sys.argv[1:])
