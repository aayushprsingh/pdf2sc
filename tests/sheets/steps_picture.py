"""Draws over a made-up sheet what the importer made of it (#266): right in green, wrong or missed in red, and a size that was tied wrong but
asks in orange. A box around each size and each view, and a line from a size to where it was tied.

python3 -I tests/sheets/steps_picture.py <part> <style> <seed> [--knob closer=10] [--out target/steps/examples]

Original code, no packages: the pen is that of make.py, and the example steps.rs paints the PDF.
"""

import argparse
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import make  # noqa: E402
from steps_knobs import KNOBS  # noqa: E402
from steps_run import asked, changed, sheet  # noqa: E402
from steps_score import circle, score  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[2]
GREEN, RED, ORANGE = (0, 0.55, 0.15), (0.9, 0, 0), (0.95, 0.5, 0)
INK = {"right": GREEN, "wrong": RED, "none": RED, "unread": RED, "marked": ORANGE}


class Over:
    """Draws on a sheet in the places of the labels: from the top left corner, y down."""

    def __init__(self, s):
        self.s, self.high = s, s.height
        s.letters, s.size = "helvetica", 9

    def lines(self, points, ink, width=1.2, dash=""):
        self.s.ink(ink)
        self.s.path([(x, self.high - y) for x, y in points], width, dash=dash)

    def box(self, box, ink, by=2.0, width=1.2, dash=""):
        a, b, c, d = box[0] - by, box[1] - by, box[2] + by, box[3] + by
        self.lines([(a, b), (c, b), (c, d), (a, d), (a, b)], ink, width, dash)

    def words(self, x, y, text, ink):
        self.s.ink(ink)
        self.s.put(x, self.high - y, text, 9)


def middle(box):
    return (box[0] + box[2]) / 2, (box[1] + box[3]) / 2


def where(points):
    """The line or the round at which a size was found, as points to draw."""
    if len(points) != 3:
        return points
    x, y, r = circle(points)
    return [(x + r * math.cos(math.pi * i / 24), y + r * math.sin(math.pi * i / 24)) for i in range(49)]


def draw(s, labels, got, scores):
    over, read, found = Over(s), (got.get("read") or {}).get("sizes", []), got.get("views") or []
    for view in scores["views"]:
        true = labels["views"][view["view"]]
        fine = view["found"] is not None and view["side"]
        over.box(true["box"], GREEN if fine else RED, 5, 1.6, "" if view["found"] is not None else "6 4")
        if not fine:
            over.words(true["box"][0], true["box"][1] - 8, "VIEW NOT FOUND" if view["found"] is None else "WRONG SIDE", RED)
    for i in scores["false"]:
        over.box(found[i]["box"], RED, 3, 2.2)
        over.words(found[i]["box"][0], found[i]["box"][3] + 14, "TAKEN FOR A VIEW", RED)
    for true, text, tie in zip(labels["sizes"], scores["texts"], scores["ties"]):
        if tie == "depth":
            over.box(true["box"], GREEN if text["is"] == "right" else RED)
            continue
        over.box(true["box"], GREEN if text["is"] == "right" else RED)
        points = read[text["read"]]["points"] if text["read"] is not None else []
        if points:
            at = where(points)
            over.lines(at, INK[tie], 2.0)
            if tie != "right":
                over.lines([middle(true["box"]), at[0] if len(points) == 3 else middle([*points[0], *points[1]])], INK[tie], 1.0, "3 2")
        elif text["read"] is not None:
            over.words(true["box"][2] + 4, true["box"][3], "NO LINE", RED)
    for i in scores["invented"]:
        x, y = read[i]["at"]
        over.box([x - 12, y - 6, x + 12, y + 6], RED, 2, 2.0)


def picture(tool, out, part, style, seed, look=None, alter=None, name=None):
    """The PNG file, and the scores of the sheet (without SolidCraft: its part counts as not looked at)."""
    out = pathlib.Path(out)
    work = out.parent / "one"
    work.mkdir(parents=True, exist_ok=True)
    out.mkdir(parents=True, exist_ok=True)
    name = name or f"{part}-{style}-{seed}"
    made = sheet((str(work), name, part, style, seed, look, alter))
    (got,) = asked(tool, [{"sheet": made["sheet"], "labels": made["labels"], "given": 0, "design": None}], 1)
    with changed(style, look, alter):
        s, truth = make.sheet(part, style, seed)
    labels = {**s.labels, "outline": s.outline}
    scores = score(labels, truth, got, "question")
    draw(s, labels, got, scores)
    over = work / f"{name}.over.pdf"
    over.write_bytes(s.pdf())
    (done,) = asked(tool, [{"sheet": str(over), "paint": str(out / f"{name}.png")}], 1)
    assert "pixels" in done, done
    return out / f"{name}.png", scores, got


def main():
    ask = argparse.ArgumentParser(description="Draws over a made-up sheet what the importer made of it.")
    ask.add_argument("part", choices=make.PARTS)
    ask.add_argument("style")
    ask.add_argument("seed", type=int)
    ask.add_argument("--knob", help="a knob of steps_knobs.py and its level, as closer=10")
    ask.add_argument("--out", default=str(ROOT / "target/steps/examples"))
    ask.add_argument("--tool", default=str(ROOT / "target/release/examples/steps"))
    said = ask.parse_args()
    look = alter = name = None
    if said.knob:
        knob, level = said.knob.split("=")
        look, alter = KNOBS[knob][1][int(level)]
        name = f"{said.part}-{knob}-{level}-{said.seed}"
    path, scores, got = picture(said.tool, said.out, said.part, said.style, said.seed, look, alter, name)
    print(path)
    print("passed:", ", ".join(k for k, ok in scores["passed"].items() if ok and k not in ("outer size", "part")), "| no part:", got.get("no_part", got.get("refused")))


if __name__ == "__main__":
    main()
