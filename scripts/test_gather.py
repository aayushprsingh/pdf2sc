"""Tests of gather.py with made-up files, and with the list of known sheets of this repository."""
import json, pathlib, tempfile
import gather

ROOT = pathlib.Path(__file__).resolve().parent.parent


def write(folder, name, text):
    (folder / name).parent.mkdir(parents=True, exist_ok=True)
    (folder / name).write_text(text, encoding="utf-8")


def refused(call, *args):
    try:
        call(*args)
    except gather.Wrong as why:
        return str(why)
    return None


def test_changes(scratch):
    assert gather.changes(scratch) == ""
    write(scratch, "20-slot.md", "- Builds a slot.\n- Repaired: a slot of 2 by 10 was a count.\n")
    write(scratch, "10-views.md", "\n- Finds the views before the sizes ([#312](https://example.invalid)).\n\n")
    write(scratch, "README.txt", "not a change")
    rows = gather.changes(scratch).splitlines()
    assert rows == ["- Finds the views before the sizes ([#312](https://example.invalid)).", "- Builds a slot.",
                    "- Repaired: a slot of 2 by 10 was a count."]
    # Two branches that each add a file give the same list, whichever is merged first: the order is that of the names.
    for name, text in {"30-empty.md": "\n", "30-prose.md": "Builds a slot.\n", "30-bare.md": "- \n", "Big.md": "- x\n"}.items():
        write(scratch, name, text)
        assert name in refused(gather.changes, scratch), name
        (scratch / name).unlink()


def test_known(scratch):
    write(scratch, "block/tidy.json", '{"is": "marked", "why": "It asks at the counterbored hole."}')
    write(scratch, "plate/angle.json", '{"is": "question", "why": "No view from the side."}')
    write(scratch, "all/lines.json", '{"is": "question", "why": "Letters as lines are not read."}')
    write(scratch, "flange/all.json", '{"is": "question", "why": "Holes beside the axis."}')
    assert list(gather.known(scratch)) == ["*/lines", "block/tidy", "flange/*", "plate/angle"]
    assert json.loads(gather.main("known", scratch))["plate/angle"]["is"] == "question"
    for text in ("{", "[]", '{"is": "marked"}', '{"is": "", "why": "x"}'):
        write(scratch, "washer/hand.json", text)
        assert "washer/hand" in refused(gather.known, scratch), text
    assert "known <folder>" in refused(gather.main, "known")


def test_the_list_of_today(scratch):
    """The list of this repository, split and gathered again, says the same."""
    old = ROOT / "tests/sheets/known.json"
    count = gather.split(old, scratch)
    sheets = json.loads(old.read_text(encoding="utf-8"))
    assert count == len(sheets) and gather.known(scratch) == sheets
    assert (scratch / "all/lines.json").is_file() == ("*/lines" in sheets)


def test_split_refuses(scratch):
    for name in ("all/lines", "block/all", "block", "a/b/c", "Block/tidy"):
        write(scratch, "known.json", '{"%s": {"is": "marked", "why": "x"}}' % name)
        assert name in refused(gather.split, scratch / "known.json", scratch / "out"), name


if __name__ == "__main__":
    for test in (test_changes, test_known, test_the_list_of_today, test_split_refuses):
        with tempfile.TemporaryDirectory() as scratch:
            test(pathlib.Path(scratch))
    print("test_gather: ok")
