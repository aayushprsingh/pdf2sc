"""How often are the sums and the round numbers of rule.py fooled? Parts with sizes by chance, always dressed for the wrong unit: the main
number stands in the brackets (#301, skill 3).

python3 -I tests/charts/units/both/chance.py [parts of each kind, by default 1000]

The same parts come out on each run. Original code, no packages.
"""

import collections
import pathlib
import random
import sys
from decimal import ROUND_DOWN, ROUND_HALF_UP, Decimal

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from pairs import OTHER, turned, written  # noqa: E402
from rule import decide  # noqa: E402

COUNTS = (3, 5, 8, 12)  # sizes on a sheet
# How a designer chooses: (unit, places of the main number, places of the converted one, a size by chance).
ROUND = {"inch": lambda r: Decimal(r.randint(2, 128)) / 16 if r.random() < 0.7 else Decimal(r.randint(4, 160)) / 20,
         "mm": lambda r: Decimal(r.randint(3, 200)) if r.random() < 0.8 else Decimal(r.randint(6, 400)) / 2}
ANY = {"inch": lambda r: Decimal(r.randint(100, 8000)) / 1000, "mm": lambda r: Decimal(r.randint(30, 2000)) / 10}
KINDS = {
    "round inches, mm of 2 decimals": ("inch", 4, 2, ROUND["inch"]), "round inches, mm of 1 decimal": ("inch", 4, 1, ROUND["inch"]),
    "round mm, inches of 3 decimals": ("mm", 1, 3, ROUND["mm"]), "round mm, inches of 2 decimals": ("mm", 1, 2, ROUND["mm"]),
    "any inches, mm of 2 decimals": ("inch", 3, 2, ANY["inch"]), "any inches, mm of 1 decimal": ("inch", 3, 1, ANY["inch"]),
    "any mm, inches of 3 decimals": ("mm", 1, 3, ANY["mm"]), "any mm, inches of 2 decimals": ("mm", 1, 2, ANY["mm"]),
}


def other_digit(r, words):
    i = r.choice([i for i, c in enumerate(words) if c.isdigit()])
    return words[:i] + str((int(words[i]) + r.randint(1, 9)) % 10) + words[i + 1:]


def sheet(r, kind, count, cut=False, slip=False):
    """The words at the sizes, and the main unit. `slip`: one digit of the first converted number is another one."""
    unit, own, other, size = kind
    out = {}
    for i in range(count):
        v = size(r)
        a, b = written(v, unit, own), written(turned(v, unit), OTHER[unit], other, ROUND_DOWN if cut else ROUND_HALF_UP)
        out[str(i)] = f"{other_digit(r, b) if slip and not i else b} [{a}]"
    return out, unit


def run(parts, **how):
    """(kind, sizes on a sheet) -> how often which step said what; and of the slips, how many were marked."""
    out = {}
    for name, kind in KINDS.items():
        for count in COUNTS:
            r, seen = random.Random(f"{name}/{count}/{how}"), collections.Counter()
            for _ in range(parts):
                words, unit = sheet(r, kind, count, **how)
                said = decide(words)
                is_by_numbers = said.step in ("the sum", "round numbers")
                seen[(said.step if is_by_numbers else "neither"), said.unit == unit] += 1
                seen["slip marked"] += "0" in said.marked
                seen["others marked"] += bool(set(said.marked) - {"0"})
            out[name, count] = seen
    return out


def main():
    parts = int(sys.argv[1]) if len(sys.argv) > 1 else 1000
    percent = lambda n: f"{100 * n / parts:.1f}"
    for title, how in (("rounded", {}), ("cut off, not rounded", {"cut": True}), ("rounded, with one wrong digit", {"slip": True})):
        print(f"\nConverted numbers {title}: % of {parts} sheets\n")
        print("| The part | Sizes | sum, right | sum, wrong | round, right | round, wrong | neither says it | slip marked | another size marked |\n" + "|---" * 9 + "|")
        for (name, count), seen in run(parts, **how).items():
            row = [seen["the sum", True], seen["the sum", False], seen["round numbers", True], seen["round numbers", False],
                   seen["neither", True] + seen["neither", False]]
            print(f"| {name} | {count} | " + " | ".join(map(percent, row)) + f" | {percent(seen['slip marked']) if how.get('slip') else ''} | {percent(seen['others marked'])} |")


if __name__ == "__main__":
    main()
