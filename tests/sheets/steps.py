"""At which step does a drawing go wrong (#266)? Makes sheets, scores each step of the importer by itself against their labels, finds the
first step that fails, and what each step is worth: the parts that come right when the steps after it get its true answer.

cargo build --release --package pdf2sc-importer --example steps                 the importer, step by step
python3 -I tests/sheets/steps.py run <solidcraft-cli> [--seeds 3] [--out ...]   all parts in all styles
python3 -I tests/sheets/steps.py pairs <solidcraft-cli>                         pairs of the styles that failed most in `run`
python3 -I tests/sheets/steps.py knobs <solidcraft-cli> [--only closer,far]     one thing gets harder at a time
python3 -I tests/sheets/steps.py one <solidcraft-cli> <part> <style> <seed>     all that one sheet scores

It writes target/steps/<what>.json and prints the counts. Original code, no packages.
"""

import argparse
import collections
import itertools
import json
import pathlib
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from judge import state  # noqa: E402
from make import PARTS, STYLES, fits  # noqa: E402
from steps_knobs import KNOBS  # noqa: E402
from steps_run import GIVEN, SolidCraft, as_expected, asked, marks, sheets  # noqa: E402
from steps_score import PASSED, STEPS, rates, score  # noqa: E402

ROOT = HERE.parents[1]
MUST_ASK = ("missing", "contradicting", "table", "assembly")  # no right part can come of these
WORKERS = 5


def load(path):
    return json.loads(pathlib.Path(path).read_text(encoding="utf-8"))


def scored(made, tool, host, given):
    """The scores of these sheets, when the importer is told so much of the truth."""
    jobs = []
    for m in made:
        design = pathlib.Path(m["sheet"]).with_suffix(f".{given}.sc")
        design.unlink(missing_ok=True)
        jobs.append({"sheet": m["sheet"], "labels": m["labels"], "given": given, "design": str(design)})
    got = asked(tool, jobs, WORKERS)
    assert not any("failed" in g for g in got), next(g for g in got if "failed" in g)
    built = [i for i, g in enumerate(got) if "part" in g]
    measured = dict(zip(built, host.measure([jobs[i]["design"] for i in built])))
    out = []
    for i, (m, g) in enumerate(zip(made, got)):
        labels, truth = load(m["labels"]), load(pathlib.Path(m["sheet"]).with_suffix(".truth.json"))
        now, why = "question", g.get("refused") or g.get("no_part", {}).get("rule", "")
        nothing = {"bodies": []}, {"holes": []}
        if i in measured:
            reply = measured[i]
            if isinstance(reply, str) or not as_expected(reply[1], g["part"]):
                why = "SolidCraft makes something else from its sizes"
            else:
                now = state(reply[1], reply[2], truth, marks(load(jobs[i]["design"])), reply[0].get("errors"), labels["names_unit"])
        if i not in measured or now == "question":
            now = state(*nothing, truth, ())
        out.append({**{k: m[k] for k in ("name", "part", "style", "seed")}, "given": given, "why": why, **score(labels, truth, g, now)})
    return out


def everything(made, tool, host):
    """Each sheet four times: with nothing of the truth, with its texts, with its views too, and with its ties too."""
    return {GIVEN[given]: scored(made, tool, host, given) for given in range(len(GIVEN))}


def worst(plain, n=6):
    """The styles whose parts come out least often. Those that give no part on purpose, and pictures, which the importer does not open, are not asked."""
    left = [s for s in STYLES if s not in (*MUST_ASK, "screenshot", "scan")]
    right = lambda style: [s["state"] in PASSED for s in plain if s["style"] == style]
    return sorted(left, key=lambda s: sum(right(s)) / len(right(s)))[:n]


def table(rows):
    wide = [max(len(str(r[i])) for r in rows) for i in range(len(rows[0]))]
    return "\n".join("  ".join(str(c).ljust(w) for c, w in zip(r, wide)).rstrip() for r in rows)


def percent(pair):
    return f"{100 * pair[0] / pair[1]:.0f} %" if pair[1] else "-"


def printed(results):
    """The counts of a run: each step, the first one that fails, and what each step is worth."""
    fair = lambda some: [s for s in some if s["style"] not in MUST_ASK]
    plain = fair(results["nothing"])
    print(table([("step", "right", "of", ""), *((name, *pair, percent(pair) if "none" not in name and "invented" not in name else "") for name, pair in rates(plain).items())]))
    first = collections.Counter(s["first"] for s in plain if s["first"])
    print("\nfirst step that fails:", ", ".join(f"{s} {first[s]}" for s in STEPS if first[s]), f"of {len(plain)} sheets that should give a part")
    print("parts right when the importer is told:", ", ".join(f"{given} {sum(s['state'] in PASSED for s in fair(some))}" for given, some in results.items()))
    asks = collections.Counter(s["state"] for s in results["nothing"] if s["style"] in MUST_ASK)
    print("sheets that have to ask:", dict(asks), "\n")


def main():
    ask = argparse.ArgumentParser(description="At which step does a drawing go wrong?")
    ask.add_argument("what", choices=("run", "pairs", "knobs", "one"))
    ask.add_argument("cli", help="solidcraft-cli")
    ask.add_argument("sheet", nargs="*", help="for `one`: part, style and seed")
    ask.add_argument("--seeds", type=int, default=3)
    ask.add_argument("--only", help="for `knobs`: some of them, with commas")
    ask.add_argument("--out", default=str(ROOT / "target/steps"))
    ask.add_argument("--tool", default=str(ROOT / "target/release/examples/steps"))
    said = ask.parse_args()
    out, start = pathlib.Path(said.out).resolve(), time.monotonic()
    host = SolidCraft(said.cli, out / f"host-{said.what}", WORKERS)
    seeds = range(said.seeds)
    if said.what == "one":
        part, style, seed = said.sheet
        made = sheets(out / "one", [(f"{part}-{style}-{seed}", part, style, int(seed), None, None)], 1)
        for given, (one,) in everything(made, said.tool, host).items():
            print(f"told {given}: {json.dumps(one, ensure_ascii=False, indent=1)}")
        return
    if said.what == "knobs":
        results = {}
        for knob in said.only.split(",") if said.only else KNOBS:
            for level, (look, alter) in KNOBS[knob][1].items():
                jobs = [(f"{knob}-{level}-{part}-{seed}", part, "tidy", seed, look, alter) for part in PARTS if fits(part, "tidy") for seed in seeds]
                made = sheets(out / "knobs", jobs, WORKERS)
                results.setdefault(knob, {})[level] = scored(made, said.tool, host, 0)
                steps = {s: sum(r["passed"][s] for r in results[knob][level]) for s in STEPS[1:]}
                print(f"{knob} {level}: of {len(made)} sheets pass", steps, flush=True)
    else:
        names = STYLES
        if said.what == "pairs":
            names = ["+".join(two) for two in itertools.combinations(worst(load(out / "run.json")["nothing"]), 2)]
        jobs = [(f"{part}-{style}-{seed}", part, style, seed, None, None) for style in names for part in PARTS for seed in seeds]
        results = everything(sheets(out / said.what, jobs, WORKERS), said.tool, host)
        printed(results)
    (out / f"{said.what}.json").write_text(json.dumps(results), encoding="utf-8")
    print(f"{said.what}: {time.monotonic() - start:.0f} s")


if __name__ == "__main__":
    main()
