# 188: What the drawing does not say is asked in SolidCraft

**Status:** on `main` since [#195](https://github.com/mkinney/pdf2sc/pull/195). What the maintainer has decided has its link below: the hole on a sheet with one view, and that the part comes alone. Since then the owner has decided [what happens with a doubt](#one-drop-one-part). All else was the choice of that pull request. It is about points 2 and 4 of [#188](https://github.com/mkinney/pdf2sc/issues/188) and the first point of [#148](https://github.com/mkinney/pdf2sc/issues/148).

## What SolidCraft lets a plugin do

From its [plugins.md](https://github.com/tangency-labs/solidcraft/blob/v0.76.0/docs/plugins.md), the same in 0.75.0 and in 0.76.0:

| Wanted | Possible? |
|---|---|
| one plugin with the importer and the panel | **no:** "A runtime's entries are all commands, all importers or all exporters". A panel belongs to commands |
| an importer that comes back to a design that it opened, and builds there | **no.** It writes one new design and is done |
| an importer that asks before it opens a file, also after a drop or **File > Open** | **yes:** `"file_first": true` shows its form for the file that was chosen |
| a length in that form, in any unit | **yes:** `"unit": "mm"`. The person can type `3/8 in`, and the plugin gets mm |
| a form that asks only for what is missing on this drawing | **not with this reader.** What the form may read of a file is its first 64 KiB, for 0.5 seconds. The sizes of a sheet need the whole file |
| two importers in one plugin | **yes** |
| a button that shows and hides the original, for a plugin that opens a PDF | **no:** "Panels belong to command plugins; the importer world remains separate". So a row of the report says where the one eye is |

## One drop, one part

**Decided by the owner** in [#188](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8187397863): the part is built on the first drop, with every guess marked, and "Stop and tell me" stays as a choice. This replaces the older rule that a doubt is built over only after a yes of the person, for the importer. The [web page](201-asked.md) still asks, because it can.

The form has one field, **When something is missing or does not fit**, in place of four ticks:

- **Build it, and mark each guess.** This one is chosen at first. That stands in one place, `AT_FIRST` in [tried.rs](../../plugin/importer/src/tried.rs); a test holds plugin.json to it.
- **Stop and tell me.** No part, and the report says what is missing. What [201](201-assumed.md) lets the importer take without a question it takes here too, with its mark: one hole in the middle, equal rounds, one note for equal chamfers, up to 40 lengths.

**What "Build it" tries.** The way with the fewest of these steps wins. That and all that follows is proposed in the pull request that adds this part:

1. nothing beyond 201;
2. what is drawn in the middle stands there;
3. what is missing is measured, when the scale is proven;
4. it is one flat plate, as thick as its edge says;
5. one line that does not fit is left out;
6. when none of these gives a part because sizes contradict each other: the one size that its own lines speak against is left out. [Decided by the owner](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8200563031); [when it stays a question](301-outline.md#one-size-contradicts-the-others).

| | |
|---|---|
| the views make a part, and one flat plate would lose what another view shows | the part of the views, also when the plate needs fewer steps. The plate wins only when all other views show no more than its edge |
| two different parts with equally many steps, and neither loses anything | no part. The report says what each of the two would be |
| the thickness stands nowhere, or two numbers stand at the edge | it is asked for, as before: that is the size that matters most. When the views alone make no part, the first rows say why, and that with a thickness it is built as one flat plate, cut right through |
| the plate would hide a question: how deep a hole is, a number that nobody could read, how the views stand when another view shows more than the edge | no plate. The question stays |

The unit is no step of these: when only the way of writing numbers says it, it is taken for each of them, and [marked](187-unit-from-the-sheet.md#the-unit).

**How the part says it:**

- The name of the design begins with `CHECK: `, also when only one size is doubtful or something was assumed that has a row, such as the projection from its symbol, one of two units, or [a view a little out of line](102-one-part-of-a-sheet.md) that was set in line.
- So does the name of a part that lacks what a text of the sheet asks for, a hole, a keyway or a chamfer, also when nothing had to be guessed ([decided](https://github.com/mkinney/pdf2sc/pull/263#issuecomment-8191172412)). `PAINT GRAY`, or a plain `BREAK SHARP EDGES`, does not count.
- The first line says what was taken: "Built as one flat plate, 10 mm thick. The view from the right shows lines that do not fit this." The same stands in the first rows.
- Each assumed size says "?? check this:" and why in **Parameters**. A plate says it at its thickness.
- What was only left out as text is one row behind all others. It says how many of them can be about the shape, and names the one when there is only one. A text with a number and no word that is known is pointed out too.

**What can go wrong:** a part that is wrong, with its marks. A note can ask for a hole that no view shows: then the part has none. Its name begins with `CHECK: `, and the last row of the report speaks of that text. The words for a shape are a list ([speaks.rs](../../reader/src/sizes/speaks.rs)): one that is not in it gives no `CHECK: `. Nobody should cut metal from a part named `CHECK:` before the rows of the report are looked at.

**Cost to change back:** one constant, the default in plugin.json, and the texts that say what happens at first.

## What was chosen

**One plugin, `pdf2sc`, and it is the importer.** Open the PDF, type the thickness, press **Open**.

1. The form has a thickness, [one choice for all that is missing or does not fit](#one-drop-one-part), **What to do with the sizes** and the **Unit** of [187](187-unit-from-the-sheet.md). When the drawing says everything, the person presses **Open** at once. [What the fields are called, and in which order](#the-form).
2. Without an answer that the part needs there is no part. The first line of the report says which one, and to open the PDF again. All that is missing is named at once.
3. When an answer would not help, the report gives the real reason, so nobody types a thickness for nothing.
4. A thickness that the drawing itself or the saved file has is not replaced by the typed one. The report says that the typed one was not used, also when there is no part. One that is only for reference does not count, so it is asked. A typed one that is used has a row of its own, because it can be left over from another drawing.
5. The file that the web page saved opens with the same plugin, through a second entry in the **Plugins** menu. It has the same two fields, and the field **Views of the part**. A flat part whose outline goes by angles is asked for its thickness too.

**In the middle** is taken because the test plate needs it. Nothing on [that sheet](../../tests/drawings/01-plate.pdf) says that its large hole and its rows of holes are in the middle, and [90](90-what-follows.md) forbids to take that from the look of it without a word. It was a tick of its own; now it is one of the guesses that are marked. A single hole in the middle of its view is [put there and marked](201-assumed.md) with either choice, when the lines of the sheet can be trusted.

**Proposed** for [#201](https://github.com/mkinney/pdf2sc/issues/201): the same answer is also for the radius of a round at an edge that is no whole circle. Such a round is seldom in the middle both ways, so the answer, or the word `CENTERED` beside the radius, counts for each way in which it is drawn so. When that is none, it is a question. Each such size is marked. It counts also on a sheet that says `DO NOT SCALE`, because nothing is measured.

**A hole on a sheet with one view goes through** when nothing beside its size says how deep it is, because one view cannot show a depth. It is not taken for sure: the size is marked "check this", and the report asks "does it go through?". **Decided by the maintainer on 2026-12-28:** a hole without a word about its depth, on a part with one view, goes through and is marked "check this:". ([#207](https://github.com/mkinney/pdf2sc/pull/207)) The other choice was no part until somebody says that the hole goes through. A flat part from a picture is still asked, as [31](31-outline-to-part.md) says. So is a hole when a text of the sheet [speaks of a depth](201-always-a-file.md#a-hole-that-only-the-view-of-its-end-shows).

**The depth of a hole has to fit into the thickness.** No view shows it, so the two numbers are compared:

| Depth of the hole | What happens |
|---|---|
| more than the thickness | no part. The report names both numbers, because one of them is wrong |
| the same | the hole goes through, and the report asks "does it go through?": a drawing hardly says a depth then |
| less | a hole with a floor |

The same is asked of a sheet with more views. Before, a hole that was too deep was built as one that goes through, without a word, when no dashed line showed its floor.

## The form

On `main` since [#247](https://github.com/mkinney/pdf2sc/pull/247), for [#211](https://github.com/mkinney/pdf2sc/issues/211).

SolidCraft 0.76.0 can show fields in the order in which a plugin declares them (`"x-solidcraft-field-order": "declared"`), but not in a form for a chosen file: there it sorts them by their internal names. So the names are chosen to sort right, and the order is declared too, for the day when SolidCraft keeps it:

| Internal name | What a person reads |
|---|---|
| | **Leave these as they are, unless a report tells you** |
| `how_thick` | Thickness, if the drawing lacks it |
| `if_missing` | When something is missing or does not fit |
| | **For each drawing** |
| `then` | What to do with the sizes |
| `unit` | Unit |

A new field needs a name that sorts to its place; a test in `plugin/importer/src/form_tests.rs` says so. `how_thick` was `thickness`, and `if_missing` takes the place of the ticks `is_flat_plate`, `measure`, `middle` and `odd_line`. A script that opens a drawing by `solidcraft-cli` with an old name is refused by SolidCraft, which names the field. What **Remember these options** kept under an old name is dropped by SolidCraft itself, before the plugin is asked: then the choice is the one at first.

## The part comes alone

As [the issue asks](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8142565239), a finished part is shown alone, and the original drawing is in the design, hidden. It is one picture, so [one eye](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8142528017) in the browser shows it, under **Canvases**.

- **The lines of the sheet are left out when there is a part.** They would be a sketch, and SolidCraft lists sketches in another folder, with an eye of their own. When no picture can be made, the lines are there in its place, also hidden.
- Without a part the sheet and its lines are shown, because then the person draws with them.
- The picture has [a line above the sheet](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8142473969) that says that it is the original and does not follow the part. It covers nothing of the drawing. Its words, color and place stand only in `plugin/src/mark.rs`, so that the web page ([#189](https://github.com/mkinney/pdf2sc/issues/189)) can use the same.

## What a person loses against the plugin with the panel

- the table in which single sizes are ticked or renamed before the build. Sizes are changed in **Parameters** afterwards;
- building into a design that is open, and new sizes for parameters that are there. An import is always a new design;
- tolerances as dimensions of a sketch. They stand in the comments of the parameters;
- the comparison of pictures of the part with the drawing. The importer has [two other looks](168-pdf-to-part.md#how-the-part-is-looked-at).

The source of the plugin with the panel stays for now: its tests and the web page use the same rules.

## The id, and who has what installed

The id stays `pdf2sc-open`, and only the name that people see becomes `pdf2sc`.

| Installed today | What happens |
|---|---|
| `pdf2sc-open` from CI | the new file takes its place |
| `pdf2sc` 0.1.0, the release | SolidCraft offers no update, because the id is another one. It keeps working, and opens no PDF. The person removes it by hand |
| both | the first is replaced, the second stays until it is removed. **Never two that open a PDF** |

With the id `pdf2sc` it would be the other way round: 0.1.0 gets its update, and who has `pdf2sc-open` from CI has two that open a PDF until one is removed.

## Open, for the owner

**The id and the release.** [166](166-open-a-pdf.md#open-how-it-is-released) leaves to the owner how the importer is released. With one plugin its second way is possible: the importer becomes the plugin of this repository. Nothing about releases is changed here, and the release job still packs the plugin with the panel.

## Dropped

- **Two plugins, where the importer leaves the sizes and the panel builds.** The person would need both, and one more step.
- **The panel plugin reads the PDF.** It could ask and build in an open design. But **File > Open** and a drop go to importers only, and a command gets a file only after a right to a folder.
- **A thickness that is assumed,** and a question afterwards. That is a silent guess in the size that matters most.
