"""Family 6 of the dimension charts (#266): one size of 40 mm, or a hole of 20 mm, with each kind of tolerance and in two units. The limits of the
fits are those that docs/reading.md of this repository has as an example. Original code, no packages.
"""

from alphabet import MINUS
from families import Family, bar
from paper import DIA, PM

SIZES = Family(6, "tolerances on a size", "mm")
row = lambda *of: ("row", *of)


def forty(name, parts, value=40.0, wide=40, **more):
    """A box with one block and this at its dimension."""
    SIZES.box(name)(lambda b: b.dim(*bar(b, wide, 16), -32, parts, value, **more))


forty("plus and minus", f"40 {PM}0.1", tolerance=[0.1, -0.1])
forty("two rows of limits", row("40", ("stack", "+0.2", f"{MINUS}0.1")), tolerance=[0.2, -0.1])
forty("two rows, one is 0", row("40", ("stack", "+0.1", "0")), tolerance=[0.1, 0])
forty("two limits in line", "40 +0.10 -0.05", tolerance=[0.1, -0.05])
forty("one limit only", "40.0 -0.2", tolerance=[0, -0.2])
forty("tolerance under the line", "40", text="over", below=f"{PM}0.1", tolerance=[0.1, -0.1])
forty("upper over lower size", ("stack", "40.1", "39.9"), 40.1, tolerance=[0, -0.2])
forty("both sizes in line", "39.9-40.1", 40.1, tolerance=[0, -0.2], also=[[39.9, 0.2, 0]])
forty("MAX", "40 MAX")
forty("MIN", "40 MIN")
forty("basic size", ("box", "40"), basic=True)


def hole(name, d, words, **more):
    """Each has its own size, so that the reader counts one circle of it."""
    @SIZES.box(name)
    def _(b):
        b.place(-40, -18)
        b.block(-16, -14, 16, 14)
        b.ring(0, 0, d)
        b.at_round(0, 0, d, 55, 50 - d / 2, [[(f"{DIA}{d} {words}", {"value": d, "kind": "diameter", "measures": b.circle(0, 0, d), **more})]], shoulder=5)


hole("fit of a hole", 18, "H7", fit="H7")
hole("fit of a shaft", 22, "g6", fit="g6")
hole("fit of both", 24, "H7/g6", fit="H7/g6")
hole("fit and its limits", 20, "H7 (+0.021/0)", fit="H7", tolerance=[0.021, 0])
hole("plus and minus at a hole", 16, f"{PM}0.05", tolerance=[0.05, -0.05])

forty("inches in square brackets", "50.8 [2.00]", 50.8, 50.8, second=2.0)
forty("inches in round brackets", "50.8 (2.00)", 50.8, 50.8, second=2.0)
forty("two units, over and under", "50.8", 50.8, 50.8, text="over", below="[2.00]", second=2.0)


@SIZES.box("a tolerance frame under it")
def _(b):
    b.place(-46, -26)
    b.block(-16, -14, 16, 14)
    b.ring(0, 0, 19)
    b.at_round(0, 0, 19, 55, 62, [[(f"{DIA}19 {PM}0.05", {"value": 19, "kind": "diameter", "measures": b.circle(0, 0, 19), "tolerance": [0.05, -0.05]})]], shoulder=5)
    x, y = b.on((0, 0))
    b.other(x + 60, y + 53, ("frame", "\u2316", f"{DIA}0.1", "A", "B"), "tolerance frame", at="left")
