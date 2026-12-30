"""The causes of what is wrong today in the tiny tests of all signs (#311), from the marks of the reader and from the results. every_sign.py puts each
fault under one cause in the folder known-every, the first that fits. Original code.
"""

import re

import signs
from every_judge import is_misread

WHY = {
    # The PDF door: the reader in Rust.
    "e-as-plus-minus": "A letter E drawn as lines before 40 is taken for ±: the size 40 is gone, and a tolerance ±40 stands in its place.",
    "point-lost": "A decimal point or comma that is drawn beside digits that are text is not seen: .40 becomes 40, 12,5 becomes 125.",
    "sign-lost": "A drawn sign that makes another thing of a number is not seen, and the number stays without a mark: ↧40, 40X, 40″, −40, ±40, 40° become the length 40.",
    "odd-sign": "sign.rs marks a number when something unknown is drawn before it (OddSign). Before a real size 40 the mark is needless when the sign says nothing about the number.",
    "changing-sign-asked": "The sign makes another thing of the number and is not known, but the number has a mark. Not silent.",
    "font-without-name": "The letter has no name in the table of its font (Strange, 'cannot be read'), as in many fonts of signs. The number gets a mark, or is left out as a note.",
    "text-near": "A letter, a word or a sign that is text stands beside the 40, and the 40 gets a mark (Near, Among, Unread) or is taken from its dimension line.",
    "frames-stacked": "Two tolerance frames, one over the other: the basic 40 under them gets the mark that it stands in a frame (Frame).",
    "drawn-beside": "guard.rs marks a number when ink that is no known sign stands beside it on its row (Beside): 'something is drawn beside this number that cannot be read'. Not silent; needless where the sign says nothing about the number.",
    "no-size-of-the-part": "The number of a finish or a weld is shown as a size, with the mark that it stands at no dimension line.",
    "surface-near": "marks.rs finds the shape of a surface sign beside the 40 and marks it (Where).",
    "left-out": "The text with the sign is left out as a note. Not silent in the list of notes, but no size.",
    "asks": "The reader asks about this way of writing, on purpose: a ball, a square, a fit, one limit, a letter that it knows only by its shape, a number with a line under it (not to scale).",
    "drawn-text": "drawn_words.rs sees letters that are drawn as lines beside the number and says that they were not read (DrawnText). Not silent; the letters of this sign say nothing about the number.",
    # The picture door: the letter reader of scans.
    "sign-as-letter": "The text recognition of scans has no way to say 'this is no letter': the sign comes out as a letter or a digit (scan-letters.js).",
    "sign-lost-scan": "The sign makes another thing of the number. The letter reader of scans says nothing about it, or another sign, and the number stays without a mark.",
    "scan-asks": "The letter reader of scans reads the row with a mark, or with a letter that it does not know.",
    "scan-silent": "The letter reader of scans says nothing at all. A row without a letter or a digit is never read.",
    "symbol": "symbolLike (symbols.js) asks, or takes one characteristic for another one.",
    "letters": "A letter or a digit is misread, or a space is lost, as it also happens without a sign.",
}
ASKS = ("Word(", "Fit", "OneLimit", "ByShape", "TimesOrBy", "NoValue", "Underlined")


def of_pdf(c, grade, shown):
    marks = set(re.findall(r"[A-Z]\w*\(?", " ".join(re.findall(r"marked ([^;]*)", shown))))
    at = signs.rows()[c["sign"]]["at_a_number"] if c["sign"] else "no"
    if c["sign"] == "E" and "±40" in shown:
        return "e-as-plus-minus"
    if grade == "wrong":
        return "point-lost" if c["sign"] in ("point", "comma") else "sign-lost"
    if "Frame" in marks:
        return "frames-stacked"
    if "Strange" in marks or "cannot be read" in shown:
        return "font-without-name"
    if grade == "none":
        return "point-lost" if c["sign"] in ("point", "comma") else "left-out"
    if any(m in shown for m in ASKS):
        return "asks"
    if "OddSign" in marks:
        return "changing-sign-asked" if not at.startswith("no") else "surface-near" if "Where" in marks else "odd-sign"
    if marks & {"Near", "Among", "Unread"}:
        return "text-near"
    if "NotJoined" in marks and c["part"] == "usual" and not c["sizes"]:
        return "no-size-of-the-part"
    if "Beside" in marks:
        return "drawn-beside"
    if "DrawnText" in marks:
        return "drawn-text"
    return None


def of_picture(c, grade, shown, extra):
    if c["sign"] in signs.CHARACTERISTICS and c["part"] in ("alone", "unlike"):
        return "symbol"
    if is_misread(c, extra):
        return "sign-as-letter"
    if grade == "none":
        return "scan-silent"
    if grade == "unsure":
        return "scan-asks"
    row = signs.rows().get(c["sign"])
    if row and row["family"] not in ("digit", "letter"):
        return "sign-lost-scan" if not row["at_a_number"].startswith("no") else "sign-as-letter" if "40" in shown else "letters"
    return "letters"


def why(c, grade, shown, extra):
    cause = of_pdf(c, grade, shown) if c["door"] == "pdf" else of_picture(c, grade, shown, extra)
    if not cause:
        raise ValueError(f"{c['name']}: {shown}: a fault without a known cause; look at it and name one in every_known.py")
    return [cause]
