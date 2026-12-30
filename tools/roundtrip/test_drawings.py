"""The made-up test drawings (#4) through the page and the plugin (#7): python3 test_drawings.py <package folder> <built page>
<scratch folder>

The first 14 are no full drawings: they were made to test reading, and each lacks a size, a view or an answer. So the plugin has to
refuse each one, and name what is missing. One is finished here as a person would do it on the page, with the size that the
drawing does not say. Then the part has the volume that follows from its sizes. The 15th is a whole shop sheet, and test_sheet.py
builds it. Original code."""

import json
import math
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "plugin/ci"))
from clicks import Host  # noqa: E402

# What the plugin says of each, when the person has confirmed every size that has a number.
SAID = {
    "01-plate": "only one view. How thick is it?",
    "02-bracket": "a place without a size (the front view, about 4 in from its upper end)",
    "03-shaft": "a diameter without a size (about 1.75 in wide in the side view)",
    "04-tolerances": "views that do not line up with one front view",
    "05-angles": "views that do not line up with one front view",
    "06-turned": "a diameter without a size (about 18 mm wide in the side view)",
    "07-printed-smaller": "only one view. How thick is it?",
    "08-details": "views that do not line up with one front view",
    "09-lying": "only one view. How thick is it?",
    "10-two-units": "only one view. How thick is it?",
    "11-no-scale": "only one view. How thick is it?",
    "12-crowded": "sizes that add up only nearly",
    "13-apart": "only one view. How thick is it?",
    "14-words": "views that do not line up with one front view",
    "16-sign-apart": "only one view. How thick is it?",
    "17-letter-for-sign": "only one view. How thick is it?",
    "18-both-units": "only one view. How thick is it?",
    "19-parts-list": "only one view. How thick is it?",
    "20-small-fractions": "a thread that is not in the table of tap drills",
}


def size(file, kind, text, value, points, **more):
    """A size that the person marks: what they know and the drawing does not say."""
    n = len(file["dimensions"]) + 1
    file["dimensions"].append({**file["dimensions"][0], "id": f"d{n}", "key": f"{n:016x}", "kind": kind, "text": text, "value": value, "words": None,
                               "tolerance": None, "count": 1, "points": points, "read_by": {"who": "person", "name": None}, "confidence": None, "name": None, **more})


def shaft(file):
    """The collar has no diameter on the drawing. Its middle is at (393, 282), and it is 126 points wide, at full size."""
    x, y = 393, 282
    size(file, "diameter", "1.75", 1.75, [[x + 63 * math.cos(t), y + 63 * math.sin(t)] for t in (0.3, 2.4, 4.5)])
    return math.pi / 4 * (1 * 2.5 + 1.75**2 * 1.75 + 0.75**2 * 1.75)


def main(package, page, scratch):
    scratch = pathlib.Path(scratch).resolve()
    drawings = sorted((HERE.parents[1] / "tests/drawings").glob("*.pdf"))
    assert [d.stem for d in drawings] == sorted([*SAID, "15-shop-sheet"])
    subprocess.run(["node", str(HERE / "pagefile.mjs"), page, str(scratch / "files"), *map(str, drawings)], check=True, stdout=subprocess.DEVNULL)
    (scratch / "host").mkdir()
    host = Host("solidcraft-cli", pathlib.Path(package).resolve(), scratch / "host")
    for name, words in SAID.items():
        file = json.loads((scratch / f"files/{name}.pdf2sc.json").read_text(encoding="utf-8"))
        for d in file["dimensions"]:
            d["confirmed"] = d["kind"] == "note" or d["value"] is not None
        for projection in (None, "third", "first"):
            file["drawing"]["projection"] = projection
            r, error = host.run(("open", {"text": json.dumps(file)}), ("build", {}), ("inspect.measure", {}))
            assert error is None, (name, error)
            said = r[0]["part"]["text"]
            assert words in said and not r[2]["bodies"], (name, projection, said)
        print(f"{name}: refused, {words}")
    file = json.loads((scratch / "files/03-shaft.pdf2sc.json").read_text(encoding="utf-8"))
    volume = shaft(file)
    r, error = host.run(("open", {"text": json.dumps(file)}), ("build", {}), ("inspect.measure", {}))
    assert error is None, error
    assert len(r[2]["bodies"]) == 1, r[1]["status"]
    (body,) = r[2]["bodies"]
    long = [(b - a) / 25.4 for a, b in zip(body["bbox"]["min"], body["bbox"]["max"])]
    assert max(abs(a - b) for a, b in zip(long, (6, 1.75, 1.75))) < 1e-6, long
    assert abs(body["volume_mm3"] / 25.4**3 - volume) < 1e-6 * volume, (body["volume_mm3"] / 25.4**3, volume)
    print("03-shaft with the diameter of its collar: built, 6 x 1.75 x 1.75 in, the volume of its sizes")


if __name__ == "__main__":
    main(*sys.argv[1:])
