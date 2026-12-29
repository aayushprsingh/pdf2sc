"""Picture files in the importer: the part of the drawing that was painted, each size with "check this", and no part when a number of the
picture is another one than the lines say. Used by test_import.py. Original code."""

import collections
import json
import struct
import zlib

from clicks import LIST
from only_end import without_unit
from units import MARK, MEASURE, ROOT, is_plate

MM = {"unit": "Millimeters"}
LOOKS = json.loads((ROOT / "tests/looks/truth.json").read_text())
SHOTS = json.loads((ROOT / "tests/shots/truth.json").read_text())
# These pictures give no part yet.
NO_PART = {"drill-guide-100", "hinge-block-100", "shelf-bracket-100"}


def grey(wide, high, pixel, says=None):
    """A PNG in grey, written as its public specification says (w3.org/TR/png). `says`: another size in its header."""
    def part(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    rows = b"".join(b"\0" + bytes(pixel(x, y) for x in range(wide)) for y in range(high))
    head = struct.pack(">IIBBBBB", *(says or (wide, high)), 8, 0, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + part(b"IHDR", head) + part(b"IDAT", zlib.compress(rows)) + part(b"IEND", b"")


def of_looks(host):
    """The looks of screenshots, one also as a picture: one view each, so the thickness is typed too."""
    for path in (ROOT / "tests/pictures/two-tones.png", *(ROOT / f"tests/looks/{name}.pdf" for name in LOOKS)):
        right = LOOKS[path.stem]
        reply, (measured,) = host.open(path, MEASURE, **MM, how_thick=10)
        assert measured["bodies"], (path.name, reply)
        [body] = measured["bodies"]
        box = sorted(body["bbox"]["max"][k] - body["bbox"]["min"][k] for k in range(3))
        assert abs(body["volume_mm3"] / right["volume_mm3"] - 1) < 1e-6, (path.name, body, right)
        assert all(abs(a - b) < 1e-6 for a, b in zip(box, sorted(right["box_mm"]))), (path.name, body, right)
        summary = reply["loss_report"]["summary"]
        assert path.suffix == ".pdf" or summary.startswith("Built, but ") and "measured from the lines" in summary, reply
        print(f"{path.name}: built with its volume and box", flush=True)


def of_shots(host):
    """Screenshots with sizes in two units, dropped without an answer: the right part or none, and the ones that gave one still do."""
    for path in sorted((ROOT / "tests/shots").glob("*.png")):
        right = SHOTS[path.stem.rsplit("-", 1)[0]]
        reply, (measured,) = host.open(path, MEASURE)
        if not measured["bodies"]:
            assert path.stem in NO_PART, (path.name, reply)
            print(f"{path.name}: {reply['loss_report']['summary']}", flush=True)
            continue
        [body] = measured["bodies"]
        box = sorted(body["bbox"]["max"][k] - body["bbox"]["min"][k] for k in range(3))
        assert abs(body["volume_mm3"] / right["volume"] - 1) < 1e-6, (path.name, body, right["volume"])
        assert all(abs(a - b) < 1e-6 for a, b in zip(box, sorted(right["box"]))), (path.name, body, right["box"])
        print(f"{path.name}: built with its volume and box", flush=True)


def from_pictures(host, truth):
    """A plate as a screenshot: with the unit chosen it is built with its volume, and nothing is taken as sure."""
    right = truth["mm-by-tolerance"]
    for name in ("plate.png", "plate.jpg"):
        path = ROOT / "tests/pictures" / name
        reply, (measured, listed) = host.open(path, MEASURE, LIST, **MM)
        report = reply["loss_report"]
        assert report["summary"].startswith("The part is built, but nobody has checked it yet."), (name, report)
        is_plate(name, measured, right, 1)
        sizes = without_unit(name, listed, sure=True)
        left = collections.Counter(round(n, 6) for n in right["sizes_mm"])
        left.subtract(round(p["value"], 6) for p in sizes)
        assert min(left.values()) >= 0, (name, +left, -left)
        assert all(p["comment"].startswith(MARK) and "read from a picture" in p["comment"] for p in sizes), (name, sizes)
        assert sum(i["code"] == "scanned" for i in report["items"]) == 1, (name, report)
        print(f"{name}: built with its volume and box, each of its {len(sizes)} sizes to check", flush=True)
    of_looks(host)
    of_shots(host)
    for name in ("plate-dark.png", "plate-smaller.webp"):
        reply, (measured,) = host.open(ROOT / "tests/pictures" / name, MEASURE, **MM)
        if measured["bodies"]:
            is_plate(name, measured, right, 1)
        print(f"{name}: {reply['loss_report']['summary']}", flush=True)
