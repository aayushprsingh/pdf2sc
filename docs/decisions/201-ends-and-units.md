# 201: Other ends of a dimension line, and the unit from more words

**Status:** accepted, 2026-12-28, for [#201](https://github.com/mkinney/pdf2sc/issues/201). The coordinator took the open decision from the [owner's word on units](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8156376751), that a parameter that says the unit is enough: a unit may be taken from a sheet that gives each size in both units without a question, as long as the report and the page say which one was taken and the largest difference, and the person can choose the other. It is about the Rust reader, which opens a PDF in SolidCraft and reads PDFs for the web page ([#303](https://github.com/mkinney/pdf2sc/issues/303)). For a scan the page takes none of this.

| What | Taken when | Else |
|---|---|---|
| **An outlined arrow**: three strokes that close a triangle | the line runs into its back, and another straight line passes its tip | it is no arrow |
| **A V that opens away from its line**, and **a dot** | another straight line passes its tip or middle; a dot is a small filled round | it is no arrow |
| **Half an arrow** ([#188](https://github.com/mkinney/pdf2sc/issues/188)): a filled triangle with one side on its line, from the tip back, and the third corner beside the line, level with the end of that side or behind it, up to 1.8 times as far from the tip | its line or round line goes on behind it, and another line or curve passes its tip; the corner stands 0.1 to 0.6 times as far beside the line as it stands behind the tip | it is no half arrow |
| **The unit behind a word in other languages**, such as `Einheit: mm` or `单位 mm` | the unit stands right behind the word, and the word stands alone | the sheet names no unit, as before |
| **One size in two units above each other**, each with its unit, on a sheet that names none | one is the other one converted, to the last digit of the inches; whole inches and fractions within 1 % | they stay two sizes, and the sheet names both units |
| **1, 2, 3, 4 in equal steps** along the frame of a sheet | four or more in one row, not in circles; the same row stands across from it, and all other texts between the two | they are numbers like any other |

**The ends of a V and a dot do not say their direction.** They are only taken in pairs, as slashes are.

**Such an end at a circle is not taken:** a round is no straight line that passes its tip. The size stays without that line, as before.

**Which of two units.** The one that more sizes of the sheet name. In the other one, a size that has only the first would have no number. When both are named as often, it is the unit of the upper one.

**The person is told.** One row of the report says that the sheet has both units, which one was taken and the largest difference between the two numbers of a size: "The sheet gives mm and inches: inches taken, up to 0.094 mm apart". The text behind it names that size and how to choose the other unit. The row is there with a part and without. When the person chose the unit, the report says it too. The web page takes the same unit from a PDF, and says which one and the largest difference beside the unit, at the button of the part and in the saved design ([303](303-assumed-about-the-sheet.md)).

**When the two numbers of a size are far apart.** From 1 % on, the size asks for a look, because its inches are rounded too far.

**The numbers of the zones** do not take the line of a size. One row alone proves no frame: sizes that are all measured from one edge, 0, 1, 2, 3, 4, stand in equal steps too. A row with a 0 before it is never one of zones.

**What can go wrong.** A sheet says `mm` behind one of these words and means only a table. The word `UNITS` could be as wrong before. A sheet with zone numbers along one side only, or with a text outside of its frame, keeps them as sizes without a line, and the report lists each.
