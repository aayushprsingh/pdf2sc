"""Both doors to the Rust reader answer the same (#311). The tests of signs ask the example program of reader/ itself. The page reads a PDF with the
same reader as WebAssembly: for a fixed share of the tiny sheets, and for one case in ten of the small set, this holds both answers against each
other, size by size: kind, text, value, count, tolerance, whether it asks for a look, and each sentence of doubt. The page may say more words
(what a basic size is), and it shows no text for a size that was not read.
Usage: python3 tests/signs/same.py <built page> <example program "sizes" of reader/> [--case <name>]     Original code, no packages.
"""

import argparse
import json
import pathlib
import subprocess
import sys
import tempfile
import time
import zlib

import by_shape
import cases
import every_cases
import every_page
import finish_cases
import finish_page
import red

HERE = pathlib.Path(__file__).resolve().parent
MANY = 200  # files for one start of Node
OF_SMALL = 10  # one of so many sheets of the small set of run.py


def sheets():
    """[(name, the bytes of its PDF)]: every sheet of the surface sign, one of twelve of all signs, and some of the small set, always the same ones."""
    out = [(f"every: {c['name']}", every_page.pdf(c)) for c in every_cases.small() if c["door"] == "pdf"]
    small = [c for c in cases.small() if c["door"] in ("beside", "filled") and zlib.crc32(cases.title(c).encode()) % OF_SMALL == 0]
    out += [(f"small: {cases.title(c)}", cases.page(c)) for c in small]
    # Last: finish_page.py adds its three look-alikes to the shapes of signs.py, which the lists above must not see.
    return out + [(f"finish: {c['name']}", finish_page.pdf(c)) for c in finish_cases.every() if c["door"] == "pdf"]


def by_page(folder, files):
    out = []
    for first in range(0, len(files), MANY):
        done = subprocess.run(["node", HERE / "by_reader.mjs", folder, *files[first:first + MANY]], capture_output=True, text=True, encoding="utf-8")
        if done.returncode:
            sys.exit(done.stderr)
        out += [json.loads(line) for line in done.stdout.splitlines()]
    return out


def near(a, b):
    return a == b or (isinstance(a, (int, float)) and isinstance(b, (int, float)) and abs(a - b) <= 1e-9 * max(1, abs(a)))


def limits(t):
    """A tolerance as (upper, lower), however it is written."""
    return None if not t else (t["upper"], t["lower"]) if isinstance(t, dict) else tuple(t)


FACTS = ("kind", "value", "count", "reference", "basic", "tolerance", "asks")
EMPTY = ("no text", "scan")  # the page's words for a sheet without a text; the program gives no sizes then


def of_program(said):
    """[(kind, value, count, reference, basic, tolerance, does it ask, text, sentences)] of the example program: its sizes, then its notes."""
    if "refused" in said:
        return None
    sizes = [(s["kind"], s["value"], s["count"], bool(s["reference"]), bool(s["basic"]), limits(s["tolerance"]), bool(s["doubts"] or s["reference"]), s["text"], [d[1] for d in s["doubts"]])
             for s in said["sizes"]]
    return sizes + [(n["about"], None, n["count"], False, False, None, bool(n["doubts"]), n["text"], [d[1] for d in n["doubts"]]) for n in said["notes"]]


def of_page(said):
    if "refused" in said or said["state"] not in ("read", *EMPTY):
        return None
    return [(s["about"] or s["kind"], s["value"], s["count"], s["reference"], s["basic"], limits(s["tolerance"]), s["look"], s["text"], s["hints"]) for s in said["sizes"]]


def differences(program, page):
    """What the page says in another way than the program, in words; [] when both say the same."""
    if program is None or page is None:
        return [] if program is None and page is None else [f"the program {'refuses the sheet' if program is None else 'reads it'}, the page {'refuses it' if page is None else 'reads it'}"]
    if len(program) != len(page):
        return [f"the program has {len(program)} sizes and notes: {[s[7] for s in program]}; the page has {len(page)}: {[s[7] for s in page]}"]
    out, order = [], lambda s: repr((s[:7], s[7] or ""))
    for a, b in zip(sorted(program, key=order), sorted(page, key=order)):
        for what, x, y in zip(FACTS, a, b):
            same = len(x) == len(y) and all(near(p, q) for p, q in zip(x, y)) if what == "tolerance" and x and y else near(x, y)
            if not same:
                out.append(f"{a[7]}: {what} is {x} by the program and {y} by the page")
        if b[7] is not None and b[7] != a[7]:
            out.append(f"the text is {a[7]} by the program and {b[7]} by the page")
        # The page may go on behind a sentence: "... is not read: ∥ | Ø.005 | A."
        out += [f"{a[7]}: the page does not say: {doubt}" for doubt in a[8] if not any(hint.startswith(doubt.rstrip(".")) for hint in b[8])]
    return out


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("page")
    ask.add_argument("sizes")
    ask.add_argument("--case")
    given = ask.parse_args()
    start = time.monotonic()
    chosen = [s for s in sheets() if given.case in (None, s[0])]
    if not chosen:
        sys.exit(f"no sheet is called {given.case}")
    with tempfile.TemporaryDirectory() as place:
        files = []
        for i, (_, data) in enumerate(chosen):
            files.append(pathlib.Path(place) / f"{i}.pdf")
            files[-1].write_bytes(data)
        program = [of_program(said) for said in by_shape.read(given.sizes, [data for _, data in chosen])]
        page = [of_page(said) for said in by_page(given.page, files)]
    faults = []
    for (name, _), a, b in zip(chosen, program, page, strict=True):
        found = differences(a, b)
        if found or given.case:
            faults.append(red.said("NOT THE SAME" if found else "the same", name, f"by the page: {b}", f"what the program says: {a}{''.join(f'; {f}' for f in found)}", red.again("same.py", given.page, given.sizes, "--case", name)))
    print("\n".join(faults))
    print(f"{len(chosen)} sheets through both doors, {sum(len(a or ()) for a in program)} sizes and notes, in {time.monotonic() - start:.1f} s")
    if faults and not given.case:
        sys.exit(f"{len(faults)} sheets: the page and the example program do not say the same")


if __name__ == "__main__":
    main()
