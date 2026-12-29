"""The paper of the charts (#266): that of tests/sheets with real typefaces and ten kinds of strokes, with fractions, limits and frames as one piece of writing, and a
PDF of one page or of many. PDF after ISO 32000-1, written by hand as in tests/drawings/pen.py. Original code, no packages.
"""

import math
import zlib

import alphabet
import faces
from paper import CAP, Paper, around
from raster import Picture, roughened
from styles import Luck
from title import MARGIN, Title, frame

MM, INCH_K = 72 / 25.4, 72.0  # points for one of them
FORMS = {
    "text": "text with a table that names its letters", "no table": "text in a font that names no letter", "strokes": "each letter as strokes of a pen",
    "shapes": "each letter as filled shapes", "clean": "a clean picture", "rough": "a rough scan",
}
LOOK = {"signs": "text", "digits": 3, "letters": "font", "arrows": "fill", "arrow": 8.5, "spread": 0.17, "thin": 0.5, "strokes": False, "hand": None, "pen": 0.07}


def said(parts):
    """A piece of writing as one row of words."""
    if isinstance(parts, str):
        return parts
    kind, *of = parts
    if kind == "row":
        return "".join(map(said, of))
    return {"stack": "/".join, "bar": "/".join, "slant": "/".join, "box": "".join, "under": "".join, "frame": "|".join}[kind](of)


class Ink(Paper):
    """`font`: a typeface of faces.py, or one of the ten kinds of strokes; `form`: one of FORMS; `high`: how high a capital is, in mm."""

    def __init__(self, width, height, font="strokes, sans", form="text", high=2.5):
        super().__init__(width, height, {**LOOK, "size": round(high * MM / CAP, 3), "strokes": form in ("clean", "rough")})
        self.font, self.form, self.tags = font, form, {}  # `font` may change from box to box

    def wide(self, words, size=None):
        return sum(faces.far(c, self.font) for c in words) * (size or self.size)

    def text(self, x, y, words, size=None, turn=0):
        size, co, si = size or self.size, math.cos(math.radians(turn)), math.sin(math.radians(turn))
        if self.form in ("text", "no table"):
            for mine, some in faces.runs(words, self.font):  # a sign that the typeface does not have is written with another font
                tag = self.tags.setdefault(self.font if mine or self.font not in faces.REAL else faces.SIGNS, f"F{len(self.tags) + 2}")
                shown = "".join(f"{faces.code(c, self.font) if mine else alphabet.file.code(c):04X}" for c in some)
                large = size * (faces.grows(self.font) if mine else 1)
                self.out.append(f"BT /{tag} {large:.3f} Tf {co:.5f} {si:.5f} {-si:.5f} {co:.5f} {x:.3f} {y:.3f} Tm <{shown}> Tj ET")
                x, y = x + self.wide(some, size) * co, y + self.wide(some, size) * si
            return
        u = 0
        for c in words:
            on = lambda p: (x + (u + p[0]) * size * co - p[1] * size * si, y + (u + p[0]) * size * si + p[1] * size * co)
            if self.form == "strokes":
                for stroke in alphabet.strokes(c, self.font)[1]:
                    self.path([on(p) for p in stroke], alphabet.FONTS[self.font]["pen"] * size)
            elif c != " ":
                ways = [" ".join(f"{a:.3f} {b:.3f} {'l' if i else 'm'}" for i, (a, b) in enumerate(map(on, shape))) + " h" for shape in faces.shapes(c, self.font)]
                self.out.append(" ".join(ways) + " f")
            u += faces.far(c, self.font)

    def long(self, parts, size=None):
        """How long a piece of writing is."""
        size = size or self.size
        if isinstance(parts, str):
            return self.wide(parts, size)
        kind, *of = parts
        if kind == "row":
            return sum(self.long(p, size) for p in of)
        if kind == "stack":
            return max(self.wide(w, 0.8 * size) for w in of) + 0.15 * size
        if kind == "bar":
            return max(self.wide(w, 0.75 * size) for w in of) + 0.25 * size
        if kind == "slant":
            return sum(self.wide(w, 0.65 * size) for w in of) + 0.3 * size
        if kind == "frame":
            return sum(self.wide(w, size) + 0.7 * size for w in of)
        return self.wide(of[0], size) + (0.8 * size if kind == "box" else 0)

    def write(self, x, y, parts, size=None, turn=0):
        """Writes it from (x, y) on; gives the box around it, on the page."""
        size = size or self.size
        if isinstance(parts, str):
            return self.put(x, y, parts, size, turn)
        co, si = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        on = lambda u, v: (x + u * co - v * si, y + u * si + v * co)
        bar = lambda *ends: self.line(*on(*ends[0]), *on(*ends[1]), max(0.5, 0.05 * size))
        kind, *of = parts
        long, boxes = self.long(parts, size), []
        if kind == "row":
            u = 0
            for p in of:
                boxes.append(self.write(*on(u, 0), p, size, turn))
                u += self.long(p, size)
        elif kind in ("stack", "bar"):
            small = (0.8 if kind == "stack" else 0.75) * size
            room = 0.1 * size if kind == "stack" else 0.16 * size
            for words, v in zip(of, (CAP / 2 * size + room, CAP / 2 * size - room - CAP * small)):
                u = 0.07 * size if kind == "stack" else (long - self.wide(words, small)) / 2
                boxes.append(self.put(*on(u, v), words, small, turn))
            if kind == "bar":
                bar((0.03 * size, CAP / 2 * size), (long - 0.03 * size, CAP / 2 * size))
        elif kind == "slant":
            small, first = 0.65 * size, self.wide(of[0], 0.65 * size)
            boxes += [self.put(*on(0, 0.32 * size), of[0], small, turn), self.put(*on(first + 0.2 * size, -0.02 * size), of[1], small, turn)]
            bar((first - 0.12 * size, -0.05 * size), (first + 0.3 * size, 0.82 * size))
        elif kind == "under":
            boxes.append(self.put(x, y, of[0], size, turn))
            bar((0, -0.2 * size), (long, -0.2 * size))
        else:
            u, low, high = 0, -0.45 * size, 1.17 * size
            for words in of:
                step = self.long(("box", words), size) if kind == "box" else self.wide(words, size) + 0.7 * size
                boxes.append(self.put(*on(u + (step - self.wide(words, size)) / 2 + (0.08 * size if kind == "frame" else 0), 0), words, size, turn))
                for ends in (((u, low), (u + step, low)), ((u, high), (u + step, high)), ((u, low), (u, high)), ((u + step, low), (u + step, high))):
                    bar(*ends)
                u += step
            corners = [on(a, b) for a in (0, long) for b in (low, high)]
            boxes.append((min(p[0] for p in corners), min(p[1] for p in corners), max(p[0] for p in corners), max(p[1] for p in corners)))
        return around(*boxes)

    def titled(self, name, number, unit):
        """The frame, and a title block along a part of its lower edge; gives the height above which the sheet is free. The block is as high as the
        reader asks for to see it as one: only lines that lie away from the edge of the paper count for it."""
        said_ = [("TITLE", name.upper()), ("DWG NO", number), ("LETTERS", self.font.upper()), ("SCALE", "1:1"), ("UNITS", unit)]
        self.look |= {"border": 1.0, "zones": False, "block_letters": None}
        title = Title({"title": "strip", "angle": "third", "angle_symbol": False}, said_, 700 + 2 * MARGIN)
        title.row = title.body = title.high = 0.06 * self.height - MARGIN + 6
        frame(self, self.look)
        title.draw(self, self.width - MARGIN, MARGIN)
        return MARGIN + title.high

    def page(self, words):
        """What a page of a PDF needs: its size, what is drawn, its font or its picture. `words`: the luck of a rough scan."""
        if self.form not in ("clean", "rough"):
            return {"size": (self.width, self.height), "drawn": "\n".join(self.out), "fonts": {tag: (font, self.form == "text") for font, tag in self.tags.items()}}
        luck, rough = Luck(words), self.form == "rough"
        two, dpi = rough and luck.pick([True, False]), 150
        dots, turn = dpi / 72, math.radians(luck.between(-0.8, 0.8)) if rough else 0.0
        wide, high = round(self.width * dots), round(self.height * dots)
        a, b = dots * math.cos(turn), dots * math.sin(turn)
        e, f = wide / 2 - (a * self.width - b * self.height) / 2, high / 2 - (b * self.width + a * self.height) / 2
        place = lambda p: (a * p[0] - b * (self.height - p[1]) + e, b * p[0] + a * (self.height - p[1]) + f)
        done = Picture(wide, high, place, 1.5 if rough else 1.0).paint(self.out, dots)
        rows = roughened(done, words, luck, two) if rough else (bytes(255 - n for n in row) for row in done.ink)
        self.labels["picture"] = {"kind": "scan" if rough else "screenshot", "dots_per_inch": dpi, "width": wide, "height": high,
                                  "matrix": [round(n, 6) for n in (a, b, -b, a, e, f)]}
        return {"size": (self.width, self.height), "picture": (wide, high, b"".join(rows))}


def book(pages, pack=False):
    """A PDF of these pages. `pack`: smaller, for a person; else the same bytes on each computer."""
    objects, fonts = [b"<< /Type /Catalog /Pages 2 0 R >>", b""], {}

    def add(data):
        objects.append(data if isinstance(data, bytes) else data.encode("cp1252"))
        return len(objects)

    def stream(data, more=""):
        if pack:
            data, more = zlib.compress(data, 6), more + " /Filter /FlateDecode"
        return add(f"<< /Length {len(data)}{more} >>\nstream\n".encode() + data + b"\nendstream")

    kids = []
    for page in pages:
        wide, high = page["size"]
        if "picture" in page:
            w, h, dots = page["picture"]
            image = stream(dots, f" /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceGray /BitsPerComponent 8")
            has, drawn = f"/XObject << /Im0 {image} 0 R >>", f"q {wide} 0 0 {high} 0 0 cm /Im0 Do Q"
        else:
            for one in page["fonts"].values():
                if one in fonts:
                    continue
                (name, named), fonts[one] = one, len(objects) + 1
                if name in faces.REAL:
                    for head, data in faces.in_pdf(fonts[one], name, named):
                        add(head) if data is None else stream(data, head)
                else:
                    for o in alphabet.file.objects(fonts[one], name, None, named, named):
                        add(o)
            has, drawn = f"/Font << {' '.join(f'/{tag} {fonts[one]} 0 R' for tag, one in page['fonts'].items())} >>", page["drawn"]
        content = stream(drawn.encode("ascii"))
        kids.append(add(f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {wide:g} {high:g}] /Contents {content} 0 R /Resources << {has} >> >>"))
    objects[1] = f"<< /Type /Pages /Kids [{' '.join(f'{k} 0 R' for k in kids)}] /Count {len(kids)} >>".encode()
    data, places = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n", []
    for i, o in enumerate(objects, 1):
        places.append(len(data))
        data += f"{i} 0 obj\n".encode() + o + b"\nendobj\n"
    table = "".join(f"{p:010d} 00000 n \n" for p in places)
    return data + f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n{table}trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{len(data)}\n%%EOF\n".encode()
