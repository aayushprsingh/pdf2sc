"""Puts pdf.js (Mozilla, Apache-2.0, https://mozilla.github.io/pdf.js/) and the font Arimo into the built page.

The build downloads one named release from the npm registry, checks its SHA-512 against the value
below, and takes only the named files. Not taken: pdf.sandbox and quickjs (they run the scripts that
a PDF can carry), the viewer, and its four Liberation Sans fonts, which are under the GPL (AGENTS.md).
pdf.js needs them for a PDF that names Helvetica or Arial without carrying it. In their place stands
Arimo (The Arimo Project Authors, SIL Open Font License 1.1), whose letters have the same widths: two
unchanged files of one commit of its repository, each with its SHA-512. Fonts, character maps and decoders go into one file, `engine.bin`,
so that the page has all of it before a drawing is opened and asks for nothing afterwards.
Original code, no packages. Usage: python3 -I web/vendor.py <cache folder> <built page>
"""

import base64
import hashlib
import json
import pathlib
import sys
import tarfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "scripts"))
from download import download  # noqa: E402

VERSION = "6.5.438"
URL = f"https://registry.npmjs.org/pdfjs-dist/-/pdfjs-dist-{VERSION}.tgz"
# The registry's own value: npm view pdfjs-dist@6.5.438 dist.integrity
SHA512 = "vg8Pw1x+AFKy4AMDvhuWl5cOYV8d698UoEANoFFhc79hqXDnZQqnOXoxw3HG907WHOg1JYOvLhP756boddFxpA=="
SCRIPTS = {"pdf.min.mjs": "legacy/build/pdf.min.mjs", "pdf.worker.min.mjs": "legacy/build/pdf.worker.min.mjs"}
ARIMO = "https://raw.githubusercontent.com/googlefonts/Arimo/22e482e2ce0ebb2e6f88ba49d029d60f558d5d67/"
FONTS = {
    "fonts/ttf/Arimo-Regular.ttf": "YM+p3PvmO22Aoavj1SdQFO2QVApuCH720GonTWmwsssB31DbeJ+Zd/qLwMbrb28jCrAFDK4MSzQsSPRk9DkHgg==",
    "fonts/ttf/Arimo-Bold.ttf": "VygcF7VSkuhfixBUre3TgE4jpHUhF/QPfej1LjgxYQttfMsR+3lic9Xuk+iFJHDnRvbOgKLN8VO3qtKSEiYEXA==",
    "OFL.txt": "ZGbH1+3qCVCjB8IfSACk3wLKaO6E/BpFFcxI8n/8tcUS62KouRgch/UlIh0XlJIIpOBQceJ084ooxar0kPfQDQ==",
}
# Text recognition for scans (#6): the core of tesseract.js and its English language data, unchanged. Not taken: its
# wrapper, which loads its parts from another site. npm view tesseract.js-core@7.0.0 dist.integrity, and the same for
# @tesseract.js-data/eng@1.0.0.
OCR = {
    "https://registry.npmjs.org/tesseract.js-core/-/tesseract.js-core-7.0.0.tgz": (
        "WnNH518NzmbSq9zgTPeoF8c+xmilS8rFIl1YKbk/ptuuc7p6cLNELNuPAzcmsYw450ca6bLa8j3t0VAtq435Vw==",
        {"tesseract-core-simd-lstm.js": "tesseract-core.mjs", "tesseract-core-simd-lstm.wasm": "core.wasm", "LICENSE": "LICENSE"}),
    "https://registry.npmjs.org/@tesseract.js-data/eng/-/eng-1.0.0.tgz": (
        "mbTumm6KQPUHyzTPQaF3ObXYnx0SqqfV2nabqFVQBwD6Kl7PhGSLSzOlfFTWy0P3BjghaSKA2W9GB19Jk+ZcTg==",
        {"4.0.0_best_int/eng.traineddata.gz": "eng.traineddata.gz"}),
}
# What is built into core.wasm besides Tesseract (naptha/tesseract.js-core at v7.0.0: third_party, and its compiler), each
# with its notice in web/notices. web/tests/licences.mjs looks for them in the file.
NOTICES = ("leptonica", "libpng", "libtiff", "zlib", "libjpeg", "libwebp", "giflib", "openlibm", "emscripten", "musl", "libcxx")
DATA_FOLDERS = ("cmaps/", "standard_fonts/Foxit")
DATA_FILES = ("wasm/jbig2.wasm", "wasm/openjpeg.wasm")
LICENCES = (
    "LICENSE", "cmaps/LICENSE", "standard_fonts/LICENSE_FOXIT",
    "wasm/LICENSE_JBIG2", "wasm/LICENSE_PDFJS_JBIG2", "wasm/LICENSE_OPENJPEG", "wasm/LICENSE_PDFJS_OPENJPEG",
)
MAX_BYTES = 32 * 1024 * 1024


def checksum(data):
    return base64.b64encode(hashlib.sha512(data).digest()).decode()


def fetched(cache, url, name, expected):
    """The file of this address, from the cache or once from the net, only with the right checksum."""
    file = cache / name
    if not file.exists():
        cache.mkdir(parents=True, exist_ok=True)
        data = download(url, MAX_BYTES)
        if checksum(data) != expected:
            sys.exit(f"{url}: not the file that this build expects (SHA-512)")
        file.write_bytes(data)
    if checksum(file.read_bytes()) != expected:
        sys.exit(f"{file.name} in the cache is not the file that this build expects (SHA-512); delete it")
    return file


def pack(files):
    """One file: the length of the index (4 bytes, little-endian), the index as JSON, then the data."""
    index, data = {}, b""
    for name, content in sorted(files.items()):
        index[name] = [len(data), len(content)]
        data += content
    head = json.dumps(index, separators=(",", ":")).encode()
    return len(head).to_bytes(4, "little") + head + data


def letters(cache, out):
    """The text recognition: its script, its other files in one, and what the licences have to say."""
    files, sums = {}, ""
    for url, (expected, wanted) in OCR.items():
        with tarfile.open(fetched(cache, url, url.rsplit("/", 1)[-1], expected), "r:gz") as tar:
            files |= {name: tar.extractfile(f"package/{source}").read() for source, name in wanted.items()}
        sums += f"{url}\nSHA-512: {expected}\n"
    (out / "tesseract-core.mjs").write_bytes(files.pop("tesseract-core.mjs"))
    licence = files.pop("LICENSE").decode()
    (out / "letters.bin").write_bytes(pack(files))
    text = (f"\n{'=' * 72}\nTesseract as WebAssembly (tesseract.js-core), Apache-2.0, and its English language data, both unchanged.\n"
            "The data is the package @tesseract.js-data/eng, whose package.json says MIT. It is an integer version of the data in\n"
            "https://github.com/tesseract-ocr/tessdata_best, which is under the Apache-2.0 licence, the same text as below.\n"
            f"{'=' * 72}\n{sums}\n{licence}")
    folder = pathlib.Path(__file__).parent / "notices"
    for name in NOTICES:
        text += f"\n{'=' * 72}\nIn Tesseract as WebAssembly: {(folder / f'{name}.txt').read_text(encoding='utf-8')}"
    return text


def rules():
    """What the rules of the plugin (web/rules.sh) carry inside: the notices of the plugin, which has the same parts and more."""
    line = "=" * 72
    text = (pathlib.Path(__file__).resolve().parent.parent / "plugin/THIRD-PARTY.txt").read_text(encoding="utf-8")
    return (f"\n{line}\nThe rules of the SolidCraft plugin as WebAssembly (rules.bin). They are the plugin's own code without its\n"
            f"interface to SolidCraft, so not all that follows is in them.\n{line}\n{text}")


def reader():
    """What the reader of PDFs (web/reader.sh) carries inside: the notices of the importer, which has the same parts and more."""
    line = "=" * 72
    text = (pathlib.Path(__file__).resolve().parent.parent / "plugin/importer/THIRD-PARTY.txt").read_text(encoding="utf-8")
    return (f"\n{line}\nThe reader of PDFs as WebAssembly (reader.bin). It is the reader of the pdf2sc importer without what builds\n"
            f"a part and paints a page, so not all that follows is in it.\n{line}\n{text}")


def main():
    cache, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
    with tarfile.open(fetched(cache, URL, f"pdfjs-dist-{VERSION}.tgz", SHA512), "r:gz") as tar:
        read = {m.name.removeprefix("package/"): tar.extractfile(m).read() for m in tar if m.isfile()}
    for name, source in SCRIPTS.items():
        (out / name).write_bytes(read[source])
    data = {n: c for n, c in read.items() if n in DATA_FILES or (n.startswith(DATA_FOLDERS) and "LICENSE" not in n)}
    fonts = {n: fetched(cache, ARIMO + n, f"arimo-{n.rsplit('/', 1)[-1]}", s).read_bytes() for n, s in FONTS.items()}
    data |= {f"standard_fonts/{n.rsplit('/', 1)[-1]}": c for n, c in fonts.items() if n.endswith(".ttf")}
    (out / "engine.bin").write_bytes(pack(data))
    parts = [
        f"This page contains files of pdf.js {VERSION} (pdfjs-dist), copyright Mozilla Foundation, unchanged.\n"
        f"Source: {URL}\nSHA-512: {SHA512}\n"
        "Its parts and their licences follow, and at the end the font Arimo with its own. pdf2sc itself is Apache-2.0, the same text as the first one.\n"
    ]
    parts += [f"\n{'=' * 72}\n{name}\n{'=' * 72}\n{read[name].decode('utf-8', 'replace')}" for name in LICENCES]
    sums = "".join(f"{ARIMO}{n}\nSHA-512: {s}\n" for n, s in FONTS.items())
    parts.append(f"\n{'=' * 72}\nArimo, two fonts, unchanged\n{'=' * 72}\n{sums}\n{fonts['OFL.txt'].decode()}")
    parts.append(letters(cache, out))
    parts.append(rules())
    parts.append(reader())
    (out / "licences.txt").write_text("".join(parts), encoding="utf-8")


if __name__ == "__main__":
    main()
