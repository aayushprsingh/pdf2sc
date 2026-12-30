"""What happens to a sign on its way through scanners, copiers, folders and files (#311): each kind of damage is a function of a picture, a strength
from 0 (none) to 1 (the most that fuzz.py tries) and its own chance. Thought out here, after what each machine does; no picture and no code of
others. Original code, no packages. To look at them: python3 tests/signs/fuzz_look.py --kinds
"""

import math

import cases
import paint
import signs

PAPER = 245


def made(p, w, h, grey, k=1.0):
    return {**p, "w": w, "h": h, "grey": bytes(grey), "cap": p["cap"] * k}


def mapped(p, w, h, back, k=1.0):
    """A new picture; `back(x, y)` says where a pixel of it was. Between pixels: in proportion."""
    g, v, u = p["grey"], p["w"], p["h"]
    out = bytearray()
    for y in range(h):
        for x in range(w):
            a, b = back(x + 0.5, y + 0.5)
            a, b = a - 0.5, b - 0.5
            i, j = math.floor(a), math.floor(b)
            if 0 <= i < v - 1 and 0 <= j < u - 1:
                s, t, n = a - i, b - j, j * v + i
                out.append(int((g[n] * (1 - s) + g[n + 1] * s) * (1 - t) + (g[n + v] * (1 - s) + g[n + v + 1] * s) * t + 0.5))
            else:
                out.append(g[min(u - 1, max(0, j)) * v + min(v - 1, max(0, i))])
    return made(p, w, h, out, k)


def shrunk(p, kx, ky):
    """Fewer dots: each new one is the mean of what it covers."""
    w, h, v, g = max(4, round(p["w"] * kx)), max(4, round(p["h"] * ky)), p["w"], p["grey"]
    xs = [(int(x / kx), max(int(x / kx) + 1, min(v, int((x + 1) / kx)))) for x in range(w)]
    out = bytearray()
    for y in range(h):
        a = min(p["h"] - 1, int(y / ky))
        b = max(a + 1, min(p["h"], int((y + 1) / ky)))
        sums = [sum(col) for col in zip(*(g[r * v:(r + 1) * v] for r in range(a, b)))]
        out += bytes(sum(sums[i:min(j, v)] or sums[-1:]) // (max(1, min(j, v) - i) * (b - a)) for i, j in xs)
    return made(p, w, h, out, ky)


def spread(p, times, pick):
    """Each pixel takes the darkest (min) or lightest (max) of its neighbours, `times` pixels far; a part of a pixel in proportion."""
    w, h, g = p["w"], p["h"], p["grey"]
    while times > 0:
        level = b"".join(bytes(map(pick, r[:1] + r[:-1], r, r[1:] + r[-1:])) for r in (g[y * w:(y + 1) * w] for y in range(h)))
        new = bytes(map(pick, level[:w] + level[:-w], level, level[w:] + level[-w:]))
        if times < 1:
            new = bytes(int(a + (b - a) * times) for a, b in zip(g, new))
        g, times = new, times - 1
    return made(p, w, h, g)


def pressed(p, shapes, dark):
    """Ink of `shapes` on top of the picture: strokes as points in pixels with half their width."""
    paper = paint.Paper(p["w"], p["h"])
    for half, points in shapes:
        for a, b in zip(points, points[1:]):
            paper.segment(a, b, half)
    return made(p, p["w"], p["h"], (int(v - v * dark * n) for v, n in zip(p["grey"], paper.ink)))


# The scanner.
def dots(p, s, luck):
    k = (200 if s <= 1 / 3 else 150 if s <= 2 / 3 else 100) / 300
    return shrunk(p, k, k)


def turned(p, s, luck):
    a = math.radians(3 * s) * luck.choice((1, -1))
    c, n, x0, y0 = math.cos(a), math.sin(a), p["w"] / 2, p["h"] / 2
    return mapped(p, p["w"], p["h"], lambda x, y: (x0 + c * (x - x0) + n * (y - y0), y0 - n * (x - x0) + c * (y - y0)))


def spine(p, s, luck):
    """The page rises into the fold of a book: lines bend, letters get narrow, and it gets dark there."""
    w, h, left = p["w"], p["h"], luck.random() < 0.5
    far = lambda x: ((w - x) if left else x) / w
    out = mapped(p, w, h, lambda x, y: (x + (1 if left else -1) * -0.18 * s * w * far(x) ** 2 * (1 - far(x)) * 2, y + 0.55 * s * p["cap"] * far(x) ** 3))
    dark = [1 - 0.55 * s * far(x + 0.5) ** 4 for x in range(w)]
    return made(p, w, h, (int(v * dark[i % w]) for i, v in enumerate(out["grey"])))


def stretched(p, s, luck):
    k, up = 1 + luck.choice((1, -0.6)) * 0.35 * s, luck.random() < 0.5
    w, h = (p["w"], round(p["h"] * k)) if up else (round(p["w"] * k), p["h"])
    return mapped(p, w, h, (lambda x, y: (x, y / k)) if up else (lambda x, y: (x / k, y)), k if up else 1.0)


def line_lost(p, s, luck):
    """A line of pixels is lost or doubled, one at a low strength and up to four."""
    w, rows = p["w"], [p["grey"][y * p["w"]:(y + 1) * p["w"]] for y in range(p["h"])]
    for _ in range(1 + int(3.99 * s)):
        y = luck.randrange(int(0.25 * len(rows)), int(0.75 * len(rows)))
        if luck.random() < 0.6:
            del rows[y]
        else:
            rows.insert(y, rows[y])
    return made(p, w, len(rows), b"".join(rows))


def streaks(p, s, luck):
    """Dirt on the glass: thin lines all the way down the page."""
    some = []
    for _ in range(1 + int(3 * s)):
        x = luck.uniform(0.1, 0.9) * p["w"]
        some.append((luck.uniform(0.01, 0.035) * p["cap"], [(x, -5), (x + luck.uniform(-0.5, 0.5), p["h"] + 5)]))
    return pressed(p, some, 0.35 + 0.6 * s)


def grey_paper(p, s, luck):
    w, h, a, b = p["w"], p["h"], luck.uniform(-0.5, 0.5), luck.uniform(-0.5, 0.5)
    noise = luck.randbytes(w * h)
    return made(p, w, h, (max(0, min(255, int(v * (1 - s * (0.38 + 0.25 * (a * (i % w) / w + b * (i // w) / h))) + s * 0.16 * (n - 128)))) for i, (v, n) in enumerate(zip(p["grey"], noise))))


def border(p, s, luck):
    """The black beside the page: it ends before the sign does."""
    w, h, g = p["w"], p["h"], bytearray(p["grey"])
    wide, side = 0.5 * s * p["cap"], luck.randrange(4)
    slant = luck.uniform(-0.1, 0.1) * p["cap"]
    for y in range(h):
        for x in range(w):
            deep, along = ((x, y / h), (w - 1 - x, y / h), (y, x / w), (h - 1 - y, x / w))[side]
            if deep < wide + slant * s * along:
                g[y * w + x] = 12
    return made(p, w, h, g)


# A copy of a copy.
def grown(p, s, luck):
    return spread(p, 0.13 * s * p["cap"], min)


def thinned(p, s, luck):
    return spread(p, 0.055 * s * p["cap"], max)


def broken(p, s, luck):
    """Pieces of the strokes did not print."""
    w, h, g = p["w"], p["h"], bytearray(p["grey"])
    ink = [i for i, v in enumerate(g) if v < 128]
    for _ in range(round((2 + 14 * s) * len(ink) / 500) if ink else 0):
        at, r = luck.choice(ink), luck.uniform(0.04, 0.07 + 0.05 * s) * p["cap"]
        for y in range(max(0, int(at // w - r)), min(h, int(at // w + r) + 1)):
            for x in range(max(0, int(at % w - r)), min(w, int(at % w + r) + 1)):
                if math.hypot(x - at % w, y - at // w) <= r:
                    g[y * w + x] = max(g[y * w + x], PAPER)
    return made(p, w, h, g)


def holes_filled(p, s, luck):
    """Toner runs into what is narrow: the ring of a letter closes."""
    far = 0.26 * s * p["cap"]
    return spread(spread(p, far, min), far, max)


def threshold(p, s, luck):
    """Black or white, with the limit too high (dirt turns black) or too low (thin strokes are lost)."""
    dark, light = min(p["grey"]), max(p["grey"])
    way = luck.choice((1, -1))
    at = (dark + light) / 2 + way * s * (light - dark) * (0.47 if way > 0 else 0.46)
    return made(p, p["w"], p["h"], (0 if v < at else 255 for v in p["grey"]))


def specks(p, s, luck):
    g = bytearray(p["grey"])
    for _ in range(int(0.05 * s * len(g))):
        g[luck.randrange(len(g))] = luck.choice((0, 0, 255))
    return made(p, p["w"], p["h"], g)


def back_side(p, s, luck):
    """The text on the back of the sheet, seen from behind."""
    text = "".join(luck.choice("ABDEKMNRST2358") for _ in range(12))
    cap, x, y = p["cap"], luck.uniform(-0.6, 0) * p["cap"], luck.uniform(0.35, 0.8) * p["h"]
    some = [(0.05 * cap * nib, [(p["w"] - x - u * cap, y - v * cap) for u, v in points]) for nib, points in cases.line_of(text, luck.randrange(4)) if nib]
    return pressed(p, some, 0.12 + 0.5 * s)


# The paper.
def fold(p, s, luck):
    """Along a fold the ink is rubbed off, and beside it lies a shadow."""
    w, h, a = p["w"], p["h"], luck.uniform(-0.12, 0.12)
    up, at, wide = luck.random() < 0.6, luck.uniform(0.35, 0.65), (0.03 + 0.13 * s) * p["cap"]
    out = bytearray(p["grey"])
    for y in range(h):
        for x in range(w):
            far = x - at * w - a * (y - h / 2) if up else y - at * h - a * (x - w / 2)
            if abs(far) < wide / 2:
                out[y * w + x] = int(out[y * w + x] + (PAPER - out[y * w + x]) * (0.5 + 0.5 * s))
            elif 0 < far < 2.2 * wide:
                out[y * w + x] = int(out[y * w + x] * (1 - 0.35 * s * (1 - (far - wide / 2) / (1.7 * wide))))
    return made(p, w, h, out)


def stain(p, s, luck):
    """A ring of coffee and what is in it."""
    w, h, x0, y0, r = p["w"], p["h"], luck.uniform(0.2, 0.8) * p["w"], luck.uniform(0.2, 0.8) * p["h"], luck.uniform(0.8, 1.6) * p["cap"]
    def dark(x, y):
        far = math.hypot(x - x0, y - y0) / r
        return 1 - s * (0.62 if 0.9 < far < 1.05 else 0.35 if far <= 0.9 else 0)
    return made(p, w, h, (int(v * dark(i % w, i // w)) for i, v in enumerate(p["grey"])))


def stamp(p, s, luck):
    """The edge and some letters of a rubber stamp, slanted over the row."""
    cap, a = p["cap"], math.radians(luck.uniform(-25, 25))
    x0, y0, k = luck.uniform(-0.2, 0.3) * p["w"], luck.uniform(0.4, 0.9) * p["h"], luck.uniform(1.3, 2) * cap
    text = [(0.07 * cap, points) for _, points in cases.line_of("".join(luck.choice("ACDEFINPRV") for _ in range(8)), 0)] + [(0.08 * cap, [(-0.5, -0.4), (12, -0.4)]), (0.08 * cap, [(-0.5, 1.4), (12, 1.4)])]
    some = [(half, [(x0 + k * (u * math.cos(a) - v * math.sin(a)), y0 - k * (u * math.sin(a) + v * math.cos(a))) for u, v in points]) for half, points in text]
    return pressed(p, some, 0.12 + 0.5 * s)


def table_line(p, s, luck):
    w, h, cap = p["w"], p["h"], p["cap"]
    if luck.random() < 0.5:
        y = luck.uniform(0.3, 0.7) * h
        line = [(-5, y), (w + 5, y)]
    else:
        x = luck.uniform(0.2, 0.8) * w
        line = [(x, -5), (x, h + 5)]
    return pressed(p, [((0.015 + 0.045 * s) * cap, line)], 0.4 + 0.6 * s)


def blueprint(p, s, luck):
    """Light lines on dark paper; a strong one is pale, with blotches."""
    far, noise = 0.85 - 0.6 * s, luck.randbytes(len(p["grey"]))
    return made(p, p["w"], p["h"], (max(0, min(255, int(70 + (255 - v) * far + s * 0.14 * (n - 128)))) for v, n in zip(p["grey"], noise)))


def faded(p, s, luck):
    left, noise = 1 - 0.88 * s, luck.randbytes(len(p["grey"]))
    return made(p, p["w"], p["h"], (max(0, min(255, int(PAPER - (PAPER - v) * left + 0.07 * (n - 128)))) for v, n in zip(p["grey"], noise)))


# The file.
WAVES = [[math.sqrt((1 if u == 0 else 2) / 8) * math.cos((2 * x + 1) * u * math.pi / 16) for x in range(8)] for u in range(8)]
BACK = [list(col) for col in zip(*WAVES)]


def times(a, b):
    turned_ = list(zip(*b))
    return [[sum(map(lambda x, y: x * y, row, col)) for col in turned_] for row in a]


def jpeg(p, s, luck):
    """Squares of 8 x 8 as sums of waves, the fine ones rounded away: what JPEG does (ITU-T T.81), with steps of our own."""
    w, h, g, step = p["w"], p["h"], p["grey"], 4 + 56 * s * s
    out = bytearray(g)
    for top in range(0, h, 8):
        for left in range(0, w, 8):
            block = [[g[min(h - 1, top + y) * w + min(w - 1, left + x)] - 128 for x in range(8)] for y in range(8)]
            waves = times(times(WAVES, block), BACK)
            waves = [[round(c / (step * (1 + 0.45 * (u + v)))) * step * (1 + 0.45 * (u + v)) for v, c in enumerate(row)] for u, row in enumerate(waves)]
            block = times(times(BACK, waves), WAVES)
            for y in range(min(8, h - top)):
                for x in range(min(8, w - left)):
                    out[(top + y) * w + left + x] = max(0, min(255, int(block[y][x] + 128.5)))
    return made(p, w, h, out)


def fax(p, s, luck):
    """One bit, 200 dots to the inch across and 100 down (up to half the strength: 200 down); each line stands there twice."""
    k = p["cap"] / 32  # what is left of 300 dots to the inch
    across, down = min(1, 2 / 3 / k), min(1, (2 / 3 if s <= 0.5 else 1 / 3) / k)
    small = shrunk(p, across, down)
    middle = (min(small["grey"]) + max(small["grey"])) / 2 + luck.uniform(-0.2, 0.2) * s * (max(small["grey"]) - min(small["grey"]))
    rows = [bytes(0 if v < middle else 255 for v in small["grey"][y * small["w"]:(y + 1) * small["w"]]) for y in range(small["h"])]
    twice = 2 if s > 0.5 else 1
    return {**p, "w": small["w"], "h": twice * small["h"], "grey": b"".join(r * twice for r in rows), "cap": p["cap"] * across}


def halftone(p, s, luck):
    """Printed as dots: the ink is gray, and gray is dots of black."""
    pitch, w = (0.07 + 0.09 * s) * p["cap"], p["w"]
    a, b = math.cos(math.pi / 4) * 2 * math.pi / pitch, math.sin(math.pi / 4) * 2 * math.pi / pitch
    ink = 1 - 0.55 * s
    def dot(i, v):
        x, y = i % w, i // w
        screen = 0.5 + 0.25 * (math.cos(a * x + b * y) + math.cos(a * y - b * x))
        return int(255 - 235 * max(0.0, min(1.0, 0.5 + 2.5 * ((255 - v) / 255 * ink - 0.03 - 0.95 * screen))))
    return made(p, w, p["h"], (dot(i, v) for i, v in enumerate(p["grey"])))


# name: (its group, what it does, up to which strength a person can still read a plain sign). The limits were set by looking at the sheets of
# fuzz_look.py --kinds: above 1 means that the full strength alone leaves it readable.
KINDS = {
    "fewer dots": ("scanner", dots, 1.3), "turned": ("scanner", turned, 6.0), "book spine": ("scanner", spine, 1.5), "stretched": ("scanner", stretched, 3.0),
    "lines lost": ("scanner", line_lost, 2.5), "streaks": ("scanner", streaks, 1.6), "gray paper": ("scanner", grey_paper, 1.6), "black border": ("scanner", border, 2.0),
    "strokes grown": ("copy", grown, 0.9), "strokes thinned": ("copy", thinned, 0.9), "strokes broken": ("copy", broken, 0.8), "holes filled": ("copy", holes_filled, 0.45),
    "bad threshold": ("copy", threshold, 1.5), "specks": ("copy", specks, 1.6), "back side": ("copy", back_side, 1.2),
    "fold": ("paper", fold, 1.5), "stain": ("paper", stain, 1.5), "stamp": ("paper", stamp, 1.1), "table line": ("paper", table_line, 1.3), "blueprint": ("paper", blueprint, 1.3),
    "faded": ("paper", faded, 1.0),
    "jpeg": ("file", jpeg, 1.6), "fax": ("file", fax, 1.2), "halftone": ("file", halftone, 1.1),
}
