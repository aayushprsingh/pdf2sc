"""The real typefaces of the charts (#301): each has letter shapes of its own, and its licence stands in FONTS.md. A sign that a typeface does not have,
as the frame signs, comes from the signs of alphabet.py as a second font, as drawing programs do it. Original code, no packages.
"""

import functools
import pathlib

import alphabet
from paper import CAP
from typeface import Typeface, objects

FOLDER = pathlib.Path(__file__).resolve().parent / "fonts"
REAL = {
    "Old Standard": {"about": "a serif: thick and thin, with feet", "file": "OldStandard.ttf"},
    "Arimo": {"about": "a plain sans, as wide as Arial", "file": "Arimo.ttf"},
    "Questrial": {"about": "a round sans, near to the letters of new CAD programs", "file": "Questrial.ttf"},
    "Pathway Gothic One": {"about": "a narrow sans", "file": "PathwayGothicOne.ttf"},
    "Cousine": {"about": "a monospace, its 0 has a mark inside", "file": "Cousine.ttf"},
    "Courier Prime": {"about": "a typewriter", "file": "CourierPrime.ttf"},
    "Stardos Stencil": {"about": "a stencil", "file": "StardosStencil.ttf"},
    "Routed Gothic": {"about": "the lettering of old drawing templates and engraved plates", "file": "RoutedGothic.ttf"},
    "Architects Daughter": {"about": "neat lettering by hand", "file": "ArchitectsDaughter.ttf"},
    "Reenie Beanie": {"about": "fast writing by hand", "file": "ReenieBeanie.ttf"},
}
SIGNS = "strokes, cad"  # where a sign comes from that a typeface does not have


@functools.lru_cache(maxsize=None)
def face(name):
    return Typeface((FOLDER / REAL[name]["file"]).read_bytes())


@functools.lru_cache(maxsize=None)
def letters_of(name):
    """The letters that a PDF takes from this typeface, in the order of their numbers. The space is one of them."""
    return tuple(c for c in [" ", *alphabet.ALL] if face(name).has(c))


@functools.lru_cache(maxsize=None)
def grows(name):
    """How much larger a typeface is set, so that its capitals are as high as those of the others."""
    top = max(y for line in face(name).outline("H") for _, y in line)
    return CAP / top


def own(c, name):
    """Does the letter come from the typeface itself?"""
    return name in REAL and c in letters_of(name)


@functools.lru_cache(maxsize=8192)
def far(c, name):
    """How far the next letter stands, in sizes of 1/0.72 of a capital, as in alphabet.py."""
    if own(c, name):
        f = face(name)
        return f.wide(f.chars[ord(c)]) / f.em * grows(name)
    return alphabet.strokes(c, SIGNS if name in REAL else name)[0]


def shapes(c, name):
    """The letter as filled outlines, in sizes."""
    if own(c, name):
        k = grows(name)
        return [[(x * k, y * k) for x, y in line] for line in face(name).outline(c)]
    return alphabet.shapes(c, SIGNS if name in REAL else name)


def runs(words, name):
    """[(from the typeface itself?, words)]: pieces that one font can write."""
    out = []
    for c in words:
        mine = own(c, name)
        if out and out[-1][0] == mine:
            out[-1][1] += c
        else:
            out.append([mine, c])
    return out


def code(c, name):
    """The number of a letter in the PDF."""
    return letters_of(name).index(c) + 1


@functools.lru_cache(maxsize=32)
def in_pdf(first, name, named):
    return objects(first, face(name), letters_of(name), f"ABCDEF+{face(name).name(6) or name.replace(' ', '')}", named)
