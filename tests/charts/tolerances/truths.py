"""What a box of a tolerance sheet knows (#301): its value, both limits, its unit, and where the tolerance comes from. The limits are typed
beside the words that say them, never read from the words. Original code, no packages.

`source`: "size" (it stands at the size), "note" (the general note of the sheet), "fit" (a letter and a number for a table), "reference",
"basic", "max", "min", "thread", or "none". A limit is None when the sheet does not say it: at a fit alone, at MAX the lower one.
"""

import dataclasses

KINDS = {"bar": "length", "post": "length", "shaft": "diameter", "disc": "diameter", "hole": "diameter", "holes": "diameter", "corner": "radius", "bevel": "length",
         "wedge": "angle", "tapped": "thread", "taps": "thread", "stud": "thread"}


def near(n):
    return None if n is None else round(n, 6)


def dev(value, upper=None, lower=None, source=None):
    """A value and how far it may be off; without both it has no tolerance."""
    if upper is None and lower is None:
        return {"value": value, "upper": None, "lower": None, "source": source or "none"}
    return {"value": value, "upper": near(value + upper), "lower": near(value + lower), "source": source or "size"}


def pm(value, by, source="size"):
    return dev(value, by, -by, source)


def lim(upper, lower, source="size"):
    """Two limits and no value: each value between them is right."""
    return {"value": None, "upper": upper, "lower": lower, "source": source}


def fit(value, name, upper=None, lower=None):
    return {**dev(value, upper, lower, "fit"), "fit": name}


def only(value, source):
    """MAX, MIN, REF and BASIC: one limit, or none."""
    return {"value": value, "upper": value if source == "max" else None, "lower": value if source == "min" else None, "source": source}


@dataclasses.dataclass
class Box:
    """`parts`: (length of the size on the part, words, truth), more than one in a chain. `trap`: words close to it that are no tolerance."""
    shape: str
    parts: list
    form: str
    trap: str = ""
    trap_at: str = "below"


def one(shape, said, form, truth, count=1, depth=None, long=None, trap="", trap_at="below", asks=""):
    """`depth`: (how deep, the words that a note about the depth has to hold). `asks`: why no answer without a question is right here."""
    if long is None:
        long = truth["value"] if truth["value"] is not None else (truth["upper"] + truth["lower"]) / 2
    more = {**({"depth": depth} if depth else {}), **({"asks": asks} if asks else {})}
    return Box(shape, [(long, said, {**truth, "kind": KINDS[shape], "count": count, **more})], form, trap, trap_at)


def chain(some, form):
    return Box("chain", [(long, said, {**truth, "kind": "length", "count": 1}) for long, said, truth in some], form)


@dataclasses.dataclass
class Sheet:
    """`block`: the rows of a field for tolerances in the title block; `notes`: lines in the corner of the sheet; `table`: rows of cells
    there. `about`: what the whole sheet shows, when it is no matter of one box."""
    name: str
    family: str
    title: str
    unit: str
    boxes: list
    block: tuple = ()
    notes: tuple = ()
    table: tuple = ()
    about: str = ""
    says_unit: str = ""
    columns: int = 3
