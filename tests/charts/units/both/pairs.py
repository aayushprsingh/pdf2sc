"""The sheets with inch AND mm at a size as data, and the command that writes them (#301, skill 3): which of the two counts?

python3 -I tests/charts/units/both/pairs.py [folder]     all sheets as PDF and truth.json, by default in target/charts/units-both

The part is thought out in one unit, the main one; the other number is converted and rounded here. a: one sign alone; b: two that agree;
c: against each other; d: the two numbers do not agree; e: both tolerances; f: other forms. All numbers are made up. Original code, no packages.
"""

import json
import pathlib
import sys
from dataclasses import dataclass, field
from decimal import ROUND_DOWN, ROUND_HALF_UP, Decimal
from fractions import Fraction
from itertools import combinations

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from paint import PM, THREAD, draw  # noqa: E402

OUT = pathlib.Path(__file__).resolve().parents[4] / "target/charts/units-both"
NAMES = ("edge", "pitch", "long", "rise", "wide", "thick", "hole", "bore")
# In the order of plate() in ../draw.py: long, wide, thick, the hole, the edge, the bore.
VALUES = {
    "inch": {"round": ("4.5", "2.75", ".375", ".25", ".5", ".875"), "odd": ("4.463", "2.763", ".387", ".283", ".517", ".877")},
    "mm": {"round": ("120", "70", "12", "9", "15", "32"), "odd": ("113.3", "70.1", "9.7", "7.3", "13.1", "22.3"),
           "fine": ("113.37", "70.19", "9.83", "7.19", "13.13", "22.28"), "of inches": ("114.3", "69.85", "9.53", "6.35", "12.7", "22.23")},
}
MIXED = ("4.5", "2.75591", ".375", ".25", ".5", ".98425")  # some sizes thought out in inch, two in mm: 70 and 25
OTHER = {"inch": "mm", "mm": "inch"}
MARK = {"inch": '"', "mm": " mm"}
WORD = {"inch": "INCHES", "mm": "MM"}
FORMS = {  # {a}: the main number, {b}: the converted one
    "a [b]": "{a} [{b}]", "[b] a": "[{b}] {a}", "a over [b]": "{a}\n[{b}]", "[b] over a": "[{b}]\n{a}",
    "a (b)": "{a} ({b})", "a over (b)": "{a}\n({b})", "(b) over a": "({b})\n{a}",
    "b [a]": "{b} [{a}]", "b over [a]": "{b}\n[{a}]", "[a] over b": "[{a}]\n{b}", "b (a)": "{b} ({a})",
    "a over b, named": "{a}{ua}\n{b}{ub}", "b over a, named": "{b}{ub}\n{a}{ua}", "a over b": "{a}\n{b}", "b over a": "{b}\n{a}",
    "a / b": "{a} / {b}", "b / a": "{b} / {a}",
}
NAMED, BARE = ("a over b, named", "b over a, named"), ("a over b", "b over a")
GENERAL = {"inch": ("TOLERANCES", f".XXX {PM}.005"), "mm": ("TOLERANCES", "ISO 2768-m")}
AT = {"inch": ".005", "mm": "0.1"}
THREADS = {"inch": ("1/4-20 UNC", {"inch": ".25", "mm": "6.35"}), "mm": ("M6", {"inch": ".2362", "mm": "6"})}
ONE_TO_ONE = "two signs, one against one: nobody can know it"


def written(v, unit, places, how=ROUND_HALF_UP):
    """`places`: how many behind the point; "fraction"; or "few", as many as the number needs. Inches below 1 have no zero before the point."""
    if places == "fraction":
        whole, rest = divmod(Fraction(v), 1)
        return " ".join([str(whole)] * (whole > 0) + [str(rest)] * (rest > 0))
    words = f"{v.normalize():f}" if places == "few" else f"{v.quantize(Decimal(1).scaleb(-places), rounding=how):f}"
    return words.removeprefix("0") if unit == "inch" and "." in words else words


def turned(v, unit):
    """The same length in the other unit, not rounded yet."""
    return v * Decimal("25.4") if unit == "inch" else v / Decimal("25.4")


@dataclass
class One:
    name: str
    unit: str  # the main one, in which the part was thought out
    why: str
    want: str  # take: the main unit; mark: a person has to look, or to be asked
    shape: str
    values: tuple
    words: dict  # name of the size -> what stands at it
    pairs: dict  # name of the size -> (its true value, the main number, the other number), as written
    rows: tuple = ()
    notes: tuple = ()
    table: tuple = ()
    slip: str = ""  # the size whose two numbers, or tolerances, do not agree
    limits: dict = field(default_factory=dict)  # name of the size -> the tolerance of the main unit
    close: bool = False


def sheet(name, unit, form, why, numbers="odd", own=None, other=None, want="take", at="", only=NAMES, slip=None, say=None, thread="", cut=False, apart="", **rest):
    """`own` and `other`: places behind the point of the main and of the converted number; `at`: the unit of the number with the tolerance;
    `slip`: (a size, "main" or "other", what makes the wrong number of the right one); `cut`: converted without rounding;
    `apart`: the size whose two tolerances do not agree."""
    v = [Decimal(n) for n in (MIXED if numbers == "mixed" else VALUES[unit][numbers])]
    own = own if own is not None else 3 if unit == "inch" else {"round": 0, "odd": 1, "fine": 2, "of inches": 2}[numbers]
    other = other if other is not None else 2 if unit == "inch" else 3
    if thread:
        v[3] = Decimal(THREADS[thread][1][unit])
    long, wide, thick, hole, edge, bore = v
    each = dict(zip(NAMES, (edge, long - 2 * edge, long, wide - 2 * edge, wide, thick, hole, bore)))
    words, pairs = {}, {}
    for size, value in each.items():
        a, b = written(value, unit, own), written(turned(value, unit), OTHER[unit], other, ROUND_DOWN if cut else ROUND_HALF_UP)
        if slip and slip[0] == size:
            a, b = (slip[2](a), b) if slip[1] == "main" else (a, slip[2](b))
        if thread and size == "hole":
            words[size] = THREAD + THREADS[thread][0]
            continue
        tail = {u: f" {PM}{AT[u]}" if at == u and size in ("long", "wide") else "" for u in OTHER}
        fill = {"a": a + tail[unit], "b": b + tail[OTHER[unit]], "ua": MARK[unit], "ub": MARK[OTHER[unit]]}
        words[size] = (say and say(size, a, b)) or (FORMS[form].format(**fill) if size in only else a + (MARK[unit] if form in NAMED else ""))
        pairs[size] = value, a, b if size in only else None
    return One(name, unit, why, want, "plate", tuple(float(n) for n in v), words, pairs, slip=slip[0] if slip else apart, **rest)


def note(unit):
    return f"ALL DIMENSIONS IN {WORD[unit]} [{WORD[OTHER[unit]]}]"


def reference(unit):
    """`unit`: the one that is only there to help."""
    return f"{'METRIC' if unit == 'mm' else 'INCH'} FOR REFERENCE ONLY"


def signs(u):
    """What can speak for the unit `u` without a bracket: what sheet() needs for it."""
    return {"title block": {"rows": (("UNITS", WORD[u]),)}, "general tolerance": {"rows": (GENERAL[u],)}, "its tolerance": {"at": u},
            "other for reference": {"notes": (reference(OTHER[u]),)}, "round": {"numbers": "round"}}


def alone():
    for u, o in OTHER.items():
        for form in ("a [b]", "[b] a", "a over [b]", "[b] over a", "a (b)", "a over (b)", "(b) over a"):
            yield sheet(f"a-{u}-{form}", u, form, "the number in brackets is the converted one")
        for form in ("a [b]", "[b] over a"):
            yield sheet(f"a-{u}-note, {form}", u, form, "the note says it", notes=(note(u),))
            yield sheet(f"a-{u}-note on brackets, {form}", u, form, "the note says it", notes=(f"DIMENSIONS IN [ ] ARE {WORD[o]}",))
        more = {"more digits": {"other": 1} if u == "inch" else {"numbers": "fine", "other": 2}, **signs(u)}
        for form in (*NAMED, *BARE):
            for sign, has in more.items():
                yield sheet(f"a-{u}-{sign}, {form}", u, form, f"only this says it: {sign}", **has)
        for form in (*NAMED, *BARE, "a / b", "b / a"):
            yield sheet(f"a-{u}-nothing, {form}", u, form, "only the place, and nobody can know it", want="mark")
        for form in ("a / b", "b / a"):
            yield sheet(f"a-{u}-title block, {form}", u, form, "the title block says it", **signs(u)["title block"])
            yield sheet(f"a-{u}-round, {form}", u, form, "only the round numbers say it", numbers="round")
    for form in BARE:
        yield sheet(f"a-inch-fractions, {form}", "inch", form, "a fraction is no converted number", numbers="round", own="fraction")


def agree():
    for u in OTHER:
        some = {"brackets": {}, **signs(u)}
        for one, two in combinations(some, 2):
            has = {**some[one], **some[two]}
            if {one, two} == {"title block", "general tolerance"}:
                has["rows"] = some[one]["rows"] + some[two]["rows"]
            yield sheet(f"b-{u}-{one} and {two}", u, "a [b]" if one == "brackets" else NAMED[0], f"{one} and {two} say the same", **has)


def against():
    for u, o in OTHER.items():
        it = f"the part was thought out in {WORD[u].lower()}: its numbers are round there"
        for form in ("b [a]", "b over [a]", "[a] over b", "b (a)"):
            yield sheet(f"c-{u}-round, but {form}", u, form, it, numbers="round")
        for form in (NAMED[1], "b [a]"):
            for sign, has in signs(o).items():
                if sign != "round":
                    yield sheet(f"c-{u}-round, but {sign}, {form}", u, form, it, **has, numbers="round")
        yield sheet(f"c-{u}-round, but note, b [a]", u, "b [a]", it, numbers="round", notes=(note(o),))
        yield sheet(f"c-{u}-round, but note, title block and tolerance, b [a]", u, "b [a]", it, numbers="round", notes=(note(o),), rows=(("UNITS", WORD[o]), GENERAL[o]))
        for form in ("a [b]", "b [a]", *NAMED):  # .5 and 12.700, 120 and 4.7244
            yield sheet(f"c-{u}-round, but more digits, {form}", u, form, it + ", and more digits only come from converting", numbers="round", other=3 if u == "inch" else 4)
        for form in ("a [b]", "b [a]", "[a] over b", NAMED[1]):  # 120 and 4.72, 4.500 and 114 or 114.3
            for places in (2,) if u == "mm" else (0, 1):
                yield sheet(f"c-{u}-round, {places} places in the other, {form}", u, form, it + ", and the converted ones are rounded far", numbers="round", other=places)
        for name, form, has in (("brackets, but title block", "a [b]", {"rows": (("UNITS", WORD[o]),)}),
                                ("title block, but general tolerance", NAMED[0], {"rows": (("UNITS", WORD[u]), GENERAL[o])}),
                                ("title block, but for reference", NAMED[0], {"rows": (("UNITS", WORD[u]),), "notes": (reference(u),)})):
            yield sheet(f"c-{u}-{name}", u, form, ONE_TO_ONE, want="mark", **has)
        for form in ("a [b]", *NAMED):
            yield sheet(f"c-{u}-round, thread of {o}, {form}", u, form, it + "; a bought thread is no sign", numbers="round", thread=o)
        yield sheet(f"c-{u}-brackets, thread of {o}", u, "a [b]", "the brackets say it; a bought thread is no sign", thread=o)
    for form in ("b [a]", "[a] over b", NAMED[1]):
        yield sheet(f"c-mm-sum goes one way, but {form}", "mm", form, "the mm can not come from these inches: 4.463 is 113.36, not 113.37", numbers="fine")
        yield sheet(f"c-inch-sum goes one way, but {form}", "inch", form, "the inches can not come from these mm: 113.4 is 4.465, not 4.463", other=1)
    yield sheet("c-inch-cut off, a [b]", "inch", "a [b]", "the brackets say it; the mm were cut off and not rounded, so they seem to be no conversion", cut=True)
    yield sheet("c-inch-cut off, named", "inch", NAMED[0], "the mm were cut off, not rounded, and nothing says the unit", cut=True, want="mark")
    yield sheet("c-inch-some sizes round in mm", "inch", "a [b]", "some sizes are round in inch, others in mm: nobody can know it for all", numbers="mixed", want="mark")
    yield sheet("c-mm-numbers of an old inch part", "mm", "a [b]", "brackets and title block say mm; 12.70 is half an inch, and the two are equal", numbers="of inches", rows=(("UNITS", "MM"),))


def other_digit(at, by=3):
    """Another digit at this place, counted among the digits."""
    def change(words):
        i = [i for i, c in enumerate(words) if c.isdigit()][at]
        return words[:i] + str((int(words[i]) + by) % 10) + words[i + 1:]
    return change


def swapped(words):
    """Two neighbours change places: the first two that differ, and no zero comes first."""
    digits = [i for i, c in enumerate(words) if c.isdigit()]
    i, k = next((i, k) for i, k in zip(digits, digits[1:]) if words[i] != words[k] and words[k] != "0")
    out = list(words)
    out[i], out[k] = out[k], out[i]
    return "".join(out)


def point(words):
    """The point one place too far to the left."""
    whole, _, rest = words.partition(".")
    return f"{whole[:-1]}.{whole[-1]}{rest}"


SLIPS = {"another digit": other_digit(1), "last digit": other_digit(-1, 5), "digits swapped": swapped, "point": point}


def slips():
    why = "the two numbers of one size do not agree"
    for u in OTHER:
        title = signs(u)["title block"]
        for form, has in (("a [b]", {}), ("[b] over a", {}), ("a (b)", {}), (NAMED[0], {}), ("a over b", title), ("a / b", title)):
            for kind, change in SLIPS.items():
                yield sheet(f"d-{u}-{kind}, {form}", u, form, why, want="mark", slip=("long", "other", change), **has)
        yield sheet(f"d-{u}-main one wrong, a [b]", u, "a [b]", why, want="mark", slip=("long", "main", other_digit(1)))
        few = {"own": "few", "other": 1} if u == "inch" else {}
        for form, has in (("a [b]", {}), ("[b] over a", {}), ("a (b)", {}), (NAMED[0], {}), ("a over b", title)):
            yield sheet(f"a-{u}-few digits, {form}", u, form, "4.5 and 114.3, 120 and 4.724: they agree", numbers="round", **few, **has)
            for kind, change in (("one of few digits", other_digit(2, 1)), ("last of few digits", other_digit(-1, 5))):  # 4.5 and 115.3, 120 and 4.734
                yield sheet(f"d-{u}-{kind}, {form}", u, form, why, want="mark", numbers="round", slip=("long", "other", change), **few, **has)
        for form in ("a [b]", NAMED[0]):
            yield sheet(f"d-{u}-bore, {form}", u, form, why, want="mark", slip=("bore", "other", other_digit(1)))


def tolerances():
    # .005 in is 0.127 mm and 0.1 mm is .0039 in: rounded outwards 0.13 and .004, inwards 0.12 and .003.
    for u, own, some in (("inch", ".005", {"outwards": "0.13", "inwards": "0.12"}), ("mm", "0.1", {"outwards": ".004", "inwards": ".003"})):
        limits = {size: float(own) for size in ("long", "wide")}
        for way, other in {**some, "far apart": "0.5" if u == "inch" else ".020"}.items():
            for form, text in (("a [b]", "{a} {pm}{x} [{b} {pm}{y}]"), ("a over [b]", "{a} {pm}{x}\n[{b} {pm}{y}]"), ("[b] over a", "[{b} {pm}{y}]\n{a} {pm}{x}"),
                               (NAMED[0], "{a} {pm}{x}{ua}\n{b} {pm}{y}{ub}")):
                def say(size, a, b, text=text, y=other, u=u, own=own, limits=limits):
                    return text.format(a=a, b=b, x=own, y=y, pm=PM, ua=MARK[u], ub=MARK[OTHER[u]]) if size in limits else None
                far = {"want": "mark", "apart": "long"} if way == "far apart" else {}
                yield sheet(f"e-{u}-{way}, {form}", u, form, "the two tolerances do not agree" if far else f"both tolerances, the converted one rounded {way}",
                            numbers="round", say=say, limits=limits, **far)


def forms():
    big, two = ("long", "wide", "bore"), ("long", "wide")
    conversions = (("INCH", "MM"), (".125", "3.18"), (".250", "6.35"), (".500", "12.70"), ("1.000", "25.40"))
    for u in OTHER:
        title = {"rows": (("UNITS", WORD[u]),)}
        for form in ("a [b]", *NAMED):
            yield sheet(f"f-{u}-three sizes have both, {form}", u, form, "the sizes with one number are in the main unit", numbers="round", only=big)
        yield sheet(f"f-{u}-three sizes have both, title block", u, "a [b]", "the title block and the sizes with one number say it", only=big, **title)
        for form in ("a [b]", NAMED[0]):
            yield sheet(f"f-{u}-table of conversions, {form}", u, form, "the table beside it is for the person, and no sign", numbers="round", table=conversions)
        yield sheet(f"f-{u}-table of conversions, one unit", u, "a [b]", "the sheet is in one unit; the table is no second one", numbers="round", only=(), table=conversions, **title)
        for form in ("a / b", "a (b)", "a [b]"):
            yield sheet(f"f-{u}-both in the notes of the holes, {form}", u, form, "the title block says it", only=("hole", "bore"), **title)
        below = lambda size, a, b, u=u: f"{a}\n[{b}]\n{PM}{AT[u]}" if size in two else None
        yield sheet(f"f-{u}-three rows, tolerance below", u, "a over [b]", "the main number, the converted one, the tolerance of the main one", say=below, limits={s: float(AT[u]) for s in two}, **title)
        ref = lambda size, a, b: f"{a}\n[{b}]\nREF" if size == "long" else None
        yield sheet(f"f-{u}-three rows, REF below", u, "a over [b]", "the main number, the converted one, a word", say=ref, **title)
        same = lambda size, a, b: f"{a} ({a})" if size in two else None
        for name, has in (("title block", title), ("nothing said", {"want": "mark"})):
            yield sheet(f"f-{u}-same number in brackets, {name}", u, "a (b)", "30 (30) is a reference and no second unit", numbers="round", only=(), say=same, **has)
    for form in (*BARE, "a over [b]", "a [b]", *NAMED):
        yield sheet(f"f-inch-fraction, one place, {form}", "inch", form, "a fraction is no converted number", numbers="round", own="fraction", other=1)
    # Two sizes, one 25.4 times the other, in two rows of dimensions that stand near each other.
    for u, along, wide in (("mm", ("48.8", "4", "101.6"), ("60", "44", "30", "16")), ("inch", ("6.1", ".5", "12.7"), ("1.6", "1.2", ".8", ".4"))):
        first, second, long, a, b, c, bore = map(Decimal, along + wide)
        each = {"edge": first, "pitch": second, "long": long, "wide": a, "rise": b, "thick": c, "bore": bore}
        words = {n: written(v, u, "few" if u == "mm" else 3) for n, v in each.items()}
        for name, rows, want in (("title block", (("UNITS", WORD[u]),), "take"), ("nothing said", (), "mark")):
            yield One(f"f-{u}-two sizes close, {name}", u, "two sizes, one 25.4 times the other, and no pair", want, "sleeve",
                      tuple(map(float, (a, b, c, first, second, long, bore))), words, {n: (v, words[n], None) for n, v in each.items()}, rows=rows, close=True)


def every():
    out = {}
    for made in (alone, agree, against, slips, tolerances, forms):
        for one in made():
            assert one.name not in out, one.name
            out[one.name] = one
    return out


def file_name(name):
    """[b] a and a (b) would be the same letters without their brackets."""
    for sign, word in {" [b]": " sq b", "[b]": "sq b", " [a]": " sq a", "[a]": "sq a", " (b)": " rd b", "(b)": "rd b", " (a)": " rd a", " / ": " slash ", ",": "", " ": "_"}.items():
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
        path = file_name(name)
        (out / path).write_bytes(draw(one).pdf())
        sizes = {n: {"words": one.words[n], "main": a, "other": b, "mm": round(float(v if one.unit == "mm" else turned(v, "inch")), 5), "tolerance": one.limits.get(n)}
                 for n, (v, a, b) in one.pairs.items()}
        truth[name] = {"file": path, "main": one.unit, "want": one.want, "why": one.why, "slip": one.slip, "rows": one.rows, "notes": one.notes, "sizes": sizes}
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
