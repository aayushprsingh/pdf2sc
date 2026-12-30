"""The tiny sheets of finish.py to look at (#311), into target/signs: all pictures in one, and each PDF that has these words in its name.
Usage: python3 tests/signs/finish_look.py [words of a name]     Original code, no packages.
"""

import re
import sys

import finish_cases
import finish_page
import fonts
import hand
import paint


def main():
    words = sys.argv[1] if len(sys.argv) > 1 else ""
    chosen = [c for c in finish_cases.every() if words in c["name"]]
    out = fonts.ROOT / "target/signs"
    out.mkdir(parents=True, exist_ok=True)
    pictures = [finish_page.picture(c) for c in chosen if c["door"] == "picture"]
    rows = [hand.beside(pictures[i:i + 8]) for i in range(0, len(pictures), 8)]
    if rows:
        wide = max(w for w, _, _ in rows)
        grey = b"".join(g[y * w:(y + 1) * w].ljust(wide, b"\xff") for w, h, g in rows for y in range(h))
        (out / "finish.png").write_bytes(paint.png(wide, len(grey) // wide, grey))
    for c in chosen if words else ():
        if c["door"] == "pdf":
            (out / (re.sub(r"\W+", "-", c["name"]) + ".pdf")).write_bytes(finish_page.pdf(c))


if __name__ == "__main__":
    main()
