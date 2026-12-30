"""Compares what the reader found on a tolerance sheet with what each of its boxes knows (#301). It shares no code with the reader.

A box is one of these:
    right    value, both limits, unit, count and the place that the tolerance comes from are right, and nothing asks
    marked   the same, and the size says "check this"
    asked    not right, but the size, or the general note, asks: a person looks
    missed   no size was found there
    other    a number of it, or of the words beside it, was taken for a size of its own or for the tolerance of another size, and nothing asks
    wrong    another value, other limits or none, and nothing asks: the worst
Original code, no packages.
"""

STATES = ("right", "marked", "asked", "missed", "other", "wrong")
SILENT = ("other", "wrong")


def alike(a, b):
    if a is None or b is None:
        return a is b
    return abs(a - b) <= 1e-6 * max(1, abs(a), abs(b))


def plain(words):
    return "".join(words.split()).upper()


def middle(corners):
    return sum(p[0] for p in corners) / len(corners), sum(p[1] for p in corners) / len(corners)


def inside(corners, box, room=0.0):
    x, y = middle(corners)
    return box[0] - room <= x <= box[2] + room and box[1] - room <= y <= box[3] + room


def said(size):
    """What the reader says of one size, in a few words."""
    holds, value = size["holds"], size["value"]
    if value is None:
        return f"\"{size['text']}\" without a value"
    if holds.get("upper") is not None:
        limits = f"{value + holds['lower']:.6g} to {value + holds['upper']:.6g}"
        return f"{value:g}, {limits}" + (f" from the note {holds['by']}".rstrip() if holds["from"] == "note" else "")
    if holds["from"] == "fit":
        return f"{value:g} with the fit {holds['fit']}"
    return f"{value:g}, " + {"reference": "for reference", "basic": "basic"}.get(holds["from"], "no tolerance")


def limits_of(size):
    holds, value = size["holds"], size["value"]
    if value is None or holds.get("upper") is None:
        return None, None
    return value + holds["upper"], value + holds["lower"]


def wrong_with(size, truth, found):
    """What is not right about it, or nothing."""
    unit = found["unit"]
    upper, lower = limits_of(size)
    comes, wanted = size["holds"]["from"], truth["source"]
    words = plain(" ".join(size["words"]))
    if size["kind"] != truth["kind"]:
        return f"read as a {size['kind']}"
    if truth["kind"] != "angle" and unit != truth["unit"]:
        return f"read in {unit}"
    if size["value"] is None:
        return "no value"
    if truth["value"] is None:
        if not (truth["lower"] - 1e-6 <= size["value"] <= truth["upper"] + 1e-6):
            return "another value"
    elif not alike(size["value"], truth["value"]):
        return "another value"
    if size["count"] != truth["count"]:
        return f"{size['count']} times, not {truth['count']}"
    if wanted in ("max", "min"):
        if comes != "none":
            return f"it got a tolerance beside its {wanted.upper()}"
        return None if wanted.upper() in words else f"nothing says {wanted.upper()}"
    if wanted == "basic" and any("basic" in d.lower() for d in size["doubts"]):
        return None  # it says so in a question
    if wanted in ("reference", "basic"):
        return None if comes == wanted else f"nothing says that it is {'for reference' if wanted == 'reference' else 'basic'}"
    if wanted == "fit" and not (size["holds"].get("fit") == truth["fit"] or plain(truth["fit"]) in words):
        return "the fit is not named"
    if not alike(upper, truth["upper"]) or not alike(lower, truth["lower"]):
        return "no tolerance" if upper is None else "a tolerance that is not there" if truth["upper"] is None else "other limits"
    if wanted == "note" and truth["upper"] is None and plain(truth["table"]) not in plain(found["general"]["standard"] or ""):
        return f"nothing says that {truth['table']} holds"
    if wanted in ("size", "note") and truth["upper"] is not None and comes != wanted:
        return "the tolerance comes from another place"
    return None


def note_is_asked(found):
    """Does the reader ask about the general note?"""
    general = found["general"]
    return bool(general["questions"] or general["angles"] or found["loose"])


def threads(box, found):
    """A thread is right when its words and its class are there."""
    mine = [n for n in found["notes"] if inside(n["corners"], box["place"])]
    words = plain(box["words"])
    for count in ("4X",):
        words = words.removeprefix(count)
    for n in mine:
        if n["about"] == "thread" and words in plain(n["text"]) and n["count"] == box["count"]:
            return ("marked" if n["marked"] else "right"), f"thread \"{n['text']}\"", n["doubts"]
    sizes = [s for s in found["sizes"] if inside(s["corners"], box["place"])]
    if not mine and not sizes:
        return "missed", "nothing found", []
    first = (mine or sizes)[0]
    asks = any(n["marked"] for n in (*mine, *sizes))
    return "asked" if asks else "wrong", f"read as \"{first['text']}\", {first.get('count')} times", first["doubts"]


def judge(box, found, taken):
    """(state, what the reader says, its doubts). `taken`: sizes of other boxes in the same place, by their number."""
    if box["source"] == "thread":
        return threads(box, found)
    here = [i for i, s in enumerate(found["sizes"]) if inside(s["corners"], box["place"]) and i not in taken]
    mine = [i for i in here if inside(found["sizes"][i]["corners"], box["area"], 3)]
    if not mine:
        if here:
            size = found["sizes"][here[0]]
            return ("asked" if size["marked"] else "other"), f"only {said(size)}, from other words", size["doubts"]
        left = [f"\"{t['text']}\": {t['why']}" for t in found["left"] if inside(t["corners"], box["area"], 3)]
        return "missed", "no size; " + ("; ".join(left) or "nothing says so"), []
    ways = {i: wrong_with(found["sizes"][i], box, found) for i in mine}
    best = min(mine, key=lambda i: (ways[i] is not None, i))
    size, why = found["sizes"][best], ways[best]
    more = [found["sizes"][i] for i in here if i != best]
    marked, doubts = size["marked"], list(size["doubts"])
    if "depth" in box and why is None:
        words = plain(box["depth"][1])
        deep = [n for n in found["notes"] if n["about"] == "depth" and inside(n["corners"], box["place"])]
        its = [n for n in deep if words in plain(n["text"])]
        marked = marked or any(n["marked"] for n in deep)
        doubts += [d for n in deep for d in n["doubts"]]
        if not its:
            why = "the depth has lost its tolerance" if deep else "its depth is not read"
    text = said(size) + (f"; {why}" if why else "")
    if more:
        text += "; and also " + ", ".join(said(s) for s in more)
    if why is None and "asks" in box and not marked:
        return "wrong", f"{text}; it has to ask: {box['asks']}", doubts
    if why is None and not more:
        return ("marked" if marked else "right"), text, doubts
    # A size that nobody has drawn has to ask by itself: a mark at the right one beside it does not say that it is wrong.
    if any(not s["marked"] for s in more):
        return "other", text, doubts
    if marked or more:
        return "asked", text, doubts + [d for s in more for d in s["doubts"]]
    if box["source"] == "note" and note_is_asked(found):
        return "asked", f"{text}; the general note is asked", [f"{q['text']}: {q['why']}" for q in found["general"]["questions"]]
    # A number of the box, or of the words beside it, that is the value or the limit of something else.
    return ("other" if box.get("trap") and why == "a tolerance that is not there" else "wrong"), text, doubts


def sheet(known, found):
    """[(box, state, what the reader says, doubts)] of one sheet."""
    out = []
    if "refused" in found:
        return [(b, "missed", f"the sheet is refused: {found['refused']}", []) for b in known["boxes"]]
    for box in known["boxes"]:
        others = [b["area"] for b in known["boxes"] if b is not box and b["place"] == box["place"]]
        taken = {i for i, s in enumerate(found["sizes"]) if any(inside(s["corners"], a, 3) for a in others)}
        out.append((box, *judge(box, found, taken)))
    return out
