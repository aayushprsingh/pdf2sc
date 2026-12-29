"""Compares what the reader says of a chart with what the chart says (#266). It knows nothing of the reader but its output, and shares no code
with it. Each size of a label becomes one of: right, marked (right, and it asks for a look), missed, wrong; what is found and is
no size is invented. Original code, no packages.
"""

import math
import re

STATES = ("right", "marked", "missed", "wrong", "invented")
NEAR = 40  # points: so far from its words a size may be reported
SAME = {"\u00d7": "X", "\u2212": "-", "\u2300": "\u00d8", "\u00f8": "\u00d8", "\u2044": "/"}


def plain(words):
    """Words without spaces, with one sign for the signs that mean the same."""
    return "".join(SAME.get(c, c) for c in words if not c.isspace()).upper()


def grown(box, by):
    return box[0] - by, box[1] - by, box[2] + by, box[3] + by


def inside(p, box):
    return box[0] <= p[0] <= box[2] and box[1] <= p[1] <= box[3]


def same(a, b):
    return a is not None and b is not None and abs(a - b) <= max(6e-4, 1e-6 * abs(b))


def limits(found):
    return [None if n is None else round(n, 6) for n in found] if found else None


def wrong_in(want, got):
    """What is not as it stands on the chart, or nothing."""
    if want["kind"] in ("thread", "depth", "chamfer", "taper", "slope"):
        words = plain(got["text"])
        if want["kind"] == "thread" and (got.get("about") != "thread" or plain(want["says"]) not in words):
            return f"read as {got.get('about') or got['kind']} {got['text']}"
        if want["kind"] != "thread" and not any(same(float(n), want["value"]) for n in re.findall(r"\d*\.?\d+", words)) and not same(got.get("value"), want["value"]):
            return f"read as {got['text']}"
        told = got.get("about") == "other" and plain(want.get("text", "?")) in words  # a note in its own words has its count in them
        return "" if told or got.get("count", 1) == want.get("count", 1) else f"count {got.get('count')}"
    if "value" not in got:
        return f"a note: {got['text']}"
    if got["kind"] != want["kind"]:
        return f"a {got['kind']} of {got['value']}"
    ways = [(want["value"], want.get("tolerance"))] + [(v, [up, low]) for v, up, low in want.get("also", ())]
    if not any(same(got["value"], value) for value, _ in ways):
        return f"value {got['value']}"
    if not any(same(got["value"], value) and all(same(a, b) for a, b in zip(limits(got["tolerance"]) or [0, 0], limits(t) or [0, 0])) for value, t in ways):
        return f"tolerance {got['tolerance']}"
    if got["count"] != want.get("count", 1):
        return f"count {got['count']}"
    for name in ("reference", "basic"):
        if bool(got[name]) != bool(want.get(name)):
            return f"{'' if got[name] else 'not '}taken as {name}"
    return ""


def is_tied(want, got):
    """Does the size stand at the right two places, or at the right round? None: the chart or the reader has no places for it."""
    points, measures = got.get("points"), want.get("measures") or {}
    if points is None or want["kind"] in ("thread", "depth", "chamfer", "taper", "slope") or not measures:
        return None
    if not points:
        return False
    near = lambda some, by=2.5: len(some) == 2 and len(points) == 2 and any(all(math.dist(p, q) <= by for p, q in zip(points, way)) for way in (some, some[::-1]))
    if want["kind"] == "angle" and len(points) == 3:
        corner, *ends = measures["points"]
        way = lambda c, p: math.degrees(math.atan2(p[1] - c[1], p[0] - c[0]))
        off = lambda p, q: abs((way(corner, p) - way(points[0], q) + 90) % 180 - 90)  # 179.9 and 0 degrees are nearly one direction
        return math.dist(points[0], corner) <= 3 and any(off(ends[0], p) <= 2 and off(ends[1], q) <= 2 for p, q in (points[1:], points[:0:-1]))
    if want["kind"] == "diameter" and len(points) == 3 and "points" in measures:  # three places on the round whose width is the line
        ways = [some for some in (measures["points"], want.get("line")) if some]
        return any(all(abs(math.dist(p, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)) - math.dist(a, b) / 2) <= 2 for p in points) for a, b in ways)
    if "circle" in measures:
        x, y, r = measures["circle"]
        return all(abs(math.dist(p, (x, y)) - r) <= 2 for p in points)
    return near(measures["points"]) or bool(want.get("line")) and near(want["line"])


def compare(wants, found, region, loose=()):
    """[(state, the size on the chart or none, what is wrong, is it marked, is it tied)] for one box. `found`: sizes and notes of the reader;
    `loose`: doubts that say nothing here, as "not joined" where there is no line."""
    left, out = [f for f in found if inside(f["at"], region)], []
    pairs = {}
    far = lambda f, w: math.dist(f["at"], ((w["box"][0] + w["box"][2]) / 2, (w["box"][1] + w["box"][3]) / 2))
    for exact in (True, False):
        for i, want in enumerate(wants):
            if i in pairs or want["kind"] == "none":
                continue
            good = [f for f in left if (inside(f["at"], grown(want["box"], NEAR)) and not wrong_in(want, f) if exact else inside(f["at"], grown(want["box"], 6)))]
            if good:
                pairs[i] = min(good, key=lambda f: far(f, want))
                left.remove(pairs[i])
    for i, want in enumerate(wants):
        if want["kind"] == "none":
            continue
        got = pairs.get(i)
        if got is None or got.get("kind") and got.get("value") is None:  # words that are kept as a size without a value say nothing
            out.append(("missed", want, "" if got is None else "its number has no value", bool(got), None))
            continue
        why, doubts = wrong_in(want, got), [d for d in got["doubts"] if d[0] not in loose]
        state = "wrong" if why else "marked" if doubts else "right"
        out.append((state, want, why or "; ".join(d[1] for d in doubts), bool(doubts), is_tied(want, got)))
    for f in left:
        if f.get("about") != "other":  # a note that is only told is no size
            out.append(("invented", None, f"{f.get('kind') or f.get('about')} {f['text']}", bool(f["doubts"]), None))
    if not out:  # a trap, and nothing fell into it
        out.append(("right", None, "", False, None))
    return out


def in_row(some, box, turn, high):
    """Those that stand in a row of words at this angle, and not in the row beside it: a box around slanted words takes in both."""
    x, y, a = (box[0] + box[2]) / 2, (box[1] + box[3]) / 2, math.radians(turn)
    return [t for t in some if abs((t["at"][0] - x) * math.sin(a) + (t["at"][1] - y) * math.cos(a)) <= high]


def letters(want, texts, box):
    """(is each letter there, the signs that are not). `want`: the words of the row; `texts`: what the reader has read there."""
    here = sorted((t for t in texts if inside(t["at"], box)), key=lambda t: (round(t["at"][1]), t["at"][0]))
    got = "".join(plain(t["text"]) for t in here)
    asked = plain(want)
    lost = [c for c in dict.fromkeys(asked) if got.count(c) < asked.count(c) and c not in "/|"]  # a bar is a line and no letter
    return not lost and len(got) <= len(asked), lost
