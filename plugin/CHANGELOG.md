# Changes of the SolidCraft plugin

The part of a version is also the text of its release. Before a version is tagged, its date takes the place of "not released".

## The next version - not released

- Builds a flat part from a picture too: one outline of straight edges with round holes that go through, when the page has read the outline and you have looked at each size and typed the thickness. From any other scan or picture it still builds nothing.
- The part stands as the front view shows it: up on the drawing is up (Z) in the design ([#153](https://github.com/mkinney/pdf2sc/issues/153)). Before, it lay on its back. A part that is in your design already stays as it is. A file that the panel still holds from the version before has to be opened again before you build from it.
- Builds a plate that is drawn from one side only, when you type its thickness on the web page or in SolidCraft ([#148](https://github.com/mkinney/pdf2sc/issues/148)). Its holes go through, and each one without a depth is a point to check.
- Repaired: a hole that is deeper than the part is thick was built as one that goes through, without a word, when no dashed line showed its floor. Now there is no part, and both numbers are named.
- Repaired: a thin three-cornered bar was built as a full square bar, without a word ([#78](https://github.com/mkinney/pdf2sc/issues/78)). A side that no view shows is a question now, so a plain plate in two views is refused too: it needs a third view, a step or a hole that goes through.
- What is on the drawing is used, named, or a question, also small views, closed shapes and lines beside the views.
- Works out what a shop sheet says without a number: `2X` at one of two equal places, `CENTERED`, the middle of a round at the outer end, a small round in several pieces, and a sheet without hidden lines. It says so under "Assumed".
- Works out the outer round of a bent wall from the wall and the inner radius, when both rounds have one middle ([#108](https://github.com/mkinney/pdf2sc/issues/108)).
- A word or a count that the drawing contradicts is a question, also when every place has its size.
- Several parts on one sheet: the panel lists the views with their numbers, and you type those of one part into the new field **Which views**. What you did not choose is named.
- A 3D picture of the part beside its views is left out, and the panel says so.
- A hole without `THRU` or a depth goes through when another view shows both of its walls from face to face. It says so under "Assumed".
- So does a hole that only the view of its end shows, also in a turned part ([#201](https://github.com/mkinney/pdf2sc/issues/201)). It is still a question when something speaks against it: a depth in a note, a hidden line that ends inside, a section with a floor, a counterbore without its depth.
- Uses a chamfer note such as `2 X 45°`, `C2` or `2 X 2` for the edges that are drawn that large. Other notes are still not built.
- Cuts the chamfer around the mouth of a hole, when a section shows its two slanted edges and the view of the hole the second circle ([#201](https://github.com/mkinney/pdf2sc/issues/201)). A diameter that is measured beside its circle belongs to it, and a hole in a counterbore goes through when the section shows the walls of both from face to face.
- Builds the bore of a turned part from dashed lines too, when an end view shows its circle.
- Tells two diameters that are drawn almost alike apart by their extension lines.
- Builds a boss on the far side of the part, and a hole that begins there, when their round is only dashed in its view ([#110](https://github.com/mkinney/pdf2sc/issues/110)). Another view has to show which of the two it is.
- Says when a diameter that you marked is drawn in another size than its number, and how wide it is drawn. On a small sheet, such as 1:5, the result said before that each view looks like the drawing.
- Takes a count such as `5X` also over ribs and gaps together, and `3X` also at the tallest of three equal steps, when it fits all straight sides of the outline that are as long. It says so under "Assumed".
- A PDF that is opened in SolidCraft, and the page when it saves a design, put a hole that is drawn in the middle of its view there, and take the size at one of several equal rounds for all of them ([#201](https://github.com/mkinney/pdf2sc/issues/201)). Each is marked "check this:" with its reason. It stays a question when the sheet is not to scale or a size does not fit its lines. A length that no text gives is measured from the lines when the sizes of its view prove their scale; the mark names what was measured and what was taken.
- The depth of a hole and the length of a chamfer get the general tolerance of the drawing in their comment, or the panel says why not ([#80](https://github.com/mkinney/pdf2sc/issues/80)).

## 0.1.0 - 2026-12-27

**An alpha: an early version, to try out and to help with.** The [web page](https://labs.craftydevs.org/pdf2sc/) reads the sizes on a shop drawing, you check and correct them, and this plugin builds the part in SolidCraft, with sizes that you can change. It needs SolidCraft 0.75.0 or newer.

**A wrong part is possible: check each size and the finished part against the drawing before anybody cuts metal.**

**Works today**

- Reading a clean PDF from a CAD program: 1484 of 1488 sizes right, on drawings that our own program made of simple parts.
- Reading a clean printed scan: about nine of ten sizes right on scans of our own drawings. You confirm each one.
- Your confirmed sizes become named parameters.
- Simple plates, brackets and turned parts are built from a CAD PDF: all 42 parts of our own test came out the same.

**Does not work yet**

- Most real drawings: on private ones of other people, about half of the sizes are right without a question, and most do not become a part. Nobody else can check this.
- Known fault: a thin three-cornered bar is built as a full square bar, without a word ([#78](https://github.com/mkinney/pdf2sc/issues/78)).
- Building from a scan, handwriting, pockets, threads that do not go through, tolerance frames, several parts on one sheet.
- The plugin was tested with SolidCraft's command line, not in its window: all tests on Linux; on Windows and macOS it installs, and builds one part as on Linux.

**How to help**

- A drawing that fails, knowledge of how drawings are read, code, or a piece of this that you already have: [tell us](https://github.com/mkinney/pdf2sc/issues/new/choose), even if it is not finished.
- Attach only a drawing that everybody may see. [More](https://github.com/mkinney/pdf2sc#how-you-can-help)

**What it does**

- Shows the sizes of the file in a table, with what is doubtful or does not fit. Nothing in the design is changed yet.
- Makes the sizes that you confirmed and ticked named parameters. Open a changed file later, and it finds them again and changes only what you tick.
- Builds the part as one new body: plates, brackets, stepped blocks, blocks with ribs, and turned parts. It says before what it will build and what it assumes, such as the drill of a thread. Then it measures the part and compares it with the drawing.
- Puts the tolerances onto the dimensions in the sketches, where there are such dimensions.
- One Undo takes all of it back.

**What it refuses, and says why**

- A size that nobody confirmed.
- Building from a scan: it needs the lines of a PDF from a CAD program. The sizes of a scan can become parameters.
- A place or a diameter without a size, sizes that do not add up, a hole without `THRU` or a depth, views from which the shape is not clear, a projection that nobody has named.
- Pockets, threads that do not go through, angles that are needed, a plate with one view only.
- More than 200 dimensions in one file.

**What to know**

- **Sizes from a scan need a look at each one.** The page can misread them. Compare every size with its piece of the picture before you confirm it.
- Threads are not cut: the hole has the size of the drill. Notes on the drawing are not built.
- SolidCraft gives the plugin the right to read the whole folder that you choose, for that one run. The plugin opens only the file that you name. Or paste the text, then it can read no file.
- Its texts are in English.
