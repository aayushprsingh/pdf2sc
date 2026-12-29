"""Writes the cases for `solidcraft-cli plugin test`, each with the file that SolidCraft opens: python3 -I cases.py <out>.

The drawings are those of this repository; the files that have to be refused are made here. Original code."""

import json
import pathlib
import shutil
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path[:0] = [str(HERE / "ci"), str(HERE.parent / "ci")]
from pictures import grey  # noqa: E402
TESTS = HERE.parents[1] / "tests"
PAGE = "open this drawing on https://labs.craftydevs.org/pdf2sc/ and "
DRAWINGS = {  # the file, what there is without a part, and what to do next, in the first line of the report
    "plate": ("drawings/01-plate.pdf", "1 view and 7 sizes", "open this file again and type its thickness."),
    "crowded": ("drawings/12-crowded.pdf", "2 views and 19 sizes", PAGE + "change one of the sizes below, so that they add up exactly. None has to be wrong."),
    "old-gear": ("old-us-sheets/49-spur-gear/clean.pdf", "5 views and 21 sizes",
                 PAGE + "save its sizes. Then open that file here, and type which views to use."),
}
SHOP = "drawings/15-shop-sheet.pdf"
SAVED = HERE.parents[1] / "format/examples/plate-with-lines.pdf2sc.json"


def pdf(content, count=1, trailer=b""):
    """A PDF whose pages all show this content."""
    kids = b" ".join(b"%d 0 R" % (4 + i) for i in range(count))
    objects = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [%s] /Count %d >>" % (kids, count),
               b"<< /Length %d >>\nstream\n%s\nendstream" % (len(content), content)]
    objects += [b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 400] /Contents 3 0 R /Resources << >> >>"] * count
    out, places = b"%PDF-1.7\n", []
    for i, body in enumerate(objects, 1):
        places.append(len(out))
        out += b"%d 0 obj\n%s\nendobj\n" % (i, body)
    table = b"".join(b"%010d 00000 n \n" % p for p in places)
    size = len(objects) + 1
    return out + b"xref\n0 %d\n0000000000 65535 f \n%strailer\n<< /Size %d /Root 1 0 R %s >>\nstartxref\n%d\n%%%%EOF\n" % (
        size, table, size, trailer, len(out))


LOCK = b"/ID [<00> <00>] /Encrypt << /Filter /Standard /V 1 /R 2 /P -4 /O <%s> /U <%s> >>" % (b"00" * 32, b"00" * 32)
LINE = b"100 100 m 300 100 l S"
REFUSED = {  # what the sentence has in it
    "no-pdf": (b"60 x 40 x 8\n", "it is damaged, or it is no PDF file"),
    "password": (pdf(LINE, trailer=LOCK), "protected with a password"),
    "scan": (pdf(b"q 600 0 0 400 0 0 cm BI /W 1 /H 1 /CS /G /BPC 8 ID a\nEI Q"), "a scan or a photo"),
    "empty": (pdf(b""), "no lines on the page"),
}

PICTURES = {  # a picture that is no drawing, or a broken one: never "damaged PDF"
    "text.png": (b"60 x 40 x 8\n", "the picture is damaged"),
    "huge.png": (grey(8, 8, lambda x, y: 255, says=(30000, 30000)), "too many pixels"),
    "photo.png": (grey(300, 200, lambda x, y: (x * 7 + y * 13) % 251), "photo"),
    "paper.png": (grey(300, 200, lambda x, y: 255), "no numbers"),
}


def main(out):
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)

    def case(name, expect, **more):
        text = json.dumps({"entry": "drawing", "file": f"{name}.pdf", **more, "expect": expect}, indent=1)
        (out / f"{name}.json").write_text(text + "\n", encoding="utf-8")

    def opened(bodies, **report):
        return {"reply": dict({"bodies": bodies}, **({"loss_report": report} if report else {}))}

    for name, (file, there, next_step) in DRAWINGS.items():
        shutil.copyfile(TESTS / file, out / f"{name}.pdf")
        case(name, opened(0, summary=f"There is no part yet, only sketches of {there}. Next: {next_step}"))
    # The volume and the sizes of each part: ci/test_import.py.
    shutil.copyfile(TESTS / SHOP, out / "shop-sheet.pdf")
    case("shop-sheet", opened(1))
    shutil.copyfile(TESTS / SHOP, out / "review-first.pdf")
    case("review-first", opened(0), params={"then": "Review first"})
    # What the drawing does not say is typed into the form (#188).
    shutil.copyfile(TESTS / DRAWINGS["plate"][0], out / "typed.pdf")
    case("typed", opened(1), params={"how_thick": 10})
    # `plugin test` takes each tests/*.json as a case, so a file to open lies in a folder of its own.
    (out / "saved").mkdir(exist_ok=True)
    shutil.copyfile(SAVED, out / "saved/plate.json")
    case("saved-sizes", opened(1), entry="saved", file="saved/plate.json")
    (out / "saved/other.json").write_text('{"a": 1}\n', encoding="utf-8")
    case("another-json", {"error": "unsupported"}, entry="saved", file="saved/other.json")
    # Only its whole numbers say mm: a guess, unless the person wants to be told, or says it (#188).
    of_the_unit = (("unit-guessed", {}, 1), ("unit-open", {"if_missing": "Stop and tell me"}, 0), ("unit-chosen", {"unit": "Millimeters"}, 1))
    for name, params, bodies in of_the_unit:
        shutil.copyfile(TESTS / "unit/one-sign.pdf", out / f"{name}.pdf")
        case(name, opened(bodies), **({"params": params} if params else {}))
    (out / "three-pages.pdf").write_bytes(pdf(LINE, count=3))
    case("three-pages", opened(0, summary=f"This is page 1 of 3. There is no part yet. Next: {PAGE}mark its sizes by hand."))
    # A picture never says for sure which unit its numbers have, so it is chosen.
    for name in ("plate.png", "plate.jpg"):
        shutil.copyfile(TESTS / "pictures" / name, out / name)
        case(name.replace(".", "-"), opened(1), file=name, params={"unit": "Millimeters"})
    for name, (data, words) in PICTURES.items():
        (out / name).write_bytes(data)
        case(name.replace(".", "-"), {"error": "unsupported", "message": words}, file=name)
    for name, (data, words) in REFUSED.items():
        (out / f"{name}.pdf").write_bytes(data)
        case(name, {"error": "unsupported", "message": words})


if __name__ == "__main__":
    main(*sys.argv[1:])
