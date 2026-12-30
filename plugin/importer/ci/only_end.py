"""For test_import.py (#201): a bore that only the view of the end shows goes through and is asked about, and stays out when a note
speaks of a depth; and the first parameter of each design names the unit. By itself it writes the sheets for the tests of
the page: python3 -I only_end.py <folder>. Original code."""

import json
import math
import pathlib
import re
import sys
import zipfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from sheets import DIA, block, box, rod, sheet  # noqa: E402

UNIT = "drawing_unit"
CHECK = "?? check this: "


def ring(note=None, beside=None, bore=f"{DIA}40"):
    """60 across and 8 long, with a bore of 40. No line is hidden, and nothing but the note says how deep the bore is. `beside`: how
    far the note stands from the number of the bore, in points; none: below the views. `bore`: the text that has this number."""
    s = sheet("RING").view(150, 260)
    box(s, 8, 60)
    s.line(*s.at(-4, 30), *s.at(12, 30), 0.25, "10 2 2 2")
    s.across((0, 0), (8, 0), -34, "8", 8, narrow=True)
    s.across((0, 0), (0, 60), 34, f"{DIA}60", 60, kind="diameter")
    s.last_outside = s.last
    s.view(470, 260)
    s.hole(30, 30, 60)
    s.hole(30, 30, 40, centre=False)
    x, y = s.leader(30, 30, 20, 40, 60, bore, 40)
    if note:
        s.text(*((x + beside[0], y + beside[1]) if beside else (40, 80)), note)
    return s, rod(60, 8) - rod(40, 8)


def outside():
    """The note stands at the size of the outside, which takes it for its own."""
    s, _ = ring()
    x, y, turn, wide = s.last_outside
    s.text(x - 14, y, "BLIND", turn=turn)
    return s.pdf()


def no_line():
    """BORE DEPTH over a number that has no dimension line: the words go to the number, and no part can go by it."""
    s, _ = ring()
    s.text(300, 120, "BORE DEPTH")
    s.text(312, 108, "5.5")
    return s.pdf()


def comment():
    """The depth stands in a comment that somebody has put into the file."""
    data = ring()[0].pdf()
    note = b"/Annots [<< /Type /Annot /Subtype /Text /Rect [40 80 60 100] /Contents (12 DEEP) >>] /Contents 4 0 R"
    assert data.count(b"/Contents 4 0 R") == 1
    # The table of the file says where each object begins: what was put in moves those behind it.
    at, more = data.index(b"/Contents 4 0 R"), len(note) - len(b"/Contents 4 0 R")
    data = data.replace(b"/Contents 4 0 R", note)
    moved = lambda m: b"%010d 00000 n" % (int(m[1]) + (more if int(m[1]) > at else 0))
    data = re.sub(rb"(\d{10}) 00000 n", moved, data)
    return re.sub(rb"startxref\n(\d+)", lambda m: b"startxref\n%d" % (int(m[1]) + more), data)


def title():
    """The title block says it, and what is read as the title is no other text of the sheet."""
    s, _ = ring()
    (i,) = [i for i, o in enumerate(s.out) if "(RING) Tj" in o]
    s.out[i] = s.out[i].replace("(RING)", "(BLIND RING)")
    return s.pdf()


# NOT and THRU as the reader hands them over: with the number taken out between them, and in the other order than on the sheet (#230).
NOT_THROUGH = {"ring-not-thru": (None, None, f"DO NOT DRILL {DIA}40 THRU"), "ring-not-above": ("DO NOT DRILL", (0, 14), f"{DIA}40 THRU")}
# A depth that went somewhere else than into the texts of the sheet (#201).
ELSEWHERE = {"ring-outside": outside, "ring-no-line": no_line, "ring-comment": comment, "ring-title": title}


def goes_through(host, scratch, measure, sizes):
    def opened(name, *note, data=None):
        s, volume = ring(*note)
        path = scratch / f"{name}.pdf"
        path.write_bytes(data or s.pdf())
        reply, (measured, listed) = host.open(path, measure, sizes)
        return volume, measured["bodies"], [i["title"] for i in reply["loss_report"]["items"]], listed["parameters"]

    volume, bodies, rows, listed = opened("ring")
    assert len(bodies) == 1 and math.isclose(bodies[0]["volume_mm3"], volume, rel_tol=1e-6), (bodies, volume, rows)
    assert [r for r in rows if "does it go through?" in r and "40" in r], rows
    marked = [p["value"] for p in listed if p["comment"].startswith(CHECK) and p["name"] != UNIT]
    assert marked == [40], listed
    for i, (note, beside) in enumerate((n, b) for n in ("BORE DEPTH 5", "BLIND", "5 TIEF") for b in (None, (0, 14), (0, -14), (30, 0))):
        _, bodies, rows, _ = opened(f"ring-with-a-depth-{i}", note, beside)
        assert not bodies and rows[0].startswith("No part: "), (note, beside, rows)
        # TIEF is read as DEEP since #311: a depth that stands alone says so, and names no hole.
        alone = "No part: " + ("it is not clear which hole one depth is for." if "TIEF" in note else "the depth of one hole was not found.")
        assert beside or rows[0] == alone, rows
    others = [opened(name, *of) for name, of in NOT_THROUGH.items()] + [opened(name, data=draw()) for name, draw in ELSEWHERE.items()]
    for name, (_, bodies, rows, _) in zip([*NOT_THROUGH, *ELSEWHERE], others):
        assert not bodies and rows[0] == "No part: the depth of one hole was not found.", (name, rows)
    print(f"a ring whose side view shows no bore: {volume:.3f} mm3 and one question; with a depth in a note there is no part", flush=True)


def without_unit(name, listed, word=None, sure=None):
    """The sizes. The parameter before them names the unit, and says so when nobody did."""
    first, *sizes = listed["parameters"]
    assert first["name"] == UNIT and all(p["name"] != UNIT for p in sizes), (name, listed)
    assert word in (None, first["text"]), (name, first)
    assert sure in (None, not first["comment"].startswith(CHECK)), (name, first)
    return sizes


def in_the_file(path):
    """(its word, its note) in a saved design, where it is a text and has the star that puts it first."""
    with zipfile.ZipFile(path) as parts:
        design = json.loads(parts.read("document.json"))
    (one,) = design["text_params"]
    assert design["favorites"] == [one["name"]] and one["name"].startswith(UNIT), (path.name, design["favorites"], one)
    return one["text"], one["comment"]


if __name__ == "__main__":
    out = pathlib.Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, drawn in (("ring", ring()), ("ring-noted", ring("BORE DEPTH 5")), ("block-no-depth", block(""))):
        (out / f"{name}.pdf").write_bytes(drawn[0].pdf())
    for name, draw in ELSEWHERE.items():
        (out / f"{name}.pdf").write_bytes(draw())
