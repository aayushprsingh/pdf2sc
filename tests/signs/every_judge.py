"""The judge of the tiny tests of all signs (#311): what the reader said, held against the one right answer. Finish, weld, material and the like only
have to do no harm (what counts is the shape: https://github.com/mkinney/pdf2sc/issues/311#issuecomment-8201259932). Shares no code with the reader.
Original code.
"""

import collections
import re

import answers
import cases
import signs
from answers import NONE, RIGHT, UNSURE, WRONG
from every_page import cell_of
from finish_judge import UNKNOWN, worst

WORDS = {"counterbore": "⌴", "countersink": "⌵", "square": "□", "depth": "↧"}
SPACE = "·"  # a space in a text that was read
CHANGES = "ØRS□⌴⌵↧±+-#⌒⌳⌲.,⍆⍅"  # before a number they make another thing of it
CHANGES_BEHIND = "°'\"X.,"
NO_LETTER = "=<>~/\\©®¢£@«»_|[]{}*^:;™¥§"  # what is no letter, no digit and no part of a size
HOLDS = {"old-finish-f": "F", "detail-circle": "A", "section-arrows": "A", "datum-freedom": "X,Y", "centre-line": "CL", "grain-arrow": ""}
IN_THE_BOX = {"indicator-intersection": "BACD", "indicator-orientation": "BACD", "indicator-direction": "ABCD", "indicator-collection": "ABCD"}


def normal(text):
    for olds, new in (("×", "X"), ("−–—", "-"), ("’‘′", "'"), ("”“″", '"'), ("⌀∅", "Ø"), (" ", "")):
        for old in olds:
            text = text.replace(old, new)
    return text.upper()


def characters(text):
    return collections.Counter(ch for ch in text if ch.isalnum() and ch not in "Ø⌀" and not 0x2460 <= ord(ch) < 0x2500)


def inside(c):
    """The letters that a sign has in itself. They may come out, apart from the number."""
    name, way = c["sign"], c["way"]
    if not name:
        return ""
    if name in IN_THE_BOX:
        return IN_THE_BOX[name][way % 4]
    if name in answers.HOLDS:
        return normal(answers.HOLDS[name][way % len(answers.HOLDS[name])])
    return normal(signs.letters_in(name) or HOLDS.get(name) or answers.LETTERS.get(name) or signs.says(name, way) or "")


def itself(c):
    said = signs.says(c["sign"], c["way"]) if c["sign"] else ""
    return said if said and len(said) < 8 else inside(c)


def whole(c):
    """All that stands on the sheet, as normal text; `|` and the mark of a space part what is not one text."""
    rows = c["text"].replace("@", itself(c)).replace("\n", "|").replace(" ", SPACE)
    beside = "" if not c["near"] else c["sizes"][0] if c["part"] != "frame" else "40"
    return normal("|".join(filter(None, (rows, beside, itself(c) if not c["text"] else ""))))


def is_part(text, of):
    """Does this text stand there, with nothing lost that changes its number?"""
    for found in re.finditer(f"{SPACE}?".join(map(re.escape, text)), of):
        before, after = of[:found.start()].rstrip(SPACE)[-1:], of[found.end():].lstrip(SPACE)[:1]
        glued = of[found.start() - 1:found.start()].isdigit() or of[found.end():found.end() + 1].isdigit()
        if not glued and not (before and before in CHANGES) and not (after and after in CHANGES_BEHIND):
            return True
    return False


def is_of_the_sheet(mark, c):
    """Marks that do not speak of the sign: a text of these sheets has no dimension line, and at a square the reader asks on purpose."""
    return (mark == "NotJoined" and (c["part"] != "beside" or c["sizes"][0] != "40")) or (mark == "Word(Square)" and c["sign"] == "square")


def items_of(said, c):
    """[(text with its signs, is it shown as a size, the marks that speak of the sign, all marks, why it is left out)]"""
    out = []
    for s in said["sizes"]:
        text = "".join(WORDS.get(w, "") for w in s["words"]) + s["text"]
        text = f"{s['count']}X{text}" if s.get("count", 1) > 1 else text
        text = f"({text})" if s.get("reference") and "(" not in text else text
        upper, lower = s.get("tolerance") or (0, 0)
        text += f"±{upper:g}".replace("±0.", "±.") if upper and upper == -lower and "±" not in text else ""
        out.append((normal(text), True, [d for d, _ in s["doubts"]], ""))
    for n in said["notes"]:
        out.append((normal(n["text"]), n.get("about") == "depth", [d for d, _ in n["doubts"]], "a note"))
    out += [(normal(text), False, [], why) for text, why in said["left"]]
    return [(text, is_size, [m for m in marks if not is_of_the_sheet(m, c)], marks, why) for text, is_size, marks, why in out]


def digits(text):
    return re.sub(r"\D", "", text)


def holds(want, text):
    """Is this size in the text, and not as a piece of a longer number? The size of a counterbore or countersink is a diameter, and the
    reader may write its Ø where the sheet has none: ⌴Ø40 is ⌴40."""
    return any(holds_so(want, t) for t in {text, text.replace("⌴Ø", "⌴").replace("⌵Ø", "⌵")})


def holds_so(want, text):
    return re.search(rf"(?<![\d.,]){re.escape(want)}(?!\d)" if want[0].isdigit() else rf"{re.escape(want)}(?!\d)", text) is not None


def of_want(want, items, near):
    """One size that has to come out."""
    good = [i for i in items if holds(want, i[0])]
    if good:
        _, is_size, marks, _, why = good[0]
        if near and want == "40" and not any(i[1] for i in good):
            return WRONG  # the size 40 of the part is no size any more
        if not is_size and want[0] not in "±+-#" and why != "a note":
            return NONE
        return UNSURE if marks else RIGHT
    plain = [i for i in items if digits(want) and digits(want) in digits(i[0])]
    if any(i[1] and not i[2] for i in plain):
        return WRONG  # its number without its sign, or with another one
    if any(i[2] for i in plain):
        return UNSURE
    return NONE if plain or not near else WRONG  # a size 40 that is lost in silence


def of_pdf(c, said):
    """(grade, what was read, letters and digits that nobody wrote)"""
    if "refused" in said:
        return NONE, "refused: " + said["refused"], ""
    items, of, wanted = items_of(said, c), whole(c), [normal(want) for want in c["sizes"]]
    shown = "; ".join(f"{text} ({'size' if is_size else why}{', marked ' + ' '.join(every) if every else ''})" for text, is_size, _, every, why in items) or "nothing"
    grades = [of_want(want, items, c["near"]) for want in wanted]
    for text, is_size, marks, every, _ in items:
        if any(holds(want, text) or (is_size and digits(text) == digits(want)) for want in wanted):
            continue  # judged as the size that it is
        if is_size and not (c["part"] == "alone" and is_part(text, of)):
            grades.append(UNSURE if marks or "NotJoined" in every else WRONG)  # its own marks, not those of another text
        elif not is_size and characters(text) - characters(of):
            grades.append(UNSURE if UNKNOWN in text else WRONG)
    extra = "".join(sorted((characters("".join(i[0] for i in items)) - characters(of)).elements()))
    return worst(grades or [RIGHT]), shown, extra


def of_picture(c, said):
    if c["part"] in ("alone", "unlike"):
        door = cases.door(c["sign"])
        grade, shown = answers.JUDGES[door]({"sign": c["sign"], "way": c["way"], "trouble": c["trouble"], "turned": False}, said)
        got = "" if door == "symbol" or shown in ("nothing", "a stroke") else normal(shown)
        return grade, shown, "" if not got or answers.same(got, inside(c), False) else "".join(sorted((characters(got) - characters(inside(c))).elements()))
    rows = [r for r in said["rows"] if r["text"]]
    if not rows:
        return NONE, "nothing", ""
    shown = normal(answers.text_of(said).replace(" ", SPACE))
    of = c["sizes"][0] if c["part"] != "usual" else cell_of(c["text"]).replace("@", itself(c))
    # A digit in place of another one is no letter that the sign added.
    more = len(re.sub(r"[^\w]", "", shown)) > len(re.sub(r"[^\w]", "", normal(of)))
    extra = "".join(sorted((characters(shown) - characters(normal(of) + inside(c))).elements())) if more else ""
    if any(r["doubts"] or r["notes"] for r in rows) or UNKNOWN in shown:
        return UNSURE, f"{shown} (marked)", extra
    return RIGHT if is_right(c, shown) else WRONG, shown, extra


def is_right(c, shown):
    """Is the row of a picture what stands there?"""
    strict = c["sign"] in ("point", "comma")
    even = (lambda t: t) if strict else (lambda t: t.replace(",", "."))  # 12,5 and 12.5 are one number
    alone = (lambda t: "I" if t == "|" else t)
    quiet = harmless(c["sign"])
    parts = [even(alone(t)) for t in shown.split(SPACE)]
    parts = [p for p in ((t.strip(NO_LETTER) if quiet and t not in (inside(c), itself(c)) else t) for t in parts) if p]
    if quiet and not any(ch.isdigit() for ch in c["text"]) and not c["near"]:
        parts = [p for p in parts if p != "-"]
    own = {even(normal(itself(c))), even(inside(c)), even(inside(c)).strip(NO_LETTER)} - {""}
    if c["part"] != "usual" and c["sizes"][0] == "40":
        if c["sign"].startswith("word-") or c["sign"] in ("common-zone", "datum-freedom"):  # words of their own: a lost space is no fault
            return "".join(parts).replace("]", "") in {"40", *(t for own_ in own for t in (f"40{own_}", f"{own_}40"))}
        if c["sign"].startswith("circled-") and "".join(parts) in {f"40{t}" for t in own if t and not t.isalnum()}:
            return True  # 40Ⓕ without its space says the same
        return "40" in parts and all(p == "40" or p in own or any(answers.same(p, t, False) for t in own) for p in parts) and parts.count("40") == 1
    if c["part"] != "usual":
        return "".join(parts) == even(normal(c["sizes"][0]))
    text = cell_of(c["text"])
    allowed = {even(normal(text.replace("@", t))) for t in (*own, *([""] if quiet else []))}
    return "".join(parts) in allowed


def harmless(name):
    """A sign that says nothing about the shape: it may be put aside in silence."""
    return bool(name) and signs.rows()[name]["at_a_number"].startswith("no") and signs.rows()[name]["family"] not in ("digit", "letter")


JUDGES = {"pdf": of_pdf, "picture": of_picture}


def is_misread(c, extra):
    """Was a sign that is no letter read as a letter or a digit?"""
    return bool(c["sign"]) and signs.rows()[c["sign"]]["family"] not in ("digit", "letter") and bool(extra)


def right(c):
    """What is right for a case, in words, for a red line."""
    if c["door"] == "picture":
        if c["part"] in ("alone", "unlike"):
            return answers.right({"door": cases.door(c["sign"]), "sign": c["sign"], "way": c["way"], "trouble": c["trouble"]})
        of = c["sizes"][0] if c["part"] != "usual" else cell_of(c["text"]).replace("@", itself(c))
        return f"the row {of}, without a mark{'; the sign may be put aside in silence' if harmless(c['sign']) else ''}"
    if c["sizes"]:
        return f"the size{'s' if len(c['sizes']) > 1 else ''} {', '.join(c['sizes'])}, without a mark; no other size, and no letter or digit that nobody wrote"
    return f"no size{f'; {itself(c)} may come out as what it is' if itself(c) else ''}, and no letter or digit that nobody wrote"
