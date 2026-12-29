"""Tests of one_slice.py with a made-up list, and of the list of this repository."""
import one_slice

LIST = """# a comment
5 plugin/src/build: page.rs views.rs
7 reader/src/sizes: join.rs finish.rs
7 plugin/src/build: places.rs
road reader/src/sizes: mod.rs read.rs
"""


def test_read():
    slices, twice = one_slice.read(LIST)
    assert slices["plugin/src/build/page.rs"] == "5" and slices["reader/src/sizes/read.rs"] == "road"
    assert len(slices) == 7 and not twice
    assert one_slice.read(LIST + "6 reader/src/sizes: join.rs\n")[1] == ["reader/src/sizes/join.rs"]


def test_slice_of():
    slices = one_slice.read(LIST)[0]
    for path, which in {
        "plugin/src/build/views.rs": "5",
        "plugin/src/build/views_tests.rs": "5",
        "plugin/src/build/views/chosen.rs": "5",
        "reader/src/sizes/join.rs": "7",
        "reader/src/sizes/mod.rs": "road",
        "sheet/src/claim.rs": "seam",
        "slices/05-views/src/lib.rs": "5",
        "slices/10b-depth/sheets/known.json": "10b",
        "slices/today.txt": None,
        "docs/reading.md": None,
        "reader/src/sizes/new_rule.rs": None,
        "plugin/CHANGELOG.md": None,
    }.items():
        assert one_slice.slice_of(path, slices) == which, path


def test_verdict():
    slices = one_slice.read(LIST)[0]

    def says(*files, only_mods=()):
        return one_slice.verdict(one_slice.touched(files, slices, only_mods))

    assert says("docs/reading.md", "tests/README.md") == (True, "no file of a slice")
    assert says("plugin/src/build/page.rs", "plugin/src/build/views_tests.rs", "docs/reading.md") == (True, "one slice: 5")
    # A rule file of slice 7 in the builder and one in the reader are one slice.
    assert says("plugin/src/build/places.rs", "reader/src/sizes/join.rs")[0]
    fine, why = says("plugin/src/build/page.rs", "reader/src/sizes/join.rs")
    assert not fine and why.startswith("2 slices in one pull request") and "5: plugin/src/build/page.rs" in why
    # The road is no part of a slice: a change of it is a pull request of its own.
    assert not says("reader/src/sizes/read.rs", "reader/src/sizes/join.rs")[0]
    assert says("reader/src/sizes/read.rs") == (True, "one slice: road")
    # But a new module has to be named in the list of modules.
    assert says("reader/src/sizes/mod.rs", "reader/src/sizes/join.rs", only_mods=["reader/src/sizes/mod.rs"])[0]
    # A change of a seam type touches who uses it.
    assert says("sheet/src/places.rs", "plugin/src/build/page.rs", "reader/src/sizes/join.rs")[0]


def test_only_mods():
    head = "diff --git a/x/mod.rs b/x/mod.rs\n--- a/x/mod.rs\n+++ b/x/mod.rs\n@@ -3,0 +4 @@\n"
    assert one_slice.is_only_mods(head + "+mod witness;\n")
    assert one_slice.is_only_mods(head + "+#[cfg(test)]\n+mod witness_tests;\n-pub(crate) mod old;\n+\n")
    assert not one_slice.is_only_mods(head + "+mod witness;\n+pub use witness::Span;\n")
    assert not one_slice.is_only_mods(head)


def test_today():
    """Each file that the list names is there, and none stands in two slices. A new file may wait for its line."""
    slices, twice = one_slice.read((one_slice.ROOT / "slices/today.txt").read_text(encoding="utf-8"))
    assert not twice, twice
    gone = [path for path in slices if not (one_slice.ROOT / path).is_file()]
    assert not gone, f"gone, so take it off slices/today.txt: {gone}"
    assert set(slices.values()) == {"1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "10b", "11", "12", "road"}


if __name__ == "__main__":
    for test in (test_read, test_slice_of, test_verdict, test_only_mods, test_today):
        test()
    print("test_one_slice: ok")
