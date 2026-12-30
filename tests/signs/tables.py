"""The tables of the sign tests (#301): by door, sign, hand or font, size and trouble, which sign is taken for which, and the file of what is
known with its reasons. Original code.
"""

import collections
import json

import signs
from answers import GRADES

# Why a sign is not read today, from the code of the reader and from the results. known.json names one of these in each row.
WHY = {
    "alone": "The letter reader gives a row only when a letter or a digit stands in it (scan-letters.js, end of readRow): this sign alone is never read, beside a number it can be.",
    "no-such-sign": "The letter reader of pictures knows no such sign. It says nothing, or takes it for letters.",
    "letters": "The text recognition takes the letter for another one, or a digit gets a question (scan-digits.js).",
    "symbol": "symbolLike (symbols.js) asks when the form is not near enough to one of its own forms, on purpose.",
    "unknown-stroke": "sign.rs knows Ø, °, ±, □ and the signs for depth, counterbore and countersink in their clean form. What else is drawn beside a number gets a mark (guard.rs).",
    "behind": "Behind a number sign.rs looks only for a °. Each other sign there gets a mark (guard.rs).",
    "filled": "filled.rs knows Ø ⌴ ⌵ ↧ R □ by their shape. With one size on the sheet nothing confirms them, so they ask. Each other filled shape gets a mark (guard.rs).",
    "words": "One letter or sign of the row is read wrong, lost, or gets a question.",
}
BEHIND = {"prime", "double-prime", "times", "common-zone"}
SHAPE_ONLY = {"diameter", "degree", "plus-minus", "plus", "minus", "point", "comma", "prime", "double-prime"}


def why(key):
    door, sign = key.split("/", 1)
    if door == "beside":
        return "behind" if sign in BEHIND or sign.startswith("circled-") else "unknown-stroke"
    if door == "letters":
        if sign in SHAPE_ONLY:
            return "alone"
        said = signs.says(sign)
        return "letters" if len(sign) == 1 or (said and said.isascii() and said not in ("all around", "all over")) or sign.startswith("circled-") else "no-such-sign"
    return {"symbol": "symbol", "strokes": "symbol", "filled": "filled", "words": "words"}[door]


def known(now, cases=None):
    """The file of what is known. `cases`: {door/sign: {case: grade}} of what is not right, for a set that is held case by case."""
    def more(k):
        return "" if cases is None else f', "cases": {json.dumps(cases.get(k, {}), ensure_ascii=False)}'
    rows = [f'    {json.dumps(k, ensure_ascii=False)}: {{"is": {json.dumps(n)}, "why": "{why(k)}"{more(k)}}}' for k, n in now.items() if n[0] < sum(n)]
    used = {why(k) for k, n in now.items() if n[0] < sum(n)}
    reasons = [f'    "{k}": {json.dumps(v, ensure_ascii=False)}' for k, v in WHY.items() if k in used]
    return '{\n  "is": "right, unsure, none, wrong",\n  "why": {\n' + ",\n".join(reasons) + '\n  },\n  "known": {\n' + ",\n".join(rows) + "\n  }\n}\n"


IN_WORDS = {
    "diameter": "Ø.250 Ø12", "radius": "R.06", "degree": "45°", "plus-minus": "±.005 25±.1", "times": "2X", "point": ".250 1.375", "comma": "12,5",
    "spherical-radius": "SR.25", "reference-brackets": "(25)", "thread-text": "M6X1 1/4-20", "counterbore": "⌴Ø.5", "countersink": "⌵82°", "depth": "↧.25",
    "number-sign": "#10-32", "minus": "1/4-20 #10-32",
}
ONLY_LETTERS = {"basic-frame", "not-to-scale", "statistical", "spotface"}  # their letters can be read here, what stands around them is not
ELSEWHERE = {"first-angle": "partly", "third-angle": "partly"}  # known on a whole CAD sheet: reader/src/sizes/symbol.rs and its tests


def read_today(results):
    """{sign: yes, partly or no}, from the easy cases alone: careful, level, 2 mm or higher. "yes": at least 8 of 10 are right in each door
    that was tried, and at most 1 of 20 is WRONG. "partly": 2 of 10 are right in some door. A sign in a small word counts there, not alone."""
    easy = [r for r in results if r[0]["trouble"] in ("plain", "clean") and not r[0]["turned"] and (r[0]["mm"] or 2.7) >= 2]
    out = {}
    for name in signs.rows():
        if name not in signs.ways():
            out[name] = "not tried"
            continue
        own = IN_WORDS.get(name, "").split()
        mine = [r for r in easy if r[0]["sign"] in own or (r[0]["sign"] == name and not (own and r[0]["door"] == "letters"))]
        doors = shares(mine, lambda c: c["door"]).values()
        good, bad = [n["right"] / sum(n.values()) for n in doors], max(n["wrong"] / sum(n.values()) for n in doors)
        is_read = min(good) >= 0.8 and bad <= 0.05 and name not in ONLY_LETTERS
        out[name] = ELSEWHERE.get(name) or ("yes" if is_read else "partly" if max(good) >= 0.2 else "no")
    return out


def shares(results, key):
    out = collections.defaultdict(collections.Counter)
    for c, grade, _ in results:
        out[key(c)][grade] += 1
    return out


def table(head, groups):
    out = [f"| {head} | cases | right | unsure | not read | WRONG |", "|---|---|---|---|---|---|"]
    for name, n in groups.items():
        all_of = sum(n.values())
        out.append(f"| {name} | {all_of} | " + " | ".join(f"{100 * n[g] / all_of:.0f} %" for g in GRADES) + " |")
    return "\n".join(out)


def by_whom(c):
    return "hand" if c["by"] == "hand" else "font"


def pairs(results, most=None):
    """[(how often, what stands there, what it is taken for)] of the wrong answers, the most common first."""
    seen = collections.Counter((c["door"], c["sign"], taken) for c, grade, taken in results if grade == "wrong")
    return [(n, *key) for key, n in sorted(seen.items(), key=lambda kv: (-kv[1], kv[0]))][:most]


def short(results):
    return table("door", shares(results, lambda c: f"{c['door']}, by {by_whom(c)}"))


def long(results):
    hand = [r for r in results if r[0]["by"] == "hand"]
    fonts = [r for r in results if r[0]["by"] != "hand"]
    letters = [r for r in fonts if r[0]["door"] in ("letters", "words")]
    parts = [
        ("By door", short(results)),
        ("By trouble, by hand, pictures", table("trouble", shares([r for r in hand if r[0]["door"] in ("letters", "words", "symbol")], lambda c: c["trouble"]))),
        ("By font, pictures of letters", table("font", shares(letters, lambda c: c["by"]))),
        ("By height in fonts, pictures of letters", table("mm", shares(letters, lambda c: c["mm"]))),
        ("By quality and turn in fonts, pictures of letters", table("picture", shares(letters, lambda c: f"{c['trouble']}, {'on its side' if c['turned'] else 'level'}"))),
        ("By sign", table("sign", shares(results, lambda c: f"{c['door']}: {c['sign']}"))),
        ("Taken for another one", "| times | door | stands there | taken for |\n|---|---|---|---|\n" + "\n".join(f"| {n} | {d} | {s} | {t.replace('|', '¦')} |" for n, d, s, t in pairs(results))),
    ]
    return "\n\n".join(f"## {head}\n\n{body}" for head, body in parts) + "\n"
