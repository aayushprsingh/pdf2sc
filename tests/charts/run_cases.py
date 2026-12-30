"""Each case of the table is a test of its own (#301): one shape with one size, or one text, in a PDF by itself.

    python3 -I tests/charts/run_cases.py                          all cases alone, then on the large sheets
    python3 -I tests/charts/run_cases.py length-text-under-line   one case, with all that came out
    python3 -I tests/charts/run_cases.py b4-holes 'text-sign-*'   a family, or names with a star
    python3 -I tests/charts/run_cases.py --list                   the names
    python3 -I tests/charts/run_cases.py --drawers                what a line of the table can have drawn
    python3 -I tests/charts/run_cases.py --write                  writes the folder `known` anew
    python3 -I tests/charts/run_cases.py --keep single            keeps each PDF with its answer, a folder for each family

Before it: cargo build --release --package pdf2sc-reader --example read --example sizes
      and: cargo build --release --manifest-path tests/charts/tolerances/probe/Cargo.toml --target-dir target/charts-probe
A text case is read in each typeface; `name@Cousine` is that one. What is not right today stands in the folder `known` with its reason. A case that
comes out otherwise, worse or better, is named, and the run ends with 1. Original code, no packages.
"""

import argparse
import collections
import concurrent.futures
import fnmatch
import json
import pathlib
import sys
import tempfile
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import single  # noqa: E402
import verdict  # noqa: E402
from faces import REAL  # noqa: E402
from ink import book  # noqa: E402
from known_cases import against, read_known, write_known  # noqa: E402
from table import ways  # noqa: E402
from tables import share, table as as_table  # noqa: E402
from texts import chart  # noqa: E402

ROOT = HERE.parents[1]
WORKERS = 8
Got = collections.namedtuple("Got", "state why")


def kind_of(case):
    return {"row": "text", "tolerance": "tolerance"}.get(case.how[0], "shape")


def jobs(families, fonts):
    """[(case, typeface)] of what is read alone."""
    return [(case, font) for some in families.values() for case in some for font in (fonts if kind_of(case) == "text" else [single.FONT])]


def name_of(case, font):
    return f"{case.name}@{font}" if kind_of(case) == "text" else case.name


def programs(options):
    return {"sizes": options.reader / "sizes", "read": options.reader / "read", "probe": options.probe}


def read_alone(some, tools, folder, keep=False):
    """{name: Got} for a part of the cases, each in its own file. `keep`: with its answer beside it."""
    made = []
    for case, font in some:
        pdf, labels = single.alone(case, font)
        path = pathlib.Path(folder) / case.family / f"{name_of(case, font).replace(' ', '-')}.pdf"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(pdf)
        if keep:
            path.with_suffix(".json").write_text(json.dumps(labels, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
        made.append((case, font, path, labels))
    of = lambda kind: [path for case, _, path, _ in made if kind_of(case) == kind]
    sizes = verdict.ask(tools["sizes"], of("shape") + of("text"))
    limits = verdict.ask(tools["probe"], of("tolerance")) if of("tolerance") else {}
    texts = verdict.ask(tools["read"], of("text"), 1)
    out = {}
    for case, font, path, labels in made:
        if kind_of(case) == "tolerance":
            got = verdict.of_tolerance(labels, limits[path])
        elif kind_of(case) == "text":
            got = verdict.of_text(labels["texts"][0], 10, texts[path].get("texts", []), sizes[path])
        else:
            got = verdict.of_shape(labels, sizes[path])
        out[name_of(case, font)] = Got(*got)
    return out


def large_sheets(families, fonts):
    """What is read together: ("shape", family, number of the sheet), ("text", typeface), ("tolerance", sheet)."""
    out = []
    for family, some in families.items():
        kinds = {kind_of(c) for c in some}
        if "shape" in kinds:
            out += [("shape", family, i) for i in range(len(single.sheets(some)))]
        if "text" in kinds:
            out += [("text", font) for font in fonts]
        if "tolerance" in kinds:
            out += [("tolerance", name) for name in single.tolerance_sheets()]
    return out


def read_together(what, tools, folder):
    """{name: Got} for all cases of one large sheet."""
    kind, *of = what
    path = pathlib.Path(folder) / f"{'-'.join(map(str, what))}.pdf".replace(" ", "-")
    some = [c for f in single.table().values() for c in f if kind_of(c) == kind]
    if kind == "tolerance":
        import draw  # noqa: PLC0415  (tests/charts/tolerances/draw.py)
        pdf, known = draw.draw(single.tolerance_sheets()[of[0]])
        path.write_bytes(pdf)
        found = verdict.ask(tools["probe"], [path])[path]
        return {c.name: Got(*verdict.of_tolerance(known, found, c.how[1].partition("/")[2])) for c in some if c.how[1].startswith(f"{of[0]}/")}
    if kind == "text":
        s = chart(of[0])
        path.write_bytes(book([s.page("x")]))
        sizes, texts = verdict.ask(tools["sizes"], [path])[path], verdict.ask(tools["read"], [path])[path].get("texts", [])
        return {name_of(c, of[0]): Got(*verdict.of_text(t, s.size, texts, sizes)) for c, t in zip(some, s.labels["texts"], strict=True)}
    mine = single.sheets(single.table()[of[0]])[of[1]]
    s = single.together(mine, of[0], str(of[1] + 1))
    path.write_bytes(book([s.page("x")]))
    sizes = verdict.ask(tools["sizes"], [path])[path]
    return {c.name: Got(*verdict.of_shape(s.labels, sizes, i)) for i, c in enumerate(mine)}


def all_of(pool, work, parts, *more):
    out = {}
    for some in pool.map(work, parts, *([m] * len(parts) for m in more)):
        out |= some
    return out


def neighbours(alone, sheet):
    """({right alone and not on the sheet}, {right on the sheet only}). Marked counts as right here: the size is there."""
    good = lambda got: got.state.split(",")[0] in ("right", "marked") and verdict.AWAY not in got.state
    return ([n for n in alone if n in sheet and good(alone[n]) and not good(sheet[n])], [n for n in alone if n in sheet and good(sheet[n]) and not good(alone[n])])


def by_way(alone):
    """Of each way in which drawings write a size: how many of its cases are right, and the others by name."""
    by = collections.defaultdict(list)
    for name in alone:
        by[name.partition("@")[0]].append(name)
    rows = []
    for way, some in ways().items():
        names = [n for one in some for n in by[one]]
        n = collections.Counter(alone[name].state.split(",")[0] for name in names)
        others = dict.fromkeys(name.partition("@")[0] for name in names if alone[name].state != "right")
        rows.append([way, len(names), sum(alone[name].state == "right" for name in names), *(n[s] for s in verdict.STATES[1:]), ", ".join(f"`{o}`" for o in others)])
    return as_table(["way", "cases", "right", *verdict.STATES[1:], "not simply right"], rows)


def report(families, fonts, alone, sheet):
    """The tables: by family, the text by typeface, and the names of what is wrong."""
    head = ["family", "cases", "right alone", "right on the sheet", *verdict.STATES[1:], "not at its place"]
    base = lambda got: got.state.split(",")[0]

    def line(title, names):
        n = collections.Counter(base(alone[name]) for name in names)
        right = sum(alone[name].state == "right" for name in names)
        on = [sheet[name].state == "right" for name in names if name in sheet]
        return [title, len(names), f"{right} ({share(right, len(names))})", f"{sum(on)} ({share(sum(on), len(on))})", *(n[s] for s in verdict.STATES[1:]), sum(verdict.AWAY in alone[name].state for name in names)]
    rows = [line(f, [name_of(c, font) for c, font in jobs({f: some}, fonts)]) for f, some in families.items()]
    out = ["## By family, alone", as_table(head, [*rows, line("**all**", list(alone))])]
    texts = [n for n in alone if "@" in n]
    if texts:
        out += ["## The text cases by typeface", as_table(["typeface", *head[1:]], [line(font, [n for n in texts if n.endswith(f"@{font}")]) for font in fonts])]
    out += ["## By way of writing", "The ways are named in the lines `#:` of the folder `cases`.", by_way(alone)] if len(families) == len(single.table()) else []
    lost, only = neighbours(alone, sheet)
    names = lambda some, of: "\n".join(f"- `{n}`: {of[n].state}, {of[n].why}" for n in some) or "None."
    out += ["## Wrong alone, and nothing asks", names([n for n in alone if base(alone[n]) == "wrong"], alone), "## Neighbours: right alone, not right on the sheet", names(lost, sheet),
            "## Right on the sheet, not right alone", names(only, alone)]
    return "\n\n".join(out) + "\n"


def chosen(words):
    """(the families with only the cases that were asked for, the typefaces)."""
    whole, fonts = single.table(), list(REAL)
    if not words:
        return whole, fonts
    want, faces = [], []
    for word in words:
        name, _, font = word.partition("@")
        want.append(name)
        faces += [f for f in REAL if font and f.lower().replace(" ", "-") == font.lower().replace(" ", "-")]
    out = {f: [c for c in some if any(w == f or fnmatch.fnmatch(c.name, w) for w in want)] for f, some in whole.items()}
    return {f: some for f, some in out.items() if some}, list(dict.fromkeys(faces)) or fonts


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("names", nargs="*", help="cases, families, or names with a star")
    ask.add_argument("--list", action="store_true")
    ask.add_argument("--drawers", action="store_true")
    ask.add_argument("--write", action="store_true", help="write what comes out now into the folder `known`")
    ask.add_argument("--no-sheets", action="store_true", help="only the cases alone")
    ask.add_argument("--table", type=pathlib.Path, help="write the tables into this file")
    ask.add_argument("--keep", type=pathlib.Path, help="keep the small PDFs and their answers in this folder")
    ask.add_argument("--reader", type=pathlib.Path, default=ROOT / "target/release/examples")
    ask.add_argument("--probe", type=pathlib.Path, default=ROOT / "target/charts-probe/release/tolerance-probe")
    options = ask.parse_args()
    families, fonts = chosen(options.names)
    if not families:
        ask.error("no such case or family; --list has the names")
    if options.list:
        print("\n".join(f"{c.name:60} {c.shows}" for some in families.values() for c in some))
        return 0
    if options.drawers:
        print("\n".join(f"{name:16} {' '.join((draw.__doc__ or '').split())}" for name, draw in sorted(single.DRAWERS.items())))
        return 0
    tools = programs(options)
    for name, path in tools.items():
        if not path.exists():
            ask.error(f"{name} is not built: the two lines with cargo are at the top of this file")
    some, start = jobs(families, fonts), time.monotonic()
    parts = [some[i::4 * WORKERS] for i in range(4 * WORKERS) if some[i::4 * WORKERS]]
    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ProcessPoolExecutor(WORKERS) as pool:
        got = all_of(pool, read_alone, parts, tools, options.keep or folder, bool(options.keep))
        alone = {name_of(*one): got[name_of(*one)] for one in some}
        first = time.monotonic() - start
        sheet = {} if options.no_sheets else all_of(pool, read_together, large_sheets(families, fonts), tools, folder)
    sheet = {n: g for n, g in sheet.items() if n in alone}
    print(f"{len(alone)} cases alone in {first:.1f} s" + (f", and on the large sheets in {time.monotonic() - start - first:.1f} s" if sheet else ""))
    if options.table:
        options.table.write_text(report(families, fonts, alone, sheet), encoding="utf-8")
    if len(some) <= 12:
        for name, one in alone.items():
            print(f"{name}\n  alone: {one.state} {one.why}" + (f"\n  sheet: {sheet[name].state} {sheet[name].why}" if name in sheet else ""))
    if options.write:
        write_known(families, alone, sheet)
        return 0
    red = against(read_known(), alone, sheet)
    print("\n".join(red) or "each case comes out as the folder `known` says")
    return 1 if red else 0


if __name__ == "__main__":
    sys.exit(main())
