"""Sheets as shops draw them, built in SolidCraft: python3 test_parts.py <package folder> <scratch folder> [solidcraft-cli]

Two parts on one sheet, of which the person chooses one (#102); a picture of the part (#103); one size for equal rounds (#127); a
hole that only another view shows to go through (#128); a thread with a depth (#74); notes about chamfers (#104); diameters that are drawn alike (#107); a
bore and its thread that only dashed lines show; a frame that ends far from the edge of the page. All sheets are made up.
Each part has to have the volume of school arithmetic and its box. The same without SolidCraft: plugin/tests/several.rs,
through.rs and bores.rs. Original code."""

import concurrent.futures
import copy
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[1] / "plugin/ci")]
from clicks import Host, example, opened  # noqa: E402

BUILD, MEASURE = ("build", {}), ("inspect.measure", {})
K, PI = 3.0, math.pi  # 3 points of the page are 1 mm
M = 210.0  # the height of the axis of the turned parts
FULL = 2 * PI


def box(x0, y0, x1, y1):
    return [[x0, y0, x1, y0], [x1, y0, x1, y1], [x1, y1, x0, y1], [x0, y1, x0, y0]]


def size(kind, value, points, **more):
    sign = {"diameter": "Ø", "radius": "R"}.get(kind, "")
    return dict(dict(kind=kind, text=f"{sign}{value}", value=value, unit="mm", points=points, count=1, words=None, tolerance=None, about=None), **more)


def across(value, x0, x1, y):
    return size("length", value, [[x0, y], [x1, y]])


def down(value, y0, y1, x):
    return size("length", value, [[x, y0], [x, y1]])


def ring(kind, value, x, y, r, at=(0.3, 2.4, 4.5), **more):
    return size(kind, value, [[x + r * math.cos(a), y + r * math.sin(a)] for a in at], **more)


def note(text, about, x, y):
    return size("note", None, [[x, y]], text=text, about=about, unit=None)


def sheet(sizes, solid, arcs=(), dashed=(), dashed_arcs=(), thin=()):
    file = copy.deepcopy(example("plate-with-lines"))
    d, first = file["drawing"], sizes[0]
    d["scale"] = {"from": first["points"][0], "to": first["points"][1], "distance": first["value"], "text": first["text"]}
    d["title_block"]["scale"] = None
    groups = [(1.4, "none", solid, arcs), (0.7, "dash", dashed, dashed_arcs), (0.5, "none", thin, ())]
    d["lines"] = [{"width": w, "dash": dash, "lines": [*lines], "arcs": [*rounds]} for w, dash, lines, rounds in groups if lines or rounds]
    model = file["dimensions"][0]
    file["dimensions"] = [{**model, **s, "id": f"d{i}", "key": f"{i:016x}"} for i, s in enumerate(sizes, 1)]
    return file


def corner_bar():
    """An angle bar of 80 x 40 x 20 mm, 10 mm thick, in two views."""
    x, y = 100, 150
    solid = [[x, y, x + 30, y], [x + 30, y, x + 30, y + 90], [x + 30, y + 90, x + 240, y + 90], [x + 240, y + 90, x + 240, y + 120],
             [x + 240, y + 120, x, y + 120], [x, y + 120, x, y], *box(440, y, 500, y + 120), [440, y + 90, 500, y + 90]]
    sizes = [across(80, x, x + 240, 300), down(40, y, y + 120, 60), across(10, x, x + 30, 130), down(10, y + 90, y + 120, 370), across(20, 440, 500, 300)]
    return sizes, solid


BAR = (10 * 40 + 70 * 10) * 20


def two_parts():
    sizes, solid = corner_bar()
    solid += box(200, 400, 320, 418)
    sizes += [across(40, 200, 320, 450), size("diameter", 6, [[458, 409], [449, 418], [440, 409]])]
    return sheet(sizes, solid, arcs=[[449, 409, 9, 0, FULL]])


def with_picture():
    sizes, solid = corner_bar()
    spots = [(0, 15), (90, 45), (90, 95), (0, 65), (30, 0), (120, 30), (120, 80)]
    edges = [(0, 1), (1, 2), (2, 3), (3, 0), (0, 4), (4, 5), (5, 1), (5, 6), (6, 2)]
    return sheet(sizes, solid + [[600 + spots[a][0], 400 + spots[a][1], 600 + spots[b][0], 400 + spots[b][1]] for a, b in edges])


def plate(r, *more):
    """80 x 40 x 10 mm with a hole that is drawn with this radius, and its two walls in the view from the right."""
    x, y = 100, 150
    sizes = [across(80, x, x + 240, 300), down(40, y, y + 120, 60), across(30, x, x + 90, 130), down(20, y, y + 60, 370), across(10, 440, 470, 300)]
    return sheet(sizes + list(more), box(x, y, x + 240, y + 120) + box(440, y, 470, y + 120), arcs=[[x + 90, y + 60, r, 0, FULL]],
                 dashed=[[440, y + 60 + off, 470, y + 60 + off] for off in (-r, r)])


def tapped(text, deep):
    """The same plate with a view from above and a thread, its walls so many mm deep and with a floor."""
    file = plate(3.75, note(text, "thread", 200, 200))
    solid, hidden = file["drawing"]["lines"]
    solid["lines"] += box(100, 60, 340, 90)
    end, up = 440 + K * deep, 90 - K * deep
    hidden["lines"] = [[440, y, end, y] for y in (206.25, 213.75)] + [[end, 206.25, end, 213.75]]
    hidden["lines"] += [[x, 90, x, up] for x in (186.25, 193.75)] + [[186.25, up, 193.75, up]]
    return file


def with_hole(*more, words=None, lines=(), arcs=(), walls=(201, 219)):
    """The same plate with a hole of 6 mm, more sizes, edges and rounds in the front view, and these heights of dashed lines."""
    file = plate(9, ring("diameter", 6, 190, 210, 9, words=words), *more)
    solid, hidden = file["drawing"]["lines"]
    solid["lines"] += lines
    solid["arcs"] += arcs
    hidden["lines"] = [[440, y, 470, y] for y in walls]
    return file


def beside_a_window(words=None):
    """A window as high as the hole: the two dashed lines are those of the window as well."""
    sizes = [across(50, 100, 250, 120), across(20, 250, 310, 120), down(17, 150, 201, 360), down(6, 201, 219, 360)]
    return with_hole(*sizes, words=words, lines=box(250, 201, 310, 219))


def between_two_holes(words=None):
    """Two holes of 12 mm, one wall of each where the walls of the small one would be."""
    big = [ring("diameter", 12, 250, 183, 18, words="THRU"), ring("diameter", 12, 310, 237, 18, words="THRU")]
    places = [across(50, 100, 250, 120), across(70, 100, 310, 110), down(11, 150, 183, 360), down(29, 150, 237, 370)]
    return with_hole(*big, *places, words=words, arcs=[[250, 183, 18, 0, FULL], [310, 237, 18, 0, FULL]], walls=(165, 201, 219, 255))


def with_hexagons():
    """Beside the bar the end of another one with six sides and a socket."""
    sizes, solid = corner_bar()
    for r in (40, 20):
        spots = [(700 + r * math.cos(PI / 6 + n * PI / 3), 500 + r * math.sin(PI / 6 + n * PI / 3)) for n in range(6)]
        solid += [[*spots[n - 1], *spots[n]] for n in range(6)]
    return sheet(sizes, solid)


def two_bars():
    """One below the other, equally wide and thick, so that each view lines up with two others."""
    sizes, solid = corner_bar()
    lower = [{**s, "points": [[x, y + 200] for x, y in s["points"]]} for s in sizes]
    return sheet(sizes + lower, solid + [[a, b + 200, c, d + 200] for a, b, c, d in solid])


def end_in_another_width():
    """The example with an end view of another part, 0.7 wide, and an edge from its corner to its side (#78)."""
    file = copy.deepcopy(example("plate-with-lines"))
    spots = [(840, 212.598), (880, 212.598), (880, 348.661), (919, 348.661), (919, 484.724), (840, 484.724)]
    lines = [[*spots[n - 1], *spots[n]] for n in range(6)] + [[880, 348.661, 840, 348.661]]
    file["drawing"]["lines"].append({"width": 0.7, "dash": "none", "lines": lines, "arcs": []})
    return file


def two_rounds():
    x, y, right, low, r = 100, 150, 340, 270, 15
    solid = [[x + r, y, right - r, y], [right, y + r, right, low], [right, low, x, low], [x, low, x, y + r], *box(440, y, 470, low), *box(x, 60, right, 90)]
    sizes = [across(80, x, right, 300), down(40, y, low, 60), across(10, 440, 470, 300), ring("radius", 5, x + r, y + r, r, (3.3, 3.9, 4.5), count=2)]
    return sheet(sizes, solid, arcs=[[x + r, y + r, r, PI, PI / 2], [right - r, y + r, r, 1.5 * PI, PI / 2]])


def cut_corners():
    x, y, right, low = 100, 150, 340, 270
    solid = [[x + 15, y, right - 15, y], [right - 15, y, right, y + 15], [right, y + 15, right, low], [right, low, x, low], [x, low, x, y + 15],
             [x, y + 15, x + 15, y], *box(440, y, 470, low), [440, y + 15, 470, y + 15], *box(x, 60, right, 90), [x + 15, 60, x + 15, 90], [right - 15, 60, right - 15, 90]]
    sizes = [across(80, x, right, 300), down(40, y, low, 60), across(10, 440, 470, 300), note("5 X 45° TYP", "other", x + 7, y + 7)]
    return sheet(sizes, solid)


def pin(frame=False):
    solid = [[100, M - 45, 214, M - 45], [214, M - 45, 220, M - 39], [220, M - 39, 220, M + 39], [220, M + 39, 214, M + 45], [214, M + 45, 100, M + 45],
             [100, M + 45, 100, M - 45], [214, M - 45, 214, M + 45], *(box(20, 130, 1170, 640) if frame else [])]
    sizes = [across(40, 100, 220, 300), ring("diameter", 30, 90, M, 45), note("2 X 45°", "other", 217, M - 42)]
    return sheet(sizes, solid, arcs=[[440, M, 45, 0, FULL], [440, M, 39, 0, FULL]])


def diameter(value, r, x, to):
    """The size, and its two extension lines from its dimension line at x to the part."""
    way = 1 if to > x else -1
    return ring("diameter", value, x, M, r), [[x - 6 * way, y, to - 3 * way, y] for y in (M - r, M + r)]


def bush(thread):
    """40 mm wide and 30 long, a bore of 20 mm 10 deep, and through the rest one of 10 mm or the thread M12."""
    r = 15.45 if thread else 15  # 10.3 mm, the drill of plugin/src/build/thread_table.rs
    walls = [[100, M - 30, 130, M - 30], [100, M + 30, 130, M + 30], [130, M - 30, 130, M + 30]]
    walls += [[130, M + off, 190, M + off] for q in ((r, 18) if thread else (r,)) for off in (-q, q)]
    marks = [diameter(40, 60, 60, 100), diameter(20, 30, 80, 100)] + ([] if thread else [diameter(10, 15, 215, 190)])
    sizes = [across(30, 100, 190, 300), across(10, 100, 130, 285), *(m[0] for m in marks)]
    sizes += [note("M12 THRU", "thread", 460, M - 60)] if thread else []
    return sheet(sizes, box(100, M - 60, 190, M + 60), arcs=[[440, M, 60, 0, FULL], [440, M, r, 0, FULL]], dashed=walls,
                 dashed_arcs=[[440, M, q, 0, FULL] for q in ((30, 18) if thread else (30,))], thin=[line for m in marks for line in m[1]])


def close():
    solid = box(100, M - 30, 160, M + 30) + box(160, M - 45, 220, M + 45) + box(220, M - 30, 280, M + 30)
    (one, a), (other, b) = diameter(20.2, 30, 70, 100), diameter(20, 30, 310, 280)
    sizes = [across(60, 100, 280, 330), across(20, 100, 160, 300), across(40, 100, 220, 315), ring("diameter", 30, 190, M, 45), one, other]
    return sheet(sizes, solid, arcs=[[440, M, 45, 0, FULL], [440, M, 30, 0, FULL]], thin=a + b)


def rod(wide, long):
    return PI * wide**2 / 4 * long


# A cone of 2 mm from 30 to 26 mm, after 38 mm of 30.
PIN = rod(30, 38) + PI * 2 / 3 * (15**2 + 15 * 13 + 13**2)
# (sheet, chosen views, volume in mm³, box in mm from small to large, words before)
CASES = {
    "the bar of two parts": (two_parts, "1, 3", BAR, (20, 40, 80), "what you did not choose: view 2"),
    "the pin of two parts": (two_parts, "2 and 4", rod(6, 40), (6, 6, 40), "what you did not choose: view 1"),
    "beside a picture": (with_picture, "", BAR, (20, 40, 80), "a picture of the part, seen aslant"),
    "a thread that a view shows": (lambda: plate(3.75, note("M3", "thread", 200, 200)), "", 32000 - rod(2.5, 10), (10, 40, 80), "goes through: the drawing does not say it"),
    "a thread with one depth": (lambda: tapped("M3 x 6 DEEP", 6), "", 32000 - rod(2.5, 6), (10, 40, 80), "the drill can go deeper than the thread"),
    "a thread and a drill with a depth": (lambda: tapped("M3 6 DEEP, DRILL 8 DEEP", 8), "", 32000 - rod(2.5, 8), (10, 40, 80), "(8 mm deep) deep"),
    "a thread with a depth and a drill through": (lambda: plate(3.75, note("M3 6 DEEP, DRILL THRU", "thread", 200, 200)), "", 32000 - rod(2.5, 10), (10, 40, 80), ", through"),
    "a hole that a view shows": (lambda: plate(9, ring("diameter", 6, 190, 210, 9)), "", 32000 - rod(6, 10), (10, 40, 80), "goes through: the drawing does not say it"),
    "a hole beside a window": (lambda: beside_a_window("THRU"), "", 32000 - rod(6, 10) - 20 * 6 * 10, (10, 40, 80), "window"),
    "a hole between two others": (lambda: between_two_holes("THRU"), "", 32000 - rod(6, 10) - 2 * rod(12, 10), (10, 40, 80), "a plate of"),
    "a hole beside a window, without THRU": (beside_a_window, "", 32000 - rod(6, 10) - 20 * 6 * 10, (10, 40, 80), "only the view of its end shows it"),
    "a hole between two others, without THRU": (between_two_holes, "", 32000 - rod(6, 10) - 2 * rod(12, 10), (10, 40, 80), "only the view of its end shows it"),
    "the bar beside hexagons": (with_hexagons, "1, 2", BAR, (20, 40, 80), "what you did not choose: view 3"),
    "the lower of two bars": (two_bars, "2, 4", BAR, (20, 40, 80), "what you did not choose: view 1"),
    "two equal rounds": (two_rounds, "", 32000 - 2 * (25 - PI * 25 / 4) * 10, (10, 40, 80), "a plate of"),
    "two corners cut off": (cut_corners, "", 32000 - 2 * 12.5 * 10, (10, 40, 80), "counts for the 2 slanted edges"),
    "a pin with a chamfer": (pin, "", PIN, (30, 30, 40), "chamfer (2 mm)"),
    "a frame far from the edge": (lambda: pin(True), "", PIN, (30, 30, 40), "4 lines of the sheet (its frame"),
    "a bore in dashed lines": (lambda: bush(False), "", rod(40, 30) - rod(20, 10) - rod(10, 20), (30, 40, 40), "a bore from end to end"),
    "a thread in a bore": (lambda: bush(True), "", rod(40, 30) - rod(20, 10) - rod(10.3, 20), (30, 40, 40), "drilled for the thread M12x1.75"),
    "two diameters drawn alike": (close, "", rod(20.2, 20) + rod(30, 20) + rod(20, 20), (30, 30, 60), "diameter_2 (Ø20.2 mm), diameter_1 (Ø30 mm), diameter_3 (Ø20 mm)"),
}


def measured(reply):
    assert len(reply["bodies"]) == 1, reply
    body = reply["bodies"][0]
    return body["volume_mm3"], sorted(b - a for a, b in zip(body["bbox"]["min"], body["bbox"]["max"]))


def built(host, case):
    make, views, volume, wide, words = case
    r, error = host.run(("open", {**opened(make())[1], "views": views}), BUILD, MEASURE)
    before = r[0]["part"]["text"] if r else ""
    assert error is None, (error, before)
    assert before.startswith("Will be built: ") and words in before, before
    assert r[1]["status"].startswith("Built from "), r[1]
    got, sides = measured(r[2])
    assert abs(got - volume) < 1e-6 * volume, (got, volume)
    assert max(abs(a - b) for a, b in zip(sides, wide)) < 1e-6, (sides, wide)


def follows(host):
    """The chamfer is a parameter, and the part goes by it."""
    r, error = host.run(opened(pin()), BUILD, ("parameters.change", {"name": "chamfer", "expression": "3 mm"}), MEASURE)
    assert error is None, error
    volume = rod(30, 37) + PI * 3 / 3 * (15**2 + 15 * 12 + 12**2)
    assert abs(measured(r[3])[0] - volume) < 1e-6 * volume, (r[3], volume)


def asked(host):
    """What the plugin cannot know builds nothing."""
    def said(file, views, words):
        r, error = host.run(("open", {**opened(file)[1], "views": views}), BUILD, MEASURE)
        text = r[0]["part"]["text"] if r else error
        assert text.startswith("The part cannot be built: ") and words in text, (words, text)
        assert error is None and not r[2]["bodies"], (words, error)

    said(two_parts(), "", "views 1 and 3 line up; views 2 and 4 line up")
    said(two_parts(), "1, 9", "a view that is not on the sheet")
    said(with_hexagons(), "", "on the sheet are 3: ")
    said(two_bars(), "", "these line up: 1 and 2, 1 and 3, 2 and 4, 3 and 4")
    said(end_in_another_width(), "", "a view in another kind of line")
    count = pin()
    count["dimensions"][2]["text"] = "2X 45°"
    said(count, "", "how long it is or how many there are")
    once = two_rounds()
    once["dimensions"][3]["count"] = 1
    said(once, "", "Do all of them have this size?")
    said(plate(3.75, note("M3 x 6 DEEP", "thread", 200, 200)), "", "a thread with a depth that is not clear")
    short = plate(9, ring("diameter", 6, 190, 210, 9))
    hidden = next(g for g in short["drawing"]["lines"] if g["dash"] == "dash")
    hidden["lines"] = [[a, b, c - 10, d] for a, b, c, d in hidden["lines"]]
    said(short, "", "The part cannot be built")
    _, error = host.run(("open", {**opened(two_parts())[1], "views": "front"}))
    assert error and "Type only the numbers of the views" in error, error


def a_blind_hole_is_not_the_part(host):
    """The hidden walls say through and the picture of the part is another one: a wall that is drawn too short after all is seen
    by the look at the built part. Here the sheet has a floor line, and no size says how deep."""
    file = plate(9, ring("diameter", 6, 190, 210, 9))
    hidden = next(g for g in file["drawing"]["lines"] if g["dash"] == "dash")
    hidden["lines"].append([455, 201, 455, 219])
    r, error = host.run(opened(file), BUILD, MEASURE)
    assert error or r[0]["part"]["text"].startswith("The part cannot be built: "), r


def main(package, scratch, cli="solidcraft-cli"):
    package, scratch = pathlib.Path(package).resolve(), pathlib.Path(scratch).resolve()
    checks = {name: lambda host, case=case: built(host, case) for name, case in CASES.items()}
    checks |= {f.__name__: f for f in (follows, asked, a_blind_hole_is_not_the_part)}

    def run(name):
        folder = scratch / name.replace(" ", "-")
        folder.mkdir(parents=True)
        try:
            checks[name](Host(cli, package, folder))
        except AssertionError as e:
            return f"{name}: {e}"
        return None

    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        wrong = [w for w in pool.map(run, checks) if w]
    print("\n".join(wrong) or f"{len(checks)} checks: ok")
    sys.exit(bool(wrong))


if __name__ == "__main__":
    main(*sys.argv[1:])
