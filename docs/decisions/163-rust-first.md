# 163: Rust first, one library that reads

**Status:** accepted, 2026-12-27.

**Chosen:** the reading of a drawing (lines and texts of the PDF, the rules that find the sizes, the doubts) moves into one Rust library. The SolidCraft plugin, the web page and a command line tool use the same one.

**Why**

- A person wants to open a drawing in SolidCraft and get the part, without a web page in between ([#163](https://github.com/mkinney/pdf2sc/issues/163)). A SolidCraft plugin is WebAssembly and cannot run the page's JavaScript.
- Two readers in two languages would drift apart, and then the same drawing gives two answers.
- A trial showed that it can be done: a PDF reader in Rust (hayro, MIT or Apache-2.0) found nearly the same lines and texts as the page, and with them the page's own rules gave the same sizes on 304 test PDFs (the 19 in `tests/drawings`, `tests/made` and `tests/public`, and 285 made by `make.py --styles`). The ten in `tests/old-us-sheets` are not among these 304; `web/tests/readers.mjs` compares them too, in CI, since the reader is in the repository (#166). SolidCraft 0.75.0 opened two PDFs through it. The rules themselves are not in Rust yet, and the trial did not port the check for hidden text, which must come before a release (#166).

**Order:** the PDF reader and the importer ([#166](https://github.com/mkinney/pdf2sc/issues/166)), then the rules for the sizes ([#167](https://github.com/mkinney/pdf2sc/issues/167)), in several pull requests. Each compares the Rust answer with the page's on all test drawings.

**What stays**

- JavaScript: buttons, painting and the camera of the page.
- Python: the tools that make test drawings and compare the result. They judge the reader, so they share no code with it.
- Scans, for now: the text reader in Rust that was tried (ocrs) invented 18 sizes on five bad scans where the page's (Tesseract) invented 1. The five are drawings 01, 03, 04, 08 and 15 of `tests/drawings`, painted and made worse with `web/tests/scan-worse.mjs`; the program that compared them is not in the repository, so nobody else can repeat it yet. For the plugin this has changed: [pictures in Rust](163-pictures-in-rust.md).

**Done:** the importer reads with the library, and since [#303](https://github.com/mkinney/pdf2sc/issues/303) the page does too, for a PDF. The rules in `web/page/read*.js` stay as long as scans need them.

**Dropped:** to keep both readers for good; to run the JavaScript inside the plugin with an engine of its own; to rewrite the Python tools.
