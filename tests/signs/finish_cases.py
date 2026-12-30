"""The cases of the surface sign (#311): the sign with its text, and the sign beside its look-alikes. Each has one sign, at most one text
beside it and one right answer, and its name says all of it. Original code.
"""

TEXTS = ("3.2", "125", "Ra 3.2", "Rz 25", "63 RMS", "N7", "0.8/Ra 1.6")
BY_HAND = ("3.2", "125", "63 RMS", "N7")  # letters.txt has no small letters, so the others are no pictures
PLACES = {"leg": "over its short leg", "bar": "under its bar"}
SIGNS = {
    "surface-any": "surface sign", "surface-cut": "surface sign with a bar", "surface-as-is": "surface sign with a circle",
    "countersink": "countersink sign", "V": "letter V", "7": "digit 7", "tick": "tick", "weld-arrow": "weld arrow", "square-root": "square root",
}
IS = {"countersink": "⌵", "V": "V", "7": "7"}  # what the reader has to say; the others are no letter and no part of a size
# How far a sign stands from the number, in heights of a capital. A countersink belongs to its number. A V and a 7 stand so far off that
# nobody reads them as one word with it.
GAPS = {"countersink": 0.25, "V": 1.2, "7": 1.2}
HANDS = ((0, "plain"), (1, "slanted"), (2, "unsteady"))
# The letter of an open font for a sign. The others have none in any font of FONTS.md: a font made here holds our own strokes.
LETTERS = {
    "V": (("plain", "V"), ("stencil-round", "V"), ("hand-1", "V")), "7": (("plain", "7"), ("stencil-round", "7"), ("hand-1", "7")),
    "countersink": (("signs", "⌵"),), "tick": (("signs-3", "✓"), ("signs-2", "✓")), "square-root": (("plain", "√"), ("signs-2", "√")),
}
OWN = ("a font made here", "")
PRIVATE = "\ue001"  # a code of Unicode that each font uses as it likes


def case(door, part, sign, by, name, **more):
    base = {"way": 0, "trouble": "plain", "text": "", "place": "", "near": False, "gap": GAPS.get(sign, 0.6), "glyph": "", "called": ""}
    return {**base, "door": door, "part": part, "sign": sign, "by": by, "name": f"{door}: {name}", **more}


def controls():
    """Without a sign. Red here: the fault is not at a sign."""
    yield case("pdf", "sign", "", "lines", "no sign, the size 40", near=True)
    for i, (way, trouble) in enumerate(HANDS):
        yield case("picture", "sign", "", "hand", f"no sign, 40 by hand {i + 1}", near=True, way=way, trouble=trouble)
        for text in BY_HAND:
            yield case("picture", "text", "", "hand", f"no sign, {text} by hand {i + 1}", way=way, trouble=trouble, text=text)
    yield case("picture", "sign", "", "lines", "no sign, 40 as clean lines", near=True)
    for text in BY_HAND:
        yield case("picture", "text", "", "lines", f"no sign, {text} as clean lines", text=text)


def with_texts():
    for text in TEXTS:
        for place, where in PLACES.items():
            for near in (False, True):
                for by in ("lines", "hand"):
                    name = f"surface sign as {'clean lines' if by == 'lines' else 'by hand'}, {text} {where}{', a size 40 near it' if near else ''}"
                    yield case("pdf", "text", "surface-any", by, name.replace("as by", "by"), text=text, place=place, near=near)
    for text in BY_HAND:
        for place, where in PLACES.items():
            yield case("picture", "text", "surface-any", "lines", f"surface sign as clean lines, {text} {where}", text=text, place=place)
            for i, (way, trouble) in enumerate(HANDS):
                yield case("picture", "text", "surface-any", "hand", f"surface sign by hand {i + 1}, {text} {where}", text=text, place=place, way=way, trouble=trouble)


def look_alikes():
    for sign, words in SIGNS.items():
        for near in (False, True):
            where = "beside 40" if near else "alone"
            for door in ("pdf", "picture"):
                yield case(door, "sign", sign, "lines", f"{words} as clean lines, {where}", near=near)
                for i, (way, trouble) in enumerate(HANDS):
                    yield case(door, "sign", sign, "hand", f"{words} by hand {i + 1}, {where}", near=near, way=way, trouble=trouble)
                fonts = LETTERS.get(sign, (OWN,))
                for by, glyph in fonts:
                    yield case(door, "sign", sign, by, f"{words} as a letter of {'the font ' * bool(glyph)}{by}, {where}", near=near, glyph=glyph, called=glyph or PRIVATE)
            if sign not in "V7":
                # As fonts of signs do: the shape is a sign, and the table of the font calls it by a key of the keyboard.
                by, glyph = fonts[0]
                yield case("pdf", "sign", sign, by, f"{words} as a letter that its font calls v, {where}", near=near, glyph=glyph, called="v")


def every():
    return [*controls(), *with_texts(), *look_alikes()]
