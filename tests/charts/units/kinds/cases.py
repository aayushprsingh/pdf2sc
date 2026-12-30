"""Sheets that ask what kind of sheet they are, as data: in inch, in mm, with both at each size, or mixed (#301).

python3 -I tests/charts/units/kinds/cases.py [folder]     all sheets as PDF and truth.json, by default in target/charts/units-kinds

Each part is drawn as large as it is, so the true length of each size is known whatever its number says. The first letters of a name are its
kind. Each kind has look-alikes: a bought screw, bar stock in a note, one size with a second unit. All parts and numbers are made up.
Original code, no packages.
"""

import json
import pathlib
import sys
from dataclasses import dataclass

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from draw import THREAD, UNDER, draw  # noqa: E402
from sheets import One, fraction, lead, two  # noqa: E402

OUT = HERE.parents[3] / "target/charts/units-kinds"
PM = "\u00b1"
NAMES = {"plate": ("edge", "pitch", "long", "rise", "wide", "thick", "hole", "bore"), "sleeve": ("edge", "pitch", "long", "wide", "thick", "rise", "bore")}
# In the order of plate() and sleeve() in ../draw.py. A plate: long, wide, thick, the hole, the edge, the bore.
MM = {"plate": (120, 70, 12, 9, 15, 32), "sleeve": (60, 44, 30, 14, 32, 70, 16)}
INCH = {"plate": (4.5, 2.75, 0.375, 0.28125, 0.5, 0.875), "sleeve": (2.25, 1.625, 1.125, 0.5, 1.125, 2.625, 0.5625)}
IN_MM, IN_INCH = (("UNITS", "MM"),), (("UNITS", "INCHES"),)


@dataclass
class Case:
    kind: str
    name: str
    sheet: One
    ask: bool = False  # nobody can know the unit of some sizes: a mark at each of them, or a question, is right
    marks: tuple = ()  # the sizes that were taken in the other unit and name none: each needs a mark


def case(kind, name, unit, own=None, say=None, shape="plate", values=None, rows=None, notes=(), ask=False, marks=(), under=False):
    """`own`: name of a size -> (what stands there, its true length in `unit`, or none when it is that of the part); `say`: how the others are written."""
    own = own or {}
    say = say or (lead if unit == "inch" else "{:g}".format)
    v = list(values or (INCH if unit == "inch" else MM)[shape])
    # Where each size stands in the values. The others follow from them: the pitch is the length without two edges.
    at = {"plate": {"long": 0, "wide": 1, "thick": 2, "hole": 3, "edge": 4, "bore": 5}, "sleeve": {"wide": 0, "rise": 1, "thick": 2, "edge": 3, "pitch": 4, "long": 5, "bore": 6}}[shape]
    for size, (_, true) in own.items():
        if true is not None:
            v[at[size]] = true
    words = lambda size, value: own[size][0] if size in own else say(value)
    rows = rows if rows is not None else IN_INCH if unit == "inch" else IN_MM
    return Case(kind, f"{kind}-{name}", One(f"{kind}-{name}", unit, (), shape, tuple(v), words, rows=tuple(rows), notes=tuple(notes), under=under), ask, marks)


def inch():
    k = lambda *a, **b: case("inch", *a, "inch", **b)
    named = lambda v: lead(v) + '"'
    yield k("plain")
    yield k("fractions", say=fraction)
    yield k("each size has its sign", say=named, rows=())
    yield k("each size says IN", say=lambda v: f"{v:.3f} IN", rows=())
    yield k("M6 holes", own={"hole": (THREAD + "M6", 6 / 25.4)})
    yield k("M6 holes, each size has its sign", say=named, rows=(), own={"hole": (THREAD + "M6", 6 / 25.4)})
    yield k("a tap in the notes", notes=("TAP M8X1.25 BEFORE PLATING",))
    yield k("a metric pin in the notes", notes=("PRESS 6 MM DOWEL PIN AFTER ANODIZE",))
    yield k("metric stock in the notes", notes=("MAKE FROM 20 MM PLATE",))
    yield k("a bearing in the notes", notes=("FITS BEARING 608, 22 MM OD",))
    yield k("ISO 2768", rows=(*IN_INCH, ("TOLERANCES", "ISO 2768-m")))
    yield k("sleeve", shape="sleeve")
    yield k("sleeve, each size has its sign", shape="sleeve", say=named, rows=())
    yield k("one size has mm too", own={"long": ("4.500 [114.30]", None)})
    yield k("large whole numbers", say="{:g}".format, values=(60, 36, 2, 1, 12, 14))
    yield k("a sign at some sizes", own={"long": ('4.500"', None), "wide": ('2.750"', None)})


def mm():
    k = lambda *a, **b: case("mm", *a, "mm", **b)
    named = "{:g} mm".format
    yield k("plain")
    yield k("comma", say=lambda v: f"{v:g}".replace(".", ","), values=(112.5, 67.5, 12.5, 8.5, 12.5, 30.5))
    yield k("each size has its unit", say=named, rows=())
    yield k("1-4-20 holes", own={"hole": (THREAD + "1/4-20 UNC", 6.35)})
    yield k("1-4-20 holes, each size has its unit", say=named, rows=(), own={"hole": (THREAD + "1/4-20 UNC", 6.35)})
    yield k("10-32 holes", own={"hole": (THREAD + "#10-32 UNF", 4.83)})
    yield k("a number drill", own={"hole": (THREAD + "#7 DRILL", 5.11)})
    yield k("a pipe thread in the notes", notes=("PLUG WITH 1/8 NPT",))
    yield k("bar stock in the notes", notes=('MAKE FROM 1/2" BAR STOCK',))
    yield k("a drill in the notes", notes=('BREAK EDGES WITH 1/4" DRILL',))
    yield k("material in inches", notes=('MATERIAL: 1/2" PLATE',))
    yield k("sleeve", shape="sleeve")
    yield k("an old inch part", say=two, values=(114.3, 69.85, 9.525, 7.14375, 12.7, 22.225))
    yield k("one size has inches too", own={"long": ("120 [4.724]", None)})
    yield k("three places", say="{:.3f}".format)
    yield k("a unit at some sizes", own={"long": ("120 mm", None), "wide": ("70 mm", None)})


def both():
    # What stands at each size: {i} the inches, {m} the mm.
    forms = {"inch [mm]": "{i} [{m}]", "mm [inch]": "{m} [{i}]", "[mm] inch": "[{m}] {i}", "inch over [mm]": "{i}\n[{m}]", "mm over [inch]": "{m}\n[{i}]", "both named": '{i}"\n{m} mm',
             "both named, mm first": '{m} mm\n{i}"', "inch (mm)": "{i} ({m})"}
    for u in ("inch", "mm"):
        k = 25.4 if u == "inch" else 1
        for name, form in forms.items():
            form = form.replace("\n", UNDER)
            text = lambda v, form=form, k=k, u=u: form.format(i=lead(v * k / 25.4), m=two(v * k) if u == "inch" else f"{v:g}")
            thread = {"hole": (THREAD + ("M6" if u == "inch" else "1/4-20 UNC"), 6 / 25.4 if u == "inch" else 6.35)} if name == "mm [inch]" else {}
            yield case("both", f"{u}, {name}", u, thread, say=text, rows=(), under=UNDER in form)


def mixed():
    metric = lambda *a, **b: case("mixed", *a, "mm", **b)
    imperial = lambda *a, **b: case("mixed", *a, "inch", **b)
    half = {"thick": ('1/2"', 12.7)}
    three = {"long": ('5"', 127), "wide": ('2.75"', 69.85), "thick": ('1/2"', 12.7)}
    yield metric("half an inch thick, mm else", own=half)
    yield metric("half an inch thick, no unit named", own=half, rows=())
    yield metric("three sizes with a sign", own=three)
    yield metric("three sizes with a sign, no unit named", own=three, rows=())
    yield metric("one size says IN", own={"thick": ("0.500 IN", 12.7)})
    yield metric("a bore in inches", own={"bore": ('1 1/4"', 31.75)})
    yield metric("a tolerance at the inches", own={"wide": (f'2.750" {PM}.005', 69.85)})
    yield metric("a sleeve with a bore in inches", shape="sleeve", own={"bore": ('.625"', 15.875)})
    yield metric("each size has its own, mostly mm", own=three, say="{:g} mm".format, rows=())
    yield metric("a thread too", own={**half, "hole": (THREAD + "1/4-20 UNC", 6.35)})
    yield imperial("a bearing seat in mm", own={"bore": ("22 mm", 22 / 25.4)})
    yield imperial("bore and holes in mm", own={"bore": ("22 mm", 22 / 25.4), "hole": ("8 mm", 8 / 25.4)})
    yield imperial("bore and holes in mm, no unit named", own={"bore": ("22 mm", 22 / 25.4), "hole": ("8 mm", 8 / 25.4)}, rows=())
    yield imperial("each size has its own, mostly inch", own={"bore": ("22 mm", 22 / 25.4), "hole": ("8 mm", 8 / 25.4), "thick": ("7 mm", 7 / 25.4)}, say=lambda v: lead(v) + '"', rows=())
    yield imperial("a sleeve for a bearing", shape="sleeve", own={"bore": ("8 mm", 8 / 25.4), "wide": ("22 mm", 22 / 25.4)}, values=(1, 0.8, 0.6, 0.5, 1.125, 2.625, 0.3))
    # From here on a size does not name the unit that it was made in.
    yield imperial("a bearing seat without a unit", own={"bore": ("22", 22 / 25.4)}, marks=("bore",))
    yield imperial("a bearing seat of 22, 8 and 7", own={"bore": ("22", 22 / 25.4), "hole": ("8", 8 / 25.4), "thick": ("7", 7 / 25.4)}, marks=("bore", "hole", "thick"))
    yield metric("a plate of .500 without a sign", own={"thick": (".500", 12.7)}, marks=("thick",))
    yield metric("holes of 3-8 without a sign", own={"hole": ("3/8", 9.525)}, marks=("hole",))
    yield metric("a sign at one and none at the other", own={"thick": ('1/2"', 12.7), "bore": ("1.250", 31.75)}, marks=("bore",))
    # Half of the sizes in each unit, and none says its own.
    halves = {"long": ("5.000", 127), "wide": ("2.750", 69.85), "thick": (".500", 12.7), "bore": ("1.250", 31.75)}
    yield metric("half and half, a title block that says mm", own=halves, ask=True)
    yield metric("half and half, and no word", own=halves, rows=(), ask=True)


def every():
    out = {}
    for made in (inch, mm, both, mixed):
        for one in made():
            assert one.name not in out, one.name
            out[one.name] = one
    return out


def file_name(name):
    for sign, word in {"[": "sq ", "]": "", "(": "rd ", ")": "", ",": "", " ": "_"}.items():
        name = name.replace(sign, word)
    return name + ".pdf"


def write(out, names=None):
    """The sheets as PDF; gives for each its path and what is true about it."""
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    truth = {}
    for name, one in every().items():
        if names is not None and name not in names:
            continue
        paper, sizes = draw(one.sheet)
        path = file_name(name)
        (out / path).write_bytes(paper.pdf())
        where = dict(zip(NAMES[one.sheet.shape], sizes))
        k = 25.4 if one.sheet.unit == "inch" else 1
        words = {n: one.sheet.say(n, v / k) for n, v in where.items()}
        truth[name] = {"file": path, "kind": one.kind, "ask": one.ask, "marks": one.marks, "sizes": {n: {"words": words[n], "mm": where[n]} for n in where}}
    assert len({t["file"] for t in truth.values()}) == len(truth), "each sheet has its own file"
    return truth


def main():
    out = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else OUT
    truth = write(out)
    rows = ",\n".join(f" {json.dumps(name)}: {json.dumps(one, ensure_ascii=False)}" for name, one in truth.items())
    (out / "truth.json").write_text("{\n" + rows + "\n}\n", encoding="utf-8")
    print(f"{len(truth)} sheets in {out}")


if __name__ == "__main__":
    main()
