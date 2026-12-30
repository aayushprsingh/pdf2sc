# 166: A PDF opens in SolidCraft

**Status:** proposed in the pull request that adds this file. [188](188-asked-in-solidcraft.md) proposes that the importer becomes the one plugin.

## Where it stands

| Folder | What it is |
|---|---|
| `reader/` | the library that [Rust first](163-rust-first.md) asks for. It reads one page of a PDF: texts, lines, arcs, filled shapes. It knows nothing of SolidCraft. The rules for the sizes ([#167](https://github.com/mkinney/pdf2sc/issues/167)) go into it |
| `plugin/importer/` | a second SolidCraft plugin, `pdf2sc-open`: it writes a new design with the sheet as a picture and its lines as a sketch |

Both are in one Cargo workspace. `plugin/`, the plugin that is released, keeps its own lock file, so nothing in it changes.

**A second plugin, because SolidCraft asks for it:** "A runtime's entries are all commands, all importers or all exporters" ([plugins.md of 0.75.0](https://github.com/tangency-labs/solidcraft/blob/v0.75.0/docs/plugins.md), "One kind per plugin").

## What a person does not see is not read

The rule is that of `web/page/in-sight.js`: a text on a layer that is off, without paint, clipped away or beside the page is left out, and a text that is drawn twice is read once. When only a part of a text can be seen, a layer goes by an expression, or a soft mask lies over the text, it is marked `unsure`, and #167 must not call its size sure.

Lines, arcs and filled shapes go by the same rule. A line that is seen in part ends where it is cut. The reader counts those that may be hidden, and those that end at no place on any sheet; the importer then says that some lines may not be right.

**Not covered:** white text and lines on white paper, and what lies under a filled shape. The page does not see these either. A clip path that is no rectangle counts as the box around it. A layer that is switched off for viewing only by its usage (`/AS`, `/ViewState /OFF`) is read as one that is on, here, in the picture and on the page.

## The size of the sheet

It is that of the paper: `UserUnit` counts. A page whose `UserUnit` is no number above zero is refused.

## What takes too long is refused before it is read

hayro reads and unpacks to the end and cannot be stopped. So `reader/src/packed.rs` finds each packed part before hayro opens the file, and `reader/src/unpack.rs` measures it behind all its filters, without keeping what comes out. `reader/src/work.rs` goes through the page, and through the comments that are painted on it, and only counts. The limits: 256 MB for one part, 2 GB for all that the filters of the file read and give together, where the start of each filter counts as 16 KB, 64 MB for all that the page draws, with a form counted each time that it is drawn, and 10,000 forms, masks, patterns, pictures and parts of the page. The groups of objects of a file may have 12 MB together, because hayro keeps them as long as the file is open. All test drawings stay within them. A picture on the page may have 84 million pixels, about what an A3 sheet has at 650 dots to the inch. A page with a larger one is refused with a sentence of its own, unless it is only a scan: then that is said. Not all that the painting costs is counted yet: a picture in color needs more memory for each pixel than one in black and white.

**The picture of the sheet** has at most 16.8 million pixels (64 MiB), and half as many when it has to be turned, because it is there twice then. SolidCraft gives a plugin 128 MiB for everything. Up to A1 it keeps two pixels for each point, and an A0 sheet gets 1.4. Measured in the plugin's own memory, with made-up sheets (#301): A0 with 300 lines took 128 MiB before and takes 69, A0 with 8000 lines and 1500 texts took 164 and takes 103. `solidcraft-cli` 0.76.0 does not hold a plugin to the memory that its `plugin.json` names, so a test there does not show when it is too much.

Refused too, because nobody can say before how long the part becomes: a predictor in a filter that has another unpacking filter behind it, filters that stand in an object of their own, and more than eight filters for one part. The format allows all of these, so the person is told to save the PDF again with another program. **Not covered:** a file that is protected without a password. Its parts can be measured only after hayro has opened it, so a group of objects in it is unpacked before.

A damaged file has parts that hayro finds only while it mends the file. To look for them, each sign that begins a dictionary is tried, also one that stands in packed data by chance. To find where a part ends, its `/Length` is tried, and when that is wrong the end is looked for. All that is read for this counts, whether it helps or not. When that takes too long, the file is refused as damaged, with that sentence.

## A page that is damaged

hayro stops at a path that it cannot read and says nothing, so what is drawn behind it is missing, in the lines and texts and in the picture. The reader puts a mark behind the content and sees whether hayro gets there. Packed content can be damaged too: hayro gives what it had up to there, or leaves the piece out. So the measuring also says whether each filter came to the end that its data name. The same holds for a group of objects, whatever page the lost ones belong to. A piece of the page, a form or a picture that is not in the file is left out without a word too, so the reader looks for each. If anything of this is missing, the drawing opens, and the report says that lines or numbers may be missing.

flate2 (MIT or Apache-2.0) is named as a dependency for the measuring. hayro's own pictures needed it already, so the plugin gets no new crate.

The page uses this library too, since [#303](https://github.com/mkinney/pdf2sc/issues/303). The rule that it had before is in `web/tests/old-reader/`, and `web/tests/readers.mjs` compares the two on the test drawings in CI.

## hayro, and its licences

[hayro](https://github.com/LaurenzV/hayro) reads and paints the PDF. It is all Rust, so it runs inside a plugin, and it is under MIT or Apache-2.0. What comes along with it asks for more than those two:

| Licence | For what |
|---|---|
| BSD-3-Clause | brotli's helpers; the fonts that stand in for missing ones (PDFium); the character maps (Adobe) |
| Zlib | foldhash |
| Unicode-3.0 | tables of characters |
| CC0-1.0 | color profiles |

None of them is copyleft. The first three ask that their notice comes along: it is in `plugin/importer/THIRD-PARTY.txt`, and `plugin/ci/notices.py` checks the crates in CI. The fonts, maps and profiles are not crates, so a person has to look at them again at each new version of hayro.

## Which way #168 should go

**Recommended: the importer itself builds the part.** One drop gives one design with the sheet, the parameters and the part.

- An importer has no commands, but it does not need them: it writes the whole design file, so sketches, features and parameters can stand in it.
- What to build is decided in `plugin/src/build`, which gives a plan and calls no command. Only the last step, which makes the features, needs a second form that writes them into the file. For that, the exports of the present plugin have to go behind a Cargo feature.
- The present plugin measures the part that it built. An importer can do so with `evaluate@0.2`: SolidCraft opens the file in a private session, and the importer measures there before it hands the design over. If the part does not fit the drawing, the design has only the sheet, and one sentence says why.
- "Never in a design that already holds something" holds by itself: an import is always a new design.

**What is not known yet:** whether `evaluate@0.2` can do each measurement that `plugin/src` makes today. #168 has to try that first. "Review first" also has no place in an importer that was found so far.

**Dropped:** the importer leaves the sizes in the design, and the present plugin builds from them. A person would need both plugins and one more click, and two versions would have to fit each other.

## Open: how it is released

"Install from URL" takes a repository only when its release has **exactly one** plugin `.zip` (same page, "Installing"). With two in one release, the installation that works today would stop. **So this pull request releases nothing.** The owner has to choose before the next release:

1. The importer gets a repository of its own for its releases. Both plugins can be installed and updated.
2. The importer becomes the one plugin of this repository. Who has `pdf2sc` 0.1.0 gets no update, because the id is another one, and the way over the web page's file ends or needs a new place.

The first one breaks nothing for anybody, so it is the recommendation.
