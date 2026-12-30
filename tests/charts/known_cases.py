"""The cases that are not right today, with what comes out (#301): the folder `known`, a file for a family and a line for a case.

    name | alone | on the sheet | why

A text case that is alike in all typefaces has one line; `name@Cousine` is a typeface that differs. Original code, no packages.
"""

import collections
import pathlib

FOLDER = pathlib.Path(__file__).resolve().parent / "known"
RIGHT = ("right", "right")
HEAD = "# name | alone | on the sheet | why\n"


def read_known(folder=FOLDER):
    """{name: (alone, on the sheet, why)}"""
    out = {}
    for path in sorted(folder.glob("*.txt")):
        for n, line in enumerate(path.read_text(encoding="utf-8").split("\n"), 1):
            if line and not line.startswith("#"):
                cells = [c.strip() for c in line.split(" | ")]
                if len(cells) != 4 or not all(cells):
                    raise ValueError(f"known/{path.name}, line {n}: name, alone, on the sheet, why")
                out[cells[0]] = tuple(cells[1:])
    return out


def expected(known, name):
    """What the list says of a case: its own line, else that of all typefaces, else it is right."""
    return known.get(name) or known.get(name.partition("@")[0]) or (*RIGHT, "")


def against(known, alone, sheet):
    """One line for each case that comes out otherwise."""
    out = []
    for name, got in alone.items():
        was = expected(known, name)
        for where, now, old in (("alone", got, was[0]), ("on the sheet", sheet.get(name), was[1])):
            if now is not None and now.state != old:
                out.append(f"{name}, {where}: was {old}, is {now.state}. {now.why}".rstrip())
    return out


def lines(names, alone, sheet):
    """The lines of one family. The reason is what comes out now, in the reader's own words."""
    out = []
    by = collections.OrderedDict()
    for name in names:
        by.setdefault(name.partition("@")[0], []).append(name)
    pair = lambda name: (alone[name].state, sheet[name].state if name in sheet else "right")
    why = lambda name: (alone[name].why if alone[name].state != "right" else sheet[name].why).replace(" | ", " / ")

    def line(title, name):
        out.append(" | ".join((title, *pair(name), why(name) or "it comes out right here")))
    for case, some in by.items():
        usual = collections.Counter(map(pair, some)).most_common(1)[0][0]
        if usual != RIGHT:
            line(case, next(n for n in some if pair(n) == usual))
        for name in some:
            if pair(name) != usual:
                line(name, name)
    return out


def write_known(families, alone, sheet):
    """Writes the files of these families anew."""
    FOLDER.mkdir(exist_ok=True)
    for family, cases in families.items():
        mine = {c.name for c in cases}
        some = lines([n for n in alone if n.partition("@")[0] in mine], alone, sheet)
        path = FOLDER / f"{family}.txt"
        path.unlink(missing_ok=True)
        if some:
            path.write_text(HEAD + "\n".join(some) + "\n", encoding="utf-8")
