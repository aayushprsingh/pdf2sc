"""No size is taken for another one, on a real design through solidcraft-cli without a window (#7):
python3 -I again.py <package folder> <scratch folder> [solidcraft-cli]

Each test opens a file on a design that has the parameters of another file: a mark deleted and a new one
with its id, another page, another drawing, a file without keys. Original code."""
import copy
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from builds import BUILD, MEASURE, bodies, part  # noqa: E402
from clicks import LIST, MAKE, Host, by_name, example, opened, rename, row, tick  # noqa: E402


def plate(keys=True):
    file = example("plate")
    if not keys:
        for d in file["dimensions"]:
            d.pop("key", None)
    return file


def slot(keys=True):
    """The plate with its third mark deleted and another one set: the web page gives it the same id."""
    file = plate(keys)
    file["dimensions"][2].update(name="slot width", points=[[200, 220], [220, 220]])
    if keys:
        file["dimensions"][2]["key"] = "0123456789abcdef"
    return file


def an_id_used_again(host):
    r, error = host.run(opened(plate()), MAKE, opened(slot()), tick("d3"), MAKE, LIST)
    assert error is None, error
    new = row(r[2], "d3")
    assert (new["take"], new["name"], new["design"]) == ("no", "slot_width", ""), new
    assert "Is this the same size, marked again?" in new["remark"], new
    assert row(r[2], "gone 0")["name"] == "plate_thickness", r[2]
    p = by_name(r[5])
    assert (p["slot_width"]["expression"], p["plate_thickness"]["expression"]) == ("10 mm", "10 mm"), p
    assert '"slot width"' in p["slot_width"]["comment"] and "plate thickness" in p["plate_thickness"]["comment"], p


def an_id_used_again_without_keys(host):
    """A file from before the keys: both names are shown, and the person says what it is."""
    start = (opened(plate(False)), MAKE, opened(slot(False)))
    r, error = host.run(*start, MAKE, rename("d3", "slot_width"), tick("d3"), MAKE, LIST)
    assert error is None, error
    asked = row(r[2], "d3")
    assert (asked["take"], asked["name"], asked["design"]) == ("no", "slot_width", "plate_thickness: 10 mm"), asked
    assert "may be this size" in asked["remark"], asked
    assert r[3]["done"] is False, "nothing is made before the person has said what it is"
    assert by_name(r[7])["slot_width"]["expression"] == "10 mm" and r[7]["count"] == 4, r[7]
    r, error = host.run(*start, tick("d3"), MAKE, LIST)
    assert error is None, error
    assert r[5]["count"] == 3 and '"slot width"' in by_name(r[5])["plate_thickness"]["comment"], r[5]


def another_page(host):
    for keys in (True, False):
        one, two = plate(keys), plate(keys)
        one["drawing"]["page"]["of"] = 2
        two["drawing"]["page"].update(number=2, of=2)
        del two["dimensions"][1:]
        two["dimensions"][0].update(name="shaft length", text="77", value=77, points=[[100, 400], [254, 400]])
        if keys:
            two["dimensions"][0]["key"] = "0123456789abcdef"
        r, error = host.run(opened(one), MAKE, opened(two), MAKE, LIST)
        assert error is None, error
        assert [(x["name"], x["take"], x["design"]) for x in r[2]["rows"]] == [("shaft_length", "YES", "")], r[2]
        assert "page 2 of 2" in r[2]["about"], r[2]
        p = by_name(r[4])
        assert (p["plate_length"]["expression"], p["shaft_length"]["expression"]) == ("120 mm", "77 mm"), p


def another_drawing(host):
    other = plate(False)
    other["drawing"].update(sha256="b" * 64, file_name="other.pdf")
    r, error = host.run(opened(plate()), MAKE, opened(other))
    assert error is None, error
    for x in r[2]["rows"][:3]:
        assert x["take"] == "no" and "from another drawing" in x["remark"], x
    assert "3 sizes not as in the design" in r[2]["status"], r[2]["status"]


def two_files_of_one_page(host):
    """What the plugin advises for more than 200 dimensions: the same work saved in two parts. A size of the second file
    could be one of the first, marked again, so the person says that it is another one."""
    a, b = plate(), plate()
    del a["dimensions"][2:]
    del b["dimensions"][:2]
    r, error = host.run(opened(a), MAKE, opened(b), tick("d3"), MAKE, LIST, opened(plate()))
    assert error is None, error
    assert row(r[2], "d3")["take"] == "no" and "Is this the same size" in row(r[2], "d3")["remark"], r[2]
    assert r[5]["count"] == 3, r[5]
    assert all(x["remark"].startswith("In the design already.") for x in r[6]["rows"][:3]), r[6]


def doubt_and_names(host):
    file = plate()
    file["dimensions"][0]["doubtful"] = True
    file["dimensions"][2].update(text="12", value=12)
    r, error = host.run(opened(file), rename("d1", "len"), MAKE, LIST, tick("d3"), MAKE, LIST)
    assert error is None, error
    assert row(r[1], "d1")["take"] == "no" and "not ticked" in r[1]["status"], r[1]
    assert row(r[0], "d3")["take"] == "no" and "they measure 10 mm" in row(r[0], "d3")["remark"], r[0]
    assert list(by_name(r[3])) == ["hole_diameter"], r[3]
    assert "does not fit its marks" in by_name(r[6])["plate_thickness"]["comment"], r[6]


def formulas(host):
    file = plate()
    changed = copy.deepcopy(file)
    changed["dimensions"][0].update(text="121", value=121)
    r, error = host.run(opened(file), MAKE,
                        ("parameters.change", {"name": "plate_length", "expression": "hole_diameter * 14"}),
                        ("parameters.change", {"name": "plate_thickness", "expression": "0.5 in"}), opened(changed))
    assert error is None, error
    assert row(r[4], "d1")["design"] == "hole_diameter * 14 = 126 mm", r[4]
    assert "formula" in row(r[4], "d1")["remark"], r[4]
    assert row(r[4], "d3")["design"] == "0.5 in = 12.7 mm", r[4]


def an_older_part(host):
    """A part that is in the design uses the same sizes: its name stands there before a tick changes it, and afterwards (#54)."""
    old, changed = "Part from own-plate.pdf", part()
    changed["dimensions"][0].update(text="15", value=15)
    r, error = host.run(opened(part()), BUILD, MEASURE, opened(changed), tick("d1"), MAKE, MEASURE)
    assert error is None, error
    assert r[0]["older"] == "" and r[1]["older"] == "", "a part that is alone needs no word"
    assert f'"{old}"' in r[4]["older"] and "then 15 mm" in r[4]["older"], r[4]["older"]
    assert bodies(r[2])[old]["volume_mm3"] != bodies(r[6])[old]["volume_mm3"], "the older part changes"
    assert f'changed too: "{old}"' in r[5]["status"], r[5]["status"]
    # The same sizes for both: nothing changes now, and a later change is one of both.
    r, error = host.run(opened(part()), BUILD, MEASURE, opened(part()), BUILD, MEASURE)
    assert error is None, error
    for text in (r[3]["older"], r[4]["status"]):
        assert f'"{old}"' in text and "both parts change" in text, text
    assert set(bodies(r[5])) == {old, f"{old} 2"} and bodies(r[5])[old] == bodies(r[2])[old], r[5]
    # A body of the person that uses such a size is named by its measures.
    box = ("solid.box", {"corner": [200, 0, 0], "length": "total_width", "width": 5, "height": 5, "operation": "new", "body_name": "Mine"})
    wider = part()
    next(d for d in wider["dimensions"] if d["id"] == "d9").update(text="65", value=65)
    r, error = host.run(opened(part()), MAKE, box, opened(wider), tick("d9"), MAKE)
    assert error is None, error
    assert "every part of the design" in r[4]["older"] and 'changed too: "Mine"' in r[5]["status"], r


def main(package, scratch, cli="solidcraft-cli"):
    host = Host(cli, pathlib.Path(package).resolve(), pathlib.Path(scratch).resolve() / "again")
    failed = 0
    for test in (an_id_used_again, an_id_used_again_without_keys, another_page, another_drawing,
                 two_files_of_one_page, doubt_and_names, formulas, an_older_part):
        try:
            test(host)
            print(f"{test.__name__}: ok")
        except (AssertionError, KeyError, StopIteration, IndexError) as e:
            failed += 1
            print(f"{test.__name__}: FAILED: {e!r:.600}")
    return failed


if __name__ == "__main__":
    sys.exit(1 if main(*sys.argv[1:]) else 0)
