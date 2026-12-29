#!/usr/bin/env python3
"""Free drawings, nine of other people and three of our own, that have a 3D model of the same part (#115): each is opened by the importer without an
answer, as SolidCraft does it, and what comes is compared with the model. free-sheets.json has the source, the licence, the
sum of each file, and the volume and the box of each model as solidcraft-cli measures them. The files are fetched from their
sources and stay outside of the repository. Original code.
Usage: python3 tools/roundtrip/free_sheets.py <package folder pdf2sc-open> <folder for the files>
It ends with an error only for a part that is wrong and asks about nothing, or for a file that is another one."""

import concurrent.futures
import hashlib
import io
import itertools
import json
import pathlib
import sys
import tempfile
import urllib.parse
import urllib.request
import zipfile

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
LIST = pathlib.Path(__file__).with_name("free-sheets.json")
SHARE, LENGTH = 1e-3, 0.05  # of the volume, and mm of the box and of a hole: what the rounding of the sizes on a sheet can make
MOST = 20_000_000  # bytes of one file
MEASURE, HOLES = ("inspect.measure", {}), ("inspect.holes", {})
EVEN = ((0, 1, 2), (1, 2, 0), (2, 0, 1))
# The 24 ways in which a box can lie, without the mirrored ones: which axis goes to x, y and z, and its sign.
WAYS = [(way, signs) for way in itertools.permutations(range(3)) for signs in itertools.product((1, -1), repeat=3)
        if (signs.count(-1) % 2 == 0) == (way in EVEN)]
sys.path[:0] = [str(ROOT / "scripts")]
from download import download  # noqa: E402


class Ask(urllib.request.Request):
    """An address, with a name of our own: nist.gov refuses the one that Python gives."""

    def __init__(self, url):
        super().__init__(url, headers={"User-Agent": "free-sheets/1.0"})

    def __str__(self):
        return self.full_url


def checked(data, right, name):
    if hashlib.sha256(data).hexdigest() != right:
        sys.exit(f"{name}: the source has another file now, or it did not come whole")
    return data


def fetch(kept, folder):
    """{name in the list: path}. A file that is there already is not fetched again; each one is checked."""
    paths, zips = {}, {}
    for s in kept["sheets"]:
        source = kept["sources"][s["source"]]
        for kind in ("drawing", "model"):
            name, right = s[kind], s[f"{kind}_sha256"]
            path = paths[name] = folder / f"{s['source']}-{pathlib.PurePosixPath(name).name}"
            if path.exists():
                checked(path.read_bytes(), right, path.name)
                continue
            if "zip" in source:
                if source["zip"] not in zips:
                    zips[source["zip"]] = checked(download(Ask(source["zip"]), MOST), source["sha256"], source["zip"])
                with zipfile.ZipFile(io.BytesIO(zips[source["zip"]])) as z:
                    data = z.read(source["files"] + name)
            else:
                data = download(Ask(source["files"] + urllib.parse.quote(name)), MOST)
            path.write_bytes(checked(data, right, name))
    return paths


def lying(body, holes, way, signs):
    """The box and the holes of a body that is turned about the middle of its box: (all sizes of the hole, its two ends)."""
    low, high = body["bbox"]["min"], body["bbox"]["max"]

    def turned(point):
        return [s * (point[k] - (low[k] + high[k]) / 2) for k, s in zip(way, signs)]

    out = []
    for h in holes:
        wide, cone = h.get("counterbore") or {}, h.get("countersink") or {}
        sizes = [h["diameter"], h["depth"], wide.get("diameter", 0), wide.get("depth", 0), cone.get("diameter", 0), cone.get("angle_deg", 0)]
        end = [c + a * h["depth"] for c, a in zip(h["center"], h["axis"])]
        out.append((sizes, h["through"], turned(h["center"]), turned(end)))
    return [high[k] - low[k] for k in way], out


def is_near(a, b):
    return all(abs(p - q) <= LENGTH for p, q in zip(a, b))


def is_same_hole(a, b):
    """As wide, as deep, at the same place and from the same side. A plain hole that goes through has no side."""
    (sizes, through, mouth, end), (others, also, at, to) = a, b
    if through != also or not is_near(sizes, others):
        return False
    return is_near(mouth, at) and is_near(end, to) or through and not any(sizes[2:]) and is_near(mouth, to) and is_near(end, at)


def has_holes_of(body, holes, model, others):
    """Has each hole its partner in the model, in one of the ways in which the two boxes lie on each other?"""
    box, mine = lying(body, holes, *WAYS[0])
    for way in WAYS:
        long, left = lying(model, others, *way)
        if len(mine) != len(left) or not is_near(box, long):
            continue
        for hole in mine:
            k = next((k for k, o in enumerate(left) if is_same_hole(hole, o)), None)
            if k is None:
                break
            left.pop(k)
        if not left:
            return True
    return False


def is_like(body, sheet):
    """The volume and the box of the model."""
    low, high = body["bbox"]["min"], body["bbox"]["max"]
    box = sorted(b - a for a, b in zip(low, high))
    volume = sheet["volume_mm3"]
    return abs(body["volume_mm3"] - volume) <= SHARE * volume and all(abs(a - b) <= LENGTH for a, b in zip(box, sheet["box_mm"]))


def verdict(sheet, bodies, holes, model, report):
    """(right, asked, wrong or refused, why): `asked` is a wrong part that has sizes to check, whatever they are.
    `model`: its body and its holes."""
    rows = report.get("items", [])
    if not bodies:
        return "refused", rows[0]["title"] if rows else "no reason is given"
    marks = sum(r["code"] == "check" for r in rows)
    alike = len(bodies) == 1 and is_like(bodies[0], sheet)
    if alike and has_holes_of(bodies[0], holes, *model):
        return "right", f"{marks} sizes to check"
    got = ", ".join(f"{b['volume_mm3']:.3f}" for b in bodies)
    why = f"its {len(holes)} holes are not the {len(model[1])} of the model" if alike else f"{got} mm3 and not {sheet['volume_mm3']}"
    return "asked" if marks else "wrong", f"{why}, {marks} sizes to check"


def look(sheet, paths, package, scratch):
    from cad import run
    from test_import import Importer

    measured, holes = run([MEASURE, HOLES], start=paths[sheet["model"]])
    (model,) = measured["bodies"]
    # The list has three decimals.
    if abs(model["volume_mm3"] - sheet["volume_mm3"]) > 1e-3 + 1e-6 * sheet["volume_mm3"] or not is_like(model, sheet):
        sys.exit(f"{sheet['model']}: the model is not measured as in the list: {model['volume_mm3']}")
    host = Importer("solidcraft-cli", package, scratch)
    replies, error = host.run(("file.import", {"path": str(paths[sheet["drawing"]])}), MEASURE, HOLES)
    if error:
        # The importer says no in one sentence; anything else is a fault of the test.
        said = json.loads(error[: error.rindex("}") + 1])["error"] if error.startswith("{") else error
        if "pdf2sc does not support" not in said:
            sys.exit(f"{sheet['drawing']}: {said}")
        return "refused", said
    return verdict(sheet, replies[1]["bodies"], replies[2]["holes"], (model, holes["holes"]), replies[0]["loss_report"])


def table(sheets, found):
    out = [f"{word:8} {s['source']}, {pathlib.PurePosixPath(s['drawing']).name}, {s['what']}: {why}" for s, (word, why) in zip(sheets, found)]
    count = {word: sum(f[0] == word for f in found) for word in ("right", "refused", "asked", "wrong")}
    return "\n".join([*out, f"{count['right']} of {len(sheets)} come out right, {count['refused']} are refused, "
                      f"{count['asked']} are wrong and ask, {count['wrong']} are wrong without a mark"]), count["wrong"]


def main(package, folder):
    sys.path[:0] = [str(ROOT / "plugin/importer/ci")]
    package, folder = pathlib.Path(package).resolve(), pathlib.Path(folder).resolve()
    if folder.is_relative_to(ROOT) and not folder.is_relative_to(ROOT / "target"):
        sys.exit("the folder must lie outside of the repository, or in its target/")
    folder.mkdir(parents=True, exist_ok=True)
    kept = json.loads(LIST.read_text(encoding="utf-8"))
    paths, sheets = fetch(kept, folder), kept["sheets"]
    with tempfile.TemporaryDirectory(prefix="free-sheets-") as scratch, concurrent.futures.ThreadPoolExecutor(4) as pool:
        jobs = [pool.submit(look, s, paths, package, pathlib.Path(scratch) / str(i)) for i, s in enumerate(sheets)]
        said, wrong = table(sheets, [j.result() for j in jobs])
    print(said)
    return 1 if wrong else 0


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    sys.exit(main(*sys.argv[1:]))
