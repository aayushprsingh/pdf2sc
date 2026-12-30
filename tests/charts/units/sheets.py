"""The unit sheets as data, and the command that writes them (#301, skill 3): sheets that do not name their unit, each an easy part.

python3 -I tests/charts/units/sheets.py [folder]     all sheets as PDF and truth.json, by default in target/charts/units

a: one sign alone; b: two signs that agree; c: signs against each other; d: both units at the sizes; e: old habits. Each sheet knows its
true unit, because the part was thought out in it. All parts, names and numbers are made up; the drill #7 is that of
plugin/src/build/thread_table.rs. Original code, no packages.
"""

import json
import pathlib
import sys
from dataclasses import dataclass
from fractions import Fraction
from itertools import combinations

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from draw import LIMITS, THREAD, UNDER, draw, pen  # noqa: E402

PM = "\u00b1"
OUT = pathlib.Path(__file__).resolve().parents[3] / "target/charts/units"
# In the order of plate() and sleeve() in draw.py.
VALUES = {
    "whole": {"plate": (120, 70, 12, 9, 15, 32), "sleeve": (60, 44, 30, 14, 32, 70, 16)},
    "tenth": {"plate": (112.5, 67.5, 12.5, 8.5, 12.5, 30.5), "sleeve": (62.5, 44.5, 31.5, 14.5, 31.5, 72.5, 16.5)},
    "small": {"plate": (4.5, 2.75, 0.375, 0.28125, 0.5, 0.875), "sleeve": (2.25, 1.625, 1.125, 0.5, 1.125, 2.625, 0.5625)},
    "large": {"plate": (9.5, 6.25, 1.25, 1.06, 1.25, 2.12), "sleeve": (4.75, 3.25, 2.12, 1.25, 2.5, 5.5, 1.12)},
    "heavy": {"plate": (60, 36, 2, 1, 12, 14), "sleeve": (30, 24, 18, 10, 12, 36, 12)},
    "inches in mm": {"plate": (114.3, 69.85, 9.525, 7.14375, 12.7, 22.225), "sleeve": (57.15, 41.275, 28.575, 12.7, 28.575, 66.675, 14.2875)},
}


def fraction(v):
    whole, rest = divmod(Fraction(v).limit_denominator(64), 1)
    return " ".join([str(whole)] * (whole > 0) + [str(rest)] * (rest > 0))


def lead(v):
    return f"{v:.3f}".removeprefix("0")


def two(v, places=2):
    """A half goes up: 9.525 is 9.53."""
    return f"{v + 1e-9:.{places}f}"


WRITE = {"lead": lead, "zero": "{:.3f}".format, "fraction": fraction, "two": two, "two lead": lambda v: f"{v:.2f}".removeprefix("0"),
         "one": "{:.1f}".format, "plain": "{:g}".format, "comma": lambda v: f"{v:g}".replace(".", ","), "three": "{:.3f}".format}
# A sign: how the numbers are written, or what else stands on the sheet. "at": behind two sizes; "bore": behind the bore;
# "row": in the title block; "holes": in place of the diameter of the four holes, with the diameter that is drawn.
SIGNS = {
    "inch": {
        ".250": {"numbers": "lead"}, "0.250": {"numbers": "zero"}, "fractions": {"numbers": "fraction"},
        f"{PM}.005": {"at": f" {PM}.005"}, f"{PM}1-64": {"row": ("FRACTIONS", f"{PM}1/64")}, "+.002 -.000": {"bore": f"{LIMITS}+.002{LIMITS}-.000"},
        ".XXX": {"row": ("TOLERANCES", f".XXX {PM}.005")}, "1-4-20": {"holes": ("1/4-20 UNC", 0.25)}, "10-32": {"holes": ("#10-32 UNF", 0.19)},
        "7 DRILL": {"holes": ("#7 DRILL", 0.201)}, "scale": {"scale": True}},
    "mm": {
        "whole": {"numbers": "plain", "set": "whole"}, "12.70": {"numbers": "two", "set": "inches in mm"}, "12,5": {"numbers": "comma"},
        f"{PM}0.1": {"at": f" {PM}0.1"}, f"{PM}0,1": {"row": ("TOLERANCES", f"{PM}0,1")}, "ISO 2768": {"row": ("TOLERANCES", "ISO 2768-m")},
        "H7": {"bore": " H7"}, "M6": {"holes": ("M6", 6)}, "scale": {"scale": True}},
}
# The threads and drills of each unit, with their diameter in it.
OWN = {unit: [s["holes"] for s in some.values() if "holes" in s] for unit, some in SIGNS.items()}
# Two that a sheet has not both: two ways to write its numbers, a point and a comma, two general tolerances in one row.
NEVER = [{"12,5", f"{PM}0.1"}, {f"{PM}0,1", "ISO 2768"}, {f"{PM}0,1", f"{PM}0.1"}]


@dataclass
class One:
    name: str
    unit: str
    signs: tuple  # what the sheet shows, for a person
    shape: str
    values: tuple
    say: object  # (the name of a size, its value) -> its words
    rows: tuple = ()
    notes: tuple = ()
    scale: bool = False  # does the title block name it?
    scale_said: str = ""
    true_size: bool = False  # else the sheet was printed a little smaller
    lines: float = 0  # points for one unit of the part, when they are not those of the unit
    paper: str = ""  # that of the other countries
    under: bool = False
    stacked: bool = False


def sheet(name, unit, signs=(), more=(), shape=None, numbers=None, values=None, write=None, **rest):
    """`signs`: names in SIGNS, of any unit; `more`: signs that are written out, as in SIGNS; `numbers` and `values`: names of WRITE and VALUES."""
    said = [next(SIGNS[u][s] for u in (unit, "mm", "inch") if s in SIGNS[u]) for s in signs] + [dict(m) for m in more]
    get = lambda key: [s[key] for s in said if key in s]
    numbers = numbers or (get("numbers") or ["two" if unit == "inch" else "plain"])[0]
    values = values or (get("set") or [("small" if get("numbers") or numbers != "two" else "large") if unit == "inch" else "tenth"])[0]
    holes, at, bore = get("holes"), "".join(get("at")), "".join(get("bore"))
    shape = shape or ("plate" if holes or sum(map(ord, name)) % 2 else "sleeve")
    v = list(VALUES[values][shape])
    wide = lambda hole: round(hole[1] * (1 if hole in OWN[unit] else 25.4 if unit == "mm" else 1 / 25.4), 4)
    if holes:
        v[3] = wide(holes[0])
    if len(holes) > 1:  # the second one takes the place of the bore
        v[5] = wide(holes[1])

    def say(size, value):
        if size == "hole" and holes:
            return THREAD + holes[0][0]
        if size == "bore" and len(holes) > 1:
            return THREAD + holes[1][0]
        tail = at if size in ("long", "wide") else bore if size == "bore" else ""
        # Beside a tolerance in decimals no one writes a fraction.
        return WRITE["lead" if numbers == "fraction" and tail else numbers](value) + tail
    scale = bool(get("scale")) or rest.pop("scale", False)
    return One(name, unit, tuple(signs) + tuple(" ".join(w) if isinstance(w, tuple) else w.replace(LIMITS, " ").strip() for m in more for w in m.values()), shape, tuple(v), write or say, tuple(get("row")) + tuple(rest.pop("rows", ())), scale=scale,
               true_size=rest.pop("true_size", scale), stacked=LIMITS in bore, **rest)


def pair(unit, one, two):
    return not ("numbers" in SIGNS[unit][one] and "numbers" in SIGNS[unit][two] or {one, two} in NEVER)


def tolerance(words):
    return {"row": ("TOLERANCES", words)}


def alone():
    for unit, some in SIGNS.items():
        for sign in some:
            yield sheet(f"a-{unit}-{sign}", unit, (sign,))
        yield sheet(f"a-{unit}-nothing", unit)
        yield sheet(f"a-{unit}-usual scale without its name", unit, true_size=True)
    # More ways to write a tolerance: which of them say the unit?
    for name, more in (("2 places", tolerance(f"{PM}.01")), ("a zero", tolerance(f"{PM}0.005")), (".XX", tolerance(f".XX {PM}.01")), ("X.XX", tolerance(f"X.XX {PM}0.01")),
                       ("at sizes a zero", {"at": f" {PM}0.02"}), ("inline", {"bore": " +.002/-.000"})):
        yield sheet(f"a-inch-tolerance {name}", "inch", more=(more,))
    yield sheet("a-inch-tolerance one place", "inch", more=({"at": f" {PM}0.1"},), numbers="one", values="heavy")
    yield sheet("a-inch-tolerance 1-8", "inch", more=({"row": ("FRACTIONS", f"{PM}1/8")},), numbers="one", values="heavy")
    for name, more in (("0.05 at sizes", {"at": f" {PM}0.05"}), ("0.2 at sizes", {"at": f" {PM}0.2"}), ("0.3", tolerance(f"{PM}0.3")), ("X.X", tolerance(f"X.X {PM}0.1")),
                       ("one side", {"bore": f"{LIMITS}+0.02{LIMITS}0"}), ("ISO 2768-mK", tolerance("ISO 2768-mK")), ("0.01", tolerance(f"{PM}0.01"))):
        yield sheet(f"a-mm-tolerance {name}", "mm", more=(more,))


def agree():
    for unit, some in SIGNS.items():
        for one, two in combinations(some, 2):
            if pair(unit, one, two):
                yield sheet(f"b-{unit}-{one}--{two}", unit, (one, two))


def against():
    """The unit is that of the part. What is against it stands on real sheets for a good reason: a screw that is bought, a title block of
    another country, a fit that both use."""
    for name, signs in (
            ("numbers and M6", (".250", "M6")), ("numbers, general and M6", (".250", ".XXX", "M6")), ("fractions and M6", ("fractions", "M6")), ("zeros and M6", ("0.250", "M6")),
            ("general and M6", (".XXX", "M6")), ("numbers and H7", (".250", "H7")), ("numbers, general and H7", (".250", ".XXX", "H7")), ("numbers and ISO 2768", (".250", "ISO 2768")),
            ("scale and M6", ("scale", "M6")), ("only M6 and ISO 2768", ("M6", "ISO 2768")), ("only M6 and H7", ("M6", "H7"))):
        yield sheet(f"c-inch-{name}", "inch", signs)
    yield sheet("c-inch-whole numbers", "inch", numbers="plain", values="heavy")
    yield sheet("c-inch-whole numbers and M6", "inch", ("M6",), numbers="plain", values="heavy")
    yield sheet("c-inch-whole numbers and 1-4-20", "inch", ("1-4-20",), numbers="plain", values="heavy")
    for name, signs in (("ISO 2768", ("ISO 2768",)), ("H7", ("H7",)), (f"{PM}0.1", (f"{PM}0.1",)), ("H7 and M6", ("H7", "M6"))):
        yield sheet(f"c-inch-whole numbers and {name}", "inch", signs, numbers="plain", values="heavy")
    yield sheet("c-inch-lines at a scale of mm", "inch", (".250",), lines=20 * pen.MM, true_size=True)
    for name, signs in (
            ("numbers and 1-4-20", ("whole", "1-4-20")), ("numbers, ISO 2768 and 1-4-20", ("whole", "ISO 2768", "1-4-20")), ("ISO 2768 and 1-4-20", ("ISO 2768", "1-4-20")),
            ("H7 and 1-4-20", ("H7", "1-4-20")), ("comma and 1-4-20", ("12,5", "1-4-20")), ("numbers and .XXX", ("whole", ".XXX")), ("numbers, H7 and .XXX", ("whole", "H7", ".XXX")),
            ("numbers and 7 DRILL", ("whole", "7 DRILL")), ("scale and 1-4-20", ("scale", "1-4-20")), ("scale and .XXX", ("scale", ".XXX")), ("only 1-4-20 and .XXX", ("1-4-20", ".XXX")),
            ("only 10-32 and .XXX", ("10-32", ".XXX"))):
        yield sheet(f"c-mm-{name}", "mm", signs)
    # An American part, now in mm: its numbers are 12.70 and 88.90, and its title block and its screws are the old ones.
    xx = tolerance(f".XX {PM}.01")
    for name, signs, more in ((".XXX", (".XXX",), ()), (".XX", (), (xx,)), ("1-4-20", ("1-4-20",), ()), ("1-4-20 and .XXX", ("1-4-20", ".XXX"), ()),
                              ("7 DRILL and .XX", ("7 DRILL",), (xx,)), (f"{PM}1-64", (f"{PM}1-64",), ())):
        yield sheet(f"c-mm-converted and {name}", "mm", ("12.70", *signs), more)
    yield sheet("c-mm-three places, 1-4-20 and .XXX", "mm", ("1-4-20", ".XXX"), numbers="three", values="whole")
    yield sheet("c-mm-lines at a scale of inches", "mm", ("whole",), lines=pen.INCH / 50, true_size=True)


def both():
    inch, mm = lambda v: lead(v), lambda v: two(v * 25.4)
    for name, form, more in (
            ("inch [mm]", lambda v: f"{inch(v)} [{mm(v)}]", {}), ("mm [inch]", lambda v: f"{mm(v)} [{inch(v)}]", {}), ("inch (mm)", lambda v: f"{inch(v)} ({mm(v)})", {}),
            ("mm (inch)", lambda v: f"{mm(v)} ({inch(v)})", {}), ("inch over [mm]", lambda v: f"{inch(v)}{UNDER}[{mm(v)}]", {"under": True}),
            ("mm over [inch]", lambda v: f"{mm(v)}{UNDER}[{inch(v)}]", {"under": True}), ("inch over mm", lambda v: f"{inch(v)}{UNDER}{mm(v)}", {"under": True}),
            ("mm over inch", lambda v: f"{mm(v)}{UNDER}{inch(v)}", {"under": True}), ("one place", lambda v: f"{inch(v)} [{two(v * 25.4, 1)}]", {}),
            ("a zero", lambda v: f"{v:.3f} [{mm(v)}]", {})):
        yield sheet(f"d-both-{name}", "inch", write=lambda size, v, form=form: form(v), values="small", shape="plate", **more)
    some = lambda size, v: f"{inch(v)} [{mm(v)}]" if size in ("long", "wide", "bore") else inch(v)
    yield sheet("d-both-at three sizes", "inch", write=some, values="small", shape="plate")


def habits():
    yield sheet("e-inch-two places", "inch", numbers="two", values="small")
    yield sheet("e-inch-two places without zero", "inch", numbers="two lead", values="small")
    yield sheet("e-inch-two places and 1-4-20", "inch", ("1-4-20",), numbers="two", values="small")
    yield sheet("e-inch-two places and .XX", "inch", more=(tolerance(f".XX {PM}.01"),), numbers="two", values="small")
    yield sheet("e-mm-three places", "mm", numbers="three", values="whole")
    yield sheet("e-mm-three places and M6", "mm", ("M6",), numbers="three", values="whole")
    yield sheet("e-mm-three places and 0.05", "mm", more=({"at": f" {PM}0.050"},), numbers="three", values="whole")
    yield sheet("e-mm-three places and scale", "mm", numbers="three", values="tenth", scale=True)
    yield sheet("e-mm-three places and .XXX", "mm", (".XXX",), numbers="three", values="whole")
    yield sheet("e-mm-tiny part without zeros", "mm", numbers="lead", values="small")
    yield sheet("e-mm-tiny part without zeros and .005", "mm", (f"{PM}.005",), numbers="lead", values="small")


def every():
    out = {one.name: one for made in (alone, agree, against, both, habits) for one in made()}
    for i, one in enumerate(out.values()):  # a third of them on the paper of the other countries: that is no sign
        one.paper = ("inch" if one.unit == "mm" else "mm") if i % 3 == 0 else one.unit
    return out


def file_name(name):
    return name.replace(PM, "pm").replace(" ", "_") + ".pdf"


def write(out, names=None):
    """The sheets as PDF; gives for each its path and what is true about it."""
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    truth = {}
    for name, one in every().items():
        if names is None or name in names:
            s, sizes = draw(one)
            (out / file_name(name)).write_bytes(s.pdf())
            truth[name] = {"file": file_name(name), "unit": one.unit, "both": name.startswith("d-"), "signs": one.signs, "sizes_mm": sizes}
    return truth


def main():
    out = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else OUT
    truth = write(out)
    rows = ",\n".join(f" {json.dumps(name)}: {json.dumps(one, ensure_ascii=False)}" for name, one in truth.items())
    (out / "truth.json").write_text("{\n" + rows + "\n}\n", encoding="utf-8")
    print(f"{len(truth)} sheets in {out}")


if __name__ == "__main__":
    main()
