"""The worst faults of the text fuzz in plain words, and up to where a size can be trusted (#309, #310, #311): for text_table.py. The patterns and what
each needs are written by hand, the numbers come from the runs. Original code, no packages.
"""

import collections

import fuzz
import text_fuzz
import text_judge
from text_judge import GRADES, RIGHT, WRONG


def of(*pairs):
    """Is one of these changes in it? "0>8": 0 became 8; "5>": it is lost; ">.": it came in."""
    want = {tuple(p.split(">")) for p in pairs}
    return lambda c, diff: bool(want & set(diff))


def lost_digit(c, diff):
    return any(a.isdigit() and not b for a, b in diff)


# (does it fit, what happens, what it needs, slice). A fault counts at the first one that fits.
PATTERNS = [
    (lambda c, diff: c["cause"] == "unlike" and c["size"][0] == WRONG, "A row broken into crumbs gives sizes such as 4 or 1. Some of them carry no mark.",
     "When most of a sheet's rows cannot be read, no crumb may be a size by itself: say that the sheet, or this place, cannot be read.", 3),
    (lambda c, diff: c["cause"] == "unlike" and c["way"] == "upright", "An upright row is read from the wrong side, or as other letters, without a doubt at the letters.",
     "Read an upright row from both sides and keep the better one; when both are poor, mark it.", 3),
    (lambda c, diff: c["cause"] == "unlike" and c["way"] == "slanted", "A slanted row falls into single letters, and those are read as if they stood level.",
     "Find the slant of the row from its line and turn it level before the letters are read.", 3),
    (lambda c, diff: c["cause"] == "unlike", "A level row is read as something quite different without a doubt at the letters.",
     "Letters far from every known shape have to say so, also when all of them fit equally badly.", 2),
    (of("0>8", "Ø>8"), "A zero with a slash inside, or a Ø, is read as 8: 0,5 becomes 8,5.", "Teach the zero with a slash and the one with a dot; ask when 0, 8 and Ø are close to each other.", 2),
    (of("Ø>0"), "In a narrow font Ø is read as 0: a diameter becomes a length, and Ø20 becomes 020.", "A 0 before a whole number, or two before a point (00.25), is no way to write a size: ask whether it is Ø.", 3),
    (lambda c, diff: "/" in c["text"] and text_judge.changes(text_judge.written(c), "".join(c["read"]).replace(" ", "")) and any(a == "1" and not b for a, b in diff) and c["kind"] in ("fraction", "feet and inches"),
     "A stacked fraction loses its numerator: 1/2 becomes 2.", "A bar with nothing above it is a fraction that was not read: mark the number below it.", 3),
    (of("±>+"), "± is read as +.", "Look for the stroke below each +; a + with one number and no second limit is a doubt.", 2),
    (of("'>°", "\">°", "'>\""), "The sign of minutes or inches is read as °, or ' as \": 45° ±30' becomes ±30°.", "Compare the sign with the ° in the same row: a ring has a hole. Without a hole it is no °.", 2),
    (of("'>1", "'>", "°>", "\">"), "A sign ', \" or ° is lost or becomes a 1: 2' becomes 2 or 21, and 30°15' becomes 3015.", "A small part high beside a digit that is not read has to mark the number.", 2),
    (of("↧>7"), "The depth sign ↧ is read as 7: a hole .50 deep becomes 7.50.", "Teach ↧ beside 7 as the signs of #311 are; a 7 that stands wider than the digits beside it is a doubt.", 2),
    (of("B>8", "B>Ø", "C>G"), "A letter of a thread's name changes: UNC-2B becomes UNC-28.", "Hold the thread against the form of its standard name (series, class with A or B) and ask when it does not fit.", 4),
    (of(".>", ",>"), "The decimal point is lost: .500 becomes 500.", "Look for a point before the first digit also in slanted letters; a size far larger than the others on the sheet is a doubt.", 2),
    (lambda c, diff: lost_digit(c, diff) and c["line"] == "touching", "A digit that touches the dimension line is lost, the others stay: 45° becomes 4 °.", "What touches a line and is taken away with it leaves a hole in the row: mark the row.", 3),
    (lost_digit, "A digit is lost without a word: (Ø12) becomes (Ø2).", "A gap as wide as a digit inside a number is a doubt, also when a stroke stands in it that is not read.", 2),
    (of("6>±", "6>É", "6>G", "6>E"), "6 becomes another sign: Ø160 becomes Ø1±0.", "A ± inside a number, before a 0 alone or before a letter, is a doubt.", 2),
    (of("Ø>@", "Ø>#", "Ø>$", "Ø>P", "Ø>("), "Ø is read as @, #, $ or p.", "None of these stands before a number on a drawing: read it as Ø with a mark.", 2),
    (of("5>S", "1>I", "1>/", "1>L", "0>O", "9>O", "2>Z", "4>L"), "A digit is read as a letter: R5 becomes RS, .010 becomes .OIO.", "A letter between digits, or after R or Ø, is a digit that was misread: read it as the digit, with a mark.", 3),
    (lambda c, diff: any(a in "+-±" and a for a, _ in diff), "A plus or a minus of a tolerance is lost.", "A stack of two limits with one sign missing is a doubt.", 3),
    (lambda c, diff: c["cause"] in ("text-cut", "texts-joined"), "One text is cut in two, or two are joined.", "Hold two parts together when their distance is that of two letters of the row, and ask when it is near the limit.", 3),
]


def weight(group):
    """A wrong size without a mark counts most; a wrong letter that the size catches much less."""
    return 10 * group["size"] + group["letters"]


def worst(runs, most=15):
    """[(name of the run, results)] -> the worst patterns with their numbers; a fault without a pattern is counted too."""
    groups = collections.defaultdict(lambda: {"size": 0, "letters": 0, "clean": 0, "faces": collections.Counter(), "tests": []})
    for name, results in runs:
        for seed, steps, c, grade, shown in results:
            if grade != WRONG:
                continue
            diff = text_judge.changes(text_judge.written(c), text_judge.normal("".join(c["read"]), c["kind"] == "fit"))
            at = next((i for i, (fits, *_) in enumerate(PATTERNS) if fits(c, diff)), None)
            g, is_size = groups[at], c["size"][0] == WRONG
            g["size" if is_size else "letters"] += 1
            g["clean"] += not steps
            g["faces"][c["face"]] += 1
            dots = f", {c['dpi']} dpi" if "dpi" in c else ""
            g["tests"].append((not is_size, sum(s for _, s in steps), seed, f"{c['name']}{dots}, {fuzz.title(seed, steps)}: {shown}"))
    rest = groups.pop(None, {"size": 0, "letters": 0})
    return sorted(groups.items(), key=lambda x: (-weight(x[1]), x[0]))[:most], rest


def worst_text(runs):
    some, rest = worst(runs)
    out = []
    for n, (at, g) in enumerate(some, 1):
        _, says, needs, number = PATTERNS[at]
        faces = ", ".join(f"{face} {k}" for face, k in g["faces"].most_common(3))
        out += [f"{n}. **{says}** {g['size']} wrong sizes without a mark; {g['letters']} more at the letters only; {g['clean']} of all without any damage. Most in: {faces}.",
                f"   - Needs (slice {number}): {needs}", f"   - Mildest case: {min(g['tests'])[3].replace('|', '¦')}"]
    return "\n".join([*out, "", f"In no pattern of this list: {rest['size']} wrong sizes and {rest['letters']} more at the letters only."])


def share(results):
    """(right without a mark, wrong without a mark, all)"""
    n = collections.Counter(r[2]["size"][0] for r in results)
    return n[RIGHT], n[WRONG], sum(n[g] for g in GRADES)


def limit_in_words(grid, least=8):
    """From which height in pixels on can a size without a mark be trusted?"""
    def pixels(r):
        return r[2]["mm"] / 25.4 * r[2]["dpi"]
    small, cells = [r for r in grid if pixels(r) < least], collections.defaultdict(list)
    for r in grid:
        if pixels(r) >= least:
            cells[r[2]["mm"], r[2]["dpi"]].append(r)
    rates = {cell: right / (right + wrong) for cell, (right, wrong, _) in ((cell, share(some)) for cell, some in cells.items()) if right + wrong}
    low, high = min(rates.values()), max(rates.values())
    unknown = sum(r[2]["size"][0] == GRADES[2] for r in small) / max(1, len(small))
    out = f"Capitals of less than {least} pixels: {100 * unknown:.0f} % are not known. From {least} pixels on {100 * low:.0f} to {100 * high:.0f} % of the sizes without a mark are right, by height and dpi."
    better = [f"{mm} mm at {dpi} dpi" for (mm, dpi), rate in rates.items() if rate == 1]
    return out + (" **There is no height and no dpi from which on a size can be taken without a look**" if low < 1 else " No wrong size without a mark was found")\
        + (f"; none was wrong only at {', '.join(better)}." if low < 1 and better else ".")


def trusted(results, key, order, head):
    """How far can a size be trusted that comes without a mark? One row for each value of `key`, and what it says in words."""
    out, never = [f"| {head} | cases | sizes without a mark | of them right |", "|---|---|---|---|"], []
    for value in order:
        right, wrong, every = share([r for r in results if key(r[2]) == value])
        out.append(f"| {value} | {every} | {right + wrong} | {f'{100 * right / (right + wrong):.1f} %' if right + wrong else '-'} |")
        if right and not wrong:
            never.append(str(value))
    return "\n".join([*out, "", f"No wrong size without a mark: {', '.join(never) or 'nowhere'}."])
