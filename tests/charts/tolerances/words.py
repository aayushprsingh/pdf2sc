"""How a size and its tolerance stand together on a sheet (#301): in one line, half as high, on a second line, one over the other, as two
limits, in a box. Each of them is a small tuple; `lay` says where each piece of it stands. Original code, no packages.
"""

import pathlib
import sys

SHEETS = pathlib.Path(__file__).resolve().parents[2] / "sheets"
sys.path.insert(1, str(SHEETS))  # behind the folder of the script that runs

import letters  # noqa: E402  (tests/sheets/letters.py)
from letters import bow  # noqa: E402

# Fits and classes need small letters (H7/g6, 6g, 2768-mK), and stacks and units a few signs. letters.py has capitals only, so these are
# added here, thought out on the same grid; font.py is imported behind this, so it takes them into its font too.
SMALL = {
    "f": [[(2.6, 5.7), *bow(1.9, 5, 0.9, 1, 80, 180), (1, 0)], [(0, 3.9), (2.3, 3.9)]],
    "g": [bow(1.6, 2.1, 1.6, 1.9, 0, 360), [(3.2, 4), (3.2, -0.5), *bow(1.6, -0.5, 1.6, 1.3, 0, -150)]],
    "h": [[(0, 0), (0, 6)], [(0, 2.6), *bow(1.5, 2.6, 1.5, 1.4, 180, 0), (3, 0)]],
    "k": [[(0, 0), (0, 6)], [(2.8, 4), (0, 1.6)], [(0.9, 2.3), (3, 0)]],
    "m": [[(0, 0), (0, 4)], [(0, 2.8), *bow(1.2, 2.8, 1.2, 1.2, 180, 0), (2.4, 0)], [(2.4, 2.8), *bow(3.6, 2.8, 1.2, 1.2, 180, 0), (4.8, 0)]],
    "[": [[(1.2, 6.6), (0, 6.6), (0, -0.8), (1.2, -0.8)]], "]": [[(0, 6.6), (1.2, 6.6), (1.2, -0.8), (0, -0.8)]],
    "'": [[(0.2, 6), (0.2, 4.4)]], '"': [[(0, 6), (0, 4.4)], [(1.3, 6), (1.3, 4.4)]], "#": [[(1, 0), (1.8, 6)], [(2.8, 0), (3.6, 6)], [(0, 2), (4.4, 2)], [(0.3, 4), (4.7, 4)]],
}
letters.GRID.update(SMALL)
letters.ALL[:] = sorted(letters.GRID)

from paper import CAP, around  # noqa: E402

LITTLE = 0.7  # letters of two rows behind a size
HALF = 0.5  # "half as high"
ROW = 1.35  # from one row to the next, in letters


# What can stand at a dimension line or a leader
def line(words):
    return "line", words


def half(main, behind):
    """The tolerance in letters half as high."""
    return "half", main, behind


def under(main, below):
    """The tolerance on a second line."""
    return "under", main, below


def stack(main, upper, lower, tail="", around=""):
    """Two rows of small letters behind the size; a row without words is left out. `around`: the brackets around them."""
    return "stack", main, upper, lower, tail, around


def limits(top, bottom, before=""):
    """Two numbers over each other, and what stands before both."""
    return "limits", top, bottom, before


def boxed(words):
    return "boxed", words


def rows(*some):
    """Several of them, one row each, from the left."""
    return "rows", *some


def flat(said):
    """All words of it in one line, for the lists."""
    kind, *parts = said
    if kind == "rows":
        return " | ".join(map(flat, parts))
    if kind == "limits":
        return f"{parts[2]}{parts[0]} over {parts[1]}"
    if kind == "stack":
        main, upper, lower, tail, brackets = parts
        a, b = brackets or ("", "")
        both = " over ".join(w or "nothing" for w in (upper, lower))
        return f"{main} {a}{both}{b}{' ' + tail if tail else ''}"
    if kind == "boxed":
        return f"{parts[0]} in a box"
    return {"half": " (small) ", "under": " (below) "}.get(kind, "").join(parts)


def lay(s, said):
    """([(words, x, y, size)], [lines], (left, low, right, high)) from the start of the first line of letters, in points."""
    em, (kind, *parts) = s.look["size"], said
    long = lambda words, share=1.0: s.wide(words, share * em)
    pieces, drawn = [], []
    if kind == "line":
        pieces = [(parts[0], 0, 0, 1)]
    elif kind == "half":
        pieces = [(parts[0], 0, 0, 1), (parts[1], long(parts[0]) + 0.3 * em, 0, HALF)]
    elif kind == "under":
        both = [long(w) for w in parts]
        pieces = [(w, (max(both) - n) / 2, y, 1) for w, n, y in zip(parts, both, (ROW * em, 0))]
    elif kind == "limits":
        top, bottom, before = parts
        x = long(before) + (0.15 * em if before else 0)
        pieces = [(top, x, ROW * em, 1), (bottom, x, 0, 1)] + ([(before, 0, ROW * em / 2, 1)] if before else [])
    elif kind == "stack":
        main, upper, lower, tail, brackets = parts
        x = long(main) + 0.3 * em
        pieces = [(main, 0, 0, 1)]
        if brackets:
            pieces.append((brackets[0], x, 0, 1))
            x += long(brackets[0]) + 0.1 * em
        pieces += [(w, x, y * em, LITTLE) for w, y in ((upper, 0.45), (lower, -0.3)) if w]
        x += max(long(w, LITTLE) for w in (upper, lower)) + 0.1 * em
        if brackets:
            pieces.append((brackets[1], x, 0, 1))
            x += long(brackets[1])
        if tail:
            pieces.append((tail, x + 0.3 * em, 0, 1))
    elif kind == "boxed":
        pieces = [(parts[0], 0.35 * em, 0, 1)]
        right = long(parts[0]) + 0.7 * em
        low, high = -0.35 * em, 1.07 * em
        drawn = [((0, low), (right, low)), ((right, low), (right, high)), ((right, high), (0, high)), ((0, high), (0, low))]
    elif kind == "rows":
        y = 0
        for some in parts:
            its, its_lines, box = lay(s, some)
            up = y - (box[3] - CAP * em)
            pieces += [(w, x, v + up, k) for w, x, v, k in its]
            drawn += [((a, b + up), (c, d + up)) for (a, b), (c, d) in its_lines]
            y = up + box[1] - ROW * em
    ends = [(x, y, x + long(w, k), y + CAP * k * em) for w, x, y, k in pieces] + [(min(a[0], b[0]), min(a[1], b[1]), max(a[0], b[0]), max(a[1], b[1])) for a, b in drawn]
    return pieces, drawn, around(*ends)


def write(s, said, x, y, turn=0):
    """Writes it with its lower left corner at (x, y), or as it stands turned by 90 degrees; gives the box around each row of letters."""
    pieces, drawn, (left, low, _, _) = lay(s, said)
    on = (lambda u, v: (x + u - left, y + v - low)) if not turn else (lambda u, v: (x - (v - low), y + u - left))
    boxes = [s.put(*on(u, v), words, k * s.look["size"], turn) for words, u, v, k in pieces if words]
    for a, b in drawn:
        s.line(*on(*a), *on(*b), s.look["thin"])
    return boxes
