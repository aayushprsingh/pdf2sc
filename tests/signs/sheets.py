"""Three books to look at (#301), into target/signs: every sign clean with its name and meaning, each sign 12 times by hand, and each sign in each
font with a gap where the font has none. They are made up and show no drawing. PDF after ISO 32000-1. Original code, no packages.
Usage: python3 tests/signs/sheets.py [folder]      python3 tests/signs/sheets.py --overview   makes overview.png anew
"""

import pathlib
import sys
import zlib

import faces
import hand
import paint
import signs

WIDE, HIGH = 842, 595  # A4, lying
GREY = "0.45 g"
# Twelve of the troubles for the book by hand; the ways to write the sign change from one to the next.
TWELVE = ("plain", "plain", "plain", "slanted", "unsteady", "out of proportion", "ends", "round corners", "pencil", "pressure", "gaps", "too thick")


class Book:
    def __init__(self, title):
        self.title, self.pages, self.pictures, self.now, self.own = title, [], [], None, None

    def page(self, words):
        self.now, self.own = [], []
        self.pages.append((self.now, self.own))
        self.text(30, HIGH - 26, f"{self.title}: {words}", 12)

    def text(self, x, y, words, size=7, grey=False, most=None):
        words = words.translate(PLAIN)
        if most and len(words) * size * 0.5 > most:
            words = words[:int(most / size / 0.5) - 2] + "..."
        safe = words.encode("cp1252", "replace").decode("latin-1").replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")
        self.now.append(f"{GREY if grey else '0 g'} BT /F1 {size} Tf {x:.1f} {y:.1f} Td ({safe}) Tj ET 0 g")

    def filled(self, contours, x, y, k):
        ways = (" ".join(f"{x + k * u:.2f} {y + k * v:.2f} {'l' if i else 'm'}" for i, (u, v) in enumerate(c)) + " h" for c in contours)
        self.now.append(" ".join(ways) + " f")

    def rule(self, x1, y1, x2, y2):
        self.now.append(f"0.85 G 0.4 w {x1:.1f} {y1:.1f} m {x2:.1f} {y2:.1f} l S 0 G")

    def picture(self, p, x, y, k):
        """`k`: points for one pixel."""
        self.pictures.append(p)
        n = len(self.pictures)
        self.own.append(n)
        self.now.append(f"q {p['w'] * k:.2f} 0 0 {p['h'] * k:.2f} {x:.2f} {y:.2f} cm /I{n} Do Q")

    def pdf(self):
        objects = [b"<< /Type /Catalog /Pages 2 0 R >>", b"", b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"]
        first = 4
        for p in self.pictures:
            data = zlib.compress(p["grey"], 9)
            objects.append(f"<< /Type /XObject /Subtype /Image /Width {p['w']} /Height {p['h']} /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /FlateDecode /Length {len(data)} >>\nstream\n".encode() + data + b"\nendstream")
        kids = []
        for out, own in self.pages:
            data = zlib.compress("\n".join(out).encode("latin-1"), 9)
            objects.append(f"<< /Filter /FlateDecode /Length {len(data)} >>\nstream\n".encode() + data + b"\nendstream")
            shown = " ".join(f"/I{n} {first + n - 1} 0 R" for n in own)
            objects.append(f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {WIDE} {HIGH}] /Contents {len(objects)} 0 R /Resources << /Font << /F1 3 0 R >> /XObject << {shown} >> >> >>".encode())
            kids.append(f"{len(objects)} 0 R")
        objects[1] = f"<< /Type /Pages /Kids [{' '.join(kids)}] /Count {len(kids)} >>".encode()
        data, places = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n", []
        for i, o in enumerate(objects, 1):
            places.append(len(data))
            data += f"{i} 0 obj\n".encode() + o + b"\nendobj\n"
        table = "".join(f"{p:010d} 00000 n \n" for p in places)
        return data + f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n{table}trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{len(data)}\n%%EOF\n".encode()


# Signs that the letters of the labels do not have, in words.
PLAIN = {ord(a): b for a, b in {"⌀": "Ø", "∅": "Ø", "⌴": "[cbore]", "⌵": "[csink]", "↧": "[depth]", "⟂": "[square to]", "−": "-", "′": "'", "″": '"', "□": "[square]"}.items()}


def fitted(contours, wide, high, most):
    """How large, and moved how far, so that the shape stands in the middle of a cell."""
    xs, ys = zip(*(p for c in contours for p in c))
    k = min(most, wide / max(0.01, max(xs) - min(xs)), high / max(0.01, max(ys) - min(ys)))
    return k, (wide - k * (max(xs) + min(xs))) / 2, (high - k * (max(ys) + min(ys))) / 2


def by_family():
    out = {}
    for name, row in signs.rows().items():
        out.setdefault(row["family"], []).append(row)
    return out


def all_signs():
    """Each sign once, as a careful drafter draws it, with its name and what it means."""
    book, across, down = Book("All signs"), 4, 6
    w, h = (WIDE - 60) / across, (HIGH - 65) / down
    for family, rows in by_family().items():
        for i, row in enumerate(rows):
            n = i % (across * down)
            if n == 0:
                book.page(family)
            x, y = 30 + n % across * w, HIGH - 40 - (n // across + 1) * h
            book.rule(x, y, x + w - 8, y)
            if row["name"] in signs.ways():
                contours = faces.shape("cad", row["name"])[0]
                k, u, v = fitted(contours, 62, h - 14, 26)
                book.filled(contours, x + u, y + 7 + v, k)
            else:
                book.text(x + 6, y + 40, "not drawn:", 7, True)
                book.text(x + 6, y + 31, "form not known", 7, True)
            book.text(x + 68, y + h - 18, row["name"], 9, most=w - 76)
            for j, line in enumerate(folded(row["means"], 32)[:4]):
                book.text(x + 68, y + h - 29 - 8.5 * j, line, 6.8)
            if row["reader_must"] == "no size":
                book.text(x + 68, y + 5, "no size", 6.5, True)
            if "NO SOURCE" in row["source"]:
                book.text(x + 105, y + 5, "no source found", 6.5, True)
    return book


def folded(words, most):
    out = [""]
    for word in words.split():
        if len(out[-1]) + len(word) >= most:
            out.append("")
        out[-1] = f"{out[-1]} {word}".strip()
    return out


def by_hand():
    """Each sign 12 times: all its ways to write it, then the troubles."""
    book, down = Book("By hand"), 8
    h = (HIGH - 50) / down
    names = list(signs.ways())
    for i, name in enumerate(names):
        if i % down == 0:
            book.page(f"{name} to {names[min(i + down, len(names)) - 1]}")
        y = HIGH - 38 - (i % down + 1) * h
        book.rule(30, y, WIDE - 30, y)
        book.text(30, y + h / 2, name, 8)
        for j, trouble in enumerate(TWELVE):
            p = hand.picture(name, j, trouble, j)
            k = min(0.62, 55 / p["w"], (h - 6) / p["h"])
            book.picture(p, 118 + j * 58, y + (h - p["h"] * k) / 2, k)
    return book


def in_fonts():
    """Each sign in each font. A pale line in place of the sign: the font has none, and the drawing beside it is ours."""
    book, down = Book("In fonts"), 14
    w, h = (WIDE - 118) / len(faces.FACES), (HIGH - 78) / down
    names = [n for n in signs.ways() if n in faces.TEXT or len(n) == 1]
    for i, name in enumerate(names):
        if i % down == 0:
            book.page("a gap means that the font has no such sign (the tests then draw it by our own strokes)")
            for j, face in enumerate(faces.FACES):
                for m, part in enumerate(face.split("-")):
                    book.text(100 + j * w, HIGH - 42 - 8 * m, part, 6)
        y = HIGH - 58 - (i % down + 1) * h
        book.rule(30, y, WIDE - 18, y)
        book.text(30, y + h / 2 - 3, name, 7)
        for j, face in enumerate(faces.FACES):
            contours, own = faces.shape(face, name)
            if own or face in faces.CAD:
                k, u, v = fitted(contours, w - 5, h - 8, 17)
                book.filled(contours, 100 + j * w + u, y + 4 + v, k)
    return book


def overview(across=17, cell=62):
    """All signs in one small picture, each once by hand: the only one that the repository keeps."""
    names, rows = list(signs.ways()), []
    for i in range(0, len(names), across):
        row = bytearray(b"\xff" * across * cell * cell)
        for j, name in enumerate(names[i:i + across]):
            left, _, right, _ = signs.box(name, 0)
            p = hand.picture(name, 0, "plain", 1, min(21, int((cell - 2) / (right - left + 0.35))))
            left, top = j * cell + (cell - p["w"]) // 2, (cell - p["h"]) // 2
            for y in range(max(0, -top), min(p["h"], cell - top)):
                for x in range(max(0, j * cell - left), min(p["w"], (j + 1) * cell - left)):
                    v = p["grey"][y * p["w"] + x]
                    row[(top + y) * across * cell + left + x] = 255 if v > 205 else v // 32 * 32  # few greys and no grain: a small file
        rows.append(bytes(row))
    grey = b"".join(rows)
    return paint.png(across * cell, len(grey) // (across * cell), grey)


def main():
    if sys.argv[1:] == ["--overview"]:
        (signs.HERE / "overview.png").write_bytes(overview())
        return
    out = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else signs.HERE.parents[1] / "target/signs"
    out.mkdir(parents=True, exist_ok=True)
    for book in (all_signs(), by_hand(), in_fonts()):
        data = book.pdf()
        (out / f"{book.title}.pdf").write_bytes(data)
        print(f"{book.title}.pdf: {len(book.pages)} pages, {len(data) // 1024} kB")


if __name__ == "__main__":
    main()
