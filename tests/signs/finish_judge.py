"""The judge of the surface sign and its look-alikes (#311): what the reader said to a tiny sheet, held against the one right answer. Shares no
code with the reader. Original code.
"""

import collections

from answers import GRADES, NONE, RIGHT, UNSURE, WRONG
from finish_cases import IS

FINISH = "at a surface sign"  # the reason that the reader gives for a number that it leaves out
BY_WORDS = "finish"  # the same when the words of the text say it: Ra 3.2, 63 RMS
WORDS = {"counterbore": "⌴", "countersink": "⌵", "square": "□"}
ITSELF = {"tick": "✓", "square-root": "√"}  # a font can name them; then they are what they are
UNKNOWN = "\ufffd"
ORDER = (RIGHT, NONE, UNSURE, WRONG)  # the worst of the parts of an answer counts


def with_signs(s):
    """A size with the signs that the reader says in words. The size of a counterbore or countersink is a diameter, and the reader may
    write its Ø: ⌴Ø40 is ⌴40."""
    text = s["text"]
    if any(w in ("counterbore", "countersink") for w in s["words"]):
        text = text.removeprefix("Ø")
    return "".join(WORDS.get(w, "") for w in s["words"]) + text


def worst(grades):
    return max(grades, key=ORDER.index)


def letters(text):
    return collections.Counter(c for c in text if c.isalnum() and c not in "ØⓈ")


def wanted(c):
    """All that stands on the sheet as text."""
    return c["text"] + IS.get(c["sign"], "") + ("40" if c["near"] else "")


def added(c, seen):
    """The letters and digits of an answer that nobody wrote. When there are no more of them than were written, one was taken for another
    one, and the sign added none."""
    many = sum(ch.isalnum() for ch in seen)  # Ø too: it stands where a 0 was
    if many <= sum(ch.isalnum() for ch in wanted(c)):
        return ""
    return "".join(sorted((letters(seen) - letters(wanted(c))).elements()))


def of_pdf(c, said):
    """(grade, what was read)"""
    if "refused" in said:
        return NONE, "refused: " + said["refused"], ""
    # Each text of the answer: (the text with its signs, is it a size, has it a mark, why it is left out).
    items = [(with_signs(s), True, [d for d, _ in s["doubts"]], "") for s in said["sizes"]]
    items += [(n["text"], True, [d for d, _ in n["doubts"]], "") for n in said["notes"]] + [(text, False, [], why) for text, why in said["left"]]
    shown = "; ".join(f"{text} ({'size' if size else why}{', marked ' + ' '.join(marks) if marks else ''})" for text, size, marks, why in items) or "nothing"
    seen = "".join(text for text, *_ in items)
    grades, rest = [], list(items)
    main = "⌵40" if c["sign"] == "countersink" else "40"
    if c["near"]:
        own = next((i for i in items if i[1] and i[0] == main), None)
        if own:
            rest.remove(own)
            grades.append(UNSURE if own[2] else RIGHT)
        else:
            other = next((i for i in items if i[1] and "40" in i[0]), None)
            if other:
                rest.remove(other)
            grades.append(UNSURE if other and other[2] else WRONG)
    if c["part"] == "text":
        if not rest:
            grades.append(NONE)
        for _, size, marks, why in rest:
            grades.append((UNSURE if marks else WRONG) if size else RIGHT if why in (FINISH, BY_WORDS) else NONE)
    else:
        sign = "" if c["near"] and c["sign"] == "countersink" else IS.get(c["sign"], "")
        if sign and not rest:
            grades.append(NONE)
        for text, size, marks, _ in rest:
            grades.append(RIGHT if text in (sign, ITSELF.get(c["sign"])) else UNSURE if marks or UNKNOWN in text else WRONG)
    return worst(grades or [RIGHT]), shown, added(c, seen)


def of_picture(c, said):
    rows = [r for r in said["rows"] if r["text"]]
    texts = [r["text"].replace("×", "X").replace("⌀", "Ø") for r in rows]
    shown = " | ".join(texts) or "nothing"
    marks = any(r["doubts"] or r["notes"] for r in rows) or UNKNOWN in shown
    if c["part"] == "text":
        want = [c["text"].replace(" ", "")]  # a space that is lost is no fault of a sign
    else:
        want = sorted(filter(None, ["⌵40"] if c["sign"] == "countersink" and c["near"] else [IS.get(c["sign"], ""), "40" if c["near"] else ""]))
    got = ["".join(texts).replace(" ", "")] if c["part"] == "text" and texts else sorted(" ".join(texts).split())
    if got == want:
        grade = UNSURE if marks else RIGHT
    else:
        grade = UNSURE if marks else WRONG if got else NONE
    return grade, shown + (" (marked)" if marks else ""), added(c, "".join(texts))


JUDGES = {"pdf": of_pdf, "picture": of_picture}


def is_misread(c, extra):
    """Was a sign that is no letter read as a letter or a digit?"""
    return bool(c["sign"]) and c["sign"] not in ("V", "7") and bool(extra)


def right(c):
    """What is right for a case, in words, for a red line."""
    if c["door"] == "picture":
        if c["part"] == "text":
            return f"the row {c['text'].replace(' ', '')}, without a mark"
        want = ["⌵40"] if c["sign"] == "countersink" and c["near"] else [t for t in (IS.get(c["sign"], ""), "40" if c["near"] else "") if t]
        return f"the row{'s' if len(want) > 1 else ''} {' and '.join(want)}, without a mark, and no letter for the sign" if want else "nothing: the sign is no letter"
    near = f"{'⌵40' if c['sign'] == 'countersink' else '40'} as a size without a mark" if c["near"] else ""
    if c["part"] == "text":
        own = f"{c['text']} left out as '{FINISH}'"
    else:
        sign = "" if c["near"] and c["sign"] == "countersink" else IS.get(c["sign"], "")
        own = f"{sign} as what it is" if sign else "no letter and no digit for the sign" if c["sign"] and c["sign"] != "countersink" else ""
    return "; ".join(t for t in (near, own) if t) or "nothing"

