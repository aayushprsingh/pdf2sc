"""Makes sheets, asks the importer what it has after each step, and lets SolidCraft measure the parts (#266), for steps.py. What the importer
has comes from plugin/importer/examples/steps.rs; the outline of each view is taken down while make.py draws it. Original code, no packages.
"""

import concurrent.futures
import contextlib
import json
import os
import pathlib
import subprocess

import make
import paper
import styles

GIVEN = ("nothing", "text", "views", "ties")  # what the importer is told, each with those before it
MARK = "?? check this: "
MEASURE, HOLES = ("inspect.measure", {}), ("inspect.holes", {})


class Traced(paper.Paper):
    """A sheet that keeps the outlines of its views: the thick lines without dashes."""

    def __init__(self, *args):
        super().__init__(*args)
        self.outline = {"lines": [], "rings": []}

    def line(self, x1, y1, x2, y2, width=0.35, dash=""):
        if width == self.look["thick"] and not dash:
            self.outline["lines"].append([*self.shown(x1, y1), *self.shown(x2, y2)])
        super().line(x1, y1, x2, y2, width, dash)

    def ring(self, x, y, r, width, dash="", start=0, end=360):
        if width == self.look["thick"] and not dash:
            self.outline["rings"].append([*self.shown(x, y), r, start, end])
        super().ring(x, y, r, width, dash, start, end)


@contextlib.contextmanager
def changed(style, look, part):
    """make.py with another look or another part, for one sheet. `look`: what to set in it; `part`: a function from a part to a part."""
    before = make.Paper, make.looks, dict(make.PARTS)
    names = style.split("+")
    if len(names) > 1:
        make.STYLES[style] = both(*names)
    make.Paper = Traced
    make.looks = lambda name, luck: {**before[1](name, luck), **(look or {})}
    if part:
        make.PARTS.update({n: lambda made=made: part(made()) for n, made in before[2].items()})
    try:
        yield
    finally:
        make.Paper, make.looks = before[:2]
        make.PARTS.clear()
        make.PARTS.update(before[2])
        if len(names) > 1:
            del make.STYLES[style]


def both(one, other):
    """Two styles on one sheet: what both have beside the views, and else the second one goes first."""
    a, b = styles.STYLES[one], styles.STYLES[other]
    return {**a, **b, "asides": (*a.get("asides", ()), *b.get("asides", ())), "about": f"{a['about']}; and {b['about']}"}


def sheet(job):
    """One sheet with its labels and what steps.rs needs to know besides. None: the part does not fit the style, or no paper has room."""
    out, name, part, style, seed, look, alter = job
    with changed(style, look, alter):
        try:
            if not make.fits(part, style):
                return None
            s, truth = make.sheet(part, style, seed)
        except ValueError as why:
            if "no paper has room" not in str(why):
                raise
            return None
        if s.look["picture"]:
            words = f"{part}/{style}/{seed}/picture"
            data, end, s.labels["picture"] = make.picture(s, words, styles.Luck(words))
        else:
            data, end = s.pdf(), ".pdf"
    path = pathlib.Path(out) / f"{name}{end}"
    path.write_bytes(data)
    looks = s.look
    unreadable = looks["letters"] in ("lines", "filled") or looks["letters"] == "font" and not looks["named"]
    labels = {**s.labels, "outline": s.outline, "unreadable": unreadable, "names_unit": looks["names_unit"]}
    labels_at = path.with_suffix(".steps.json")
    labels_at.write_text(json.dumps(labels), encoding="utf-8")
    path.with_suffix(".truth.json").write_text(json.dumps(truth), encoding="utf-8")
    return {"name": name, "part": part, "style": style, "seed": seed, "sheet": str(path), "labels": str(labels_at)}


def sheets(out, jobs, workers):
    """`jobs`: (name, part, style, seed, look, alter) of each."""
    pathlib.Path(out).mkdir(parents=True, exist_ok=True)
    with concurrent.futures.ProcessPoolExecutor(workers) as pool:
        return [m for m in pool.map(sheet, [(str(out), *job) for job in jobs], chunksize=8) if m]


def asked(tool, jobs, workers):
    """The answers of steps.rs to these jobs, in their order. Each program gets every n-th job, so that all end at about one time."""
    def some(first):
        mine = jobs[first::workers]
        done = subprocess.run([tool], input="".join(json.dumps(j) + "\n" for j in mine), capture_output=True, text=True, check=False)
        lines = done.stdout.splitlines()
        assert done.returncode == 0 and len(lines) == len(mine), (len(lines), len(mine), done.stderr[-2000:])
        return [json.loads(line) for line in lines]

    out = [None] * len(jobs)
    with concurrent.futures.ThreadPoolExecutor(workers) as pool:
        for first, answers in enumerate(pool.map(some, range(workers))):
            out[first::workers] = answers
    return out


class SolidCraft:
    """Opens designs without a window and says what they measure: many designs in one program, because most of its time is the start."""

    AT_ONCE = 40

    def __init__(self, cli, scratch, workers):
        self.cli, self.scratch, self.workers = str(cli), pathlib.Path(scratch), workers
        (self.scratch / "plugins").mkdir(parents=True, exist_ok=True)

    def run(self, n, paths):
        """(the replies of the designs before the first error, the error)"""
        steps = [("doc.open", {"path": str(p)}) for p in paths]
        script = self.scratch / f"script-{n}.json"
        script.write_text(json.dumps({"commands": [{"command": c, "params": p} for step in steps for c, p in (step, MEASURE, HOLES)]}), encoding="utf-8")
        settings = self.scratch / f"settings-{n}"
        settings.mkdir(exist_ok=True)
        done = subprocess.run([self.cli, "--plugins-dir", str(self.scratch / "plugins"), "run", str(script), "--results"], capture_output=True, text=True,
                              check=False, env=dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=str(settings)))
        out, error = json.loads(done.stdout) if done.stdout.strip() else {}, None
        if isinstance(out, dict):
            error, out = json.dumps(out.get("error")) + done.stderr[-500:], out.get("results", [])
        out = [r["result"] if isinstance(r, dict) and "result" in r else r for r in out]
        return [out[i:i + 3] for i in range(0, len(out) - 2, 3)], error

    def some(self, job):
        n, paths = job
        out = []
        while len(out) < len(paths):
            got, error = self.run(n, paths[len(out):])
            out += got
            if len(out) < len(paths):
                assert error, (n, len(out), len(paths))
                out.append(error)  # this design is the one that stopped it
        return out

    def measure(self, paths):
        """For each design [the reply of opening it, its measures, its holes], or the error as a text."""
        chunks = [paths[i:i + self.AT_ONCE] for i in range(0, len(paths), self.AT_ONCE)]
        with concurrent.futures.ThreadPoolExecutor(self.workers) as pool:
            return [one for some in pool.map(self.some, enumerate(chunks)) for one in some]


def marks(design):
    """The parameters of a design that ask to be checked."""
    listed = [*design.get("params", ()), *design.get("text_params", ())]
    return [p["name"] for p in listed if (p.get("comment") or "").startswith(MARK)]


def as_expected(measured, expects):
    """Did SolidCraft build what the importer counted on? Else the importer keeps no part (compare.rs; its look at each edge is not repeated)."""
    if len(measured["bodies"]) != 1:
        return False
    (body,), box = measured["bodies"], expects["box"]
    near = all(abs(a - b) < 1e-3 for end, side in zip(box, ("min", "max")) for a, b in zip(end, body["bbox"][side]))
    return near and abs((body.get("volume_mm3") or 0) - expects["volume"]) < 0.01 * expects["volume"]
