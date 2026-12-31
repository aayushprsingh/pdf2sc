"""Made-up plates whose faces are filled with a color, as in exercise books and on the screen of a CAD program (#363).

python3 -I tests/sheets/fills.py [--case one-tone] [--bare] [--out folder]    a PNG for each case and its .labels.json

`--bare`: the same sheet without the fill, all its rims drawn and its light lines in black. Both must be read alike. It is a picture for the
reader (reader/tests/filled_faces.rs) and no style, because no part of parts.py is flat. Original code, no packages.
"""

import argparse
import json
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from paper import BLACK, Paper  # noqa: E402
from raster import Picture, png  # noqa: E402
from styles import Luck, looks  # noqa: E402

LONG, HIGH, CUT, SHORT, STEP, DEEP = 90, 60, 66, 38, 40, 14  # mm
HOLE = 65, 24, 18  # its place and its diameter
K = 3.0  # points of the page for one of them
WIDE, TALL, DPI = 470, 300, 150
AT, SIDE = (70, 62), (390, 62)  # where the views stand, in points
WHITE = (1, 1, 1)
PLATE = [(0, 0), (LONG, 0), (LONG, SHORT), (CUT, HIGH), (0, HIGH)]
EDGE = [(0, 0), (DEEP, 0), (DEEP, HIGH), (0, HIGH)]


def between(a, b, t):
    return tuple(p + (q - p) * min(1.0, max(0.0, t)) for p, q in zip(a, b))


# The color of a place of the face, `u` and `v` from 0 to 1 over the plate.
def green(u, v):
    return 0.55, 0.85, 0.6


def two_ways(u, v):
    """Along the plate from yellow to green, and up it to a blue."""
    return between(between((1, 0.95, 0.1), (0.1, 0.9, 0.2), u), (0.3, 0.7, 1), 0.7 * v)


def dark(u, v):
    return 0.12, 0.2, 0.42


def orange(u, v):
    return 1, 0.7, 0.3


# For each case: the colors of the two views (None: no such view), has the plate a hole, is its rim drawn, and the ink on the fill.
CASES = {
    "one-tone": (green, None, False, True, BLACK),
    "two-ways": (two_ways, None, False, True, BLACK),
    "light-lines": (dark, None, False, True, WHITE),
    "no-rim": (green, None, False, False, BLACK),
    "hole": (orange, None, True, True, BLACK),
    "two-views": (green, orange, True, True, BLACK),
}


def sheet(case, bare=False):
    first, second, hole, rim, on_fill = CASES[case]
    words = f"plate/filled/{case}"
    look = looks("coloured-sizes", Luck("plate/filled"))
    look |= {"sheet": words, "ink_sizes": BLACK, "arrows": "fill", "thick": 1.0, "thin": 0.5, "arrow": 9}
    s = Paper(WIDE, TALL, look)
    on = lambda u, v, at=AT: (at[0] + u * K, at[1] + v * K)
    line = lambda a, b, width, at=AT: s.line(*on(*a, at), *on(*b, at), width)
    on_fill = BLACK if bare else on_fill

    def outline(corners, at):
        if rim or bare:
            for a, b in zip(corners, [*corners[1:], corners[0]]):
                line(a, b, look["thick"], at)

    def size(value, a, b, off, at=AT, inside=False, words=None):
        """A level or an upright size from a to b, its line `off` mm beside a."""
        up = a[0] == b[0] if off[0] else False
        p, q = ((a[0] + off[0], a[1]), (b[0] + off[0], b[1])) if up else ((a[0], a[1] + off[1]), (b[0], a[1] + off[1]))
        if not inside:
            for start, end in ((a, p), (b, q)):
                way = [(n > m) - (n < m) for m, n in zip(start, end)]
                line((start[0] + way[0] * 1.2, start[1] + way[1] * 1.2), (end[0] + way[0] * 2, end[1] + way[1] * 2), look["thin"], at)
        p, q = on(*p, at), on(*q, at)
        turn = math.degrees(math.atan2(q[1] - p[1], q[0] - p[0]))
        s.tip(*p, turn + 180)
        s.tip(*q, turn)
        s.line(*p, *q, look["thin"])
        words = words or str(value)
        half = s.wide(words) / 2
        x, y = (p[0] + q[0]) / 2, (p[1] + q[1]) / 2
        box = s.put(x - 3, y - half, words, turn=90) if up else s.put(x - half, y + 3, words)
        s.is_size(words, value, "length", box, [s.shown(*p), s.shown(*q)], (p, q), turn=90 if up else 0)

    s.ink(BLACK)
    outline(PLATE, AT)
    s.ink(on_fill)
    line((STEP, 0), (STEP, HIGH), look["thick"])  # an edge on the face
    size(STEP, (0, 20), (STEP, 20), (0, 0), inside=True)
    s.ink(BLACK)
    size(LONG, (0, 0), (LONG, 0), (0, -12))
    size(CUT, (0, HIGH), (CUT, HIGH), (0, 9))
    size(HIGH, (0, 0), (0, HIGH), (-10, 0))
    size(SHORT, (LONG, 0), (LONG, SHORT), (8, 0))
    if hole:
        x, y, wide = HOLE
        s.ring(*on(x, y), wide / 2 * K, look["thick"])
    if second:
        outline(EDGE, SIDE)
        size(DEEP, (0, 0), (DEEP, 0), (0, -12), SIDE)
    return s


def covered(s, runs):
    """How much of each dot these shapes cover, 0 to 255."""
    dots = DPI / 72
    place = lambda p: (p[0] * dots, (TALL - p[1]) * dots)
    done = Picture(round(WIDE * dots), round(TALL * dots), place)
    if isinstance(runs, list):
        done.fill([[place(p) for p in run] for run in runs], 1.0)
        return done.ink
    return done.paint(runs.out, dots).ink


def ring(x, y, r, way):
    return [(x + r * math.cos(way * n * math.pi / 60), y + r * math.sin(way * n * math.pi / 60)) for n in range(121)]


def painted(s, case, bare):
    """The rows of the picture: the faces, and the lines over them."""
    first, second, hole, _, _ = CASES[case]
    dots = DPI / 72
    wide, high = round(WIDE * dots), round(TALL * dots)
    rows = [[(255.0, 255.0, 255.0)] * wide for _ in range(high)]

    def lay(mask, color):
        for y, own in enumerate(mask):
            if any(own):
                row = rows[y]
                for x, n in enumerate(own):
                    if n:
                        row[x] = between(row[x], [255 * v for v in color(x, y)], n / 255)

    def face(corners, at, tone, inner=None):
        points = [(at[0] + u * K, at[1] + v * K) for u, v in corners]
        runs = [[*points, points[0]], *([inner] if inner else [])]
        long, tall = max(p[0] for p in corners), max(p[1] for p in corners)
        lay(covered(s, runs), lambda x, y: tone((x / dots - at[0]) / K / long, (TALL - y / dots - at[1]) / K / tall))

    if not bare:
        x, y, w = HOLE
        # The other way round, so that the hole is none of the face.
        inner = ring(AT[0] + x * K, AT[1] + y * K, w / 2 * K, -1) if hole else None
        face(PLATE, AT, first, inner)
        if second:
            face(EDGE, SIDE, second)
    now, layers = BLACK, []
    for one in s.out:
        if one.endswith(" rg"):
            now = tuple(map(float, one.split()[-4:-1]))
        elif layers and layers[-1][0] == now:
            layers[-1][1].out.append(one)
        else:
            layers.append((now, argparse.Namespace(out=[one])))
    for color, own in layers:
        lay(covered(s, own), lambda x, y, color=color: color)
    return wide, high, [bytes(round(v) for dot in row for v in dot) for row in rows]


def main():
    ask = argparse.ArgumentParser(description="Plates whose faces are filled, as pictures.")
    ask.add_argument("--case", choices=[*CASES], action="append")
    ask.add_argument("--bare", action="store_true", help="without the fill")
    ask.add_argument("--out", default="target/sheets")
    said = ask.parse_args()
    out = pathlib.Path(said.out)
    out.mkdir(parents=True, exist_ok=True)
    for case in said.case or CASES:
        s = sheet(case, said.bare)
        wide, high, rows = painted(s, case, said.bare)
        path = out / f"plate-{'bare' if said.bare else 'filled'}-{case}.png"
        path.write_bytes(png(wide, high, rows, True))
        s.labels["picture"] = {"kind": "screenshot", "dots_per_inch": DPI, "width": wide, "height": high, "matrix": [DPI / 72, 0, 0, DPI / 72, 0, 0]}
        path.with_suffix(".labels.json").write_text(json.dumps(s.labels) + "\n", encoding="utf-8")
        print(path)


if __name__ == "__main__":
    main()
