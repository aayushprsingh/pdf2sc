"""The three ways inside SolidCraft's own limits (#301): the packaged importer opens drawings through solidcraft-cli with
the option `way`, and this says for each whether a part came, what the report says first, and how long it took. No window.

python3 -I tests/join/in_solidcraft.py <package folder> <empty folder> <solidcraft-cli> <a PDF> ...

A drawing of the repository or a made-up sheet; the names of the files are printed only with --names.
Provenance: original code; the calls are those of plugin/importer/ci/test_import.py."""

import json
import pathlib
import sys
import time

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "plugin/importer/ci"), str(ROOT / "plugin/ci")]
from test_import import MEASURE, Importer  # noqa: E402

WAYS = ("old", "new", "both")


def one(host, path, way):
    """(what came, the first words of the report or of the refusal, seconds)"""
    start = time.monotonic()
    try:
        reply, (measured,) = host.open(path, MEASURE, way=way)
    except AssertionError as why:
        return "no part", str(why)[:160], time.monotonic() - start
    took = time.monotonic() - start
    bodies = measured.get("bodies", [])
    report = reply["loss_report"]
    marked = any(i["code"] in ("guess", "check") for i in report["items"])
    what = "no part" if not bodies else "a part, marked" if marked else "a part"
    return what, report["summary"][:160], took


def with_way(package, scratch):
    """A copy of the package whose form has the setting `way`. SolidCraft hands a plugin only what its plugin.json names, and
    the package that people get does not name it: they get the old way."""
    copy = scratch / "with-way" / package.name
    copy.mkdir(parents=True)
    (copy / "pdf2sc-open.wasm").write_bytes((package / "pdf2sc-open.wasm").read_bytes())
    form = json.loads((package / "plugin.json").read_text(encoding="utf-8"))

    def add(node):
        if isinstance(node, dict):
            if "input_schema" in node:
                node["input_schema"]["properties"]["way"] = dict(type="string", title="Way", enum=list(WAYS), default="old")
            for value in node.values():
                add(value)
        elif isinstance(node, list):
            for value in node:
                add(value)

    add(form)
    (copy / "plugin.json").write_text(json.dumps(form), encoding="utf-8")
    return copy


def main(package, scratch, cli, *paths):
    names = "--names" in paths
    paths = [pathlib.Path(p).resolve() for p in paths if p != "--names"]
    host = Importer(cli, with_way(pathlib.Path(package), pathlib.Path(scratch)), pathlib.Path(scratch))
    slowest = 0.0
    counts = {way: {} for way in WAYS}
    for n, path in enumerate(paths):
        for way in WAYS:
            what, says, took = one(host, path, way)
            slowest = max(slowest, took)
            counts[way][what] = counts[way].get(what, 0) + 1
            if names:
                print(f"{path.name} | {way} | {what} | {took:.1f} s | {says}")
    print(f"{len(paths)} drawings through solidcraft-cli")
    for way in WAYS:
        print(f"{way}: " + ", ".join(f"{what} {n}" for what, n in sorted(counts[way].items())))
    print(f"The slowest import: {slowest:.1f} s")


if __name__ == "__main__":
    if len(sys.argv) < 5:
        sys.exit(__doc__)
    main(*sys.argv[1:])
