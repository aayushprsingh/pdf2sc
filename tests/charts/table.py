"""The table of the cases (#301): one line for each, in the files of the folder `cases`, a file for a family. README.md says how a line is written.
This module reads the lines, the short writing for stacks and frames, and the answers. Original code, no packages.
"""

import dataclasses
import fnmatch
import pathlib
import re

FOLDER = pathlib.Path(__file__).resolve().parent / "cases"
HEADS = ("name", "shows", "unit", "draw", "answer")
WORDS = ("thread", "none", "letters")  # answers without a number


@dataclasses.dataclass
class Case:
    name: str
    shows: str
    unit: str
    draw: str
    answer: str
    family: str

    @property
    def how(self):
        """(the drawer, what stands behind its name)."""
        word, _, rest = self.draw.partition(" ")
        return word, rest.strip()

    @property
    def answers(self):
        return [read_answer(a) for a in self.answer.split(" ; ")]


def lines_of(path):
    for n, line in enumerate(path.read_text(encoding="utf-8").split("\n"), 1):
        if line.strip() and not line.startswith("#"):
            cells = [c.strip() for c in line.split(" | ")]
            if len(cells) != len(HEADS) or not all(cells):
                raise ValueError(f"{path.name}, line {n}: a case has {len(HEADS)} cells: {', '.join(HEADS)}")
            yield Case(*cells, path.stem)


def cases(folder=FOLDER):
    """{family: [cases]} in the order of the files' names and of their lines."""
    out, seen = {}, set()
    for path in sorted(folder.glob("*.txt")):
        out[path.stem] = list(lines_of(path))
        for case in out[path.stem]:
            if case.name in seen or not re.fullmatch(r"[a-z0-9]+(-[a-z0-9]+)*", case.name):
                raise ValueError(f"{path.name}: the name {case.name} is there twice, or is not made of small letters, digits and dashes")
            seen.add(case.name)
    return out


def ways(folder=FOLDER):
    """{a way in which drawings write a size: [names of its cases]}, from the lines `#: way = name, name-with-a-star-*`. A case can show several ways."""
    names = [c.name for some in cases(folder).values() for c in some]
    out = {}
    for path in sorted(folder.glob("*.txt")):
        for line in path.read_text(encoding="utf-8").split("\n"):
            way, is_, some = line.partition(" = ")
            if line.startswith("#: ") and is_:
                found = [[n for n in names if fnmatch.fnmatchcase(n, one.strip())] for one in some.split(",")]
                if not all(found):
                    raise ValueError(f"{path.name}: no case for a name in \"{line}\"")
                out.setdefault(way[3:], []).extend(n for one in found for n in one)
    return {way: list(dict.fromkeys(some)) for way, some in out.items()}


# Words: "1.50{stack +.002 ^ -.000}" is a number with two rows behind it.
def parts_of(words):
    """The short writing as ink.py takes it: a string, or ("row", ...) of strings and stacks, bars, slants, boxes, lines under, and frames."""
    out = []
    for i, piece in enumerate(re.split(r"\{(\w+ [^}]*)\}", words)):
        if i % 2:
            kind, _, rest = piece.partition(" ")
            out.append((kind, *(w.strip() for w in rest.split(" ^ "))))
        elif piece:
            out.append(piece)
    return out[0] if len(out) == 1 else ("row", *out)


def written(parts):
    """The other way."""
    if isinstance(parts, str):
        return parts
    kind, *of = parts
    return "".join(map(written, of)) if kind == "row" else f"{{{kind} {' ^ '.join(of)}}}"


# Answers: "diameter 0.25, +0.005/-0.005, 4 times, basic"
def number(n):
    return "0" if n == 0 else f"{n:.6g}"


def limits(pair):
    return "/".join("none" if n is None else ("+" if n > 0 else "") + number(n) for n in pair)


def read_limits(words):
    return [None if w == "none" else float(w) for w in words.split("/")]


def read_answer(words):
    """What a size is, as the labels have it."""
    first, *more = words.strip().split(", ")
    kind, _, value = first.partition(" ")
    out = {"kind": kind, "count": 1}
    if kind == "thread":
        out["says"] = value
    elif kind not in WORDS and value:
        out["value"] = float(value)
    for word in more:
        if word in ("basic", "reference"):
            out[word] = True
        elif word.endswith(" times"):
            out["count"] = int(word.split()[0])
        elif word.startswith("or "):
            _, value, pair = word.split()
            out.setdefault("also", []).append([float(value), *read_limits(pair)])
        else:
            out["tolerance"] = read_limits(word)
    return out


def write_answer(size):
    """The other way, from a label."""
    kind = size["kind"]
    out = [kind + (f" {size['says']}" if kind == "thread" else "" if kind in WORDS or size.get("value") is None else f" {number(size['value'])}")]
    if size.get("tolerance"):
        out.append(limits(size["tolerance"]))
    if size.get("count", 1) != 1:
        out.append(f"{size['count']} times")
    out += [w for w in ("basic", "reference") if size.get(w)]
    out += [f"or {number(v)} {limits(pair)}" for v, *pair in size.get("also", ())]
    return ", ".join(out)


def write_limits(truth):
    """The same from a box of a tolerance sheet, which knows two limits and where they come from: "length 1.5, 1.495 to 1.505, from the note"."""
    kind, value, source = truth["kind"], truth["value"], truth["source"]
    out = [f"thread {re.sub('^[0-9]+X ', '', truth['says'])}" if kind == "thread" else kind if value is None else f"{kind} {number(value)}"]
    if None not in (truth["lower"], truth["upper"]):
        out.append(f"{number(truth['lower'])} to {number(truth['upper'])}")
    if truth["count"] != 1:
        out.append(f"{truth['count']} times")
    if source == "fit":
        out.append(f"fit {truth['fit']}")
    elif source not in ("size", "none", "thread"):
        out.append("from the note" if source == "note" else source)
    return ", ".join(out)


def settings(rest):
    """("40", {"text": "over"}, "the words") of `40 text=over say=the words`: numbers and settings, and last the words to be written."""
    head, _, say = rest.partition("say=")
    plain, named = [], {}
    for word in head.split():
        key, is_, value = word.partition("=")
        if is_:
            named[key] = read_value(value)
        else:
            plain.append(read_value(word))
    return plain, named, say


def read_value(word):
    if "," in word:
        return tuple(read_value(w) for w in word.split(",") if w)
    try:
        return float(word) if "." in word else int(word)
    except ValueError:
        return {"yes": True, "no": False}.get(word, word.replace("_", " "))
