"""The key of a sheet, damaged on purpose (#317): as if a slice before had made one fault. The slice must then ask or mark; a part
that is wrong without a mark is the worst fault. A part that is still right needs no mark: the damage did not reach it. Which size is hit follows from the name of the sheet, so that a run is
the same each time. Original code, no packages.
"""

import copy
import zlib


def pick(name, how, some):
    return some[zlib.crc32(f"{name}/{how}".encode()) % len(some)] if some else None


def wrong_size(good, name, turn):
    """One size has another value than the sheet: a quarter more."""
    valued = [n for n, r in enumerate(good["readings"]) if r["value"]]
    hit = pick(name, f"wrong size {turn}", valued)
    if hit is None:
        return None
    bad = copy.deepcopy(good)
    bad["readings"][hit]["value"] = round(good["readings"][hit]["value"] * 1.25, 6)
    return bad


def missing_size(good, name, turn):
    """One size is not there: no tie has it."""
    hit = pick(name, f"missing {turn}", list(range(len(good["ties"]))))
    if hit is None:
        return None
    bad = copy.deepcopy(good)
    del bad["ties"][hit]
    return bad


def extra_view(good, name, in_line):
    """One view too many: a box beside the views that holds nothing of the part, alone or in line with the first view."""
    bad = copy.deepcopy(good)
    first = good["views"][0]["area"]
    right = max(v["area"][2] for v in good["views"])
    high = first[3] - first[1]
    area = [right + 40, first[1], right + 40 + 0.8 * high, first[3]] if in_line else [30, 30, 110, 90]
    bad["views"].append({"area": area, "part": 0, "in_line": [0] if in_line else [], "doubts": []})
    if in_line:
        bad["views"][0]["in_line"].append(len(bad["views"]) - 1)
    bad["settled"]["scales"].append(good["settled"]["scales"][0])
    bad["settled"]["doubts"]["scales"].append([])
    return bad


def each(good, name):
    """(how it is damaged, the damaged key), a few for each sheet."""
    ways = [("wrong size 1", wrong_size(good, name, 1)), ("wrong size 2", wrong_size(good, name, 2)),
            ("missing size 1", missing_size(good, name, 1)), ("missing size 2", missing_size(good, name, 2)),
            ("view too many, alone", extra_view(good, name, False)), ("view too many, in line", extra_view(good, name, True))]
    return [(how, bad) for how, bad in ways if bad is not None]
