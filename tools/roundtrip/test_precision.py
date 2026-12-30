"""A size stays as precise as on the drawing, and its tolerance becomes a real one (#57):
python3 test_precision.py <built page> <scratch folder> [<package folder>]

Four made-up sheets are drawn here: decimals and fractions of an inch, millimeters, a general tolerance in the title block with
a basic size and one for reference, and an angle. The page's own reader reads
them, the plugin makes the parameters and the part, and SolidCraft says what it has. The text on the drawing, the number in the
file, the expression in SolidCraft and the measured part have to agree: the part within 1e-6 mm. Each tolerance is asked back
from SolidCraft, also after saving, and in a design in inches. Without a package folder only the reading is tested. Original code."""
import json
import math
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[1] / "plugin/ci"), str(HERE.parents[1] / "tests/drawings")]
import pen  # noqa: E402

O, PM = "\u00d8", "\u00b1"
NEAR = 1e-6  # mm
IN = 25.4


def across(s, a, b, off, value, text, more):
    """A dimension; with `boxed` a box stands around its number."""
    more = dict(more)
    boxed = more.pop("boxed", False)
    s.across(a, b, off, text, value, **more)
    if boxed:
        x, y, _, w = s.last
        for line in ((x - 3, y - 2, x + w + 3, y - 2), (x - 3, y + 10, x + w + 3, y + 10), (x - 3, y - 2, x - 3, y + 10), (x + w + 3, y - 2, x + w + 3, y + 10)):
            s.line(*line, 0.35)


def plate(unit, scale, wide, high, thick, holes, decimals, more=()):
    """Two views in third-angle projection: the front, and the side from the right with its hidden lines."""
    s = pen.Sheet(842, 595, unit, scale).view(150, 230)
    (w, w_text, w_more), (h, h_text, h_more), (t, t_text, t_more) = wide, high, thick
    s.edge([(0, 0), (w, 0), (w, h), (0, h)], close=True)
    s.across((0, 0), (w, 0), -30 - 24 * len(holes), w_text, w, **w_more)
    s.across((0, 0), (0, h), 30 + 24 * len(holes), h_text, h, **h_more)
    for i, ((x, x_text, x_more), (y, y_text, y_more), (d, d_text, d_more)) in enumerate(holes):
        s.hole(x, y, d)
        across(s, (0, 0), (x, 0), -24 - 24 * i, x, x_text, x_more)
        across(s, (0, 0), (0, y), 24 + 24 * i, y, y_text, y_more)
        s.leader(x, y, d / 2, 60, 20, d_text, d, drop=70 + 30 * i, **d_more)
    s.view(560, 230)
    s.edge([(0, 0), (t, 0), (t, h), (0, h)], close=True)
    for _, (y, *_), (d, *_) in holes:
        for edge in (y - d / 2, y + d / 2):
            s.edge([(0, edge), (t, edge)], width=0.5, dash="4 2")
    s.across((0, 0), (t, 0), -24, t_text, t, **t_more)
    s.frame([("TITLE", "TEST PLATE"), ("DIMENSIONS IN", decimals), ("PROJECTION", "THIRD ANGLE"), *more])
    return s


def inches():
    return plate(pen.INCH, 1, (3.4375, "3 7/16", {}), (2.5, f"2.500{PM}.005", {"tolerance": [0.005, -0.005]}), (0.5, f".500{PM}.010", {"tolerance": [0.01, -0.01]}), [
        ((0.7505, f".7505{PM}.0005", {"tolerance": [0.0005, -0.0005]}), (0.875, "7/8", {}), (0.625, f"{O}.625 +.000 -.003 THRU", {"tolerance": [0, -0.003]})),
        ((2.25, "2.250", {}), (1.75, "1.75", {}), (0.375, f"{O}.3750 H7 THRU", {}))], "INCHES")


def millimeters():
    return plate(pen.MM, 1, (76.2, f"76.200 +0.2 +0.1", {"tolerance": [0.2, 0.1]}), (50.8, "50.80", {}), (12.7, "12.700", {}), [
        ((25.4, f"25.400{PM}0.013", {"tolerance": [0.013, -0.013]}), (20.05, "20.05", {}), (10, f"{O}10.00 H7 THRU", {}))], "MILLIMETERS")


def general():
    """The title block has a tolerance for two and for three decimals, and none for fractions."""
    return plate(pen.INCH, 1, (3.4375, "3 7/16", {}), (2.5, "2.500", {}), (0.5, ".50", {}), [
        ((1, f"1.00{PM}.002", {"tolerance": [0.002, -0.002]}), (0.875, ".875", {}), (0.625, f"{O}.625 THRU", {})),
        ((2.25, "2.250", {"boxed": True}), (1.75, "(1.75)", {"reference": True}), (0.375, f"{O}.3750 H7 THRU", {}))], "INCHES", [("TOLERANCES", f".XX {PM}.01  .XXX {PM}.005")])


def angle():
    s = pen.Sheet().view(200, 200)
    s.edge([(0, 0), (90, 0), (60, 60), (0, 60)], close=True)
    s.across((0, 0), (90, 0), -40, "90.0", 90)
    s.corner(0, 0, 0, 90, 60, "90.00\u00b0", 90)
    s.frame([("TITLE", "CORNER"), ("DIMENSIONS IN", "MILLIMETERS")])
    return s


class General(tuple):
    """A tolerance that does not stand at the size but holds for the whole drawing."""


# For each sheet: the text on the drawing, how SolidCraft has to write it, its value there in mm or degrees, and the tolerance in mm,
# or the fit, or the role of the dimension. The first three are the outer sizes, and the third is the thickness.
SHEETS = {
    "inches": (inches, {
        "3 7/16": ("3 7/16 in", 3.4375 * IN, None), "2.500": ("2.500 in", 2.5 * IN, (0.005 * IN, 0.005 * IN)),
        ".500": (".500 in", 0.5 * IN, (0.01 * IN, 0.01 * IN)), ".7505": (".7505 in", 0.7505 * IN, (0.0005 * IN, 0.0005 * IN)),
        "7/8": ("7/8 in", 0.875 * IN, None), ".625": (".625 in", 0.625 * IN, (0, 0.003 * IN)),
        "2.250": ("2.250 in", 2.25 * IN, None), "1.75": ("1.75 in", 1.75 * IN, None), ".3750": (".3750 in", 0.375 * IN, "H7")}),
    "millimeters": (millimeters, {
        "76.200": ("76.200 mm", 76.2, (0.2, -0.1)), "50.80": ("50.80 mm", 50.8, None), "12.700": ("12.700 mm", 12.7, None),
        "25.400": ("25.400 mm", 25.4, (0.013, 0.013)), "20.05": ("20.05 mm", 20.05, None), "10.00": ("10.00 mm", 10, "H7")}),
    "general": (general, {
        "3 7/16": ("3 7/16 in", 3.4375 * IN, None), "2.500": ("2.500 in", 2.5 * IN, General((0.005 * IN, 0.005 * IN))),
        ".50": (".50 in", 0.5 * IN, General((0.01 * IN, 0.01 * IN))), "1.00": ("1.00 in", IN, (0.002 * IN, 0.002 * IN)),
        ".875": (".875 in", 0.875 * IN, General((0.005 * IN, 0.005 * IN))), ".625": (".625 in", 0.625 * IN, General((0.005 * IN, 0.005 * IN))),
        "2.250": ("2.250 in", 2.25 * IN, "exact"), "1.75": ("1.75 in", 1.75 * IN, "auxiliary"), ".3750": (".3750 in", 0.375 * IN, "H7")}),
    "angle": (angle, {"90.0": ("90.0 mm", 90, None), "90.00\u00b0": ("90.00 deg", 90, None)}),
}
ROLES = {"exact": "basic", "auxiliary": "reference"}  # of a dimension in SolidCraft, and in the file
# What the panel says before the part is built, and the result again.
SAID = {
    "inches": ["is at its upper limit, the lower one is 0.622 in", "1 only in the comments of the parameters (total_depth"],
    "millimeters": ["is outside of its limits 76.3 mm and 76.4 mm", "0 only in the comments"],
    "general": ["(2.500 in) general tolerance \u00b10.005 in from .XXX of the drawing", "(.50 in) general tolerance \u00b10.01 in from .XX of the drawing", "1 only in the comments",
                "(2.250 in) basic, without a tolerance", "(1.75 in) for reference, without a tolerance", "Without any tolerance: total_width (3 7/16 in): none is given for fractions"],
    "assumed": ["(50.80 mm) ASSUMED general tolerance \u00b10.3 mm from ISO 2768-m, not on the drawing", "1 only in the comments"],
}
BUILD, MEASURE = ("build", {}), ("inspect.measure", {})


def bare(d):
    return d["text"].lstrip(O).strip()


def read(page, scratch):
    """The files of the page: the number is that of the text, to the last digit, and so is the tolerance."""
    drawings = []
    for name, (make, _) in SHEETS.items():
        drawings.append(scratch / f"{name}.pdf")
        drawings[-1].write_bytes(make().pdf())
    subprocess.run(["node", str(HERE / "pagefile.mjs"), page, str(scratch / "files"), *map(str, drawings)], check=True, stdout=subprocess.DEVNULL)
    files = {}
    for name, (_, sizes) in SHEETS.items():
        file = files[name] = json.loads((scratch / f"files/{name}.pdf2sc.json").read_text(encoding="utf-8"))
        got = {bare(d): d for d in file["dimensions"] if d["kind"] != "note"}
        assert set(got) == set(sizes), (name, sorted(got), sorted(sizes))
        for text, (_, value, tolerance) in sizes.items():
            d = got[text]
            factor = IN if d["unit"] == "inch" else 1
            assert d["value"] * factor == value, (name, text, d["value"])
            assert d.get("role") == ROLES.get(tolerance), (name, text, d)
            if tolerance in ROLES or isinstance(tolerance, General):
                assert d["tolerance"] is None, (name, text, d)
            elif isinstance(tolerance, tuple):
                own = (d["tolerance"]["upper"] * factor, -d["tolerance"]["lower"] * factor)
                assert max(abs(a - b) for a, b in zip(own, tolerance)) < 1e-12, (name, text, own)
            else:
                assert d["tolerance"] is None and (tolerance or "") in (d["words"] or ""), (name, text, d)
            d.update(confirmed=True, doubtful=False)  # the person has looked at each
        assert (file["drawing"].get("general_tolerance") or {}).get("from") == ("drawing" if name == "general" else None), (name, file["drawing"])
        print(f"{name}: {len(sizes)} sizes read, each number and tolerance as on the drawing", flush=True)
    return files


def asked(host, steps, sketches):
    """The sketch dimensions that say more than a number: (value in mm, tolerance, role)."""
    look = [("sketch.inspect", {"sketch": i}) for i in sketches]
    r, error = host.run(*steps, *look)
    assert error is None, error
    all_ = [(i, c) for i, one in zip(sketches, r[len(steps):]) for c in one["constraints"] if c.get("param")]
    r, error = host.run(*steps, *[("sketch.dimension_tolerance", {"sketch": i, "dimension": c["id"]}) for i, c in all_])
    assert error is None, error
    out = [(c["value"], reply["tolerance"], reply["role"]) for (_, c), reply in zip(all_, r[len(steps):])]
    return [o for o in out if o[1] or o[2] != "normal"]


def same(tolerance, want):
    if isinstance(want, str):
        return tolerance == {"fit": want}
    return "plus" in tolerance and max(abs(tolerance["plus"] - want[0]), abs(tolerance["minus"] - want[1])) < 1e-9


def kept(host, steps, found, got):
    """Changed parameters move the places that dimensions hold, and the tolerances stay; also in a saved design."""
    change = [("parameters.change", {"name": found[old]["name"], "expression": new}) for old, new in (("2.500 in", "4 in"), (".7505 in", "1 in"), ("3 7/16 in", "3 in"))]
    path = str(host.scratch / "saved.sc")
    r, error = host.run(*steps, *change, MEASURE, ("file.save", {"path": path}))
    assert error is None, error
    (body,) = r[-2]["bodies"]
    long = sorted(b - a for a, b in zip(body["bbox"]["min"], body["bbox"]["max"]))
    assert max(abs(a - b) for a, b in zip(long, (0.5 * IN, 3 * IN, 4 * IN))) < NEAR, long
    volume = (0.5 * 3 * 4 - 0.5 * math.pi / 4 * (0.625**2 + 0.375**2)) * IN**3
    assert abs(body["volume_mm3"] - volume) < 1e-6 * volume, (body["volume_mm3"], volume)
    after = asked(host, [("doc.open", {"path": path})], [1, 3, 5])
    assert [o[1:] for o in after] == [o[1:] for o in got], (after, got)
    assert any(abs(v - 4 * IN) < NEAR for v, *_ in after) and any(abs(v - IN) < NEAR for v, *_ in after), after


def others(host, file):
    """A size for reference, as only the words beside it say, has no tolerance. A fit that does not exist builds nothing."""
    file = json.loads(json.dumps(file))
    by = {bare(d): d for d in file["dimensions"]}
    by["2.500"].update(words="for reference")
    steps = [("open", {"text": json.dumps(file)}), BUILD]
    r, error = host.run(*steps)
    assert error is None and "Built from" in r[1]["status"], (error, r[1:])
    said = r[1]["status"]
    assert "Tolerances: 4 set" in said and "1 only in the comments" in said and "for reference, without a tolerance" in said, said
    got = asked(host, steps, [1, 3, 5])
    assert [(round(v / IN, 6), t) for v, t, role in got if role == "auxiliary"] == [(2.5, None)], got
    assert len(got) == 4, got
    by[".3750"].update(words="H99 THRU")
    r, error = host.run(("open", {"text": json.dumps(file)}), BUILD, MEASURE)
    assert error is None and "a word beside a hole that the builder does not know" in r[1]["status"] and not r[2]["bodies"], (error, r[1:])
    print("a size for reference, and a fit that does not exist: right, and said")


def assumed(file):
    """The sheet in millimeters says nothing for all sizes, and the person has chosen ISO 2768-m on the page."""
    file = json.loads(json.dumps(file))
    file["drawing"]["general_tolerance"] = {"from": "assumed", "text": "ISO 2768-m", "standard": "ISO 2768-m", "rules": []}
    sizes = dict(SHEETS["millimeters"][1])
    for text, limit in (("50.80", 0.3), ("12.700", 0.2), ("20.05", 0.2)):
        sizes[text] = (*sizes[text][:2], General((limit, limit)))
    return file, sizes


def built(host, name, file, before=(), sizes=None):
    sizes = sizes or SHEETS[name][1]
    steps = [*before, ("open", {"text": json.dumps(file)}), BUILD]
    r, error = host.run(*steps, ("parameters.list", {"filter": "user"}), MEASURE)
    assert error is None, (name, error)
    said, shown = r[-4]["part"]["text"], r[-3]["status"]
    assert "Built from" in shown, (name, said, shown)
    found = {p["expression"]: p for p in r[-2]["parameters"]}
    for text, (expression, value, _) in sizes.items():
        assert expression in found, (name, text, sorted(found))
        assert abs(found[expression]["value"] - value) < 1e-9, (name, text, found[expression])
    (body,) = r[-1]["bodies"]
    texts = list(sizes)
    outer = sorted(sizes[t][1] for t in texts[:3])
    long = sorted(b - a for a, b in zip(body["bbox"]["min"], body["bbox"]["max"]))
    assert max(abs(a - b) for a, b in zip(long, outer)) < NEAR, (name, long, outer)
    wide = [sizes[t][1] for t in texts if sizes[t][2] == "H7" or t == ".625"]
    volume = math.prod(outer) - min(outer) * sum(math.pi / 4 * d * d for d in wide)
    assert abs(body["volume_mm3"] - volume) < 1e-6 * volume, (name, body["volume_mm3"], volume)
    # What SolidCraft has on the dimensions is what the drawing says, and each one stands at its own number.
    # The first sketch is the outline, and behind each one stands the feature that it makes.
    got = asked(host, steps, [1 + 2 * i for i in range(1 + len(wide))])
    thick = texts[2]
    want = {t: (v, tolerance) for t, (_, v, tolerance) in sizes.items() if tolerance and t != thick}
    assert len(got) == len(want), (name, got, want)
    for text, (value, tolerance) in want.items():
        fits = [t is None and role == tolerance if tolerance in ROLES else role == "normal" and same(t, tolerance) for v, t, role in got if abs(v - value) < NEAR]
        assert fits == [True], (name, text, got)
    assert f"Tolerances: {len(want)} set on dimensions in the sketches" in shown, shown
    for words in SAID[name]:
        assert words in shown and (words in said or "only in the comments" in words), (words, said, shown)
    if name == "inches" and not before:
        kept(host, steps, found, got)
    print(f"{name}{' in another design unit' if before else ''}: built within {NEAR} mm, {len(got)} tolerances asked back and right", flush=True)


def main(page, scratch, package=None):
    scratch = pathlib.Path(scratch).resolve()
    scratch.mkdir(parents=True, exist_ok=True)
    files = read(page, scratch)
    if not package:
        return
    from clicks import LIST, MAKE, Host
    (scratch / "host").mkdir()
    host = Host("solidcraft-cli", pathlib.Path(package).resolve(), scratch / "host")
    built(host, "inches", files["inches"])
    built(host, "millimeters", files["millimeters"])
    others(host, files["inches"])
    built(host, "general", files["general"])
    file, sizes = assumed(files["millimeters"])
    built(host, "assumed", file, sizes=sizes)
    # The same numbers in a design whose own unit is another one than that of the drawing.
    built(host, "inches", files["inches"], [("document.units", {"units": "mm"})])
    built(host, "millimeters", files["millimeters"], [("document.units", {"units": "in"})])
    r, error = host.run(("open", {"text": json.dumps(files["angle"])}), MAKE, LIST)
    assert error is None, error
    got = {p["expression"]: p["value"] for p in r[2]["parameters"]}
    assert got == {e: v for e, v, _ in SHEETS["angle"][1].values()}, got
    print("angle: the parameters say what the drawing says")


if __name__ == "__main__":
    main(*sys.argv[1:])
