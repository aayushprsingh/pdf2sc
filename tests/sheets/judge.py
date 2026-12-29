"""Is a built part the one of the sheet (#266)? It is compared with the truth that make.py writes: volume, box, middle of mass and each
hole. The part may stand another way than the truth, but it may not be its mirror image: that is what a misread projection makes,
with the same volume and the same box. Shares no code with the reader or the builder. Original code, no packages.
"""

import itertools

# From good to bad. "wrong, marked": another part, and at least one size says "check this". "wrong": another part, and nothing says so.
# "asked": right too, for a sheet that must not give a part in silence: there is none and a reason, or the size in question says "check this".
STATES = ("right", "asked", "marked", "question", "wrong, marked", "wrong")
SMALL = 1e-3  # mm
LIST = "tests/sheets/known.json"


def turns():
    """The 24 ways to set a part down: which axis each number comes from, and its sign. A mirror is none of them."""
    for order in itertools.permutations(range(3)):
        swaps = sum(order[i] > order[j] for i, j in ((0, 1), (0, 2), (1, 2)))
        for signs in itertools.product((1, -1), repeat=3):
            if signs[0] * signs[1] * signs[2] == (-1) ** swaps:
                yield lambda p, order=order, signs=signs: [s * p[k] for k, s in zip(order, signs)]


def close(a, b, off=SMALL):
    return all(abs(x - y) <= off for x, y in zip(a, b))


def is_the_part(measured, holes, truth):
    """`measured`, `holes`: what inspect.measure and inspect.holes of SolidCraft say."""
    if len(measured["bodies"]) != 1:
        return False
    (body,) = measured["bodies"]
    if not body.get("volume_mm3") or abs(body["volume_mm3"] - truth["volume_mm3"]) > 1e-6 * truth["volume_mm3"]:
        return False
    low, high = body["bbox"]["min"], body["bbox"]["max"]
    middle = [(a + b) / 2 for a, b in zip(low, high)]
    box = [b - a for a, b in zip(low, high)]
    half = [n / 2 for n in truth["box_mm"]]
    from_middle = lambda p: [a - b for a, b in zip(p, half)]
    mass = [a - b for a, b in zip(body["center_of_mass"], middle)]
    found = [([a - b for a, b in zip(h["center"], middle)], h["axis"], widths(h)) for h in holes["holes"]]
    for turn in turns():
        if not close([abs(n) for n in turn(truth["box_mm"])], box) or not close(turn(from_middle(truth["center_of_mass_mm"])), mass):
            continue
        right = [(turn(from_middle(h["from"])), turn(from_middle(h["to"])), h["diameter"]) for h in truth["holes_mm"]]
        if all(any(fits(r, f) for f in found) for r in right) and all(any(fits(r, f) for r in right) for f in found):
            return True
    return False


def widths(hole):
    """The diameters of a hole; its counterbore is a field of it."""
    wide = hole.get("counterbore")
    return [hole["diameter"], *([wide["diameter"]] if wide else [])]


def fits(right, found):
    """The same diameter, and on the same axis."""
    (a, b, d), (center, axis, wide) = right, found
    way = [y - x for x, y in zip(a, b)]
    long = sum(n * n for n in way) ** 0.5
    along = sum(x * y for x, y in zip(way, axis)) / long
    share = sum((c - x) * w for c, x, w in zip(center, a, way)) / long**2
    beside = [c - x - share * w for c, x, w in zip(center, a, way)]
    return abs(abs(along) - 1) < 1e-6 and close(beside, (0, 0, 0)) and any(abs(d - w) < SMALL for w in wide)


def state(measured, holes, truth, marks, errors=False, names_unit=True):
    """What came of a sheet. A table for three parts and an assembly have no volume in their truth: no part is right for them. `marks`: the sizes that ask to be checked. A sheet that names no unit has to have one at the unit, else it was guessed in silence."""
    must_ask = truth.get("must_ask")
    if not measured["bodies"]:
        return "asked" if must_ask else "question"
    if not names_unit and "drawing_unit" not in marks:
        return "wrong"
    if must_ask and not marks:
        return "wrong"
    if not errors and "volume_mm3" in truth and is_the_part(measured, holes, truth):
        return "asked" if must_ask else "marked" if marks else "right"
    return "wrong, marked" if marks else "wrong"


def row_of(known, name):
    """The row of a sheet in the list: its own, or the one of its whole style, "*/style", or of its part, "part/*"."""
    return next((known[n] for n in rows_for(name) if n in known), {})


def rows_for(name):
    part, style = name.split("/")
    return name, f"*/{style}", f"{part}/*"


def against(known, results, whole=True):
    """What does not agree with the list of known failures: a sentence for each. A wrong part without a mark is never known.
    `whole`: each sheet of the list has to be among the results."""
    used = {n for name in results for n in rows_for(name)}
    out = [f"{name}: in {LIST}, and no sheet of this test" for name in known if whole and name not in used]
    for name, (now, why) in results.items():
        # A row for a whole part or style is about the sheets that should give a part.
        listed = "asked" if now == "asked" and name not in known else row_of(known, name).get("is", "right")
        if listed not in STATES[:-1]:
            out.append(f"{name}: \"{listed}\" can not be a known failure")
        if now == "wrong":
            out.append(f"{name}: a WRONG part, and nothing says so. {why}")
        elif now != listed:
            better = listed in STATES and STATES.index(now) < STATES.index(listed)
            do = "is right now: take it out of" if now in STATES[:2] else f"is \"{now}\" now: change it in"
            if name not in known and listed != "right":
                do = f"stands for other sheets too: give this one a row of its own, \"{now}\", in"
            out.append(f"{name}: {'better' if better else 'worse'} than the list says: {now}, not {listed}. {why}"
                       + (f" Its row {do} {LIST}, in this pull request." if better else ""))
    return out


def table(results, parts, styles):
    """Part by style, and the counts, as Markdown."""
    rows = [f"| | {' | '.join(styles)} |", "|---" * (len(styles) + 1) + "|"]
    for part in parts:
        rows.append(f"| {part} | " + " | ".join(results.get(f"{part}/{style}", ("–",))[0] for style in styles) + " |")
    count = {s: sum(now == s for now, _ in results.values()) for s in STATES}
    said = f"{count['right']} right, {count['asked']} asked as they should, {count['marked']} marked, {count['question']} question, {count['wrong, marked'] + count['wrong']} wrong"
    return "\n".join(rows), f"{said} ({count['wrong']} of them without a mark), of {len(results)} sheets"
