"""Tiny sheets with one sign and at most one text beside it (#311), as a PDF with strokes or letters, or as a picture. PDF after ISO 32000-1,
the font after the OpenType specification (https://learn.microsoft.com/typography/opentype/spec/). Original code, no packages.
"""

import functools
import struct
import sys

import by_shape
import cases
import faces
import fonts
import hand
import signs

sys.path.append(str(fonts.ROOT / "tests/sheets"))  # behind our own folder
import font as made_font  # noqa: E402

CAP = 3.5  # mm, height of a capital in the PDFs
MM = 2.7  # the same in the pictures
K = CAP * by_shape.MM
LARGE = 1.5  # a surface sign is higher than its text
EM = 0.7  # height of a capital in the font made here, of its size


@functools.cache
def shapes_of(name, way):
    """The strokes of a sign: of the list, or one of the three look-alikes in finish.txt."""
    if "tick" not in signs.ways():
        name_of = None
        for line in (signs.HERE / "finish.txt").read_text(encoding="utf-8").splitlines():
            if line.startswith("  "):
                signs.ways()[name_of].append(line.strip())
            elif not line.startswith("#"):
                name_of = line.strip()
                signs.ways()[name_of] = []
    return signs.strokes(name, way)


def text_wide(text):
    """In heights of a capital. Arimo has the widths of Helvetica."""
    return sum(fonts.font("plain").wide(c) for c in text) / by_shape.CAP


def with_text(place, way, wide):
    """A surface sign made to go with a text so wide: (strokes, where the text begins, its foot)."""
    leg = shapes_of("surface-any", way)
    if place == "leg":  # over the short leg, up to the long one
        foot = 1.35  # clear of the sign
        return [(nib, [(x * LARGE, y * LARGE) for x, y in points]) for nib, points in leg], 0.95 - wide, foot
    (nib, points), = shapes_of("surface-any", 3)  # under the bar
    points = [(x * LARGE, y * LARGE) for x, y in points]
    start = 1.85
    return [(nib, [*points[:-1], (start + wide + 0.15, points[-1][1])])], start, 0.95


def moved(shapes, dx, dy=0.0):
    return [(nib, [(x + dx, y + dy) for x, y in points]) for nib, points in shapes]


def ends(shapes):
    xs = [x for _, points in shapes for x, _ in points]
    return min(xs), max(xs)


def drawn(shapes, x, y, pen=0.05):
    """Strokes in a PDF. `x`, `y`: where their 0 stands, in points."""
    out = [f"q 1 J 1 j {2 * pen * K:.3f} w"]
    for nib, points in shapes:
        way = " ".join(f"{x + u * K:.3f} {y + v * K:.3f} {'l' if i else 'm'}" for i, (u, v) in enumerate(points))
        out.append(f"{way} S" if nib else f"{way} h f")
    return "\n".join([*out, "Q"])


def said(text, x, y):
    return f"BT /F1 {K / by_shape.CAP:.3f} Tf {x:.3f} {y:.3f} Td ({text}) Tj ET"


def size_40(x, y):
    """The length 40 of a plate, one to one: its two sides, the line between them with arrows, and the number over it."""
    half, line = 20 * by_shape.MM, y - 0.6 * K
    out = [said("40", x, y), "q 0.5 w"]
    middle = x + text_wide("40") * K / 2
    for e, d in ((middle - half, 1), (middle + half, -1)):
        out.append(f"{e:.2f} {line + 4:.2f} m {e:.2f} {line - 40:.2f} l S {e:.2f} {line:.2f} m {e + d * 7:.2f} {line + 1.2:.2f} l {e + d * 7:.2f} {line - 1.2:.2f} l h f")
    out.append(f"{middle - half:.2f} {line:.2f} m {middle + half:.2f} {line:.2f} l S")
    out.append(f"1.2 w {middle - half:.2f} {line - 40:.2f} {2 * half:.2f} -60 re S Q")
    return "\n".join(out)


# A plate without a size, far below: a page without any line is refused before its signs are looked at.
PLATE = "q 1.2 w 140 40 120 60 re S Q"


def one_letter(contours, letter, first=6):
    """A TrueType font with one shape, which its own table calls `letter`; the four objects of the PDF for it, numbered from `first` on."""
    glyph, box = made_font.outline([[(x * EM, y * EM) for x, y in c] for c in contours])
    wide = max(1, box[2]) + 60
    table = struct.pack(">HHHHI", 0, 1, 3, 1, 12) + struct.pack(">15H", 4, 32, 0, 4, 4, 1, 0, ord(letter), 0xFFFF, 0, ord(letter), 0xFFFF, (1 - ord(letter)) % 65536, 1, 0) + b"\0\0"
    tables = {
        "cmap": table, "glyf": glyph,
        "head": struct.pack(">IIIIHHqq4hHHhhh", 0x10000, 0x10000, 0, 0x5F0F3CF5, 3, made_font.EM, 0, 0, *box, 0, 6, 2, 1, 0),
        "hhea": struct.pack(">I3hH11hH", 0x10000, 900, -200, 0, wide, box[0], 0, box[2], 1, 0, 0, 0, 0, 0, 0, 0, 2),
        "hmtx": struct.pack(">HhHh", 500, 0, wide, box[0]), "loca": struct.pack(">3I", 0, 0, len(glyph)),
        "maxp": struct.pack(">I14H", 0x10000, 2, sum(map(len, contours)), len(contours), 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0),
    }
    rows, body, at = b"", b"", 12 + 16 * len(tables)
    for name in sorted(tables):
        rows += name.encode() + struct.pack(">III", made_font.total(tables[name]), at + len(body), len(tables[name]))
        body += tables[name] + b"\0" * (-len(tables[name]) % 4)
    data = struct.pack(">IHHHH", 0x10000, len(tables), 64, 2, 16 * len(tables) - 64) + rows + body
    hexed = data.hex() + ">"
    return [o.encode() for o in (
        "<< /Type /Font /Subtype /Type0 /BaseFont /MADEUP+One /Encoding /Identity-H /DescendantFonts [%d 0 R] >>" % (first + 1),
        "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /MADEUP+One /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >>"
        f" /FontDescriptor {first + 2} 0 R /DW {wide} /CIDToGIDMap /Identity >>",
        f"<< /Type /FontDescriptor /FontName /MADEUP+One /Flags 4 /FontBBox [-200 -200 {made_font.EM} 900] /ItalicAngle 0 /Ascent 900 /Descent -200 /CapHeight 700 /StemV 80 /FontFile2 {first + 3} 0 R >>",
        f"<< /Length {len(hexed)} /Length1 {len(data)} /Filter /ASCIIHexDecode >>\nstream\n{hexed}\nendstream")]


def contours_of(c):
    """The shape of a sign in a font: its own, or our strokes as wide as those of a letter."""
    if c["glyph"]:
        return faces.set_in(c["by"], c["glyph"])
    return faces.widened(shapes_of(c["sign"], 0), 0.05)


def by_whom(c, shapes):
    return hand.by_hand(shapes, c["name"], c["trouble"]) if c["by"] == "hand" else shapes


def pdf(c):
    """The page of a case."""
    x, y = 180.0, 200.0
    if c["part"] == "text":
        if not c["sign"]:
            return by_shape.pdf("\n".join([PLATE, said(c["text"], x, y)]))
        shapes, start, foot = with_text(c["place"], c["way"], text_wide(c["text"]))
        up = y + 3 * K if c["near"] else y
        out = [drawn(by_whom(c, shapes), x + K, up), said(c["text"], x + K * (1 + start), up + foot * K)]
        return by_shape.pdf("\n".join([*out, size_40(x, y) if c["near"] else PLATE]))
    parts = [size_40(x, y) if c["near"] else PLATE]
    if not c["sign"]:
        return by_shape.pdf("\n".join(parts))
    if c["by"] in ("hand", "lines"):
        shapes = by_whom(c, shapes_of(c["sign"], c["way"]))
        return by_shape.pdf("\n".join([drawn(shapes, x - K * (c["gap"] + ends(shapes)[1]), y), *parts]))
    contours = contours_of(c)
    left = x - K * (c["gap"] + max(u for k in contours for u, _ in k))
    parts.append(f"BT /F2 {K / EM:.3f} Tf {left:.3f} {y:.3f} Td <0001> Tj ET")
    return by_shape.pdf("\n".join(parts), " /F2 6 0 R", one_letter(contours, c["called"]))


def in_row(text, way):
    """The strokes of a text by hand; a space is as wide as half a letter."""
    out, at = [], 0.0
    for word in text.split(" "):
        shapes = cases.line_of(word, way)
        out += moved(shapes, at)
        at += ends(shapes)[1] + 0.6
    return out


def picture(c):
    """The same as a picture, only the row of the sign: {w, h, grey, cap}."""
    of_font = c["by"] not in ("hand", "lines")
    way = 3 if c["way"] == 2 else c["way"]  # of the letters: the third way to write a 0 has a slash, as a diameter has
    if c["part"] == "text":
        text = in_row(c["text"], way)
        shapes = text
        if c["sign"]:
            sign, start, foot = with_text(c["place"], c["way"], ends(text)[1])
            shapes = [*sign, *moved(text, start, foot)]
    elif of_font:
        contours = contours_of(c)
        if c["near"]:
            right = max(u for k in contours for u, _ in k) + c["gap"]
            beside = faces.set_in("plain", "40")
            left = min(u for k in beside for u, _ in k)
            contours = [*contours, *([(u - left + right, v) for u, v in k] for k in beside)]
        return cases.printed(contours, c["name"], MM, False, False)
    else:
        sign = shapes_of(c["sign"], c["way"]) if c["sign"] else ()
        shapes = [*sign, *(moved(cases.line_of("40", way), ends(sign)[1] + c["gap"] if sign else 0) if c["near"] else ())]
    if c["by"] == "hand":
        return hand.on_paper(hand.by_hand(shapes, c["name"], c["trouble"]), c["name"], c["trouble"])
    return cases.printed(faces.widened(shapes, 0.05), c["name"], MM, False, False)
