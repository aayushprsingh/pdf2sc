# 301: Three faults that gave a wrong part without a mark

**Status:** proposed on the branch that adds this file, for [#301](https://github.com/mkinney/pdf2sc/issues/301). It is about the Rust reader and the importer.

[The hunt](../../target/hunt/REPORT.md) drew 74 honest sheets. 12 of them gave a wrong part, and no size said "check this", from three faults. Two are about the unit, where a wrong part is 25.4 times too large or too small.

## 1. A unit in a note is not always the one of the sheet

The word of a unit names nothing for the sheet when it stands

- **right behind a number:** `0.005 MILLIMETERS`, `±0.1 MM`. A scale is no such number: `1:1 MILLIMETERS` still names mm;
- **behind a hyphen, or before a force:** `POUND-INCHES`, `INCH-POUNDS`. `UNITS-MM` still names mm;
- **in a sentence about something that is no size of the part:** plating, a coating, a film, paint, a torque, a pipe, a tube, a hose, a wire, a thread, a screw and the like: `FILM THICKNESS IN MM`, `PIPE SIZES IN INCHES`. The list is in [unit_words.rs](../../reader/src/sizes/unit_words.rs). When the sentence goes on to the sizes, the unit counts: `THREADS AND DIMENSIONS IN MM`. So it does behind AFTER, BEFORE and the like: `DIMENSIONS AFTER PLATING ARE IN MM`.

A sheet without another word for its unit is then one that names none, and [187](187-unit-from-the-sheet.md) says what happens.

## 2. The scale is asked also when the sheet names its unit

- **METRIC as a text of its own names mm,** also as `(METRIC)` or `3. METRIC`, but not in `ISO METRIC THREAD`. A sheet in centimeters with that stamp stays refused.
- **With INCHES on the same sheet it names both.** The unit is in doubt.
- **Also one named unit is compared with the scale of the title block.** When that scale fits the lengths of the lines only in the other unit, the unit is in doubt.

A unit in doubt is a guess like the others: [the owner has decided](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8187397863) that a guess is built and marked. So

- the part is built in the unit that the lines prove, each size says "check this", the name begins with "CHECK:", and the first line of the report says why: "its unit is in doubt: the sheet says inches, and its scale fits the lines only in mm. It is taken as mm.";
- when a size has the named unit at its own number, such as `80 IN`, the part is built in the named unit, with the same marks: in the other unit that number would have no value;
- with "Stop and tell me" there is no part;
- a person who chose the named unit in the form gets it, and is told what the scale says;
- when the scale and the lines prove nothing, nothing changes: a sheet that names one unit is built in it, and one that names both is a question.

## 3. A line through a number asks whether it is crossed out

A size, a thread or a depth gets the doubt "A line is drawn through this number: is it crossed out?" when a solid straight line goes through the digits from side to side, level or slanted, so one stroke of a cross is enough. The part is built with the old number, and marked.

**The new number is offered and never taken.** It is one that stands right beside the old one, or in a text such as `LENGTH 85 WAS 80`, `WAS 80 IS 85` or `FROM 80 TO 85`. The question is then "is it crossed out, and is it 85 now?".

No such doubt comes from

- a line under or over the number: a dimension line, or the line that says "not to scale";
- the bar of a fraction, and the line between two limits;
- a line that goes on for more than one and a half letters beside the text: an edge, a hatching;
- a line with the tip of an arrow on it: a dimension line, or an extension line that runs under a text;
- the side of a frame: other lines meet it at both ends. The letters of a basic size can stand so high or low in its box that a side runs through them;
- dashes, and a circle around the number.

## Measured

| | before | after |
|---|---|---|
| the 74 sheets of the hunt: wrong without a mark | 12 | 0 |
| the 64 test PDFs of `tests/`: reports that changed | | 0 |
| 620 sheets from the makers in `tests/`, in all their styles: sizes that the reader reads or asks in another way | | 0 |

Of the other 62 sheets of the hunt one changed: `metric-only` names its unit now, with the word METRIC alone, so its right part has no mark any more. `struck-note`, `struck-row` and `revised-in-the-block` are still built 80 long and not 85, now with the mark that offers 85.

## Still possible

- A note over two lines, `FILM THICKNESS` and below it `IN MILLIMETERS`: each line is read alone. The scale finds that when the title block names one.
- Something else with a unit that is not on the list, on a sheet without a scale.
- A named unit that is wrong on a sheet without a scale, or with a scale that fits in neither unit, as after printing it smaller.
- A number that is crossed out by a curve, by many short lines, by a dashed line, or by a line that goes on for long.
- A comment or a stamp of the PDF was a doubt before, and stays one.
- The web page has its own reader for PDFs in JavaScript, with the old rules, until [#167](https://github.com/mkinney/pdf2sc/issues/167) removes it.

## Dropped

- **To take the new number.** `LENGTH 85 WAS 80` can be about another 80, and the line about something else.
- **No part when the unit is in doubt.** A marked part shows the person more than a question, and the choice **Unit** settles it.
- **To believe the named unit.** Many shops draw parts in mm on their form for inches. The lines were drawn for this part, and the form was not.
- **Only the words behind DIMENSIONS name a unit.** Many sheets have MILLIMETERS in a cell of its own.
