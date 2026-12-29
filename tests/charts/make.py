"""Makes the charts (#266), each of which tries one skill of the reader:

python3 -I tests/charts/make.py text [font ...]          target/charts/Real font, <font>.pdf or A text, <strokes>.pdf: each height, direction and form, a page each
python3 -I tests/charts/make.py dimensions [family ...]  target/charts/<family>, sheet <n>.pdf, and its .labels.json: the cases of the table, twenty on a sheet
python3 -I tests/charts/make.py --list                   the kinds of letters and the families

`--out` names another folder, `--quick` leaves the pictures out. README.md beside this file says what the labels mean. Original code, no packages.
"""

import argparse
import concurrent.futures
import json
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from alphabet import FONTS as STROKES  # noqa: E402
from faces import REAL  # noqa: E402
from ink import FORMS, book  # noqa: E402
from single import sheets, table, together  # noqa: E402
from texts import HEIGHTS, TURNS, chart, chart_name  # noqa: E402

FONTS, WORKERS = REAL | STROKES, 6
PICTURES = ("clean", "rough")


def text_page(what):
    font, form, high, turn = what
    s = chart(font, form, high, turn)
    return s.page(chart_name(*what))


def text_book(font, forms, workers):
    """All pages of one kind of letters: first the text at each height and in each direction, then the other forms."""
    whats = [(font, form, high, turn) for form in forms for turn in TURNS for high in HEIGHTS]
    with concurrent.futures.ProcessPoolExecutor(workers) as pool:
        return book(list(pool.map(text_page, whats)), pack=True)


def main():
    ask = argparse.ArgumentParser(description="Makes the charts for the skills of the reader.")
    ask.add_argument("what", nargs="?", choices=["text", "dimensions"])
    ask.add_argument("which", nargs="*", help="the kinds of letters, or the families; none: all")
    ask.add_argument("--out", default="target/charts")
    ask.add_argument("--quick", action="store_true", help="no pictures")
    ask.add_argument("--list", action="store_true")
    said = ask.parse_args()
    out = pathlib.Path(said.out)
    families = {name: some for name, some in table().items() if some[0].how[0] not in ("row", "tolerance")}
    if said.list:
        print("Letters:", *(f"  {n:12} {f['about']}" for n, f in FONTS.items()), "Forms:", *(f"  {n:12} {f}" for n, f in FORMS.items()), sep="\n")
        print("Families:", *(f"  {name}" for name in families), sep="\n")
        return
    if not said.what:
        ask.error("say text or dimensions, or --list")
    out.mkdir(parents=True, exist_ok=True)
    if said.what == "text":
        for font in said.which or FONTS:
            path = out / (f"Real font, {font}.pdf" if font in REAL else f"A text, {font}.pdf")
            # A typeface is no pen, so it has no strokes.
            path.write_bytes(text_book(font, [f for f in FORMS if not (said.quick and f in PICTURES) and not (font in REAL and f == "strokes")], WORKERS))
            print(path)
        return
    if not set(said.which) <= set(families):
        ask.error("no such family; --list has the names")
    for name in said.which or families:
        for i, some in enumerate(sheets(families[name]), 1):
            s = together(some, name, str(i))
            path = out / f"{name}, sheet {i}.pdf"
            path.write_bytes(book([s.page(path.stem)], pack=True))
            path.with_suffix(".labels.json").write_text(json.dumps(s.labels, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
            print(path)


if __name__ == "__main__":
    main()
