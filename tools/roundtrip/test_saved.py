"""The SolidCraft files that the web page saves (#189): python3 test_saved.py <built page> <empty folder> [chrome] [solidcraft-cli]

web/tests/make.mjs goes the way of a person in headless Chrome, at 1440 and at 390, and saves. SolidCraft opens each file: one
body, no error, the volume and the box of school arithmetic, the holes at their places. The drawing is there, hidden, and stays
when a size is changed, and the part follows. SolidCraft saves it again, in the format that it writes itself: when that is a
newer one than ours, this test says so, and with a release that cannot open ours it fails. Original code."""

import concurrent.futures
import json
import math
import os
import pathlib
import subprocess
import sys
import zipfile

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "plugin/importer/ci"), str(ROOT / "tests/drawings"), str(ROOT / "tools/roundtrip")]
import shop  # noqa: E402
from bevel import HIGH, THICK, VOLUME, WIDE  # noqa: E402
from only_end import ring  # noqa: E402
from sheets import SHEETS, example  # noqa: E402
from test_sheet import has_its_holes  # noqa: E402

INCH = 25.4
FORMAT = 104  # plugin/save/src/design.rs
NAME = "Original drawing (does not change)"
MARKS = ("?? check this: ", "not checked yet ")


def rod(d, long):
    return math.pi / 4 * d**2 * long


# tests/drawings/make.py draws them; how thick the plate is, and what else the bracket lacks, the person says in make.mjs.
PLATE = (10 * (130 * 80) - rod(32, 10) - 4 * rod(9, 10), (130, 80, 10))
BRACKET = ((2 * (6 * 1 + 1.25 * 3.5) - 2 * rod(0.375, 2) - rod(0.75, 1.25)) * INCH**3, tuple(n * INCH for n in (6, 4.5, 2)))
SHOP = (shop.volume(0.089) * INCH**3, tuple(n * INCH for n in (shop.WIDE, shop.TOP + shop.ROUND, shop.DEEP)))
WAYS = {f"{name} at {wide}": known for name, known in (("a plate", PLATE), ("a bracket", BRACKET), ("a shop sheet", SHOP)) for wide in (1440, 390)}
WAYS |= {f"the made {'angle bar' if name == 'bar' else name}": draw()[1:] for name, draw in SHEETS.items()}
WAYS |= {"the made bevel": (VOLUME, (WIDE, THICK, HIGH))}
WAYS |= {f"the made {name}": (ring()[1], (8, 60, 60)) for name in ("ring", "ring-noted")}
# Pictures of the screen (#163): their parts, by the arithmetic of tests/shots/make.py.
SHOTS = json.loads((ROOT / "tests/shots/truth.json").read_text(encoding="utf-8"))
WAYS |= {f"the picture {name}-{dpi}": (part["volume"], part["box"]) for name, part in SHOTS.items() for dpi in (100, 150, 200)}


class Cli:
    def __init__(self, cli, scratch):
        self.cli, self.scratch, self.n = cli, scratch, 0
        scratch.mkdir()

    def on(self, design, *steps, output=None):
        """The results of the steps on this file."""
        self.n += 1
        settings = self.scratch / f"settings-{self.n}"
        settings.mkdir()
        script = self.scratch / f"script-{self.n}.json"
        script.write_text(json.dumps({"commands": [{"command": c, "params": p} for c, p in steps]}), encoding="utf-8")
        more = ["--save", str(output)] if output else []
        done = subprocess.run([self.cli, "run", str(script), "--in", str(design), "--results", *more], capture_output=True, text=True,
                              check=False, env=dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=str(settings)))
        assert done.returncode == 0, (design.name, done.stdout[-2000:], done.stderr[-2000:])
        return [r["result"] if isinstance(r, dict) and "result" in r else r for r in json.loads(done.stdout)]


def near(a, b):
    return abs(a - b) <= 1e-6 * abs(b)


def body_of(measured, name):
    assert len(measured["bodies"]) == 1, (name, measured)
    return measured["bodies"][0]


def document(path):
    """The design in the file, and the names of the pictures in it."""
    with zipfile.ZipFile(path) as z:
        assert z.testzip() is None, path
        return json.loads(z.read("document.json")), {n: z.getinfo(n).file_size for n in z.namelist() if n.startswith("blobs/")}


def has_its_drawing(path, name):
    design, pictures = document(path)
    (canvas,) = design["canvases"]
    assert canvas["name"] == NAME and canvas["visible"] is False, (name, canvas)
    assert len(pictures) == 1 and min(pictures.values()) > 10_000, (name, pictures)
    return int(design["format"].split("/")[1])


def edges(cli, path, body, *change):
    replies = cli.on(path, *change, ("model.edges", {"body": body}))
    assert not any(r.get("errors") for r in replies), (path.name, change, replies)
    return sorted([*e["mid"], e["length"]] for e in replies[-1]["edges"])


def differ(some, others):
    return len(some) != len(others) or any(abs(a - b) > 1e-4 for x, y in zip(some, others) for a, b in zip(x, y))


def is_right(cli, name, path, volume, box):
    measured, holes, listed = cli.on(path, ("inspect.measure", {}), ("inspect.holes", {}), ("parameters.list", {"filter": "user"}))
    body = body_of(measured, name)
    its = sorted(b - a for a, b in zip(body["bbox"]["min"], body["bbox"]["max"]))
    assert near(body["volume_mm3"], volume), (name, body["volume_mm3"], volume)
    assert all(near(a, b) for a, b in zip(its, sorted(box))), (name, its, box)
    # The part stands as the front view shows it: up is Z (#153).
    low = body["bbox"]["min"]
    places = sorted([*(round(h["center"][k] - low[k], 6) for k in (0, 2)), round(h["diameter"], 6)] for h in holes["holes"])
    if name.startswith("a shop sheet"):
        has_its_holes(holes, body, 0.089)
    if name == "the made plate":
        assert places == sorted([x, y, example.HOLE] for x, y in example.HOLES), places
    if name.startswith("a plate"):
        assert places == sorted([*([x, y, 9] for x in (15, 115) for y in (15, 65)), [65, 40, 32]]), places
    assert has_its_drawing(path, name) == FORMAT
    first, *sizes = listed["parameters"]
    assert first["name"] == "drawing_unit" and first["text"] in ("mm", "inches"), (name, first)
    # Nobody has looked at a size that was read, so each says so.
    unmarked = [p["name"] for p in sizes if not p["comment"].startswith(MARKS)]
    # A size to check says that first, also when nobody has looked at it (#206).
    assert not any(p["comment"].startswith("not checked yet ??") for p in sizes), (name, sizes)
    before = edges(cli, path, body["name"])
    for p in sizes:
        change = ("parameters.change", {"name": p["name"], "expression": f"({p['expression']}) * 1.004"})
        after = edges(cli, path, body["name"], change)
        assert differ(after, before), f"{name}: {p['name']} changes nothing"
    # Saved again by SolidCraft with one size changed: the drawing and its name are still there, and the part has followed.
    first = sizes[0]
    again = path.with_name("again.sc")
    cli.on(path, ("parameters.change", {"name": first["name"], "expression": f"({first['expression']}) * 1.004"}), output=again)
    writes = has_its_drawing(again, name)
    assert writes >= FORMAT, writes
    if writes > FORMAT:
        print(f"::notice::SolidCraft now writes the format {writes}, and the page still {FORMAT}", flush=True)
    (measured,) = cli.on(again, ("inspect.measure", {}))
    assert differ(edges(cli, again, body_of(measured, name)["name"]), before), (name, first)
    print(f"{name}: {body['volume_mm3']:.3f} mm3 as by school arithmetic, {len(sizes)} sizes that change it, {len(unmarked)} said by the person", flush=True)


def main(page, scratch, chrome="google-chrome", cli="solidcraft-cli"):
    scratch = pathlib.Path(scratch).resolve()

    def go(name):
        subprocess.run(["node", str(ROOT / "web/tests/make.mjs"), page, str(scratch / "page"), chrome, name], check=True)

    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        list(pool.map(go, WAYS))
    host = Cli(cli, scratch / "host")
    for name, (volume, box) in WAYS.items():
        folder = scratch / "page" / name.replace(" ", "-")
        way = json.loads((folder / "way.json").read_text(encoding="utf-8"))
        is_right(host, name, folder / way["name"], volume, box)


if __name__ == "__main__":
    main(*sys.argv[1:])
