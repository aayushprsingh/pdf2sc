# pdf2sc: from a shop drawing to a SolidCraft part

**Alpha: an early version, to try out and to help with.** pdf2sc reads the sizes on a shop drawing, asks for what is missing, and makes a part for [SolidCraft](https://solidcraft.io), with sizes that you can check and change.

- **The web page:** [open it and drop a drawing](https://labs.craftydevs.org/pdf2sc/). Nothing is uploaded. From a PDF of a CAD program it saves [a SolidCraft file](docs/web-page.md#a-pdf-from-the-drawing-to-the-part) with the part; that needs SolidCraft 0.75.0 or newer, and no plugin.
- **The plugin for SolidCraft**, to build into a design that you have already: [how to install it](docs/plugin.md#install-update-remove). It takes the file that the page saves, and needs SolidCraft 0.75.0 or newer.

**A wrong part is possible: check each size and the finished part against the drawing before anybody cuts metal.**

[![The page with a drawing of a plate: nine sizes are read and marked, none is confirmed yet](docs/page.png)](https://labs.craftydevs.org/pdf2sc/)

## Works today

- **Reading a clean PDF from a CAD program.** On drawings that our own program made of simple parts, [1484 of 1488 sizes](docs/results.md#the-score) were right. They all have one style.
- **Reading a clean printed scan, with your eyes on it.** On clean scans that we made of our own drawings, [about nine of ten sizes](docs/decisions/5-scans.md) were right, and each wrong one was marked. You confirm every size of a scan one by one.
- **Correcting.** You can change every value. The plugin builds [only with sizes that you confirmed](docs/plugin.md#what-it-builds). The SolidCraft file of the web page takes the others too, and each of them says there that [nobody has checked it](docs/web-page.md#a-pdf-from-the-drawing-to-the-part).
- **Named sizes in SolidCraft.** Each confirmed size can become a parameter such as `plate_length`.
- **Building simple plates, brackets and turned parts** from a CAD PDF. With the plugin 0.1.0 all 42 parts of our own test came out the same as the original. With the version after it, which is not released, it is [40 of the 42](docs/results.md#what-the-questions-cost): the other two, plain plates in two views, are a question.
- **Building one flat part from a clean picture**, such as a screenshot: straight edges and round holes that go through. You look at each size and type the thickness ([how](docs/web-page.md#a-picture-of-a-flat-part)). It was tried only on pictures that our own tests paint. **The plugin 0.1.0 cannot do this yet:** it needs the version after it, which is not released.

## Does not work yet

- **Most real drawings.** On drawings of other people, about half of the sizes are right without a question today, and most of these drawings do not become a part yet. Those drawings are private, so nobody else can check this. A frequent reason: [a hole that is seen only from the side](https://github.com/mkinney/pdf2sc/issues/105). **The plugin 0.1.0 also refuses** [several parts on one sheet](https://github.com/mkinney/pdf2sc/issues/102) and does not use [a chamfer given as a note](https://github.com/mkinney/pdf2sc/issues/104). The version after it, which is not released, lets you choose the views of one part, and uses a note such as `2 X 45°`.
- **Known fault in 0.1.0: a wrong part without a word.** A thin three-cornered bar is built as a full square bar, with twice its volume ([#78](https://github.com/mkinney/pdf2sc/issues/78); repaired after 0.1.0, with [#86](https://github.com/mkinney/pdf2sc/pull/86)).
- **Building from any other scan or photo.** Its sizes can become parameters, but [no part is built](docs/plugin.md#what-it-builds).
- **Handwriting and small hand lettering.** On two sheets of a US Navy book, [6 of 32 sizes](docs/decisions/5-scans.md) were right.
- **Pockets, pipe threads, angles that the shape needs** ([#74](https://github.com/mkinney/pdf2sc/issues/74)). Threads are never cut: the hole gets the size of the drill. **The plugin 0.1.0 also refuses** a thread that does not go through. The version after it, which is not released, builds its hole when the note says how deep it is.
- **Tolerance frames (GD&T)** ([#56](https://github.com/mkinney/pdf2sc/issues/56)). The page shows them, with a `?` at what it could not read for sure. They are not saved, and not used for the part.
- **A file with several sheets as several parts** ([#37](https://github.com/mkinney/pdf2sc/issues/37)).
- **A full test in SolidCraft's window.** The tests that run with each change use the command line. A few drawings were opened by hand in the window: [what was tried there, and what not](docs/plugin.md#not-tested).

When the plugin does not understand a drawing, it is meant to say why and build nothing. [All numbers, and what may still go wrong](docs/results.md).

## How you can help

- **You have a drawing that fails?** [Tell us what went wrong](https://github.com/mkinney/pdf2sc/issues/new?template=drawing-failed.yml). Attach it only if everybody may have it. Else describe it, or draw a small one with the same fault.
- **You are a machinist and know how drawings are read?** [Tell us](https://github.com/mkinney/pdf2sc/issues/new?template=drawing-failed.yml) where the page reads one in a way that no shop would. Some [open issues](https://github.com/mkinney/pdf2sc/issues) need your knowledge before any code, such as [how deep to drill for a thread](https://github.com/mkinney/pdf2sc/issues/74) when the sheet does not say it.
- **You write programs?** [From the clone to the first green test](CONTRIBUTING.md) is a few lines. Then take a [good first issue](https://github.com/mkinney/pdf2sc/labels/good%20first%20issue), or one where [help is wanted](https://github.com/mkinney/pdf2sc/labels/help%20wanted).
- **You already have a piece of this?** A reader for GD&T, a set of free drawings with their models, fonts of old drawings, a better way to find dimension lines: [tell us, even if it is not finished](https://github.com/mkinney/pdf2sc/issues/new?template=something-that-fits.yml).

## More about the plugin

The [plugin for SolidCraft](docs/plugin.md) makes the sizes that you confirmed on the page named parameters of your design, and builds simple plates, brackets and turned parts from them, and after 0.1.0 also flat parts from a picture. It says before what it will build, and refuses what it does not understand. The first release is 0.1.0, an alpha. In SolidCraft open **Preferences > Plugins**, press **Install from URL…** and paste `mkinney/pdf2sc`: [all steps](docs/plugin.md#install-update-remove). After 0.1.0, a plain plate needs a third view or a hole that goes through: two views with only straight sides would also fit a wedge.

## What it should do

1. Take a scan or a PDF of a drawing of **one part** with two or three views.
2. Show **what it read**: each dimension, marked on the drawing, how sure it is, and what is missing or does not add up.
3. **You** confirm or correct. Nothing is built from a guess that you did not see.
4. Write a SolidCraft design with plain names for the sizes, so that you can change them later.

It starts with plates, brackets and turned parts. Whole machines, free curves and hand sketches are not the goal.

## Where it was tested

By programs, without a window, on 2026-12-29 and again with each change:

| | Tested with | How |
|---|---|---|
| Plugin | SolidCraft 0.76.0 on Linux (Ubuntu 26.04) | all tests |
| Plugin | SolidCraft 0.76.0 on Windows (Server 2025) and macOS 26 (Apple silicon) | installed, used, removed; one part is built and is the same as on Linux |
| Page | Chrome 159 | all tests |
| Page | Firefox 162 and WebKit 27.2, the engine of Safari, on Linux, as large as a desktop and as a phone | a drawing is opened, read, confirmed, saved and opened again; one scan, as large as a desktop only |

Not tested by these programs: the window of SolidCraft, Safari itself, a real phone, Windows 11, a Mac with an Intel processor.

## Is your PDF from a CAD program?

Then its lines and texts are still in the file, and the page can read the sizes. If you only need the lines, you may not need this: the free plugin [PDF to DXF for SolidCraft](https://github.com/NorthwestNosmo/solidcraft-pdf-to-dxf) opens such a drawing as a sketch in true size. It is not ours, and pdf2sc does not repeat it.

## Rules

Built clean room: no code, files or output of other CAD programs, and only drawings that may be shared ([AGENTS.md](AGENTS.md)). Independent of Tangency Labs, the makers of SolidCraft. Licence: Apache-2.0. The test drawings that are not ours are not under it: [tests/README.md](tests/README.md) names the source and the licence of each.
