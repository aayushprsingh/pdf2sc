"""The models of other people in tests/models (#8) on the whole way, from the STEP file to the plugin:
python3 test_models.py <package folder> <built page> <pdf.min.mjs> <scratch folder>

Each model stands in SAID with what becomes of it today and the issue that would change it. A model without an entry, an entry
without a model, another checksum or another outcome makes the test fail, so nothing is left out in silence and nothing gets
better or worse without a word. Where the drawing maker refuses a full drawing, a sheet with gaps can still be made: the
builder and the plugin have to refuse that one too. Original code; the models are named in tests/README.md."""

import hashlib
import json
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "plugin/ci"))
from clicks import Host  # noqa: E402
from roundtrip import built, draw_one, read  # noqa: E402

MODELS = HERE.parents[1] / "tests/models"
# Why there is no full drawing, the issue, and what is said of the sheet with gaps. None: that sheet is not finished
# within the minute that a part gets, and waiting for it would tell nothing.
SAID = {
    "filleted-boss-grid": ("free, ball or ring faces", 98, None),
    "sliver-faces": ("a step or an offset too small to be seen", 99, "a side that no view shows"),
}


def sums():
    """{name: checksum} as the list says, and each file has to have the one of its row."""
    listed = {}
    for line in (MODELS / "SHA256SUMS").read_text(encoding="utf-8").splitlines():
        sha, name = line.split()
        listed[pathlib.PurePath(name).stem] = sha
        assert hashlib.sha256((MODELS / name).read_bytes()).hexdigest() == sha, f"{name}: not the file that was taken"
    there = {f.stem for f in MODELS.glob("*.step")}
    assert there == set(listed) == set(SAID), (there, set(listed), set(SAID))


def with_gaps(step, words, package, page, pdfjs, out):
    """The sheet with gaps through the reader and the builder, and through the page file and the plugin."""
    drawn = draw_one(step, None, out, False)
    assert drawn["state"] == "drawn" and drawn["gaps"], (step.stem, drawn["state"], drawn.get("why"))
    pdf = out / f"{drawn['number']}.pdf"
    state = built(read(pdf, {"reader": page, "pdfjs": pdfjs}), str(step), drawn)
    assert state["state"] == "not built" and words in state["why"], (step.stem, state)
    subprocess.run(["node", str(HERE / "pagefile.mjs"), page, pdfjs, str(out / "files"), str(pdf)], check=True, stdout=subprocess.DEVNULL)
    text = (out / f"files/{drawn['number']}.pdf2sc.json").read_text(encoding="utf-8")
    assert json.loads(text)["dimensions"], (step.stem, "no size was read")
    (out / "host").mkdir()
    host = Host("solidcraft-cli", pathlib.Path(package).resolve(), out / "host")
    r, error = host.run(("open", {"text": text}), ("build", {}), ("inspect.measure", {}))
    assert error is None, (step.stem, error)
    assert not r[2]["bodies"] and words in r[1]["status"], (step.stem, r[1]["status"], r[2]["bodies"])


def main(package, page, pdfjs, scratch):
    sums()
    for name, (why, issue, words) in SAID.items():
        out = pathlib.Path(scratch).resolve() / name
        out.mkdir()
        step = MODELS / f"{name}.step"
        drawn = draw_one(step, None, out, True)
        assert drawn["state"] == "left out" and drawn["why"] == why, (
            f"{name}: {drawn['state']}, {drawn.get('why')}. If #{issue} is done, this test has to follow the model on to the built part")
        print(f"{name}: no full drawing, {why} (#{issue})")
        if words:
            with_gaps(step, words, package, page, pdfjs, out)
            print(f"{name}: on a sheet with gaps the builder and the plugin refuse too, {words}")


if __name__ == "__main__":
    main(*sys.argv[1:])
