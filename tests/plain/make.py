"""Home drawings by one command (#301): simple parts as people at home draw them, each with its true part.
python3 -I tests/plain/make.py --list                 the parts, and how many sheets the test has
python3 -I tests/plain/make.py <folder>               all sheets of the test, each with its .truth.json
python3 -I tests/plain/make.py <folder> plate 7       one sheet: this part in the look of this seed

The same part and seed give the same bytes. The seed chooses how many views there are, which unit and whether the sheet names
it, how the numbers are written (1/4, .25, 0.25, 1/4", 6mm, 6 mm), with or without the sign of a diameter, a scale, a title and
centre lines, how a hole is called (HOLE, DRILL, THRU), and whether the place of a hole in the middle has a size. All of it is
made up. Original code, no packages.
"""

import hashlib
import json
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from draw import MM, draw  # noqa: E402
from more_parts import PARTS  # noqa: E402

SEEDS = 16  # for each part: 13 x 16 = 208 sheets
UNITS = ("inch", "mm", "both", "mixed", "none")
NOTES = {"inch": ("DIMENSIONS IN INCHES", "ALL DIMS IN INCHES", "UNITS: INCHES", "INCH"), "mm": ("DIMENSIONS IN MM", "ALL DIMENSIONS IN MILLIMETERS", "UNITS: MM")}
MARKS = {"inch": ('"', " in", " IN", '"'), "mm": ("mm", " mm", "MM", "mm")}
SCALES = ((5, "5:1"), (2, "2:1"), (1, "1:1"), (0.5, "1:2"), (0.2, "1:5"))


class Luck(dict):
    """Chance that depends only on the name of the sheet and on how often it was asked. It is the look of a sheet as well."""

    def __init__(self, name):
        super().__init__()
        self.name, self.n = name, 0

    def roll(self):
        self.n += 1
        return int.from_bytes(hashlib.sha256(f"{self.name}/{self.n}".encode()).digest()[:6], "big") / 2**48

    def pick(self, some):
        return some[int(self.roll() * len(some))]

    def chance(self, share):
        return self.roll() < share


def name_of(part, seed):
    return f"{part}-{seed}"


def units_of(kind, luck):
    """(the unit of the part, the unit of its holes, the look of the numbers)"""
    unit = {"inch": "inch", "mm": "mm", "both": "inch"}.get(kind) or luck.pick(("inch", "mm"))
    other = "mm" if unit == "inch" else "inch"
    hole, marks, notes, no = unit, {"inch": "", "mm": ""}, [], []
    if kind in ("inch", "mm"):
        by = luck.pick(("note", "marks", "both"))
        if by != "marks":
            notes.append(luck.pick(NOTES[unit]))
        if by != "note":
            marks[unit] = luck.pick(MARKS[unit])
    elif kind == "both":
        notes += ["DIMENSIONS IN INCHES [MM]"] if luck.chance(0.5) else []
    elif kind == "mixed":
        hole = other
        marks[other] = luck.pick(MARKS[other])
        if luck.chance(0.5):
            notes.append(luck.pick(NOTES[unit]) + luck.pick(("", " EXCEPT AS NOTED", " UNLESS NOTED")))
        else:
            marks[unit] = luck.pick(MARKS[unit])
    else:  # nothing names the unit; in one of four sheets the holes are in the other one, and nothing says that either
        hole = other if luck.chance(0.25) else unit
        no.append("unit")
    return unit, hole, {"marks": marks, "notes": notes, "no": no, "both": kind == "both"}


def sheet(part, seed):
    """(the PDF, the truth)"""
    name = name_of(part, seed)
    index, luck = list(PARTS).index(part), Luck(name)
    kind = UNITS[(seed + index) % len(UNITS)]
    unit, hole, look = units_of(kind, luck)
    made = PARTS[part](luck, unit, hole)
    luck.update(look)
    luck["views"] = made.can[seed % len(made.can)]
    luck["second"] = "top" if part == "bracket" else "right" if part in ("spacer", "washer", "disc", "pin") else luck.pick(("right", "top"))
    luck["form"] = "three" if kind == "both" else luck.pick(("fraction", "point", "zero", "three"))
    luck["sign"], luck["pitch"], luck["even"] = luck.chance(0.6), luck.chance(0.3), luck.chance(0.6)
    luck["hidden"], luck["centre"], luck["frame"] = luck.chance(0.6), luck.chance(0.7), luck.chance(0.5)
    luck["arrows"], luck["words"], luck["size"] = luck.pick(("fill", "open", "fill")), luck.pick(("gap", "above")), luck.pick((9, 10, 11))
    luck["closed"] = luck.chance(0.4)
    luck["title"] = luck.pick(("", "", "MATERIAL: ALUMINUM", "MAT'L: STEEL", "QTY 2", "6061 ALUMINUM"))
    wide, high, _ = made.truth["box_mm"][0], made.truth["box_mm"][2], None
    fits = [(n, said) for n, said in SCALES if wide * MM * n <= 250 and high * MM * n <= 190]
    scale, said = fits[0]
    if luck.chance(0.55):
        luck["notes"] = luck["notes"] + [luck.pick(("SCALE {}", "SCALE: {}", "SCALE {}")).format(said)]
    else:
        scale *= luck.pick((1, 0.85, 0.7, 1))  # nobody says a scale, and the sheet need not have a usual one
    luck["scale"] = scale
    drawn, says = draw(made, luck)
    truth = dict(made.truth, part=part, unit=unit, hole_unit=hole, units=kind, **says)
    return drawn.pdf(), truth


def names():
    return [(part, seed) for seed in range(SEEDS) for part in PARTS]


def write(folder, part, seed):
    """The sheet and its truth in this folder; gives the PDF."""
    folder = pathlib.Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    pdf, truth = sheet(part, seed)
    path = folder / f"{name_of(part, seed)}.pdf"
    path.write_bytes(pdf)
    path.with_suffix(".truth.json").write_text(json.dumps(truth, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    return path


def main(args):
    if not args or args[0] == "--list":
        print(f"{len(PARTS)} parts, {len(names())} sheets: " + ", ".join(PARTS))
        return
    if len(args) == 3:
        print(write(args[0], args[1], int(args[2])))
        return
    for part, seed in names():
        write(args[0], part, seed)
    print(f"{len(names())} sheets in {args[0]}")


if __name__ == "__main__":
    main(sys.argv[1:])
