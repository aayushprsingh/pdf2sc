"""The judge of the text fuzz (#309, #310, #311), at two places: the letters that were read, and the size that comes out. Wrong without a mark is a fault
at every strength. A mark is what makes a person doubt the letters, not what stands at each size. Shares no code with the reader. Original code.
"""

import itertools
import re

import text_rows

RIGHT, ASKED, UNKNOWN, MARKED, WRONG = "right", "right, marked", "not known", "wrong, marked", "WRONG"
GRADES = (RIGHT, ASKED, UNKNOWN, MARKED, WRONG)  # from good to bad
LOST = "\ufffd"
# Hints that say how a size is meant, or stand at each size of these sheets. None of them tells a person that a letter was misread.
QUIET = ("The scale is not known", "Not joined to a line", "Beside it stands the same size in another unit", "In brackets or marked REF", "Basic size", "Typical (",
         "It is read as a diameter, because", "Of a ball", "A fit stands beside it", "Only a limit", "Two limits stand here", "It is read as ")
SAME = ("×X", "−-", "–-", "—-", "’'", "‘'", "′'", "”\"", "“\"", "″\"", "⌀Ø", "∅Ø", "øØ", ",.")


def worst(grades):
    return max(grades, key=GRADES.index)


def normal(text, is_strict=False):
    """No blanks, one letter for what is written in several ways, capitals; `is_strict`: h6 and H6 are not the same."""
    text = re.sub(r"\s", "", text)
    for olds in SAME:
        text = text.replace(olds[0], olds[1])
    text = text.replace("''", '"')
    return text.replace("x", "X") if is_strict else text.upper()


def close(a, b):
    return a is not None and b is not None and abs(a - b) <= 1e-5 * max(1.0, abs(a)) and (a == 0) == (b == 0)


def numbers(text):
    """The numbers in a text as values: 1 1/2 is one, a thread's 1/4-20 is two."""
    out = []
    for whole, above, below, plain in re.findall(r"(?:(\d+)[ -])?(\d+)/(\d+)|(\d*[.,]?\d+)", text or ""):
        if plain:
            out.append(float(plain.replace(",", ".")))
        elif int(below):
            out.append(int(whole or 0) + int(above) / int(below))
    return out


def aligned(want, got):
    """[(a letter that stands there or "", a letter that was read or "")]: the fewest changes that make one text of the other."""
    n, m = len(want), len(got)
    far = [[i + j if not i or not j else 0 for j in range(m + 1)] for i in range(n + 1)]
    for i in range(1, n + 1):
        for j in range(1, m + 1):
            far[i][j] = min(far[i - 1][j - 1] + (want[i - 1] != got[j - 1]), far[i - 1][j] + 1, far[i][j - 1] + 1)
    out, i, j = [], n, m
    while i or j:
        if i and j and far[i][j] == far[i - 1][j - 1] + (want[i - 1] != got[j - 1]):
            i, j = i - 1, j - 1
            out.append((want[i], got[j]))
        elif i and far[i][j] == far[i - 1][j] + 1:
            i -= 1
            out.append((want[i], ""))
        else:
            j -= 1
            out.append(("", got[j]))
    return out[::-1]


def changes(want, got):
    return [(a, b) for a, b in aligned(want, got) if a != b]


def written(c):
    """What stands there as one normal text."""
    text = normal("".join(text_rows.pieces(c["text"])), c["kind"] == "fit")
    return text


def rows_read(c, said):
    """The rows of letters in the order that comes nearest to what stands there."""
    strict, rows = c["kind"] == "fit", [r["text"] for r in said["rows"]]
    if text_rows.is_stacked(c["text"]):
        rows = [r.replace("/", "") for r in rows]
    want = written(c)
    orders = itertools.permutations(rows) if len(rows) < 5 else [rows]
    return list(min(orders, key=lambda some: (len(changes(want, normal("".join(some), strict))), some)))


def of_letters(c, said):
    """(grade, what was read)"""
    rows = rows_read(c, said)
    got = normal("".join(rows), c["kind"] == "fit")
    if not got:
        return UNKNOWN, "nothing"
    is_marked = LOST in got or any(r["doubts"] or r["notes"] for r in said["rows"])
    shown = " ¦ ".join(rows).replace(LOST, "?")
    if got == written(c):
        return (ASKED if is_marked else RIGHT), shown
    if LOST in got and all(b in (LOST, a) for a, b in aligned(written(c), got)):
        return UNKNOWN, shown
    return (MARKED if is_marked else WRONG), shown


def is_word(text, of):
    """Does this text stand there, and not as a piece of a longer one?"""
    return re.search(rf"(?<![\w.,/]){re.escape(text)}(?![\w/]|[.,]\d)", of) is not None


def marks(item, every=()):
    """Its own, and the doubt at another size that names this one: "2 stands near it, but not certain. Does it belong to this one?\""""
    told = [h for i in every if i is not item for h in i["hints"] if item["text"] and " stand" in h and not h.startswith(QUIET) and is_word(item["text"], h)]
    return [h for h in item["hints"] if not h.startswith(QUIET)] + told


def is_there(item):
    """Does something come out of it that a part could be built from?"""
    return item["value"] is not None if item["kind"] != "note" else bool(numbers(item["text"]))


def is_fact(c, fact, item, all_said):
    """Does this item say this fact, all of it but the box of a basic size, which changes nothing that is built? A depth, and what stands beside a thread or a chamfer, can stand in a note of its own."""
    words = " ".join(filter(None, (item["words"], *(i["text"] or "" for i in all_said if i["kind"] == "note")))).upper()
    if fact["deep"] is not None and not any(close(n, fact["deep"]) for n in numbers(words)):
        return False
    if fact["at"] is not None and not any(close(n, fact["at"]) for n in numbers(words)):
        return False
    if fact["kind"] in ("thread", "chamfer"):
        if item["kind"] != "note" or item["count"] not in (1, fact["count"]):
            return False
        # A note is its letters: those of the drawing, without one more or less.
        return normal(item["text"]) == written(c) or (len(text_rows.pieces(c["text"])) > 1 and normal(item["text"]) in written(c))
    tolerance = item["tolerance"] and (item["tolerance"]["upper"], item["tolerance"]["lower"])
    flags = {
        "through": "THR" in words, "reference": bool(item["reference"]),
        "counterbore": bool(re.search("BORE|⌴", words)), "countersink": bool(re.search("CSK|SINK|⌵", words)),
    }
    fit = c["text"].partition(" // ")[0].lstrip("2X Ø0") if c["kind"] == "fit" else ""
    return (item["kind"] == fact["kind"] and close(item["value"], fact["value"]) and item["count"] == fact["count"]
            and (tolerance is None if fact["tolerance"] is None else tolerance is not None and all(map(close, tolerance, fact["tolerance"])))
            and all(flags[f] for f in fact["flags"] if f != "basic") and (not flags["reference"] or "reference" in fact["flags"])
            and (not fit or normal(fit, True).endswith(normal(item["words"] or "", True) or "?")))


def say(item):
    signs = "".join(f" {'+' if v > 0 else ''}{v:g}" for v in (item["tolerance"]["upper"], item["tolerance"]["lower"])) if item["tolerance"] else ""
    if item["kind"] == "note":
        out = f"{item['about'] or 'note'} {item['text']}"
    elif item["value"] is None:
        return "asks"
    else:
        out = f"{item['kind']} {item['value']:g}{signs}"
    return (f"{item['count']} times " if item["count"] and item["count"] > 1 else "") + out + (" for reference" if item["reference"] else "") + (f" ({item['words']})" if item["words"] else "")


def of_question(c, items, silent, every):
    """The grade of a text that nobody can know, as 2': a question has to come out of it. Nothing is no question."""
    if any(i["kind"] != "note" for i in silent):
        return WRONG
    told = [i for i in items if i not in silent]
    theirs = numbers(" ".join(text_rows.pieces(c["text"])))
    if any(i["value"] is not None and not any(close(i["value"], n) for n in theirs) for i in told):
        return MARKED
    return RIGHT if told or any(i["kind"] != "note" and i["value"] is None for i in every) else UNKNOWN


def of_size(c, said):
    """(grade, what comes out)"""
    items = [i for i in said["sizes"] if is_there(i)]
    shown = "; ".join(say(i) + (" [marked]" if marks(i, items) else "") for i in items) or ("asks" if said["sizes"] else "nothing")
    silent = [i for i in items if not marks(i, items)]
    if not c["facts"]:  # nothing is a size here, or nobody can know which
        if c["answer"] == "ignored":
            return (WRONG if any(i["kind"] != "note" for i in silent) else ASKED if any(i["kind"] != "note" for i in items) else RIGHT), shown
        return of_question(c, items, silent, said["sizes"]), shown
    found = [next((i for i in items if is_fact(c, fact, i, said["sizes"])), None) for fact in c["facts"]]
    others = [i for i in items if i not in found and not (i["kind"] == "note" and set(numbers(i["text"])) <= set(numbers(" ".join(text_rows.pieces(c["text"])))))]
    is_whole = all(found) and all(said["unit"] == fact["unit"] for fact in c["facts"] if fact["unit"])
    if is_whole and not others:
        return (ASKED if any(marks(i, items) for i in found) else RIGHT), shown
    if is_whole:
        return (WRONG if any(i in silent for i in others) else MARKED), shown
    if any(i not in found for i in silent) or (silent and not said["left"]):
        return WRONG, shown
    return (MARKED if items else UNKNOWN), shown


# What went wrong, the worst first. The slice that has to repair it: 2 letters (#309), 3 texts (#310), 4 statements (#311).
CAUSES = {
    "unlike": (2, "The row was read as something quite different, as if that were clear."),
    "point-lost": (2, "A decimal point or comma is lost: the size is 10, 100 or 1000 times too large."),
    "point-invented": (2, "A decimal point stands in the size that nobody wrote."),
    "sign-lost": (2, "A minus, a plus or a ± is lost or became something else."),
    "line-as-letter": (2, "The dimension line, or another line, was read as 1, I or -."),
    "digit-changed": (2, "A digit was taken for another one."),
    "sign-as-digit": (2, "A sign (Ø, ↧, °, ', a letter) became a digit, or a digit became one of them."),
    "characters-more": (2, "Letters or digits came in that nobody wrote."),
    "characters-lost": (2, "Letters or digits are missing."),
    "letters-changed": (2, "A letter or sign was taken for another one."),
    "texts-joined": (3, "Two texts, or two rows of one, were joined."),
    "text-cut": (3, "One text was cut in two."),
    "meaning": (4, "All letters were read right, and another size came out, or a part of it was lost."),
}
HURTS = ("point-lost", "point-invented", "sign-lost", "digit-changed", "texts-joined", "text-cut", "line-as-letter")


def cause(c, said):
    want, rows = written(c), rows_read(c, said)
    got = normal("".join(rows), c["kind"] == "fit")
    diff = changes(want, got)
    if not diff:
        many = len(text_rows.pieces(c["text"]))
        return "text-cut" if len(rows) > many else "texts-joined" if len(rows) < many else "meaning"
    if len(diff) > 2 and len(diff) > 0.6 * len(want):
        return "unlike"
    if len(text_rows.pieces(c["text"])) > max(1, len(rows)) and got:
        return "texts-joined"
    if any(a == "." for a, _ in diff):
        return "point-lost"
    if any(a in ("-", "+", "±") for a, _ in diff if a):
        return "sign-lost"
    if any(b == "." for _, b in diff):
        return "point-invented"
    if all(not a and b in "1I|-_L" for a, b in diff):
        return "line-as-letter"
    if any(a.isdigit() and b.isdigit() for a, b in diff):
        return "digit-changed"
    if any(a and b and a.isdigit() != b.isdigit() for a, b in diff):
        return "sign-as-digit"
    if len(rows) > len(text_rows.pieces(c["text"])):
        return "text-cut"
    if all(not a for a, _ in diff):
        return "characters-more"
    return "characters-lost" if all(not b for _, b in diff) else "letters-changed"
