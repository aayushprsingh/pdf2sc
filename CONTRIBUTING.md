# Contributing to pdf2sc

Thank you. pdf2sc is an alpha, and help of every kind is welcome, not only code: see [How you can help](README.md#how-you-can-help). The full rules are in [AGENTS.md](AGENTS.md); they hold for people and for agents.

## From the clone to the first green test

You need Git, Python 3 and Node 22 or later. The build downloads pdf.js, the text recognition and two fonts, and checks each file. If you have Rust, it needs `rustup target add wasm32-unknown-unknown` once; without Rust the page only cannot say what the plugin builds.

```sh
git clone https://github.com/mkinney/pdf2sc.git
cd pdf2sc
python3 scripts/check.py
sh web/build.sh
node web/tests/reading.mjs target/web-page target/drawings
```

The first check says `repository rules: ok`. The last command prints tables: how many sizes of our test drawings the page reads right, wrong and not at all. It is green when it ends without an error.

**The plugin** needs Rust 1.95 or later, and no SolidCraft for these tests:

```sh
cd plugin
cargo test
```

## Where things are

The reader moves from JavaScript to Rust ([why](docs/decisions/163-rust-first.md)). A fix in `web/page/read*.js` is still welcome: add a drawing with its right sizes as the test, because the Rust version must pass it too. Draw it in [tests/drawings/make.py](tests/drawings/make.py), which also writes the right sizes to `truth.json`, and run `python3 -I tests/drawings/make.py` and then `node web/tests/reading.mjs target/web-page target/drawings`. CI compares the two: when your fix makes a new difference, change the rule in `reader/src/sizes/` too, or [put the difference on the list](docs/decisions/167-sizes-in-rust.md#the-comparison). A whole new kind of thing to read (say, weld symbols) waits for Rust: ask in the issue first.

| You want to change | Look in | Test it with |
|---|---|---|
| how a PDF is read | `web/page/read*.js`, [how it reads](docs/reading.md) | `node web/tests/<name>.mjs target/web-page`, after `sh web/build.sh` |
| how a scan is read | `web/page/scan*.js` | `node web/tests/scans.mjs target/web-page target/smoke google-chrome 0 -v` (needs Chrome) |
| the web page | `web/page/`, [the page](docs/web-page.md#build-and-test) | `node web/tests/all.mjs target/web-page target/smoke` (needs Chrome, takes long) |
| how a PDF is read in Rust | `reader/`, [why there are two readers for now](docs/decisions/166-open-a-pdf.md) | `cargo test --workspace --all-features` |
| which sizes the Rust reader finds | `reader/src/sizes/`, [what it finds](docs/decisions/167-sizes-in-rust.md) | the same, and `node web/tests/sizes.mjs` (how: at its top) |
| what a text means, without a drawing | `reader/src/sizes/`, the rows in [tests/meaning](tests/meaning/README.md) | `cargo test -p pdf2sc-reader --test meaning` |
| how a PDF opens in SolidCraft | `plugin/importer/`, [the importer](docs/plugin.md#the-importer-a-pdf-opens-in-solidcraft) | `cargo test --workspace --all-features` |
| what "Save for SolidCraft" asks and writes | `plugin/page/src/make.rs`, `plugin/save/`, `web/page/make.js`, [why](docs/decisions/189-page-saves-sc.md) | `cargo test --workspace` in `plugin/` |
| what the plugin builds | `plugin/src/build/`, [the plugin](docs/plugin.md#build-and-test) | `cargo test --workspace` in `plugin/` |

If Chrome has another name on your computer, give its path in the place of `google-chrome`. You do not have to run everything: each pull request runs all tests. One that changes only text that no program reads, such as this file, gets a check of the repository rules and no more ([the list](scripts/text_only.py)).

## A pull request

- Take an issue with [good first issue](https://github.com/mkinney/pdf2sc/labels/good%20first%20issue) or [help wanted](https://github.com/mkinney/pdf2sc/labels/help%20wanted), and say in it that you are on it. For something larger, ask first.
- One issue, one pull request; `Fixes #N` or `Refs #N` in the body.
- Write a test that fails before your change. Someone who did not write the change reviews it.
- Never a silent guess: what is not clear on a drawing is a question to the person.

## Drawings

- **A test drawing helps a lot:** one part, two or three views, all dimensions, in the public domain or under a licence that allows sharing. [Use this form](https://github.com/mkinney/pdf2sc/issues/new?template=test-drawing.yml), and say where it comes from (book, page, link).
- **Never attach** a customer's drawing, a page of a book or magazine under copyright, or anything that you may not share. Describe it, or draw a small one with the same fault.

A contribution is licensed under Apache-2.0, as section 5 of the [LICENSE](LICENSE) says.
