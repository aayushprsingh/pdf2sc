"""The list of whole dimension texts (#309, #310, #311): what stands there, in which pieces, and what it has to mean. The list is texts.txt, its
meanings are those of tests/meaning. Shares no code with the reader. Original code, no packages.
"""

import functools
import re

import signs

KINDS = {"len": "length", "dia": "diameter", "rad": "radius", "ang": "angle"}
FLAGS = {"through": "through", "ref": "reference", "basic": "basic", "cbore": "counterbore", "csk": "countersink"}
UNITS = ("inch", "mm")
ANSWERS = ("taken", "marked", "asked", "ignored")


def facts_of(means):
    """[{kind, value, count, tolerance, deep, at, unit, flags}] of the words in `means`; None: nobody can know, []: nothing."""
    if means in ("?", "-"):
        return None if means == "?" else []
    out = []
    for part in means.split(" + "):
        words = part.split()
        fact = {"kind": None, "value": None, "count": 1, "tolerance": None, "deep": None, "at": None, "unit": None, "flags": set()}
        while words:
            word = words.pop(0)
            if word in KINDS:
                fact["kind"], fact["value"] = KINDS[word], float(words.pop(0))
            elif word == "thread":
                fact["kind"], fact["value"] = "thread", words.pop(0)
            elif word == "chamfer":
                fact["kind"], fact["value"] = "chamfer", (float(words.pop(0)), float(words.pop(0)))
            elif word == "tol":
                fact["tolerance"] = float(words.pop(0)), float(words.pop(0))
            elif word in ("deep", "at"):
                fact[word] = float(words.pop(0))
            elif re.fullmatch(r"x\d+", word):
                fact["count"] = int(word[1:])
            elif word in UNITS:
                fact["unit"] = word
            elif word in FLAGS:
                fact["flags"].add(FLAGS[word])
            else:
                raise ValueError(f"{means}: what is {word}?")
        out.append(fact)
    return out


def rows_of(text):
    """The rows of a text: [(where, words)]; where: "" the first, "below", "over" or "under"."""
    first, *more = text.split(" // ")
    out = [("", first)]
    for part in more:
        where, _, words = part.partition(" ")
        if where not in ("below", "over", "under"):
            raise ValueError(f"{text}: where is {where}?")
        out.append((where, words))
    return out


def boxed(words):
    """(the words without their box, is there one)"""
    return (words[2:-2], True) if words.startswith("[[") and words.endswith("]]") else (words, False)


def cut(words):
    """The pieces of a row, from left to right: words, or (above, below) of a stacked fraction."""
    out = []
    for part in re.split(r"(\{[^}]*\})", boxed(words)[0]):
        if part.startswith("{"):
            out.append(tuple(part[1:-1].split("/")))
        elif part:
            out.append(part)
    return out


def pieces(text):
    """All pieces of ink that stand apart, as they are written."""
    out = []
    for _, words in rows_of(text):
        for piece in cut(words):
            out += list(piece) if isinstance(piece, tuple) else [piece]
    return out


def is_stacked(text):
    return "{" in text


def shown(text):
    """As a person would say it in one line."""
    out = re.sub(r"(?<=\d)\{", " {", text).replace(" // below ", " / ").replace(" // over ", " ").replace(" // under ", " / ")
    return out.replace("{", "").replace("}", "").replace("[[", "|").replace("]]", "|")


@functools.cache
def every():
    """The list: ({kind, text, unit, means, answer, made, facts}, ...). `made`: not a row of tests/meaning."""
    out, kind = [], None
    for line in (signs.HERE / "texts.txt").read_text(encoding="utf-8").splitlines():
        if line.startswith("== "):
            kind = line[3:].strip()
        elif line.strip() and not line.startswith("# "):
            text, unit, means, answer = (part.strip() for part in line.split(" | "))
            made, answer = answer.endswith("*"), answer.rstrip("* ")
            if answer not in ANSWERS or unit not in (*UNITS, "?") or kind is None:
                raise ValueError(line)
            out.append({"kind": kind, "text": text, "unit": unit, "means": means, "answer": answer, "made": made, "facts": facts_of(means)})
    return tuple(out)


def kinds():
    return tuple(dict.fromkeys(row["kind"] for row in every()))


@functools.cache
def by_text(text):
    return next(row for row in every() if row["text"] == text)
