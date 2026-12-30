# 187: The unit that a sheet shows, and why no size was found

**Status:** proposed in the pull request that adds this file, for [#187](https://github.com/mkinney/pdf2sc/issues/187). It is about the importer, which builds a part before a person has looked. The web page keeps its own rules ([30](30-unit.md)).

## The unit

A wrong unit makes a part 25.4 times too large or too small. So when a drawing does not name its unit, the importer collects signs:

| Sign | For inches | For mm |
|---|---|---|
| how the numbers are written | `.250`, `1.375`, `3/8`: two or more, a quarter of the sizes or more, and four times as many as of the other kind | `12`, `130`, `12,5`: three or more, more than half of the sizes, and four times as many as of the other kind |
| tolerances | `±.005`, `+.010`, `±1/64` | `ISO 2768`, `±0,1` |
| threads and drills | `1/4-20`, `#10-32 UNF`, `#7 DRILL` | `M6`, `M6X1` |
| the unit at a few sizes, not at most of them | `2"` | `5 mm` |
| the unit of the general tolerance | inches | mm |
| the scale | the lines fit the scale of the title block, or without one a usual scale, in inches only | the same in mm only |

- **Two kinds of signs or more, and none for the other unit:** the unit is taken. Each size of the part begins with "check this:" and the signs. The report asks it in one row for all sizes, "Check the unit: ...", which is never cut off.
- **The scale of the title block is enough alone,** as before: it says the same as the word would. But when another sign is against it, there is no part. Before, that sign was not looked at.
- **Signs for both units, or too few:** no part. The first row says so, the next ones list the signs and why they are too few, and the first line sends the person to the option **Unit**.
- **One clear sign is a guess** ([#188](https://github.com/mkinney/pdf2sc/issues/188)). When the way in which the numbers are written is the only sign, and nothing speaks for the other unit, the part is built in that unit with [every guess marked](188-asked-in-solidcraft.md#one-drop-one-part), as the owner has [decided for all guesses](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8187397863). Which sign is clear enough is proposed in the pull request that adds this line:
  - `12`, `130` and `12,5`, or `.250` and `3/8`, in the numbers that the table asks for, unless the lines fit a scale only in the other unit. There 1:2.5, 1:12, 1:24, 1:25 and 1:48 count as a doubt too;
  - `0.250` and `1.375` only when all lengths with a line, two or more, are drawn at one usual scale in inches and in inches only. This counts also when the title block names another scale: the report says that too.
  - One tolerance, one thread or one size with a unit is never enough: a sheet in mm can name a thread of inches.
  - With "Stop and tell me" there is no part, as before.
- One size with a unit behind it is more than one sign when the lines of the other sizes fit at its scale in one unit only ([decision 301](301-unit-kinds.md)).
- One kind of sign counts once, however often it is there. Numbers written in both ways speak for both units.
- **One text is one sign.** The three rows about tolerances and the unit at a size are one kind together, because `±.005 IN` and `4.00" ±.005` are both at once. A size, a tolerance or a thread in a text that is a sign already does not count again.
- **`1.375` is only a weak sign.** The issue names it for inches, but a program can write mm with three decimals too, as `7.000`. It counts for inches only beside two sizes such as `.250` or `3/8`. Alone it is still against mm: then there is no part.
- `4.00` says nothing, and neither does `±0.1`.

**The size of the paper is no sign.** A sheet of A4 or Letter says where it was printed, not in which unit it was drawn. It is used only as the true length of the lines, for the scale. A sheet that was printed smaller has no usual scale and gives no such sign.

**The person's choice wins.** The importer has the option **Unit**: From the drawing (default), Inches, Millimeters. SolidCraft remembers options, so a choice can be left over from the drawing before. When the drawing names the other unit, alone or too, or a sign speaks for it, the part is built in the chosen one, and the first line of the report and each size say what is against it. For this the sheet is read once more without the choice, because the choice hides signs: in the wrong unit the scale of the title block fits nothing. When there is no part, the first line says it too. It sends the person back to the **Unit** alone only when the sheet, read without the choice, does not stop at the same reason. Else it names the Unit beside the other answer, when the PDF has to be opened again for that one. When the drawing names no unit and no strong sign speaks for the chosen one, the first line of a report with a part says so, "You chose inches; the drawing does not say its unit.", and a point of the report, which is there without a part too, names a weak sign for the other unit. A drawing in centimeters, meters or feet stays refused.

**Measured for the one clear sign** on the sheets of this repository that name their unit, with that word taken away: it says the right unit on each sheet where it says one. The made-up sheets that can mislead, a sheet in inches with whole numbers at 1:25 among them, stay a question.

**Measured** on the sheets of this repository that name one unit, with that word taken away: of 32 sheets the signs say the right unit for 10 and leave 22 open, and of the 266 of `tests/drawings/make.py --styles` they say it for 35 and leave 231 open. None says the wrong one. Real sheets of strangers were not measured.

**Still possible:** a sheet whose signs all agree and are all wrong, such as an old drawing in mm with numbers like `.250` and a tolerance of `±.005`. It says "check this:" at each size.

## Why no size was found

"No size was found on it" did not say what to do. Now the first row says which one it is, in this order:

1. **A scan or a photo:** one picture covers more than half of the page, also with a frame drawn around it.
2. **The letters are drawn as lines** or filled shapes. The rule is the one of the page (`web/page/read-drawn.js`), now in Rust too; the JavaScript goes with the page's change to the Rust reader ([#163](https://github.com/mkinney/pdf2sc/issues/163)).
3. **The numbers are text, and what they measure was not found** ([#188](https://github.com/mkinney/pdf2sc/issues/188)). A logo that is drawn as shapes made the report say that the numbers are drawn, and sent the person away with a wrong reason. So before it says that, it looks at the texts: when three of them or more have a number and a line that ends beside them and points at their middle, as a dimension line or a leader does, the numbers are text. The report then names some of them. A number above an unbroken dimension line, and one that stands upright, are not counted: a sheet with a logo and only such numbers still gets reason 2.
4. **The drawing is a picture among words** ([#50](https://github.com/mkinney/pdf2sc/issues/50)), as on a page of a book: the picture covers more than a tenth of the page, and no number stands at a line. The rule is the one of the page too.
5. **The only numbers stand away from each line,** as the number of a page does, and no dimension line is drawn. Before, such a number counted as a size, and the report asked for the unit.
6. **There is text, and none of it was understood.** The report shows some of the texts with a number.

A page without any text keeps the old words.

**Views that are pictures** ([#188](https://github.com/mkinney/pdf2sc/issues/188)). Some CAD programs save a shaded view as a picture and only the sizes around it as lines and text. The sizes are read then, and the report said that the views do not line up, about lines that are no views. Now, when the builder finds no set of views, and two sizes or more, and at least a third of those with a line, end at a picture of at most half of the page, the first row says that the views may be pictures. What the lines alone say stands behind it. A logo or a background does not count. A picture that is cut close around the view, with its dimension lines outside of it, is not found by this. It is a reason only: no part is built or lost by it.

## Letters drawn as lines beside texts

One real size on a sheet was enough, and nobody was told that the other letters are lines (#50). Now the report says it, with a part and without, and a size or a thread beside such letters asks for a look: they can be its tolerance or its count. No part is refused because of them, since they can be a note. An angle beside them is still compared with the lengths, and when the two contradict each other there is no part.

A sheet with sizes has threads, teeth of gears, holes and hatching, which look a little like letters. So a word is told only when three letters or more, of one height, stand on one line that is level or upright, close together, each with more than one stroke, and not all of one form. The rule for a sheet without sizes, above, asks for less.

**What it cannot see:** one or two drawn letters, such as `2X`, also when a `1` or a point stands between more of them, as in `100` or `0.25`; letters whose strokes do not meet at their ends, such as `T`, `H`, `X` and `+`; and rows that lie aslant.

## Dropped

- **One sign is enough without a mark.** Whole numbers alone stand on sheets in inches too. So it is a guess, and the name of the part begins with "CHECK:".
- **Asking the person at the import.** An importer has no question after its options.
- **A unit by vote,** three signs against one: the one can be the right one.
