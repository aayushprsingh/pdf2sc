"""The button "Build the part", on designs that are not empty: python3 -I builds.py <package folder> <scratch folder>

What is there already stays as it is, one Undo takes the part back, a changed parameter changes it, and a size that is
open, missing or wrong ends with its name and without a part. Whether the part is the right one is measured with the
round trip (tools/roundtrip/by_plugin.py). Original code."""
import copy
import json
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from clicks import LIST, MAKE, Host, by_name, example, opened, row, tick  # noqa: E402

BUILD = ("build", {"panel": "pdf2sc", "event": "press", "path": "build", "row": None, "value": None})
MEASURE = ("inspect.measure", {})
UNDO = ("edit.undo", {})
# The part of the example: 64 x 48 x 14 with a hole of 5.5 through it and one of 22 that is 9 deep.
PI = 3.141592653589793
WHOLE = 64 * 48 * 14 - PI * (2.75**2 * 14 + 11**2 * 9)


def part(**drawing):
    file = example("plate-with-lines")
    file["drawing"].update(file_name="own-plate.pdf")
    file["drawing"].update(drawing)
    return file


def bodies(reply):
    return {b["name"]: b for b in reply["bodies"]}


def box(body):
    """From left to right, up, and from front to back, as the front view shows it: up is Z (#153)."""
    wide, deep, high = (round(b - a, 6) for a, b in zip(body["bbox"]["min"], body["bbox"]["max"]))
    return [wide, high, deep]


def beside_others(host):
    """A body of the same name at the same place, a parameter and a sketch of the person stay as they are."""
    name = "Part from own-plate.pdf"
    before = [("parameters.add", {"name": "mine", "expression": "50 mm"}),
              ("solid.box", {"corner": [-40, -40, -40], "length": "mine", "width": 80, "height": 80, "operation": "new", "body_name": name}), MEASURE]
    r, error = host.run(*before, opened(part()), BUILD, MEASURE, LIST, BUILD, MEASURE, UNDO, MEASURE, LIST)
    assert error is None, error
    old, new = bodies(r[2])[name], bodies(r[5])
    assert "Will be built: a plate of total_width (64 mm)" in r[3]["part"]["text"], r[3]["part"]
    assert set(new) == {name, f"{name} 2"}, set(new)
    assert (new[name]["bbox"], new[name]["volume_mm3"]) == (old["bbox"], old["volume_mm3"]), "another body was changed"
    built = new[f"{name} 2"]
    assert box(built) == [64, 48, 14] and abs(built["volume_mm3"] - WHOLE) < 1e-4 * WHOLE, built
    said = r[4]["status"]
    assert "Built from the drawing own-plate.pdf" in said and "one body of 64 x 48 x 14 mm" in said, said
    assert "Compared only by the lines of the drawing: hole_2_depth" in said, said
    sizes = by_name(r[6])
    assert sizes["hole_2_depth"]["expression"] == "9 mm" and "a depth" in sizes["hole_2_depth"]["comment"], sizes
    assert "is built already" in r[7]["status"] and set(bodies(r[8])) == set(new), "it is not built twice"
    assert set(bodies(r[10])) == {name} and list(by_name(r[11])) == ["mine"], "one Undo takes all of it back"


def follows(host):
    """Each size of the part changes it, and only as far as it should."""
    def grown(name, by):
        r, error = host.run(opened(part()), BUILD, ("parameters.change", {"name": name, "expression": by}), MEASURE)
        assert error is None and not r[2].get("errors"), (name, error)
        (one,) = r[3]["bodies"]
        return box(one), one["volume_mm3"]

    assert grown("total_width", "70 mm")[0] == [70, 48, 14]
    size, volume = grown("total_depth", "20 mm")
    assert size == [64, 48, 20] and abs(volume - (64 * 48 * 20 - PI * (2.75**2 * 20 + 11**2 * 9))) < 1, volume
    size, volume = grown("hole_2_depth", "5 mm")
    assert size == [64, 48, 14] and abs(volume - (WHOLE + PI * 11**2 * 4)) < 1, volume
    size, volume = grown("hole_1_diameter", "8 mm")
    assert abs(volume - (WHOLE - PI * (4**2 - 2.75**2) * 14)) < 1, volume


def in_inches(host):
    file = part(unit="inch")
    for d in file["dimensions"]:
        d["unit"] = d["unit"] and "inch"
    r, error = host.run(opened(file), BUILD, MEASURE, LIST)
    assert error is None, error
    (one,) = r[2]["bodies"]
    assert [round(v / 25.4, 6) for v in box(one)] == [64, 48, 14], box(one)
    assert by_name(r[3])["total_width"]["expression"] == "64 in"


def with_parameters_made_before(host):
    r, error = host.run(opened(part()), MAKE, LIST, BUILD, MEASURE, UNDO, MEASURE, LIST)
    assert error is None, error
    assert len(r[4]["bodies"]) == 1 and "made or changed" not in r[3]["status"], r[3]["status"]
    assert not r[6]["bodies"] and r[7]["count"] == r[2]["count"], "the Undo takes back the part, not the sizes"


def in_a_component(host):
    """The part is built in the component that is active, whatever lies at the same place in others."""
    box_of = ("solid.box", {"corner": [-9, -9, -9], "length": 90, "width": 90, "height": 90, "operation": "new", "body_name": "Other"})
    new = ("component.create", {"name": "Mine", "activate": True})
    for steps in ([box_of, new], [new, box_of, ("component.activate.parent", {})]):
        r, error = host.run(*steps, opened(part()), BUILD, MEASURE)
        assert error is None, error
        assert "Built from" in r[-2]["status"] and set(bodies(r[-1])) == {"Other", "Part from own-plate.pdf"}, r[-2]["status"]
        assert round(bodies(r[-1])["Other"]["volume_mm3"]) == 90**3


def open_sizes(host):
    """Not ticked, or another value in the design: nothing is built, and the size has its name."""
    r, error = host.run(opened(part()), tick("d9"), BUILD, MEASURE, LIST)
    assert error is None, error
    assert "total_width" in r[2]["status"] and "not ticked" in r[2]["status"], r[2]["status"]
    assert not r[3]["bodies"] and r[4]["count"] == 0
    r, error = host.run(opened(part()), MAKE, ("parameters.change", {"name": "total_width", "expression": "70 mm"}), opened(part()), BUILD, MEASURE)
    assert error is None, error
    assert row(r[3], "d9")["take"] == "no" and "total_width" in r[4]["status"] and not r[5]["bodies"], r[4]["status"]


def refused(host):
    """What does not fit, is missing or can be understood in two ways, is a question that names the size."""
    def said(words, change):
        file = part()
        change(file, {d["id"]: d for d in file["dimensions"]})
        r, error = host.run(opened(file), BUILD, MEASURE, LIST)
        assert error is None, (words, error)
        assert r[0]["part"]["can_be_built"] is False and not r[2]["bodies"] and r[3]["count"] == 0, words
        for text in (r[0]["part"]["text"], r[1]["status"]):
            assert text.startswith("The part cannot be built: ") and words in text, (words, text)

    def without(*names):
        def change(file, _):
            file["dimensions"] = [d for d in file["dimensions"] if d["id"] not in names]
        return change

    def no_walls(file, by_id):
        """No THRU, and the hidden walls end inside of the plate: whole ones would show that the hole goes through (#128)."""
        by_id["d4"].update(words=None)
        for line in next(g for g in file["drawing"]["lines"] if g["dash"] == "dash")["lines"]:
            if line[0] > 700:
                line[3] = 130

    said("does not name its projection", lambda f, _: f["drawing"].update(projection=None))
    said("no lines of the drawing", lambda f, _: f["drawing"].update(lines=None))
    said("nobody has confirmed (length_1 (14 mm))", lambda _, d: d["d1"].update(confirmed=False))
    said("without a place on the drawing (length_1 (14 mm))", lambda _, d: d["d1"].update(points=[]))
    said("nor has a depth (diameter_1 (Ø22 mm); a line in the view from above ends inside the part there)", without("d10"))
    said("nor has a depth (diameter_2 (Ø5.5 mm); ", no_walls)
    said("a place without a size", without("d8"))
    said("belongs to no hole", lambda _, d: d["d10"].update(belongs_to=None))
    said("a hole that is deeper than the views show the part", lambda _, d: d["d10"].update(text="x 9 IN DEEP"))
    said("\"M6\" beside diameter_2 (Ø5.5 mm)", lambda _, d: d["d4"].update(words="THRU, M6"))


def passed_over(host):
    """Lines in another width, in line with marks far below them: they are named before the part is built and after it."""
    file = part()
    file["dimensions"][3].update(words="thru")
    file["drawing"]["lines"].append({"width": 0.9, "dash": "none", "lines": [[555.307, 420, 555.307, 470], [719.717, 420, 719.717, 470]], "arcs": []})
    r, error = host.run(opened(file), BUILD, MEASURE)
    assert error is None, error
    for text in (r[0]["part"]["text"], r[1]["status"]):
        assert "2 lines inside of the front view, in another width" in text, text
    assert len(r[2]["bodies"]) == 1 and "looks like the drawing." not in r[1]["status"], r[1]["status"]


def not_like_the_drawing(host):
    """A line of the drawing that the sizes do not explain."""
    file = part()
    file["dimensions"][7].update(text="53", value=53)
    _, error = host.run(opened(file), BUILD)
    assert "Nothing was built" in error and "the size hole_1_from_left does not fit the place" in error, error
    file = part()
    for group in file["drawing"]["lines"]:
        if group["dash"] != "none" and group["lines"]:
            group["lines"] = group["lines"][:-1]
    r, error = host.run(opened(file), BUILD)
    if error is None:
        assert r[0]["part"]["can_be_built"] is False, r[1]["status"]
    else:
        assert "Nothing was built" in error and "does not look like the drawing" in error, error


def tapped(note, wide, scaled=True, count=1):
    """The example with a thread at its small hole, which is drawn so wide in mm, with middle lines that go on as far past it."""
    file = part(**({} if scaled else {"scale": None}))
    d = file["dimensions"][3]
    d.update(kind="note", about="thread", text=note, count=count, value=None, unit=None, words=None, points=d["points"][:1])
    x, y, point = 719.717, 416.693, 362.84 / 64
    more = (wide - 5.5) / 2 * point
    for group in file["drawing"]["lines"]:
        for arc in group["arcs"]:
            if arc[:2] == [x, y]:
                arc[2] += more
        if group["dash"] == "dash":
            for line in group["lines"]:
                if line[0] == line[2] and abs(line[0] - x) < 20:
                    line[0] = line[2] = line[0] + (more if line[0] > x else -more)
        if group["dash"] == "chain":
            for line in group["lines"]:
                for k, middle in ((0, x), (1, y)):
                    if abs(line[0] - x) < 25 and abs(line[1] - y) < 25:
                        for i in (k, k + 2):
                            if abs(line[i] - middle) > 20:
                                line[i] += more if line[i] > middle else -more
    return file


def threads(host):
    """A thread is drawn at its drill, its core or its outside, and the part has the drill. At a hole of another size it is no
    thread of that hole, with a scale and without one."""
    def volume(drill):
        return WHOLE + PI * (2.75**2 - (drill / 2)**2) * 14

    for wide in (5, 5.5, 6):
        for scaled in (True, False):
            r, error = host.run(opened(tapped("M6 THRU", wide, scaled)), BUILD, MEASURE)
            assert error is None, (wide, scaled, error)
            (one,) = r[2]["bodies"]
            assert abs(one["volume_mm3"] - volume(5)) < 1e-4 * WHOLE, (wide, one)
            assert "for about 75 % of the thread" in r[0]["part"]["text"] and "Assumed: " in r[1]["status"], r[1]["status"]
    for note in ("M14 THRU", "M2 THRU"):
        for scaled in (True, False):
            r, error = host.run(opened(tapped(note, 5.5, scaled)), BUILD, MEASURE)
            assert error is None and "fits no group of equal holes" in r[0]["part"]["text"] and not r[2]["bodies"], (note, scaled, error, r)
    # The number of holes in the text counts, and another one beside it is a question.
    for note, count, words in (("4X M6 THRU", 1, "4 times"), ("4X M6 THRU", 2, "4 in its text, 2 beside it"), ("M6 THRU, 0.5 DRILL", 1, "between the core and the outside")):
        r, error = host.run(opened(tapped(note, 5.5, count=count)), BUILD, MEASURE)
        text = r[0]["part"]["text"]
        assert error is None and text.startswith("The part cannot be built: ") and words in text and not r[2]["bodies"], (note, error, text)
    # Another drill in the design is the one of the person; when it does not fit the thread, that is said before and after.
    file, change = tapped("M6 THRU", 5.5), ("parameters.change", {"name": "thread_m6x1_drill", "expression": "7 mm"})
    r, error = host.run(opened(file), MAKE, change, opened(file), BUILD, MEASURE)
    assert error is None, error
    for text in (r[3]["part"]["text"], r[4]["status"], row(r[3], "d4")["remark"]):
        assert "not between the core and the outside of the thread" in text, text
    assert abs(r[5]["bodies"][0]["volume_mm3"] - volume(7)) < 1e-4 * WHOLE, r[5]


def smaller(file, by):
    """The same sheet, so much smaller on the paper; the example is 2:1."""
    d = file["drawing"]
    d["page"].update(width=d["page"]["width"] * by, height=d["page"]["height"] * by)
    if d["scale"]:
        d["scale"].update({end: [v * by for v in d["scale"][end]] for end in ("from", "to")})
    for group in d["lines"]:
        group["lines"] = [[v * by for v in line] for line in group["lines"]]
        group["arcs"] = [[v * by for v in arc[:3]] + arc[3:] for arc in group["arcs"]]
    for size in file["dimensions"]:
        size["points"] = [[v * by for v in p] for p in size["points"]]
    return file


def small_sheets(host):
    """How far a drawn hole may be from its size is a share of the hole, not a length on the paper, which is much at 1:5."""
    for by in (0.5, 0.25, 0.1):
        for scaled in (True, False):
            for wide in (5, 5.5, 6):
                r, error = host.run(opened(smaller(tapped("M6 THRU", wide, scaled), by)), BUILD, MEASURE)
                assert error is None, (by, scaled, wide, error)
                volume = WHOLE + PI * (2.75**2 - 2.5**2) * 14
                assert abs(r[2]["bodies"][0]["volume_mm3"] - volume) < 1e-4 * WHOLE, (by, scaled, wide)
            for wide, note in ((6.6, "M6"), (5.5, "M8"), (5.5, "M10"), (7, "M6"), (7, "M10"), (7, "M12")):
                r, error = host.run(opened(smaller(tapped(f"{note} THRU", wide, scaled), by)), BUILD, MEASURE)
                assert error is None and "fits no group of equal holes" in r[0]["part"]["text"] and not r[2]["bodies"], (by, scaled, wide, note, error, r)
        # A diameter that nobody marked, at a hole of another size.
        for scaled in (True, False):
            for wide in (6, 7):
                file = tapped("M6 THRU", wide, scaled)
                file["dimensions"][3].update(kind="diameter", about=None, text="Ø5.5", value=5.5, unit="mm", words="THRU", points=[])
                r, error = host.run(opened(smaller(file, by)), BUILD, MEASURE)
                assert error is None and "without a place on the drawing" in r[0]["part"]["text"] and not r[2]["bodies"], (by, scaled, wide, error, r)
    # A diameter that somebody marked and confirmed, at a hole that is drawn a little wider: the number counts, and it is said (#82).
    for by, scaled in ((0.25, True), (0.25, False), (0.1, True), (0.1, False)):
        file = tapped("M6 THRU", 5.5, scaled)
        points = part()["dimensions"][3]["points"]
        file["dimensions"][3].update(kind="diameter", about=None, text="Ø5", value=5, unit="mm", words="THRU", points=points)
        r, error = host.run(opened(smaller(file, by)), LIST, BUILD, MEASURE)
        assert error is None, (by, scaled, error)
        assert "is drawn 5.5 mm wide" in r[0]["part"]["text"] and "is drawn 5.5 mm wide" in r[2]["status"], (by, scaled, r)
        assert "looks like the drawing" not in r[2]["status"], r[2]["status"]
        assert abs(r[3]["bodies"][0]["volume_mm3"] - (WHOLE + PI * (2.75**2 - 2.5**2) * 14)) < 1e-4 * WHOLE, (by, scaled)


def bushing(more=()):
    """A section and the end of a bushing: 38 long, Ø44, a bore of Ø20 and in it a groove of Ø27 from 14 to 20. 4 points for a mm."""
    file = part()
    one = file["dimensions"][0]
    x = [100, 156, 180, 252]
    edges = [[x[0], 212, x[3], 212], [x[0], 388, x[3], 388], [x[0], 212, x[0], 388], [x[3], 212, x[3], 388]]
    for y in (260, 340):
        edges += [[x[0], y, x[1], y], [x[2], y, x[3], y]]
    edges += [[x[1], 246, x[2], 246], [x[1], 354, x[2], 354], [x[1], 246, x[1], 354], [x[2], 246, x[2], 354]]
    hatch = [[x0, y0, x0 + 20, y0 + 20] for y0 in (218, 360) for x0 in (110, 130, 190, 210)]
    file["drawing"].update(scale={"from": [100, 420], "to": [252, 420], "distance": 38, "text": "38"}, lines=[
        {"width": 1.4, "dash": "none", "lines": edges, "arcs": [[500, 300, 88, 0, 2 * PI], [500, 300, 40, 0, 2 * PI], *more]},
        {"width": 0.5, "dash": "none", "lines": hatch, "arcs": []}])

    def size(kind, value, points):
        n = len(file["dimensions"]) + 1
        file["dimensions"].append(dict(one, id=f"d{n}", key=f"{n:016x}", kind=kind, value=value, text=f"{'Ø' if kind == 'diameter' else ''}{value}", points=points))

    file["dimensions"] = []
    size("length", 38, [[x[0], 420], [x[3], 420]])
    size("length", 14, [[x[0], 440], [x[1], 440]])
    size("length", 6, [[x[1], 440], [x[2], 440]])
    size("diameter", 44, [[588, 300], [500, 388], [412, 300]])
    size("diameter", 20, [[540, 300], [500, 340], [460, 300]])
    size("diameter", 27, [[222, 300], [168, 354], [114, 300]])
    return file


def inner_groove(host):
    """A bore with a groove, from a section. The cut for the look is gone again afterwards."""
    file = bushing()
    r, error = host.run(opened(file), BUILD, MEASURE, ("inspect.holes", {}), ("parameters.change", {"name": "diameter_3", "expression": "30 mm"}), MEASURE)
    assert error is None, error
    words = "a bore from end to end, with the diameters diameter_2 (Ø20 mm), diameter_3 (Ø27 mm), diameter_2 (Ø20 mm) from left to right"
    assert words in r[0]["part"]["text"], r[0]["part"]
    assert len(r[2]["bodies"]) == 1, r[1]["status"]
    for reply, wide in ((r[2], 27), (r[5], 30)):
        (one,) = reply["bodies"]
        volume = PI / 4 * (44**2 * 38 - 20**2 * 32 - wide**2 * 6)
        assert box(one) == [38, 44, 44] and abs(one["volume_mm3"] - volume) < 1e-3 * volume, (one, volume)
    # On a small sheet a groove can be drawn in another size than its number: the number counts, and it is said (#82).
    file = bushing()
    file["dimensions"][5].update(value=26, text="Ø26")
    r, error = host.run(opened(smaller(file, 0.2)), LIST, BUILD, MEASURE)
    assert error is None, error
    assert "is drawn 27 mm wide" in r[0]["part"]["text"] and "is drawn 27 mm wide" in r[2]["status"], r
    assert "looks like the drawing" not in r[2]["status"], r[2]["status"]
    volume = PI / 4 * (44**2 * 38 - 20**2 * 32 - 26**2 * 6)
    assert abs(r[3]["bodies"][0]["volume_mm3"] - volume) < 1e-3 * volume, r[3]


def behind(host):
    """A plate of 80 x 40 x 10 with a boss of 16 x 5 and a blind hole of 10 x 6 on its far side (#110), and a hole through the boss."""
    file, one = part(), part()["dimensions"][0]
    solid = [[100, 150, 340, 150], [340, 150, 340, 270], [340, 270, 100, 270], [100, 270, 100, 150], [440, 150, 470, 150], [440, 270, 470, 270],
             [440, 150, 440, 270], [470, 150, 470, 270], [470, 186, 485, 186], [485, 186, 485, 234], [485, 234, 470, 234], [100, 60, 340, 60],
             [340, 60, 340, 90], [340, 90, 100, 90], [100, 90, 100, 60], [196, 60, 196, 45], [196, 45, 244, 45], [244, 45, 244, 60]]
    dashed = [[452, 225, 470, 225], [452, 255, 470, 255], [452, 225, 452, 255], [265, 60, 265, 78], [295, 60, 295, 78], [265, 78, 295, 78],
              [440, 201, 485, 201], [440, 219, 485, 219], [211, 45, 211, 90], [229, 45, 229, 90]]
    circles = [[220, 210, 24, 0, 2 * PI], [280, 240, 15, 0, 2 * PI]]
    sizes = [(80, [100, 300], [340, 300]), (40, [60, 150], [60, 270]), (10, [440, 300], [470, 300]), (5, [470, 320], [485, 320]), (40, [100, 130], [220, 130]),
             (20, [80, 150], [80, 210]), (60, [100, 120], [280, 120]), (30, [70, 150], [70, 240]), (6, [452, 340], [470, 340])]
    rounds = [(d, [[x + r, y], [x, y + r], [x - r, y]]) for d, x, y, r in ((16, 220, 210, 24), (10, 280, 240, 15), (6, 220, 210, 9))]
    all_sizes = [("length", v, ends) for v, *ends in sizes] + [("diameter", v, marks) for v, marks in rounds]
    file["dimensions"] = [dict(one, id=f"d{n}", key=f"{n:016x}", kind=kind, value=v, text=f"{'Ø' if kind == 'diameter' else ''}{v}", points=points,
                               words="THRU" if n == len(all_sizes) else None) for n, (kind, v, points) in enumerate(all_sizes, 1)]
    file["drawing"].update(scale={"from": [100, 300], "to": [340, 300], "distance": 80, "text": "80"}, lines=[
        {"width": 1.4, "dash": "none", "lines": solid, "arcs": [[220, 210, 9, 0, 2 * PI]]}, {"width": 0.7, "dash": "dash", "lines": dashed, "arcs": circles}])
    r, error = host.run(opened(file), BUILD, MEASURE, ("parameters.change", {"name": "boss_1_height", "expression": "8 mm"}), MEASURE)
    assert error is None and "looks like the drawing" in r[1]["status"], (error, r)
    for reply, high in ((r[2], 5), (r[4], 8)):
        volume = 80 * 40 * 10 + PI * (8**2 * high - 5**2 * 6 - 3**2 * (10 + high))
        assert box(reply["bodies"][0]) == [80, 40, 10 + high] and abs(reply["bodies"][0]["volume_mm3"] - volume) < 1e-4 * volume, (reply, volume)


def the_most_lines(host):
    """A drawing with nearly as many lines as a file may hold: the sizes are shown in any case."""
    for dash in ("none", "dash", "chain"):
        for step in (0, 5):
            file = part()
            lines = [[420 + i % 80 * 4.4, 220 + i // 80 * 2.5, 424.4 + i % 80 * 4.4, 220 + i // 80 * 2.5 + step] for i in range(7600)]
            file["drawing"]["lines"].append({"width": 1.42, "dash": dash, "lines": lines, "arcs": []})
            r, error = host.run(opened(file), LIST)
            assert error is None, (dash, error)
            assert len(r[0]["rows"]) == 10 and r[0]["part"]["can_be_built"] is False, (dash, r[0]["part"])
    # In another width than the edges, beside the views: joined and in one small place, as letters, and as a table.
    def zigzag(i):
        return [900 + i % 2 * 0.5, 500 + i * 0.01]

    def letter(i):
        x, y = 860 + i // 4 % 60 * 5, 100 + i // 240 * 14
        spots = [[x, y], [x + 3, y], [x + 3, y + 6], [x, y + 6], [x, y]]
        return [*spots[i % 4], *spots[i % 4 + 1]]

    close, many = [[*zigzag(i), *zigzag(i + 1)] for i in range(7600)], [letter(i) for i in range(7600)]
    table = [[850, 100 + i * 0.1, 1100, 100 + i * 0.1] for i in range(3800)] + [[850 + i * 0.05, 100, 850 + i * 0.05, 480] for i in range(3800)]
    for name, lines in (("close", close), ("letters", many), ("table", table)):
        file = part()
        file["drawing"]["lines"].append({"width": 0.7, "dash": "none", "lines": lines, "arcs": []})
        r, error = host.run(opened(file), LIST)
        assert error is None, (name, error)
        said = r[0]["part"]
        assert len(r[0]["rows"]) == 10 and ("more lines close to each other" in said["text"] or "closed shapes in other kinds" in said["text"] or "another kind of line" in said["text"]), (name, said)


def main(package, scratch, cli="solidcraft-cli"):
    host = Host(cli, pathlib.Path(package).resolve(), pathlib.Path(scratch).resolve())
    for test in (beside_others, follows, in_inches, with_parameters_made_before, in_a_component, open_sizes, refused, passed_over, not_like_the_drawing, threads, small_sheets, inner_groove, behind, the_most_lines):
        test(host)
        print(f"{test.__name__}: ok", flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
