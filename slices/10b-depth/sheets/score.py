"""The score of slices 10 and 10b alone (#317, #318): each made-up sheet goes in with the true answer of all slices before, and what
comes out is judged against the truth of the sheet.

    cargo build --release --example depth                      # in slices/10b-depth
    python3 -I slices/10b-depth/sheets/score.py                # each part in each style, 3 seeds; against known.json
    python3 -I slices/10b-depth/sheets/score.py --damage       # the same with one wrong size, one missing, one view too many
    python3 -I slices/10b-depth/sheets/score.py --one block tidy 0    # all about one sheet; with --key: its key, for tests/keys
    python3 -I slices/10b-depth/sheets/score.py --write        # writes what comes out now into known.json

`--sheets` names the folder of tests/sheets/make.py: the made-up sheets of this checkout, or of a branch that has more parts.
It ends with 1 when a sheet is WRONG WITHOUT A MARK, when a doubt of the input got lost, or when a sheet comes out otherwise than
known.json says. Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "slices/10-features/sheets"))
import damage  # noqa: E402
import judge  # noqa: E402
import key  # noqa: E402
import trace  # noqa: E402

BINARY = ROOT / "slices/10b-depth/target/release/examples/depth"
SKIP = ("assembly",)  # several parts on one sheet: no slice chooses the part yet (#301)
LINES = ("features", "depth", "part")


def sheets(make, seeds):
    """(name, the key, the truth) of each sheet that shows one part."""
    for part in make.PARTS:
        if getattr(make.PARTS[part](), "items", None):
            continue
        for style in make.STYLES:
            if style in SKIP or not getattr(make, "fits", lambda *_: True)(part, style):
                continue
            for seed in range(seeds):
                page, labels, truth = trace.traced(make, part, style, seed)
                yield f"{part}/{style}/{seed}", key.key(page, labels, truth, make.PARTS[part]()), truth


def ask(binary, keys):
    """What the slices find for each key."""
    said = "".join(json.dumps(k) + "\n" for k in keys)
    out = subprocess.run([str(binary)], input=said, capture_output=True, text=True, check=True).stdout
    return [json.loads(line) for line in out.splitlines()]


def table(results):
    """The counts of each line, and part by style for the line `part`."""
    rows = []
    for line in LINES:
        count = collections.Counter(r[line] for r in results.values())
        said = ", ".join(f"{count[s]} {s}" for s in (*judge.STATES, "-") if count[s])
        rows.append(f"{line}: {said}, of {len(results)}")
    return "\n".join(rows)


def by_style(results):
    count = collections.defaultdict(collections.Counter)
    for name, r in results.items():
        count[name.split("/")[1]][r["part"]] += 1
    wide = max(map(len, count))
    return "\n".join(f"  {style:{wide}}  " + ", ".join(f"{n} {s}" for s, n in sorted(c.items())) for style, c in count.items())


def main():
    ask_ = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask_.add_argument("--sheets", default=str(ROOT / "tests/sheets"), help="the folder of make.py")
    ask_.add_argument("--binary", default=str(BINARY))
    ask_.add_argument("--seeds", type=int, default=3)
    ask_.add_argument("--damage", action="store_true")
    ask_.add_argument("--one", nargs=3, metavar=("PART", "STYLE", "SEED"))
    ask_.add_argument("--key", action="store_true", help="with --one: print the key of the sheet only, as the tests keep it")
    ask_.add_argument("--write", action="store_true")
    ask_.add_argument("--known", default=str(HERE / "known.json"))
    said = ask_.parse_args()
    make = trace.maker(said.sheets)
    if said.one:
        part, style, seed = said.one[0], said.one[1], int(said.one[2])
        page, labels, truth = trace.traced(make, part, style, seed)
        given = key.key(page, labels, truth, make.PARTS[part]())
        if said.key:
            print(json.dumps(given, ensure_ascii=False))
            return 0
        (found,) = ask(said.binary, [given])
        print(json.dumps({"truth": truth, "found": found, "judged": judge.judge(found, truth)}, indent=1, ensure_ascii=False))
        return 0
    names, keys, truths = zip(*sheets(make, said.seeds))
    if said.damage:
        # The truth stays as it is: a damage that does not reach the part (say, a size of the body, which slice 9 has said) may
        # leave it right in silence; a part that is wrong then has to have a mark.
        hurt = [(f"{n}/{how}", k, t) for n, good, t in zip(names, keys, truths) for how, k in damage.each(good, n)]
        names, keys, truths = zip(*hurt)
    found = ask(said.binary, keys)
    results = {n: judge.judge(f, t) for n, f, t in zip(names, found, truths)}
    lost = [n for n, f in zip(names, found) if f.get("doubts_lost")]
    print(table(results), by_style(results), sep="\n")
    red = [f"{n}: {line} is WRONG WITHOUT A MARK" for n, r in results.items() for line in LINES if r[line] == judge.STATES[-1]]
    red += [f"{n}: a doubt of the input is in neither answer" for n in lost]
    known_file = pathlib.Path(said.known)
    known = json.loads(known_file.read_text(encoding="utf-8")) if known_file.exists() else {}
    which = "damaged" if said.damage else "whole"
    now = {n: r["part"] for n, r in results.items() if r["part"] != "right"}
    if said.write:
        # One line for each state, so that the file stays short: {"whole": {"asked": [names], ...}, "damaged": {...}}.
        known[which] = {state: sorted(n for n, s in now.items() if s == state) for state in sorted(set(now.values()))}
        rows = [f' "{w}": {{\n' + ",\n".join(f"  {json.dumps(s)}: {json.dumps(names)}" for s, names in known[w].items()) + "\n }" for w in sorted(known)]
        known_file.write_text("{\n" + ",\n".join(rows) + "\n}\n", encoding="utf-8")
    else:
        was = {n: state for state, names in known.get(which, {}).items() for n in names}
        red += [f"{n}: was {was.get(n, 'right')}, is {r['part']}" for n, r in results.items() if r["part"] != was.get(n, "right")]
    print("\n".join(red) or "each sheet comes out as known.json says, none is wrong without a mark, and no doubt got lost")
    return 1 if red else 0


if __name__ == "__main__":
    sys.exit(main())
