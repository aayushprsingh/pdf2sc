"""Up to which strength is each sign still known, and what does it become first (#311)? Each sign and number of the fuzz goes through each kind of
damage alone, at four strengths; the chance is the same at each strength. Original code, no packages.
Usage: python3 tests/signs/fuzz_table.py <built page>      target/signs/fuzz-strength.md and .tsv, in some minutes
"""

import collections
import sys

import damage
import every_cases
import fuzz
import signs
from answers import RIGHT, UNSURE, WRONG

OUT = signs.HERE.parents[1] / "target/signs"
STRENGTHS = (0.25, 0.5, 0.75, 1.0)
GROUPS = ("scanner", "copy", "paper", "file")


def cases():
    """{name: case}: each number; each sign that changes a number, beside 40; the comma in its number; all others alone. All as clean lines."""
    out = {}
    for text in fuzz.NUMBERS:
        out[text] = every_cases.case("picture", "number", "", "lines", text, text=text, sizes=(text,))
    for name in signs.ways():
        if name in every_cases.BECOMES:
            out[name] = every_cases.case("picture", "beside", name, "lines", "beside 40", near=True, sizes=(every_cases.BECOMES[name],))
        elif name == "comma":
            text, sizes = every_cases.usual(name)
            out[name] = every_cases.case("picture", "usual", name, "lines", "in its number", text=text, sizes=sizes)
        else:
            out[name] = every_cases.case("picture", "alone", name, "lines", "alone")
    return out


def measured(folder):
    """{name: {(kind, strength): (grade, what was read)}}; ("clean", 0) is without damage. After the first WRONG a kind is not tried any more."""
    every, out, done = cases(), collections.defaultdict(dict), set()
    for name, said in zip(every, fuzz.said_of(folder, [(name, (), c) for name, c in every.items()]), strict=True):
        out[name]["clean", 0] = fuzz.judged(every[name], said)
    for s in STRENGTHS:
        some = [(name, ((kind, s),), c) for name, c in every.items() if out[name]["clean", 0][0] != WRONG for kind in damage.KINDS if (name, kind) not in done]
        for (name, ((kind, _),), c), said in zip(some, fuzz.said_of(folder, some), strict=True):
            out[name][kind, s] = fuzz.judged(c, said)
            if out[name][kind, s][0] == WRONG:
                done.add((name, kind))
    return out


def still_known(row, kind):
    """The greatest strength up to which the answer was right at each step."""
    best = 0
    for s in STRENGTHS:
        if row.get((kind, s), ("",))[0] != RIGHT:
            break
        best = s
    return best


def first_wrong(row):
    """(strength, kind, what was read) of the smallest damage with a WRONG answer; measured by what a person can stand of that kind."""
    wrong = [(s / damage.KINDS[kind][2], s, kind, shown) for (kind, s), (grade, shown) in row.items() if grade == WRONG and kind != "clean"]
    return min(wrong)[1:] if wrong else None


def line_of(name, c, row):
    grade, shown = row["clean", 0]
    stands = "in its number" if c["part"] == "usual" else c["part"].replace("beside", "beside 40")
    known = [[still_known(row, kind) for kind, (group, *_) in damage.KINDS.items() if group == g] for g in GROUPS]
    clean = {RIGHT: "right", UNSURE: "not known"}.get(grade, f"WRONG: `{shown}`")
    if grade == RIGHT:
        cells = [f"{sum(k) / len(k):.2f}" for k in known]
    else:
        cells = ["-"] * len(GROUPS)
    wrong = first_wrong(row)
    becomes = f"`{wrong[2].replace('|', '¦')}` ({wrong[1]} {wrong[0]:g})" if wrong else "-" if grade == WRONG else "never WRONG"
    return f"| {name} | {stands} | {clean.replace('|', '¦')} | {' | '.join(cells)} | {becomes} |"


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    every, rows = cases(), measured(sys.argv[1])
    out = [f"| sign | stands | clean | {' | '.join(GROUPS)} | becomes first |", "|---|---|---|" + "---|" * (len(GROUPS) + 1)]
    out += [line_of(name, c, rows[name]) for name, c in every.items()]
    (OUT / "fuzz-strength.md").write_text("\n".join(out) + "\n", encoding="utf-8")
    table = ["\t".join(("sign", "clean", *damage.KINDS))]
    for name, row in rows.items():
        table.append("\t".join((name, " ".join(row["clean", 0]), *(f"{still_known(row, kind):g}" for kind in damage.KINDS))))
    (OUT / "fuzz-strength.tsv").write_text("\n".join(table) + "\n", encoding="utf-8")
    kinds = ["| damage | tried | right | not known | WRONG |", "|---|---|---|---|---|"]
    for kind in damage.KINDS:
        n = collections.Counter(grade for row in rows.values() for (k, _), (grade, _) in row.items() if k == kind)
        kinds.append(f"| {kind} | {sum(n.values())} | {n[RIGHT]} | {n[UNSURE]} | {n[WRONG]} |")
    (OUT / "fuzz-kinds.md").write_text("\n".join(kinds) + "\n", encoding="utf-8")
    print("\n".join(kinds))


if __name__ == "__main__":
    main()
