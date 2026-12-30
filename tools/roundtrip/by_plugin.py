"""Builds the parts of a round trip with the plugin instead of our builder, and compares them by number (#7):
python3 tools/roundtrip/by_plugin.py <package folder> <run folder> <folder of page files> --out <journal> [--workers 4]

<run folder> is what roundtrip.py wrote (drawn.jsonl), the page files are those of pagefile.mjs, one for each sheet.
Each part: the plugin opens the file and builds, the part is exported and laid on the STEP file, as bodies.py does it.
Then one parameter is changed: the part has to follow without an error. "late" is a comparison that did not finish within
three minutes, also when it was repeated alone. Original code."""

import argparse
import concurrent.futures
import json
import pathlib
import queue
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2] / "plugin/ci"))
from bodies import against, plain  # noqa: E402
from cad import CadError, Late  # noqa: E402
from clicks import LIST, Host  # noqa: E402

MEASURE = ("inspect.measure", {})


def build(host, text, out):
    """(what the plugin said, the replies after it): the part is in the file `out`, and one size was changed."""
    r, error = host.run(("open", {"text": text}), ("build", {}), MEASURE, LIST)
    if error is None and len(r[2]["bodies"]) != 1:
        return r[1]["status"] if len(r) > 1 else "", None
    if error is not None:
        return error, None
    body, sizes = r[2]["bodies"][0], r[3]["parameters"]
    lengths = [p for p in sizes if p["unit"] in ("mm", "in")]
    most = max(lengths, key=lambda p: p["value"])
    more = {"name": most["name"], "expression": f"({most['expression']}) * 1.01"}
    r, error = host.run(("open", {"text": text}), ("build", {}), ("file.export_step", {"path": str(out), "bodies": [body["name"]]}),
                        ("parameters.change", more), MEASURE)
    if error is not None:
        return error, None
    after = r[4]["bodies"]
    return r[1]["status"], {"body": body, "follows": len(after) == 1 and not r[3].get("errors")
                            and abs(after[0]["volume_mm3"] - body["volume_mm3"]) > 1e-6 * body["volume_mm3"], "changed": most["name"]}


def standing(frame):
    """The frame of the sheet has y up on the paper and z towards the eye. The part of the plugin stands: up is Z, and the eye
    looks along Y (#153). That is a quarter turn about X, so a mirrored part still never fits."""
    right, up, near = frame
    return [right, [-n for n in near], up]


def one(host, drawn, text, scratch):
    number = drawn["number"]
    out = scratch / f"{number}.step"
    said, done = build(host, text, out)
    if done is None:
        return {"number": number, "state": "not built", "said": plain(said)}
    try:
        found = against(drawn["step"], standing(drawn["frame"]), str(out), drawn["sheet"]["slip"])
    except Late:
        return {"number": number, "state": "late"}
    except CadError as why:
        return {"number": number, "state": "not compared", "said": plain(str(why))}
    state = {True: "same", False: "another part", None: "not compared"}[found.pop("same")]
    box = [round(b - a, 6) for a, b in zip(done["body"]["bbox"]["min"], done["body"]["bbox"]["max"])]
    return {"number": number, "state": state, "follows": done["follows"], "changed": done["changed"], "box": box,
            "volume_mm3": round(done["body"]["volume_mm3"], 4), **{f"{k} fits" if k != "apart" else k: v for k, v in found.items()}}


def main():
    ask = argparse.ArgumentParser(description=__doc__)
    for name in ("package", "run", "files"):
        ask.add_argument(name, type=pathlib.Path)
    ask.add_argument("--out", type=pathlib.Path, required=True)
    ask.add_argument("--workers", type=int, default=4)
    ask.add_argument("--least", type=int, default=0, help="end with an error when fewer parts are the same")
    args = ask.parse_args()
    lines = map(json.loads, (args.run / "drawn.jsonl").read_text(encoding="utf-8").splitlines())
    jobs = [d for d in lines if d.get("state") == "drawn"]
    with tempfile.TemporaryDirectory(prefix="by-plugin-") as folder:
        folder = pathlib.Path(folder)
        hosts = queue.Queue()
        for n in range(args.workers):
            (folder / str(n)).mkdir()
            hosts.put(Host("solidcraft-cli", args.package, folder / str(n)))

        def work(drawn):
            file = args.files / f"{drawn['number']}.pdf2sc.json"
            if not file.exists():
                return {"number": drawn["number"], "state": "no page file"}
            host = hosts.get()
            try:
                return one(host, drawn, file.read_text(encoding="utf-8"), folder)
            finally:
                hosts.put(host)

        with concurrent.futures.ThreadPoolExecutor(args.workers) as pool:
            rows = list(pool.map(work, jobs))
        # Four comparisons at once can be too much for a small computer: what was not finished gets it for itself.
        rows = [work(d) if r["state"] == "late" else r for d, r in zip(jobs, rows)]
    args.out.write_text("".join(json.dumps(r) + "\n" for r in rows), encoding="utf-8")
    count = {}
    for r in rows:
        count[r["state"]] = count.get(r["state"], 0) + 1
        if r["state"] != "same" or not r["follows"]:
            print(json.dumps(r))
    follow = sum(bool(r.get("follows")) for r in rows)
    print(f"{len(rows)} parts: " + ", ".join(f"{n} {s}" for s, n in sorted(count.items())) + f"; {follow} follow a changed size")
    if count.get("another part") or count.get("same", 0) < args.least:
        sys.exit("not good enough")


if __name__ == "__main__":
    main()
