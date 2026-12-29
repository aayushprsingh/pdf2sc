"""Input that is damaged on purpose (#314): the true answer of the slices before, with one fault in it, as a slice before could make it.

    wrong     one number says something else than the sheet (a digit read wrongly)
    missing   one number is not there (a text that was lost)
    view      one view too many (something that is no view was taken for one)

The slice must ask or mark then, and never be silently wrong. Which size or which view is damaged follows from the name of the sheet,
so each run damages the same. Shares no code with the crate. Original code, no packages.
"""

import math
import zlib

import judge
import true_input

DRAWN = ("length", "diameter", "radius")  # a number of these is as long as something in its view


def pick(name, some):
    return some[zlib.crc32(name.encode()) % len(some)] if some else None


def rows_of(text):
    """The lines of the text, and the line of each number."""
    rows = text.splitlines()
    return rows, [i for i, row in enumerate(rows) if row.startswith("number ")]


def wrong(labels, text, name):
    """One drawn number says a third more or a quarter less: far enough that no rounding explains it."""
    kept = true_input.numbers_of(labels)
    # A size that the sheet itself has wrong (the style `contradicting`) is not taken: the damage could repair it.
    drawn = [n for n, i in enumerate(kept) if labels["sizes"][i]["kind"] in DRAWN and labels["sizes"][i]["value"] and "drawn" not in labels["sizes"][i]]
    n = pick(name, drawn)
    if n is None:
        return None
    rows, at = rows_of(text)
    words = rows[at[n]].split()
    value = float(words[7])
    words[7] = repr(round(value * (1.3333 if zlib.crc32(name.encode()) & 1024 else 0.75), 4))
    rows[at[n]] = " ".join(words)
    return {"text": "\n".join(rows) + "\n", "size": kept[n], "kept": kept}


def missing(labels, text, name):
    """One drawn number is not there."""
    kept = true_input.numbers_of(labels)
    drawn = [n for n, i in enumerate(kept) if labels["sizes"][i]["kind"] in DRAWN]
    n = pick(name, drawn)
    if n is None:
        return None
    rows, at = rows_of(text)
    del rows[at[n]]
    return {"text": "\n".join(rows) + "\n", "size": kept[n], "kept": kept[:n] + kept[n + 1:]}


def view(labels, text, name):
    """One view more: the half of a true view with the room beside it, or a box around the title block. It stands in no line."""
    luck = zlib.crc32(name.encode())
    blocks = [o["box"] for o in labels["others"] if o["kind"] == "title block"]
    if luck % 3 == 0 and blocks:
        box = blocks[0]
    else:
        left, top, right, bottom = labels["views"][luck % len(labels["views"])]["box"]
        box = [left - 70, top - 10, (left + right) / 2, bottom + 10] if luck % 2 else [(left + right) / 2, top - 70, right + 10, bottom + 10]
    rows = text.splitlines()
    last = max(i for i, row in enumerate(rows) if row.startswith("view "))
    rows.insert(last + 1, "view " + " ".join(f"{n:.3f}" for n in box) + " 0")
    return {"text": "\n".join(rows) + "\n", "kept": true_input.numbers_of(labels)}


DAMAGES = {"wrong": wrong, "missing": missing, "view": view}


def state(how, hurt, true, tie, got, i):
    """The state of a size on a damaged sheet. The number that was made wrong is right only with a mark: who is sure of it hands a
    wrong number on in silence, at whichever place."""
    now = judge.state(true, tie, got["places"])
    if how == "wrong" and i == hurt["size"] and now == "right":
        return "WRONG"
    return now


def lost_state(hurt, labels, got):
    """Does the slice say that a place has no number, for the size that was taken away? `asked`, or `WRONG` when nothing says so."""
    true = labels["sizes"][hurt["size"]]
    measures = true.get("measures") or {}
    # A note that lost its first row says so at the numbers that are left of it.
    if any("row-lost" in tie["doubts"] for tie in got["ties"].values()) and "circle" in measures:
        return "asked"
    for p in got["bare"]:
        place = got["places"][p]
        if "circle" in measures:
            if "round" in place and math.dist(place["round"][:2], measures["circle"][:2]) <= judge.SMALL:
                return "asked"
        elif judge.is_at(true, place):
            return "asked"
    return "WRONG"
