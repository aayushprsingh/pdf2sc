"""The hunt for a wrong part without a mark (#301): made-up sheets that an honest draftsman could draw, each with the part that it
means, through the importer. All parts are made up; none is a real part.
python3 -I target/hunt/hunt.py <package folder> <empty folder> <solidcraft-cli> [case ...]
Writes each sheet beside this file, and prints what SolidCraft built against the truth. A case is a name, or @1 to @5 for a batch.
A wrong part without a mark is red, unless known.json has it with its reason; a known one that does better is red too.
Original code; draws with tests/drawings/pen.py.
"""

import json
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(ROOT / "plugin/importer/ci")]
import cases  # noqa: E402
import cases2  # noqa: E402
import cases3  # noqa: E402
import cases4  # noqa: E402
import cases5  # noqa: E402
from test_import import HOLES, LIST, MARK, MEASURE, Importer  # noqa: E402

BATCHES = {"@1": cases.CASES, "@2": cases2.CASES, "@3": cases3.CASES, "@4": cases4.CASES, "@5": cases5.CASES}
STATES = {(True, True): "marked", (True, False): "right", (False, True): "wrong, marked", (False, False): "wrong"}


def near(a, b, off=1e-4):
    return abs(a - b) <= off * max(1.0, abs(b))


def one(host, name, draw):
    """(what it printed, its state: right, marked, question, "wrong, marked" or wrong)"""
    s, truth = draw()
    path = HERE / f"{name}.pdf"
    path.write_bytes(s.pdf())
    (HERE / f"{name}.truth.json").write_text(json.dumps(truth, indent=1) + "\n", encoding="utf-8")
    r, error = host.run(("file.import", {"path": str(path)}), MEASURE, HOLES, LIST)
    if error is not None or len(r) < 4:
        return f"== {name}: ERROR {error} {r}", "error"
    reply, measured, holes, listed = r
    report = reply["loss_report"]
    marks = [p["name"] for p in listed["parameters"] if p["comment"].startswith(MARK)]
    out = [f"== {name}: {truth['about']}", f"   summary: {report['summary']}"]
    out += [f"   [{i['code']}] {i['title']} :: {i['message'][:230]}" for i in report["items"]]
    out.append("   sizes: " + ", ".join(f"{p['name']}={p['expression']}" + ("??" if p["name"] in marks else "") for p in listed["parameters"]))
    if not measured["bodies"]:
        return "\n".join(out + ["   RESULT: question (no part)"]), "question"
    built, found = [], []
    for b in measured["bodies"]:
        low, high = b["bbox"]["min"], b["bbox"]["max"]
        built.append((b.get("volume_mm3") or 0, [round(y - x, 4) for x, y in zip(low, high)]))
        found = [([round(c - x, 3) for c, x in zip(h["center"], low)], [round(a, 2) for a in h["axis"]], round(h["diameter"], 4),
                  h.get("depth"), h.get("through"), (h.get("counterbore") or {}).get("diameter")) for h in holes["holes"]]
    out.append(f"   built: {[(round(v, 3), box) for v, box in built]}")
    out.append(f"   truth: {round(truth['volume_mm3'], 3)}, {truth['box_mm']}")
    out += [f"   hole (from the low corner, axis, d, depth, through, cbore): {h}" for h in found]
    out += [f"   true hole: {h}" for h in truth.get("holes", [])]
    same = len(built) == 1 and near(built[0][0], truth["volume_mm3"]) and all(near(a, b) for a, b in zip(sorted(built[0][1]), sorted(truth["box_mm"])))
    places = truth.get("holes")
    if same and places is not None and all(near(a, b) for a, b in zip(built[0][1], truth["box_mm"])):  # it stands as the truth does
        same = sorted((h[0], h[2]) for h in found) == sorted(([float(n) for n in p], d) for p, d in places)
    # A sheet whose size is in doubt on its face (crossed out) may not give a part without a mark, whatever the part is.
    same = same and not (truth.get("needs_a_mark") and not marks)
    now = STATES[same, bool(marks)]
    return "\n".join(out + [f"   RESULT: {now}" + (f" (errors: {reply['errors']})" if reply.get("errors") else "")]), now


def main(package, scratch, cli, *names):
    scratch = pathlib.Path(scratch).resolve()
    host = Importer(cli, pathlib.Path(package).resolve(), scratch / "host")
    every = {name: draw for batch in BATCHES.values() for name, draw in batch.items()}
    names = [n for name in names for n in BATCHES.get(name, [name])]
    known = json.loads((HERE / "known.json").read_text(encoding="utf-8"))
    count, red = {}, []
    for name in names or every:
        said, now = one(host, name, every[name])
        print(said, flush=True)
        count[now] = count.get(now, 0) + 1
        listed = known.get(name, {}).get("is")
        if listed:
            print(f"   KNOWN as {listed}: {known[name]['why']}")
        if now != listed and (listed or now in ("wrong", "error")):
            red.append(f"{name}: {now}" + (f", and known.json says {listed}" if listed else ", and known.json does not have it"))
    print("\n" + ", ".join(f"{n} {state}" for state, n in sorted(count.items())))
    sys.exit("\n".join(red) if red else 0)


if __name__ == "__main__":
    main(*sys.argv[1:])
