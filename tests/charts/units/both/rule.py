"""The rule of decision 201 as it was proposed, and no part of the reader: which unit is the main one on a sheet with inch and mm at its sizes (#301, skill 3).

It gets only what a person sees, the words at the sizes, the notes and the title block, and it shares no code with the sheets. score.py
compares it with the reader of today, and chance.py counts how often its first two steps are fooled. Original code; the arithmetic is that
one inch is 25.4 mm.
"""

import re
from dataclasses import dataclass, field
from fractions import Fraction

NUMBER = re.compile(r"""(?P<open>[\[(])?\s*(?P<sign>[ØR±])?(?P<number>\d+\ \d+/\d+|\d+/\d+|\d*\.\d+|\d+)(?:\s*±(?P<limit>[\d.]+))?\s*(?P<unit>mm|")?\s*[\])]?""", re.X)
OTHER = {"inch": "mm", "mm": "inch"}
NAMES = {"inch": r"INCH(?:ES)?", "mm": r"(?:MM|METRIC)"}
FEWEST = {"sum": 2, "round": 3}  # so many sizes have to say it


@dataclass
class Number:
    value: Fraction
    last: Fraction  # one in its last place; 0 for a fraction, which is no rounded number
    bracket: bool
    limit: str
    unit: str


@dataclass
class Pair:
    inch: Number
    mm: Number

    def comes_from(self, unit):
        """Can the other number be the one in `unit`, converted, and rounded or cut off? Then it is less than one of its last place away."""
        if unit == "inch":
            return abs(25.4 * float(self.inch.value) - float(self.mm.value)) < float(self.mm.last) - 1e-9
        return abs(float(self.mm.value) / 25.4 - float(self.inch.value)) < float(self.inch.last) - 1e-9

    def agrees(self, unit):
        """Is the other number the one in `unit`, converted, and its tolerance too? 4.5 [115.3] fits when 115.3 is the main number, and not when 4.5 is."""
        if not self.comes_from(unit):
            return False
        if self.inch.limit and self.mm.limit:
            inch, mm = (float(n.limit) for n in (self.inch, self.mm))
            return abs(25.4 * inch - mm) <= max(25.4 * last(self.inch.limit), last(self.mm.limit))
        return True

    def is_round(self, unit):
        """mm: 30, 12.5. Inches: a fraction, .125, .0625 or .063, 1.350; of two decimals only .25, .50 and .75."""
        n = self.mm if unit == "mm" else self.inch
        if unit == "mm":
            return n.value % Fraction(1, 2) == 0
        sixteenth = abs(n.value - Fraction(round(n.value * 16), 16))
        if not n.last or n.last > Fraction(1, 200):
            return sixteenth == 0
        return sixteenth <= n.last / 2 or n.value % Fraction(1, 20) == 0


@dataclass
class Says:
    unit: str | None = None  # None: no size has two numbers, so this rule has nothing to say
    step: str = ""
    against: list = field(default_factory=list)
    marked: list = field(default_factory=list)  # the sizes whose numbers do not agree

    @property
    def look(self):
        """Does the sheet ask for a look?"""
        return bool(self.against)


def last(words):
    return 10.0 ** -len(words.partition(".")[2])


def number(found):
    words = found["number"]
    value = sum(map(Fraction, words.split()))
    places = Fraction(0) if "/" in words else Fraction(1, 10 ** len(words.partition(".")[2]))
    return Number(value, places, bool(found["open"]), found["limit"] or "", {'"': "inch", "mm": "mm"}.get(found["unit"], ""))


def numbers(words):
    """The numbers at one size without its count and its tolerance: one, or two that are a pair."""
    out = [number(f) for f in NUMBER.finditer(re.sub(r"^\d+X ", "", words)) if f["sign"] != "±"]
    if len(out) > 1 and out[0].value == out[1].value:  # 30 (30) is a reference
        out = out[:1]
    return out[:2]


def pair(two):
    named = {n.unit: n for n in two if n.unit}
    if len(named) == 2:
        return Pair(**named)
    low, high = sorted(two, key=lambda n: n.value)
    return Pair(low, high)


def most(count, fewest, of=0):
    """The unit that enough sizes speak for: at least four times as many as for the other one, and half of all of them."""
    for unit, n in count.items():
        if n >= fewest and n >= 4 * count[OTHER[unit]] and 2 * n >= of:
            return unit
    return None


def words_say(notes, rows):
    """What the sheet says in words, each with its name."""
    out = []
    for text in notes:
        for unit, name in NAMES.items():
            if re.search(rf"\b{name} FOR REFERENCE", text) or re.search(rf"IN \[ \] ARE {name}\b", text):
                out.append(("a note", OTHER[unit]))
            elif re.search(rf"DIMENSIONS IN {name}\b", text):
                out.append(("a note", unit))
    for label, text in rows:
        for unit, name in NAMES.items():
            if label == "UNITS" and re.fullmatch(name, text):
                out.append(("the title block", unit))
    return out


def tolerances_say(pairs, rows):
    out = []
    for label, text in rows:
        if label == "TOLERANCES":
            out.append(("the general tolerance", "mm" if "ISO 2768" in text else "inch"))
    for unit in OTHER:
        if any(getattr(p, unit).limit and not getattr(p, OTHER[unit]).limit for p in pairs):
            out.append(("the number with the tolerance", unit))
    return out


def decide(sizes, notes=(), rows=()):
    """`sizes`: name -> the words at it. The first sign that says a unit wins; a later one against it asks for a look."""
    found = {name: numbers(words) for name, words in sizes.items()}
    pairs = {name: pair(two) for name, two in found.items() if len(two) == 2}
    if not pairs:
        return Says()
    out = Says()
    good = [p for p in pairs.values() if p.comes_from("inch") or p.comes_from("mm")]
    signs = []
    bare = [("the brackets", unit) for unit in OTHER if any(getattr(p, OTHER[unit]).bracket and not getattr(p, unit).bracket for p in pairs.values())]
    alone = {two[0].unit or (bare[0][1] if len(bare) == 1 else "") for two in found.values() if len(two) == 1} - {""}
    if len(alone) == 1:
        signs.append(("sizes with one number only", *alone))
    ways = {unit: sum(p.comes_from(unit) and not p.comes_from(OTHER[unit]) for p in good) for unit in OTHER}
    if unit := most(ways, FEWEST["sum"]) if min(ways.values()) == 0 else None:
        signs.append(("the sum", unit))
    rounds = {unit: sum(p.is_round(unit) and not p.is_round(OTHER[unit]) for p in good) for unit in OTHER}
    if unit := most(rounds, FEWEST["round"], len(good)):
        signs.append(("round numbers", unit))
    elif min(rounds.values()) > 1:  # some sizes were thought out in each of the two units
        out.against.append("round numbers in both units")
    signs += words_say(notes, rows) + bare + tolerances_say(good, rows)
    if signs:
        (out.step, out.unit), *rest = signs
        out.against += [name for name, unit in rest if unit != out.unit]
    else:
        first = next(two for two in found.values() if len(two) == 2)[0]
        out.step, out.unit = "the first number", "mm" if first is next(iter(pairs.values())).mm else "inch"
        out.against.append("nothing says which one counts")
    out.marked = [name for name, p in pairs.items() if not p.agrees(out.unit)]
    return out
