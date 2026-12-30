"""The old way, the new way and both, side by side (#301, docs/decisions/301-join.md).

python3 -I tests/join/score.py sheets --maker tests/sheets [--first 1] [--seeds 2] [--styles tidy,marks]
python3 -I tests/join/score.py pdfs <folder or file> ... [--names] [--private <file>]

`sheets` makes each made-up part in each style and judges what each way gives against the part that the maker drew: right, right
and marked, asked, wrong and marked, WRONG WITHOUT A MARK. It ends with 1 when `both` has one of the last kind.
`pdfs` has no truth: it counts the pages that give any part and the outer size, and at which slice the new way stops, and why;
and whether each part of the old way is the same part in `both`. `--names` names the files that lose one: for public drawings.
With `--private` each page gets a line in that file, which is made readable for its owner only and belongs into no repository.

The judge shares no code with the importer. It gets, from plugin/importer/examples/join.rs, where lines along each edge of the
part's box run inside of it, and asks the bodies of the maker (solid.py) the same. The part may stand another way; a mirror
image is another part. What SolidCraft makes of the design is not looked at here: plugin/importer/ci/test_styles.py does that.
Original code, no packages.
"""

import argparse
import collections
import concurrent.futures
import itertools
import json
import os
import pathlib
import re
import subprocess
import sys

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
TOOL = ROOT / "target/release/examples/join"
WAYS = ("old", "new", "both")
STATES = ("right", "right, marked", "asked", "wrong, marked", "WRONG")
LINES = 32  # as in plugin/importer/src/join/told.rs
WORKERS = 5


def run(paths):
    """What the tool says for each path: a list of pages, each with the three ways."""
    def some(chunk):
        said = subprocess.run([str(TOOL)], input="\n".join(map(str, chunk)) + "\n", capture_output=True, text=True, check=False)
        rows = [json.loads(line) for line in said.stdout.splitlines()]
        out, at = [], 0
        for path in chunk:
            pages = []
            while at < len(rows) and (not pages or rows[at].get("page", 0) > 0):
                pages.append(rows[at])
                at += 1
            out.append(pages or [{"failed": "the tool ended"}])
        return out

    chunks = [paths[i::WORKERS * 4] for i in range(WORKERS * 4)]
    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        found = list(pool.map(some, [c for c in chunks if c]))
    by_path = {path: pages for chunk, got in zip([c for c in chunks if c], found) for path, pages in zip(chunk, got)}
    return [by_path[path] for path in paths]


def turns():
    """The 24 ways to set a part down: which edge of the truth each edge of the part is, and whether it runs the other way."""
    for order in itertools.permutations(range(3)):
        swaps = sum(order[i] > order[j] for i, j in ((0, 1), (0, 2), (1, 2)))
        for flips in itertools.product((False, True), repeat=3):
            if (sum(flips) + swaps) % 2 == 0:
                yield order, flips


def inside(solid, part, p, way):
    """The pieces of a ray that run inside of the true part."""
    adds = solid.union([q for body in part.adds for q in solid.pieces(body, p, way)])
    cuts = solid.union([q for body in part.cuts for q in solid.pieces(body, p, way)])
    out = []
    for a, b in adds:
        for c, d in cuts:
            if d <= a or c >= b:
                continue
            if c > a:
                out.append((a, c))
            a = max(a, d)
        if b > a:
            out.append((a, b))
    return [(a, b) for a, b in out if b - a > 1e-6]


def is_the_part(built, part, solid, near=0.02):
    """Do the lines through the built part run inside of it where they run inside of the true one? In mm."""
    mm = 25.4 if part.unit == "inch" else 1.0
    box = [n / mm for n in built["box"]]
    true = part.box()[1]
    for order, flips in turns():
        if any(abs(box[k] - true[order[k]]) > near / mm + 1e-4 * box[k] for k in range(3)):
            continue
        off, at = 0, 0
        for axis in range(3):
            u, v = [k for k in range(3) if k != axis]
            for i in range(LINES):
                for k in range(LINES):
                    b = [0.0, 0.0, 0.0]
                    b[u], b[v] = (i + 0.37) / LINES * box[u], (k + 0.37) / LINES * box[v]
                    p, way = [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]
                    for e in range(3):
                        p[order[e]] = true[order[e]] - b[e] if flips[e] else b[e]
                    way[order[axis]] = -1.0 if flips[axis] else 1.0
                    right = [n for piece in inside(solid, part, p, way) for n in piece]
                    its = [n / mm for n in built["lines"][at]]
                    at += 1
                    if len(right) != len(its) or any(abs(x - y) > near / mm for x, y in zip(right, its)):
                        off += 1
            if off > 0.005 * 3 * LINES * LINES:
                break
        else:
            return True
    return False


def state(told, truth, part, solid, names_unit):
    """One of STATES for what one way gives. As tests/sheets/judge.py counts: a sheet that must ask may give no part in silence."""
    built = told.get("part")
    if not built:
        return "asked"
    marked, must_ask = built["marked"], truth.get("must_ask")
    if (not names_unit and not built["unit_marked"]) or (must_ask and not marked):
        return "WRONG"
    if "volume_mm3" in truth and is_the_part(built, part, solid):
        return "asked" if must_ask else "right, marked" if marked else "right"
    return "wrong, marked" if marked else "WRONG"


def plain(why):
    """A reason without the numbers that make each one its own."""
    return re.sub(r"\d+(\.\d+)?", "#", why or "")[:90]


def stops(pages, out):
    """Counts where the new way stops, and what the two ways give."""
    count = collections.Counter()
    slices = collections.Counter()
    slowest = 0
    for page in pages:
        if "old" not in page:
            count["not read"] += 1
            slices[("page", plain(page.get("refused") or page.get("failed") or "a fault of the program"))] += 1
            continue
        count["pages"] += 1
        new = page["new"]
        for way in WAYS:
            count[f"{way}: a part"] += "part" in page[way]
            slowest = max(slowest, page[way].get("ms", 0))
        count["old: outer size"] += "part" in page["old"]
        count["new: outer size"] += bool(new.get("outer")) or "part" in new
        count["both: outer size"] += "part" in page["both"] or bool(new.get("outer"))
        if "stop" in new:
            slices[(new["stop"]["slice"], plain(new["stop"]["why"]))] += 1
        agree = page["both"].get("agree", "")
        count[f"both: {agree.split(',')[0].split(':')[0]}"] += 1
    print("\n| | count |\n|---|---|", file=out)
    for name in sorted(count):
        print(f"| {name} | {count[name]} |", file=out)
    print(f"\nThe slowest way through one page: {slowest} ms.", file=out)
    print("\n| The new way stops at | why | pages |\n|---|---|---|", file=out)
    by_slice = collections.Counter()
    for (name, why), n in slices.items():
        by_slice[name] += n
    for (name, why), n in sorted(slices.items(), key=lambda row: (-by_slice[row[0][0]], row[0][0], -row[1])):
        print(f"| {name} ({by_slice[name]}) | {why} | {n} |", file=out)
    return count


def sheets(said):
    sys.path.insert(0, str(pathlib.Path(said.maker).resolve()))
    import make
    import solid
    import styles

    out = pathlib.Path(said.out).resolve()
    jobs = []
    wanted = said.styles.split(",") if said.styles else list(make.STYLES)
    for seed in range(said.first, said.first + said.seeds):
        for style in wanted:
            for part in make.PARTS:
                if not make.fits(part, style):
                    continue
                try:
                    path = make.write(out / "sheets", part, style, seed)
                except ValueError:
                    continue
                if path.suffix == ".pdf":
                    jobs.append((part, style, seed, path))
    found = run([job[3] for job in jobs])
    table = {way: collections.Counter() for way in WAYS}
    rows, pages = {}, []
    for (part, style, seed, path), got in zip(jobs, found):
        page = got[0]
        pages.append(page)
        truth = json.loads(path.with_suffix(".truth.json").read_text(encoding="utf-8"))
        look = make.looks(style, styles.Luck(make.sheet_name(part, style, seed)))
        if "old" not in page:
            states = {way: "asked" for way in WAYS}
        else:
            states = {way: state(page[way], truth, make.PARTS[part](), solid, look["names_unit"]) for way in WAYS}
        for way in WAYS:
            table[way][states[way]] += 1
        rows[f"{part}/{style}/{seed}"] = {**states, "stop": page.get("new", {}).get("stop"), "agree": page.get("both", {}).get("agree")}
        for name in (".pdf", ".truth.json", ".labels.json"):
            path.with_suffix(name).unlink(missing_ok=True)
    print(f"{len(jobs)} made-up sheets\n\n| | " + " | ".join(STATES) + " |\n|---|" + "---|" * len(STATES))
    for way in WAYS:
        print(f"| {way} | " + " | ".join(str(table[way][s]) for s in STATES) + " |")
    lost = [name for name, row in rows.items() if STATES.index(row["both"]) > STATES.index(row["old"]) and row["old"] in STATES[:2]]
    print(f"\nRight by the old way and worse by both: {len(lost)}" + "".join(f"\n- {name}: {rows[name]['both']}" for name in lost[:40]))
    silent = [name for name, row in rows.items() if row["both"] == "WRONG"]
    print(f"\nWRONG WITHOUT A MARK by both: {len(silent)}" + "".join(f"\n- {name} (old: {rows[name]['old']}, new: {rows[name]['new']}, {rows[name]['agree']})" for name in silent[:60]))
    stops(pages, sys.stdout)
    (out / "sheets.json").write_text(json.dumps(rows, indent=1) + "\n", encoding="utf-8")
    return 1 if silent else 0


def kept(paths, found, names):
    """Nothing that the old way builds may be lost in both: the same solid, and a mark more is said."""
    same = marked = 0
    lost = []
    for path, got in zip(paths, found):
        for n, page in enumerate(got):
            old = page.get("old", dict()).get("part")
            if not old:
                continue
            both = page["both"].get("part")
            if not both or both["box"] != old["box"] or abs(both["volume"] - old["volume"]) > 1e-6 * max(1.0, old["volume"]):
                lost.append(f"{path.name} page {n + 1}")
            elif both["marked"] and not old["marked"]:
                marked += 1
            else:
                same += 1
    print(f"\nParts of the old way: {same + marked + len(lost)}. In both: the same part {same}, the same part with a mark more {marked}, lost {len(lost)}.")
    if names:
        print("".join(f"- lost: {name}\n" for name in lost), end="")
    bare = [sum(1 for got in found for page in got if page.get(way, dict()).get("part", dict(marked=True))["marked"] is False) for way in WAYS]
    print("Parts without any mark: " + ", ".join(f"{way} {n}" for way, n in zip(WAYS, bare)) + ".")


def pdfs(said):
    paths = []
    for one in said.paths:
        one = pathlib.Path(one).expanduser()
        if one.is_dir():
            for folder, folders, files in os.walk(one):
                folders[:] = sorted(f for f in folders if f != "engines")  # never opened
                paths += [pathlib.Path(folder) / f for f in sorted(files) if f.lower().endswith(".pdf")]
        else:
            paths.append(one)
    found = run(paths)
    pages = [page for got in found for page in got]
    print(f"{len(paths)} files, {len(pages)} pages")
    stops(pages, sys.stdout)
    kept(paths, found, said.names)
    if said.private:
        private = pathlib.Path(said.private).expanduser()
        with open(os.open(private, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w", encoding="utf-8") as out:
            out.write("# Private: each real page through the old way, the new way and both. Never into a repository.\n\n")
            stops(pages, out)
            out.write("\n| file | page | old | new | both |\n|---|---|---|---|---|\n")
            for path, got in zip(paths, found):
                for n, page in enumerate(got):
                    if "old" not in page:
                        out.write(f"| {path} | {n + 1} | not read: {page.get('refused') or page.get('failed') or 'fault'} | | |\n")
                        continue
                    old = "part" if "part" in page["old"] else page["old"]["no_part"]["rule"]
                    new = page["new"]
                    new_ = "part" if "part" in new else f"{new['stop']['slice']}: {new['stop']['why']}"
                    new_ += f", outer {new['outer']}" if new.get("outer") else ""
                    both = ("part, " if "part" in page["both"] else "no part, ") + page["both"].get("agree", "")
                    out.write(f"| {path} | {n + 1} | {old} | {new_} | {both} |\n")
        os.chmod(private, 0o600)
    return 0


def main():
    ask = argparse.ArgumentParser(description="The old way, the new way and both, side by side.")
    kinds = ask.add_subparsers(dest="kind", required=True)
    made = kinds.add_parser("sheets")
    made.add_argument("--maker", required=True, help="the folder tests/sheets of a checkout that has all parts and styles")
    made.add_argument("--seeds", type=int, default=1)
    made.add_argument("--first", type=int, default=0)
    made.add_argument("--styles", default="")
    made.add_argument("--out", default=str(ROOT / "target/join"))
    real = kinds.add_parser("pdfs")
    real.add_argument("paths", nargs="+")
    real.add_argument("--private", default="")
    real.add_argument("--names", action="store_true", help="name the files that lose a part: for public drawings only")
    said = ask.parse_args()
    if not TOOL.exists():
        sys.exit("build the tool first: cargo build --release -p pdf2sc-importer --example join")
    sys.exit(sheets(said) if said.kind == "sheets" else pdfs(said))


if __name__ == "__main__":
    main()
