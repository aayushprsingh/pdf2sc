"""What the text fuzz says in tables (#309, #310, #311): per font, per kind of text, per damage, which letter becomes which, and up to which dots per
inch and height of letters a size can be trusted. Original code, no packages.
Usage: python3 tests/signs/text_fuzz.py <built page> --all      first: each text in each font once, damaged
       python3 tests/signs/text_table.py <built page> --clean   each text in each font once without damage, into target/signs/text-clean.json
       python3 tests/signs/text_table.py <built page> --grid    each text at each height and number of dots, into target/signs/text-grid.json
       python3 tests/signs/text_table.py                        target/TEXTFUZZ.md from the three; [--jobs N] for the two in the middle
"""

import argparse
import collections
import json
import sys

import damage
import fuzz
import text_fuzz
import text_judge
import text_page
import text_rows
import text_worst
from text_judge import GRADES, RIGHT, WRONG

DOTS = (300, 200, 150, 100)


def clean_cases():
    return [(seed, (), text_fuzz.subject(seed)) for seed in text_fuzz.ALL]


def grid_cases():
    """Each text at each height and each number of dots, level or upright with its line below; the font changes from text to text."""
    out = []
    for i, row in enumerate(text_fuzz.TEXTS):
        for j, mm in enumerate(text_page.HEIGHTS):
            seed = i + 1 + (7 * i + j) % len(text_fuzz.FACES) * len(text_fuzz.TEXTS)
            c = {**text_fuzz.subject(seed), "mm": mm, "way": ("level", "upright")[i % 2], "line": "below"}
            out += [(seed, (), {**c, "dpi": dpi}) for dpi in DOTS]
    return out


def measured(reader, cases):
    said = reader.said_of(cases)
    return [text_fuzz.judged(*case, one) for case, one in zip(cases, said, strict=True)]


def read_back(name):
    """The answers of a run, judged anew: the judge can change without reading all of it again."""
    out = []
    for seed, steps, c, *_ in json.loads((text_fuzz.OUT / f"text-{name}.json").read_text(encoding="utf-8")):
        out.append(text_fuzz.judged(seed, tuple(map(tuple, steps)), {**c, "facts": text_rows.facts_of(c["means"])}, c["said"]))
    return out


def counted(results, keys):
    """{key: {place: Counter of grades}}"""
    out = collections.defaultdict(lambda: {"letters": collections.Counter(), "size": collections.Counter()})
    for r in results:
        for key in keys(r):
            for place in ("letters", "size"):
                out[key][place][r[2][place][0]] += 1
    return out


def percent(n, of):
    return f"{100 * n / of:.0f} %" if of else "-"


def grade_table(head, rows, order=None):
    out = [f"| {head} | cases | " + " | ".join(f"size: {g}" for g in GRADES) + " | letters: right, with or without a mark | letters: WRONG |", "|---|" + "---|" * (len(GRADES) + 3)]
    for key in order or sorted(rows):
        size, letters = rows[key]["size"], rows[key]["letters"]
        of = sum(size.values())
        if of:
            out.append(f"| {key} | {of} | " + " | ".join(f"{size[g]}" + (f" ({percent(size[g], of)})" if g == RIGHT else "") for g in GRADES)
                       + f" | {percent(letters[RIGHT] + letters[GRADES[1]], of)} | {letters[WRONG]} |")
    return "\n".join(out)


def confusions(results):
    """{(a letter that stands there, what it became): (how often, how often without a mark)}, only where most of the row was read."""
    out = collections.defaultdict(lambda: [0, 0])
    for r in results:
        c = r[2]
        want, got = text_judge.written(c), text_judge.normal("".join(c["read"]), c["kind"] == "fit")
        diff = text_judge.changes(want, got)
        if not got or len(diff) > max(1, 0.34 * len(want)):
            continue
        for pair in diff:
            out[pair][0] += 1
            out[pair][1] += c["letters"][0] == WRONG
    return out


def name_of(letter):
    return {"": "nothing", text_judge.LOST: "a letter that it cannot read"}.get(letter, f"`{letter.replace('|', '¦')}`")


def confusion_table(results, most=40):
    out = ["| stands there | was read as | times | of them without a mark |", "|---|---|---|---|"]
    some = sorted(confusions(results).items(), key=lambda x: (-x[1][0], x[0]))
    return "\n".join(out + [f"| {name_of(a)} | {name_of(b)} | {n} | {silent} |" for (a, b), (n, silent) in some[:most]]), len(some)


def grid_table(results):
    """Rows: heights; columns: dots per inch. Each cell: sizes that are right / WRONG without a mark, in percent of its cases."""
    cells = collections.defaultdict(collections.Counter)
    for r in results:
        cells[r[2]["mm"], r[2]["dpi"]][r[2]["size"][0]] += 1
        cells[r[2]["mm"], r[2]["dpi"]]["letters"] += r[2]["letters"][0] == WRONG
    out = ["| height of a capital | " + " | ".join(f"{dpi} dpi" for dpi in DOTS) + " |", "|---|" + "---|" * len(DOTS)]
    for mm in text_page.HEIGHTS:
        row = []
        for dpi in DOTS:
            n = cells[mm, dpi]
            of = sum(n[g] for g in GRADES)
            row.append(f"{percent(n[RIGHT] + n[GRADES[1]], of)} right, {n[WRONG]} WRONG ({n['letters']} at the letters); {mm / 25.4 * dpi:.0f} px")
        out.append(f"| {mm} mm | " + " | ".join(row) + " |")
    return "\n".join(out)


def by_pixels(results):
    """The same by the height in pixels, whatever it comes from."""
    steps, rows = (8, 11, 14, 18, 24, 32, 45, 100), collections.defaultdict(collections.Counter)
    for r in results:
        px = r[2]["mm"] / 25.4 * r[2]["dpi"]
        rows[next(s for s in steps if px < s)][r[2]["size"][0]] += 1
    out, low = ["| pixels of a capital | cases | right | right, marked | not known | wrong, marked | WRONG | of the answers without a mark, right |", "|---|---|---|---|---|---|---|---|"], 0
    for s in steps:
        n = rows[s]
        if n:
            silent = n[RIGHT] + n[WRONG]
            out.append(f"| {low} to {s - 1} | {sum(n.values())} | " + " | ".join(str(n[g]) for g in GRADES) + f" | {f'{100 * n[RIGHT] / silent:.1f} %' if silent else '-'} |")
        low = s
    return "\n".join(out)


def hurting(results):
    """The faults that hurt most, by place."""
    out = ["| fault | WRONG at the size | WRONG at the letters only | wrong and marked |", "|---|---|---|---|"]
    for key in text_judge.CAUSES:
        some = [r for r in results if r[2]["cause"] == key]
        size = sum(r[2]["size"][0] == WRONG for r in some)
        letters = sum(r[2]["letters"][0] == WRONG and r[2]["size"][0] != WRONG for r in some)
        bold = "**" if key in text_judge.HURTS else ""
        out.append(f"| {bold}{key}{bold}: {text_judge.CAUSES[key][1]} | {size} | {letters} | {len(some) - size - letters} |")
    return "\n".join(out)


def silent_list(known):
    """All that comes out as a wrong size without a mark, the smallest damage first."""
    rows = []
    for key, group in known.items():
        for seed, (name, where, least, read, _) in group["tests"].items():
            if "size" in where:
                rows.append((sum(s for _, s in fuzz.parsed(least)[1]), key, group["slice"], seed, name, least, read))
    out = ["| text | smallest damage | letters => size | fault | slice |", "|---|---|---|---|---|"]
    for _, key, number, seed, name, least, read in sorted(rows):
        out.append(f"| {name.replace('|', '¦')} | `{least}` | {read.replace('|', '¦')} | {key} | {number} |")
    return "\n".join(out), len(rows)


def document(clean, damaged, grid, known):
    both = [("clean", clean), ("damaged", damaged)]
    keys = {"font": lambda r: [r[2]["face"]], "kind of text": lambda r: [r[2]["kind"]], "stands": lambda r: [r[2]["way"], {"below": "line close below", "gap": "in a gap", "touching": "line touches a letter"}[r[2]["line"]]],
            "height": lambda r: [f"{r[2]['mm']} mm"], "how much damage": lambda r: ["a person can read it" if text_fuzz.load(r[2], r[1]) <= 1 else "nobody can be sure"]}
    out = ["# Scanner fuzz of whole dimension texts", "",
           f"{len(text_fuzz.TEXTS)} texts in {len(text_rows.kinds())} kinds, {len(text_fuzz.FACES)} faces. Made by `tests/signs/text_table.py`; the words are explained in `tests/signs/README.md`.", ""]
    out += ["## All", "", grade_table("run", {name: counted(some, lambda r: ["all"])["all"] for name, some in (*both, ("heights and dots", grid))}, ["clean", "damaged", "heights and dots"]), ""]
    out += ["## The worst 15", "", "Of all three runs. A wrong size without a mark weighs ten times a wrong letter that the size catches.", "", text_worst.worst_text([*both, ("grid", grid)]), ""]
    for title, key in keys.items():
        for name, some in both:
            if title == "how much damage" and name == "clean":
                continue
            order = {"font": text_fuzz.FACES, "kind of text": text_rows.kinds()}.get(title)
            out += [f"## By {title}, {name}", "", grade_table(title, counted(some, key), order), ""]
    out += ["## By damage", "", "A case with several damages counts at each of them.", "", grade_table("damage", counted(damaged, lambda r: [kind for kind, _ in r[1]]), tuple(damage.KINDS)), ""]
    out += ["## The faults, damaged", "", "In bold those that hurt most.", "", hurting(damaged), "", "## The faults, clean", "", hurting(clean), ""]
    for name, some in both:
        table, of = confusion_table(some)
        out += [f"## Which letter becomes which, {name}", "", f"Only rows of which most was read. The first 40 of {of}.", "", table, ""]
    out += ["## Up to which dots and height", "", "No other damage; level or upright, the line below, all fonts in turn.", "", grid_table(grid), "", by_pixels(grid), "", text_worst.limit_in_words(grid), ""]
    for head, key, order, some in (("dpi", lambda c: c["dpi"], DOTS, grid), ("height in mm", lambda c: c["mm"], text_page.HEIGHTS, grid),
                                   ("way, clean", lambda c: c["way"], text_page.WAYS, clean), ("line, clean", lambda c: c["line"], text_page.LINES, clean),
                                   ("font, clean and all heights and dots", lambda c: c["face"], text_fuzz.FACES, clean + grid)):
        out += [text_worst.trusted(some, key, order, head), ""]
    table, n = silent_list(known)
    out += [f"## Every wrong size without a mark, damaged ({n})", "", table, ""]
    return "\n".join(out)


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("page", nargs="?")
    ask.add_argument("--clean", action="store_true")
    ask.add_argument("--grid", action="store_true")
    ask.add_argument("--jobs", type=int, default=2)
    given = ask.parse_args()
    if given.clean or given.grid:
        reader = text_fuzz.Reader(given.page, given.jobs)
        results = measured(reader, clean_cases() if given.clean else grid_cases())
        text_fuzz.OUT.mkdir(parents=True, exist_ok=True)
        (text_fuzz.OUT / f"text-{'clean' if given.clean else 'grid'}.json").write_text(json.dumps(results, ensure_ascii=False, default=sorted), encoding="utf-8")
        print(text_fuzz.summary(results))
        return
    known = json.loads(text_fuzz.KNOWN["all"].read_text(encoding="utf-8"))
    out = text_fuzz.OUT.parent / "TEXTFUZZ.md"
    out.write_text(document(read_back("clean"), read_back("all"), read_back("grid"), known), encoding="utf-8")
    print(f"{out.name}: {len(out.read_text(encoding='utf-8').splitlines())} lines")


if __name__ == "__main__":
    sys.exit(main())
