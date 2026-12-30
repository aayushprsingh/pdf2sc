"""The tiny tests of all signs (#311): each sign alone, beside a real size 40, with its usual text, beside its look-alikes and in frames; as lines, as
a letter of an open font, as plain text and by hand. A name says all of a case: `diameter, pdf as clean lines, beside 40`. Original code.
"""

import functools
import re
import zlib

import faces
import signs
from finish_cases import HANDS, PRIVATE
from usual import FRAMES, usual

PLAIN = {"⌀": "Ø", "−": "-", "′": "'", "″": '"', "×": "X"}  # as Helvetica writes them; all others of cp1252 are themselves
IN_FONTS = ("plain", "signs", "signs-2", "signs-3", "stencil-round")  # looked through in this order for a letter that is the sign
# The number is inside the strokes of these, or they stand around it.
WITH_NUMBER = ("fraction-bar", "slanted-fraction-bar", "reference-brackets", "basic-frame", "not-to-scale", "thread-text", "plus-over-minus")
AROUND = {"reference-brackets": "(40)", "basic-frame": "40", "not-to-scale": "40"}
# What the size 40 is with the sign beside it. All others leave it as it is.
BECOMES = {
    "point": ".40", "prime": "40'", "double-prime": '40"', "plus": "+40", "minus": "-40", "number-sign": "#40", "diameter": "Ø40", "radius": "R40", "spherical-diameter": "SØ40",
    "spherical-radius": "SR40", "controlled-radius": "CR40", "square": "□40", "arc-length": "⌒40", "slope": "⌳40", "conical-taper": "⌲40", "counterbore": "⌴40", "counterdrill": "⌴40",
    "spotface": "⌴SF40", "countersink": "⌵40", "depth": "↧40", "times": "40X", "degree": "40°", "plus-minus": "±40", "thickness": "⍆⍅40",
}
NOT_BESIDE = ("comma", "fraction-bar", "slanted-fraction-bar")  # they stand between two numbers


def case(door, part, sign, by, words, **more):
    base = {"way": 0, "trouble": "plain", "text": "", "sizes": (), "near": False, "glyph": "", "other": ""}
    return {**base, "door": door, "part": part, "sign": sign, "by": by, "name": f"{sign or 'no sign'}, {door} {words}", **more}


@functools.cache
def text_of(name):
    """The sign as plain text of Helvetica, or nothing."""
    said = signs.letters_in(name) if name.startswith("word-") else signs.says(name)
    said = "".join(PLAIN.get(c, c) for c in said or "")
    return said if said and all(c.encode("cp1252", "ignore") for c in said) and name not in ("basic-frame", "not-to-scale", "statistical", "all-around", "all-over", "continuous-feature", "plus-over-minus",
                                                                                              "old-straight-or-flat") else ""


@functools.cache
def font_of(name):
    """(font, letter): the first open font that has the sign as one letter. None: a font made here holds our own strokes."""
    for face in IN_FONTS:
        text = faces.text_in(face, name)
        if text and len(text) == 1:
            return face, text
    return "a font made here", ""


def hands(many):
    return [(f"by hand {i + 1}", "hand", {"way": way, "trouble": trouble}) for i, (way, trouble) in enumerate(HANDS[:many])]


def in_font(name):
    face, letter = font_of(name)
    return f"as a letter of {'the font ' if letter else ''}{face}", face, {"glyph": letter, "called": letter or PRIVATE}


def ways_of(name, door, many=3):
    """How a sign can be made: (words, by, more)."""
    out = [("as clean lines", "lines", {}), *hands(many)]
    if name not in WITH_NUMBER:
        out.append(in_font(name))
    if door == "pdf" and text_of(name):
        out.append(("as text", "text", {}))
    return out


@functools.cache
def names_in(words):
    """The signs that a cell of `looks_like` names; it also says things that are no signs, and those are left."""
    by_letter = {}
    for name, row in signs.rows().items():
        for said in (row["unicode"], signs.says(name)):
            if said and len(said) == 1 and said != "-":
                by_letter.setdefault(said, name)
    found = [w.strip() for w in re.split(r"[,;]", words)]
    return tuple(dict.fromkeys(n for n in (w if w in signs.rows() else by_letter.get(w) for w in found) if n in signs.ways()))


def pairs():
    """Signs that look alike, each pair once."""
    out = {}
    for name, row in signs.rows().items():
        if name in signs.ways():
            for other in names_in(row["looks_like"]):
                if other != name:
                    out.setdefault(frozenset((name, other)), (name, other))
    return list(out.values())


def of_sign(name):
    row = signs.rows()[name]
    for door in ("pdf", "picture"):
        for words, by, more in ways_of(name, door):
            if not (door == "pdf" and by == "hand" and more["way"]):
                yield case(door, "alone", name, by, f"{words}, alone", **more)
            if name not in NOT_BESIDE and not (name == "thread-text" and by != "lines"):
                yield case(door, "beside", name, by, f"{words}, beside 40", near=True, sizes=(BECOMES.get(name, AROUND.get(name, "40")),), **more)
        said = usual(name)
        if said is None or (door == "picture" and "|" in said[0] and row["family"] != "letter in a circle or a frame"):
            continue  # the cells of a frame are pictures of their own: the sign alone is the first one
        text, sizes = said
        for words, by, more in ways_of(name, door, 1 if door == "pdf" else 3):
            yield case(door, "usual", name, by, f"{words}, in {text.replace('@', '*')}", text=text, sizes=sizes, **more)


def in_frames():
    for name in signs.CHARACTERISTICS:
        for look, text in FRAMES.items():
            for words, by, more in ways_of(name, "pdf", 1):
                if by != "text":
                    yield case("pdf", "frame", name, by, f"{words}, {look}, beside a basic 40", text=text, near=True, sizes=("40",), **more)


def look_alikes():
    """Each of a pair has to be apart from the other: drawn in another way than in the tests above."""
    for a, b in pairs():
        for one, other in ((a, b), (b, a)):
            for words, by, more in (("as clean lines", "lines", {"way": 1}), ("by hand 4", "hand", {"way": 3})):
                yield case("picture", "unlike", one, by, f"{words}, apart from {other}", other=other, **more)


def controls():
    """Without a sign. Red here: the fault is not at a sign."""
    yield case("pdf", "beside", "", "lines", "40", near=True, sizes=("40",))
    for words, by, more in (("as clean lines", "lines", {}), *hands(3)):
        yield case("picture", "beside", "", by, f"{words}, 40", near=True, sizes=("40",), **more)


@functools.cache
def every():
    return [*controls(), *(c for name in signs.ways() for c in of_sign(name)), *in_frames(), *look_alikes()]


def small(share=12):
    """One of twelve, always the same ones, and the size 40 without a sign."""
    return [c for c in every() if not c["sign"] or zlib.crc32(c["name"].encode()) % share == 0]
