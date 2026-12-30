"""The text that usually stands with each sign, and what has to come out of it (#311). `@` is the sign that is tested; `|` parts the cells of a
tolerance frame; every other character is itself. The sizes in the texts are made up. Original code.
"""

import signs

# name: (text, the sizes in it). No sizes: every number there belongs to a tolerance, a finish, a weld or a name, and is no size of the part.
USUAL = {
    "point": ("@250", (".250",)), "comma": ("12@5", ("12,5",)), "prime": ("5@", ("5'",)), "double-prime": (".250@", ('.250"',)),
    "plus": ("1.50 @.01", ("1.50",)), "minus": ("1.50 @.01", ("1.50",)), "number-sign": ("@10-32 UNF", ()),
    "diameter": ("@.250", ("Ø.250",)), "radius": ("@.25", ("R.25",)), "spherical-diameter": ("@.50", ("SØ.50",)), "spherical-radius": ("@.50", ("SR.50",)),
    "controlled-radius": ("@.25", ("CR.25",)), "square": ("@.50", ("□.50",)), "slope": ("@ 1:20", ()), "conical-taper": ("@ 1:10", ()),
    "counterbore": ("@ Ø.50 ↧ .25", ("⌴Ø.50", "↧.25")), "counterdrill": ("@ Ø.50 ↧ .25", ("⌴Ø.50", "↧.25")), "spotface": ("@ Ø.50", ("⌴SFØ.50",)),
    "countersink": ("@ Ø.50 X 82°", ("⌵Ø.50", "82°")), "depth": ("Ø.25 @ .50", ("Ø.25", "↧.50")), "thickness": ("@ .06", ("⍆⍅.06",)),
    "times": ("3@ Ø.25", ("3XØ.25",)), "degree": ("82@", ("82°",)), "plus-minus": (".500 @.005", (".500±.005",)),
    "statistical": (".500 ±.005 @", (".500±.005",)), "continuous-feature": ("2X Ø.50 @", ("2XØ.50",)),
    "between": ("A @ B", ()), "all-around": ("|⌓|.010|A| @", ()), "all-over": ("|⌓|.010|A| @", ()), "thread-text": ("@ 6H", ()), "grain-arrow": ("GRAIN @", ()),
    "R": ("@.25", ("R.25",)), "C": ("@R.25", ("CR.25",)), "S": ("@R.50", ("SR.50",)), "M": ("@6X1", ()), "X": ("3@ Ø.25", ("3XØ.25",)), "H": ("Ø.50 @7", ("Ø.50",)),
    "D": ("@IA", ()), "T": ("@HRU", ()), "U": ("THR@", ()),
    "circled-E": ("Ø.500 @", ("Ø.500",)), "circled-I": ("Ø.500 @", ("Ø.500",)), "circled-U": ("|⌓|.010@.004|A|", ()), "circled-P": ("|⌖|Ø.010@1.50|A|", ()),
    "common-zone": ("|⏥|.010 @|", ()), "any-length": ("|⏤|.010@|", ()), "word-SEP-REQT": ("|⌖|Ø.010|A| @", ()),
}
USUAL |= {str(d): (f"1@.5", (f"1{d}.5",)) for d in range(10)}
USUAL |= {c: (f"VIEW @", ()) for c in "ABEFGIJKLNOPQVWYZ"}
USUAL |= {n: ("|@|.005|", ()) for n in ("straightness", "flatness", "circularity", "cylindricity", "old-flatness", "old-straight-or-flat")}
USUAL |= {n: ("|@|.010|A|B|C|", ()) for n in ("line-profile", "surface-profile")}
USUAL |= {n: ("|@|.005|A|", ()) for n in ("angularity", "perpendicularity", "parallelism")}
USUAL |= {n: ("|@|.002|A-B|", ()) for n in ("circular-runout", "total-runout")}
USUAL |= {n: ("|@|Ø.005|A|", ()) for n in ("concentricity", "symmetry")}
USUAL |= {n: ("|@|A|.005|", ()) for n in ("old-symmetry", "old-position", "old-concentricity", "old-parallelism")}
USUAL |= {"position": ("|@|Ø.010Ⓜ|A|B|C|", ())}
USUAL |= {f"circled-{c}": ("|⌖|Ø.010@|A|", ()) for c in "MLSFTARGXNC"}
BEHIND_A_DATUM = ("datum-translation", "datum-orientation-only", "datum-freedom", *(f"word-{w}" for w in ("ALS", "SL", "PL", "PT", "DV", "MD", "LD", "PD")))
BEHIND_A_SIZE = tuple(f"word-{w}" for w in ("CT", "UF", "ACS", "SCS"))


def usual(name):
    """(text, sizes), or None when the sign stands without a text, or has it inside."""
    row = signs.rows()[name]
    if name in USUAL:
        return USUAL[name]
    if name in BEHIND_A_DATUM:
        return "|⌖|Ø.010|A@|", ()
    if name in BEHIND_A_SIZE:
        return "2X Ø.500 @", ("2XØ.500",)
    if name.startswith("word-"):
        return "|⌖|.010 @|A|", ()
    if name.startswith("criterion-"):
        return "Ø.500 @", ("Ø.500",)
    if name.startswith("indicator-"):
        return "|∥|.002|A| @", ()
    if row["family"] == "surface":
        return "125 @", ()
    if row["family"] == "welding":
        return ".25 @", ()
    return None


# How a frame can look, beside a basic size: with one, two, three and five cells, and two frames one over the other.
FRAMES = {
    "a frame with one cell": "|@|", "a frame with two cells": "|@|.010|", "a frame with three cells": "|@|Ø.010|A|", "a full frame": "|@|Ø.010Ⓜ|A|B|C|",
    "two frames, one over the other": "|@|Ø.010Ⓜ|A|B|C|\n|@|Ø.005|A|",
}
