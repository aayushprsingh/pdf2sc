# 189: The page saves a SolidCraft file

**Status:** on `main` since [#192](https://github.com/mkinney/pdf2sc/pull/192), for [#189](https://github.com/mkinney/pdf2sc/issues/189). What has no link to a decision below was the choice of that pull request. **Decided by the maintainer on 2026-12-28:** a hole without a word about its depth, on a part with one view, goes through and is marked "check this:". ([#207](https://github.com/mkinney/pdf2sc/pull/207)) On the same day the owner decided it for two and more views too ([#201](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8157722411)).

The person drops a PDF, answers what is missing, presses **Save for SolidCraft** and opens the file. No plugin is needed.

## What is accepted without a person's look

The same as when SolidCraft opens the PDF itself ([168](168-pdf-to-part.md#what-is-accepted-without-a-persons-look)): the sizes that the page has read make the part before anybody has confirmed them. What stands in for the look:

| What | What happens |
|---|---|
| a size that nobody has confirmed | its parameter begins with "not checked yet", and the page says it beside the button |
| a size with a doubt (`judge.js`) | its parameter begins with "check this:" and the reason. The page lists it, and a press opens it |
| a hole without a word about its depth, on a part with one view | it goes through, the page says so, and its size is marked "check this:". One view cannot show more |
| the same on a part with more views, when only the view of its end shows it for sure | the same, unless something speaks against it. Then it is a question or no part: [the rule](201-always-a-file.md#a-hole-that-only-the-view-of-its-end-shows) |
| the drill of a thread, when the note does not say it | the usual one, as in [62](62-tap-drill.md). The page lists it, and its size is marked "check this:" |
| a chamfer from a note such as `0.5 X 0.5`, which can be two sizes | it is used, and its size is marked "check this:" |
| what stands on the drawing and is not in the part: a note, a tolerance at no size, a line without a number, a scale that does not fit | a list above the button, open, also beside each question but the first one, for a missing unit. Names, dates and captions are left away, as in the importer |
| what the page did not find and took as usual | a list on the page, closed at first |

**What is asked, one question at a time:** the unit, when nothing on the drawing names it; the thickness of a part with one view; how the views stand, when it makes a difference; whether a hole goes through, when something on the drawing speaks against it; a place that no size gives, with a line on the drawing from where to where, and what its lines measure.

The page never says that the drawing does not say something: it can only say that it did not find it. When a text speaks of a thickness, the question repeats it, and the person types the number. It repeats the material too when that has a number in it, such as `12 PLATE`.

A hole that is deeper than the typed thickness makes no part: the page names both numbers, and opens the thickness first. One that is just as deep goes through, and is a size to check. This is the rule of [188](188-asked-in-solidcraft.md).

**What is drawn in the middle** is asked too, with one press. [90](90-what-follows.md) says that to look centered is nothing, and that stays: only the "yes" of the person puts the word `CENTERED` beside the size. **Changed later:** a single hole in the middle of its view is [put there and marked](201-assumed.md), and so is a length that only the lines give.

What is typed in a form and not kept yet is not passed over: the page asks before it takes an answer or saves. After an answer the focus is on the next question or on the line that says what the part is, never on a button, so that a key which is held down answers nothing.

The person's answers are ordinary sizes and words of the work. They stand in the list, can be changed there, and are in the `.json` file as well.

## One set of rules

What a part is, and which question is missing, is decided in `plugin/src/build` and `plugin/page/src/make.rs`. The page writes the answer into the work and asks again. The new crate `plugin/save` turns the plan into a file: it has no rule of its own, and a command line tool ([#138](https://github.com/mkinney/pdf2sc/issues/138)) can use it.

It uses the modules of the importer that make parameters, sketches and features out of a plan, by their path (`#[path]`), so there is one copy of them. A crate for both would be cleaner. It would have meant moving files that other pull requests change at the same time, so it is left for later.

## How the part is looked at

The plugin compares pictures of the finished part with the drawing, and the importer asks SolidCraft to build it. A web page has neither. What takes their place:

1. **The plan against the drawing**, on each save, as in the importer ([168](168-pdf-to-part.md#how-the-part-is-looked-at)): which edges each view would show, compared with the lines of the sheet. When that fails there is no part, and the file has [only its views and sizes](201-always-a-file.md).
2. **SolidCraft against the plan**, only in CI: [test_saved.py](../../tools/roundtrip/test_saved.py) opens the files that a browser saved, and compares volume, box and holes with school arithmetic. It changes each size, and saves the design again.

So a mistake of SolidCraft on one certain part would show only when the person opens it.

## The drawing in the file

It is a picture in the design, named `Original drawing (does not change)`, **hidden from the start**, and above its frame stands that it does not follow the part. That is the maintainer's decision for both ways ([a finished part comes alone](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8142565239), [the words on the sheet](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8142473969)). Whoever gets the file can see the drawing. The page says so after the save, and the name of the drawing's file is in it.

A sheet whose picture is larger than the 16 MB that SolidCraft takes, such as one with a photo behind it, gets a picture with fewer pixels.

## What counts as saved

The page cannot open a `.sc` again. The answers to its questions are in the part, so after the save the page can be closed without a word. What the person confirmed or changed in the steps is more than that: it counts as saved only with the `.json` file. The page says so, and asks before it is lost.

## The format

The page writes the format of SolidCraft 0.75.0, `solidcraft/104`: a ZIP with `container.json`, `document.json` and the picture. SolidCraft raises the number with its releases and rewrites older designs when it opens them. The steps from 99 to 104 are about things that we do not write (lofts, sheet metal, split faces and the like). So a newer SolidCraft should open our file, and an older one says that it needs an update. **Tried with 0.76.0:** it writes `solidcraft/105`, and opens our 104 with the same volume, box and holes. So the page still writes 104, which 0.75.0 opens too.

"Should" is not a proof, so test_saved.py opens our files with the version that CI installs. When that version is raised and cannot open them, the test fails; when it writes a newer number, the test says so.

Only the names and the meaning of the fields come from SolidCraft's source (Apache-2.0). No code of it is in here. The ZIP is written without compression by a few lines of our own: PNG is compressed already, and the rest is a few kilobytes.

## Left out

- The rule which texts are shown beside the button is in JavaScript (`web/page/unused.js`), because it looks at what the page's own reader found. It is the one of `reader/src/sizes/asides.rs` and goes with that reader ([#167](https://github.com/mkinney/pdf2sc/issues/167)).

- A picture of a flat part has its own list, and still saves the `.json` file for the plugin. Scans and photos have no lines, so no part comes from them; a clean picture has them ([#163](163-pictures.md)).
- A diameter that no size gives, and the views of one part out of several, are not asked yet: the page says why there is no part.
- Tolerances stand in the comments of the parameters, as with the importer.
