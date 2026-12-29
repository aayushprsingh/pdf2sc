"""Tests of free_sheets.py without the network and without SolidCraft: python3 tools/roundtrip/test_free_sheets.py. Original code."""

import hashlib
import json
import pathlib
import tempfile

import free_sheets as free

KEPT = json.loads(free.LIST.read_text(encoding="utf-8"))
PLATE = {"volume_mm3": 15000.0, "box_mm": [10.0, 40.0, 40.0], "source": "made-up", "drawing": "a/plate.pdf", "what": "a plate"}
CHECK = {"code": "check", "title": "Check 10 mm"}


def body(volume, x, y, z):
    return {"volume_mm3": volume, "bbox": {"min": [-1, 0, 2], "max": [x - 1, y, z + 2]}}


def hole(x, y, d=5.0, deep=10.0, **more):
    """In a plate of 40 x 40 x 10 that lies as body() puts it: at x and y from its corner, from above."""
    return {"center": [x - 1, y, 12], "axis": [0, 0, -1], "diameter": d, "depth": deep, "through": deep == 10, **more}


def test_list():
    """Each sheet has its source, a licence that lets everybody copy, and sums; and no more than twelve are taken."""
    assert 5 <= len(KEPT["sheets"]) <= 12
    assert {s["source"] for s in KEPT["sheets"]} == set(KEPT["sources"])
    for name, source in KEPT["sources"].items():
        assert source["licence"] in ("public domain", "CC0-1.0", "CC-BY-4.0", "MIT"), name
        assert source["words"] and all(source[k].startswith("https://") for k in ("by", "licence_page")), name
        # A name that can move, such as `main`, is no source: the commit, or the sum of the zip.
        assert len(source.get("sha256", "")) == 64 or any(len(p) == 40 for p in source["files"].split("/")), name
    for s in KEPT["sheets"]:
        assert all(len(s[k]) == 64 for k in ("drawing_sha256", "model_sha256")) and s["volume_mm3"] > 0, s
        assert s["box_mm"] == sorted(s["box_mm"]) and s["volume_mm3"] < s["box_mm"][0] * s["box_mm"][1] * s["box_mm"][2], s
    assert len({s["model_sha256"] for s in KEPT["sheets"]}) == len(KEPT["sheets"])


def test_verdict():
    for bodies, rows, word in (
        ([body(15000, 40, 10, 40)], [], "right"), ([body(15000, 40, 10, 40)], [CHECK], "right"), ([body(15010, 40, 40, 10.02)], [], "right"),
        ([body(16000, 40, 40, 10)], [], "wrong"), ([body(16000, 40, 40, 10)], [CHECK], "asked"),
        ([body(15000, 60, 40, 10)], [], "wrong"), ([body(15000, 40, 40, 10)] * 2, [], "wrong"),
        ([], [{"code": "no-part", "title": "No part: why."}], "refused"),
    ):
        assert free.verdict(PLATE, bodies, [], (body(15000, 40, 40, 10), []), {"items": rows})[0] == word, (bodies, rows, word)


def test_holes():
    """The right box and a volume within 0.1 %, and only the holes tell that it is another part."""
    wide, cone = {"counterbore": {"diameter": 9.0, "depth": 1.0}}, {"countersink": {"diameter": 9.0, "angle_deg": 90.0}}
    three = [hole(8, 5), hole(30, 5, 3.0), hole(8, 20, 5.0, 4)]
    model = body(15000, 40, 40, 10)

    def said(mine, others, rows=(), of=model, part=None):
        return free.verdict(PLATE, [part or body(15010, 40, 40, 10)], mine, (of, others), {"items": rows})[0]

    assert said(three, three) == said(three[::-1], three) == said([hole(8.02, 5), *three[1:]], three) == "right"
    for mine in (
        three[:2], [], [*three, hole(30, 30)], [*three[:2], three[0]],  # one less, none, one more, one twice
        [hole(8, 5, 5.2), *three[1:]], [*three[:2], hole(8, 20, 5.0, 5)],  # wider, deeper
        [hole(8, 7), *three[1:]],  # at another place
        [{**h, "center": [38 - h["center"][0], *h["center"][1:]]} for h in three],  # mirrored
        [hole(8, 5, **wide), *three[1:]], [hole(8, 5, **cone), *three[1:]],
        [*three[:2], {**three[2], "center": [7, 20, 2], "axis": [0, 0, 1]}],  # from below
    ):
        assert said(mine, three) == "wrong" and said(mine, three, [CHECK]) == "asked", mine
        assert said(three, mine) == "wrong", mine
    # A plain hole that goes through has no side; one with a wide end has.
    below = {"center": [7, 5, 2], "axis": [0, 0, 1]}
    assert said([{**hole(8, 5), **below}], [hole(8, 5)]) == "right"
    # Two of them, so that no turn of the plate brings one side to the other: that would be the same part.
    assert said([{**hole(8, 5, **wide), **below}, three[1], three[2]], [hole(8, 5, **wide), *three[1:]]) == "wrong"
    # The model lies in another way: x, y, z of the part are its y, z, x.
    turned = [{**h, "center": [h["center"][k] for k in (2, 0, 1)], "axis": [h["axis"][k] for k in (2, 0, 1)]} for h in three]
    lies = {"volume_mm3": 15000, "bbox": {"min": [2, -1, 0], "max": [12, 39, 40]}}
    assert said(three, turned, of=lies) == "right" and said(three[:2], turned, of=lies) == "wrong"
    assert len(free.WAYS) == 24


def test_table():
    said, wrong = free.table([PLATE] * 4, [("right", ""), ("refused", "No part: why."), ("asked", ""), ("wrong", "")])
    assert wrong == 1 and "No part: why." in said
    assert said.endswith("1 of 4 come out right, 1 are refused, 1 are wrong and ask, 1 are wrong without a mark"), said


def test_another_file():
    """A file that is not the one of the list ends the run, also one that is there already."""
    right = {f"{k}_sha256": hashlib.sha256(b"this").hexdigest() for k in ("drawing", "model")}
    kept = {"sources": {"made-up": {}}, "sheets": [{"source": "made-up", "drawing": "a.pdf", "model": "a.step", **right}]}
    with tempfile.TemporaryDirectory() as folder:
        folder = pathlib.Path(folder)
        for name in ("a.pdf", "a.step"):
            (folder / f"made-up-{name}").write_bytes(b"this")
        assert set(free.fetch(kept, folder)) == {"a.pdf", "a.step"}
        (folder / "made-up-a.step").write_bytes(b"that")
        try:
            free.fetch(kept, folder)
        except SystemExit as end:
            assert "another file" in str(end)
        else:
            raise AssertionError("another file was taken")


if __name__ == "__main__":
    for test in (test_list, test_verdict, test_holes, test_table, test_another_file):
        test()
    print("test_free_sheets: ok")
