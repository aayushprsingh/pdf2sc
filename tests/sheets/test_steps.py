"""Tests the scores of steps.py (#266) on a small sheet of numbers, where each fault is put in by hand, and that a knob changes the sheet and
never the part. It needs no importer and no SolidCraft: python3 tests/sheets/test_steps.py. Original code, no packages.
"""

import copy
import itertools
import json
import math
import pathlib
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from make import PARTS, fits  # noqa: E402
from steps_knobs import KNOBS  # noqa: E402
from steps_run import sheet  # noqa: E402
from steps_score import circle, score, share  # noqa: E402

# Two views in line, 100 x 50 and 20 x 50 points, and a hole of 10 in the first one.
LABELS = {
    "views": [{"name": "front", "box": [100, 100, 200, 150]}, {"name": "right", "box": [260, 100, 280, 150]}],
    "sizes": [
        {"text": "50", "value": 50, "kind": "length", "count": 1, "view": 0, "box": [145, 170, 155, 180], "line": [[100, 182], [200, 182]], "measures": {"points": [[100, 150], [200, 150]]}},
        {"text": "25", "value": 25, "kind": "length", "count": 1, "view": 1, "box": [300, 120, 310, 130], "line": [[312, 100], [312, 150]], "measures": {"points": [[280, 100], [280, 150]]}},
        {"text": "Ø10", "value": 10, "kind": "diameter", "count": 1, "view": 0, "box": [180, 60, 200, 70], "line": None, "measures": {"circle": [150, 125, 10]}}],
    "outline": {"lines": [[100, 100, 200, 100], [200, 100, 200, 150], [200, 150, 100, 150], [100, 150, 100, 100],
                          [260, 100, 280, 100], [280, 100, 280, 150], [280, 150, 260, 150], [260, 150, 260, 100]], "rings": [[150, 125, 10, 0, 360]]}}
TRUTH = {"box_mm": [50, 10, 25]}


def size(kind, value, at, points):
    return {"kind": kind, "value": value, "count": 1, "at": at, "points": points, "doubts": [], "fits": True}


RIGHT = {
    "read": {"notes": [], "sizes": [size("length", 50, [150, 175], [[100, 182], [200, 182]]), size("length", 25, [305, 125], [[312, 150], [312, 100]]),
                                    size("diameter", 10, [190, 65], [[160, 125], [150, 135], [140, 125]])]},
    "views": [{"role": "front", "box": [100, 100, 200, 150], "lines": LABELS["outline"]["lines"][:4], "arcs": [[150, 125, 10, 0, 2 * math.pi]]},
              {"role": "right", "box": [260, 100, 280, 150], "lines": LABELS["outline"]["lines"][4:], "arcs": []}],
    "part": {"box": [[0, 0, 0], [50, 10, 25]]}}


def with_fault(change):
    got = copy.deepcopy(RIGHT)
    change(got)
    return score(LABELS, TRUTH, got, "question")


def the_scores():
    assert circle([(1, 0), (0, 1), (-1, 0)]) == (0, 0, 1)
    whole = score(LABELS, TRUTH, RIGHT, "right")
    assert all(whole["passed"].values()) and whole["first"] is None, whole

    def fault(first, change, **parts):
        got = with_fault(change)
        assert got["first"] == first, (first, got)
        for name, value in parts.items():
            assert got[name] == value, (name, got[name])

    sizes, views = (lambda g: g["read"]["sizes"]), (lambda g: g["views"])
    fault("part", lambda g: None)
    fault("text", lambda g: sizes(g)[0].update(value=60))
    fault("text", lambda g: sizes(g)[2].update(kind="radius"))
    fault("text", lambda g: sizes(g).pop(1), ties=["right", "unread", "right"])
    fault("text", lambda g: sizes(g).append(size("length", 7, [500, 500], [])), invented=[3])
    fault("views", lambda g: views(g).pop(), false=[])
    fault("views", lambda g: views(g)[1].update(role="left"))
    fault("views", lambda g: views(g).append({**views(g)[0], "box": [400, 100, 440, 150]}), false=[2])
    # The same height, but at the other view; the length of the other line; the same with a question; and at no line.
    fault("ties", lambda g: sizes(g)[1].update(points=[[90, 100], [90, 150]]), ties=["right", "wrong", "right"])
    fault("ties", lambda g: sizes(g)[0].update(points=[[100, 182], [180, 182]]), ties=["wrong", "right", "right"])
    fault("ties", lambda g: sizes(g)[0].update(points=[[100, 182], [180, 182]], doubts=["?"]), ties=["marked", "right", "right"])
    fault("ties", lambda g: sizes(g)[2].update(points=[]), ties=["right", "right", "none"])
    fault("ties", lambda g: sizes(g)[2].update(points=[[165, 125], [150, 140], [135, 125]]))
    fault("outline", lambda g: views(g)[0]["lines"].pop())
    fault("outline", lambda g: views(g)[0]["arcs"].clear())
    fault("outline", lambda g: views(g)[1]["lines"].append([260, 120, 280, 120]))
    fault("outer size", lambda g: g.update(part={"box": [[0, 0, 0], [50, 10, 26]]}))
    fault("file", lambda g: (g.clear(), g.update(refused="a scan")))


def the_knobs():
    """Each level gives a sheet, with the part as it was; and a harder one is another sheet than the first one."""
    truth = PARTS["bracket"]().truth()
    assert fits("bracket", "tidy")
    with tempfile.TemporaryDirectory() as out:
        for knob, (about, levels) in KNOBS.items():
            seen = {}
            for level, (look, alter) in levels.items():
                made = sheet((out, f"{knob}-{level}", "bracket", "tidy", 0, look, alter))
                if not made:  # no paper has room for it
                    continue
                path = pathlib.Path(made["sheet"])
                assert json.loads(path.with_suffix(".truth.json").read_text(encoding="utf-8")) == truth, (knob, level)
                seen[level] = path.read_bytes()
                boxes = [one["box"] for one in json.loads(pathlib.Path(made["labels"]).read_text(encoding="utf-8"))["sizes"]]
                assert knob != "inside" or not any(share(a, b) for a, b in itertools.combinations(boxes, 2)), (level, "two sizes on one place")
            assert len(seen) > 2 and len(set(seen.values())) > 1, (knob, about, list(seen))
    print(f"{len(KNOBS)} knobs")


if __name__ == "__main__":
    the_scores()
    the_knobs()
    print("steps: ok")
