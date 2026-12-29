"""Drawings of tests/ that do not name their projection, and whose full lines say it (#201, plugin/src/build/which_side.rs), for
test_import.py: the volume and the box of each by school arithmetic from the numbers on its sheet. Original code."""

import math

from units import INCH


def disc(across):
    return math.pi / 4 * across**2


# A step at one end; both holes are beside it.
STEP_PLATE = (120 * 60 * 16 - 30 * 60 * 8 - 2 * disc(11) * 16, [120, 60, 16], 1, [])
# The volume and the box in mm, the unit, and what is on no sheet in that unit: each has a mark in the design.
BY_EDGES = {
    # The foot goes from end to end and the leg stands on it. Two holes go through the foot, one through the leg. 1.250 over 1.245
    # is a size of 1.250. No size says how
    # high the two holes of the foot are, nor how far in the hole of the leg is.
    "drawings/02-bracket.pdf": (
        (6 * 2 * 1 + 1.25 * 2 * 3.5 - 2 * disc(0.375) * 2 - disc(0.75) * 1.25) * INCH**3,
        [6 * INCH, 2 * INCH, 4.5 * INCH],
        INCH,
        [0.5, 1],
    ),
    "made/clean.pdf": STEP_PLATE,
    # The distance between its two holes is not on it, and follows from the others.
    "made/missing.pdf": STEP_PLATE,
}


def says_its_projection(name, report):
    """What was taken from the lines is told."""
    rows = [i["title"] for i in report["items"]]
    assert any("third-angle projection, by their edges" in r for r in rows), (name, rows)
