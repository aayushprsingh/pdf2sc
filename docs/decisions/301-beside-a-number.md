# 301: What is drawn beside a number

**Status:** proposed, for [#301](https://github.com/mkinney/pdf2sc/issues/301). It is about the Rust reader, which opens a PDF in SolidCraft and, since [#306](https://github.com/mkinney/pdf2sc/pull/306), reads it on the web page too. So the page asks about these sizes as well.

A PDF can write the number of a size as text, and draw its sign as strokes or as a filled shape. Then a sign that the reader does not know was lost without a word: Ø25 became a length of 25, and SØ became Ø.

**What is not known asks.** Something that is drawn directly before or behind a number, on its line and about as high as it, gives the size the mark "Something is drawn beside this number that cannot be read". No list of signs stands behind it. It is no mark when the thing is

- a line longer than a sign, or touches one: dimension and extension lines, leaders, edges, frames;
- an arrow with its line. The line can turn once and go level to the number, more than 1.2 letters long. Or it is slanted and broken by the number: then its arrow stands behind the number, and all else in the heap goes on in a line too, as the dashes of a centre line do;
- a pair of square brackets that are drawn around a number, as many programs do with the second unit of a size;
- strokes that all run one way: dashes, a line under a text, the bar of a fraction. One or two short upright strokes at the head of the digits, behind the number, are ′ or ″, and ask;
- on a text or around one: a balloon;
- nearer to another text of the line, or behind an upright line, as in another cell;
- a sign or a bracket that was read.

**What stands in drawn square brackets** asks itself, unless it was read as the second unit of a size and is a number without a sign. They are a pair only when both stand there, equally high and level with the number, open to it, with nothing drawn between them and the number. What stands outside of them, or at the first unit, asks as at any number.

Where more than 300 strokes and shapes lie around a number, nobody can tell what belongs to it, and it asks too.

**Six filled signs before a number are known by their shape:** Ø ⌴ ⌵ ↧ as in [decision 188](188-letters-of-the-font.md), and R and □. The same rule holds for them: no mark when the size fits its line at the scale of the sheet, or when the sign is a Ø and its line leads to a whole round; else the size asks whether the sign is right. A □ always asks, as before. All other filled shapes have the mark above.

**Dropped:** a list of all signs with their shapes. A sign that is missed in it would be lost again without a word.

**What can go wrong**

- A sign that touches a long line, or that lies under a text, is taken for a part of it, and has no mark.
- A stroke alone before a number, such as a minus that is drawn, is taken for a dash, and has no mark.
- The last letter of a word that is painted, right before a number that is text, can be an R. Then the letter before it is not known, and the size asks.
- A sign of an arrow whose line turns once and goes level to the number, longer than 1.2 letters, would be taken for a leader. We know none.
- A second unit in drawn square brackets that has a sign of its own, such as Ø, asks also when the first unit has the same sign.
- Brackets that are filled shapes, or that touch another stroke at their number, are not known, and ask.
- A small round of the part right beside a number asks, though it is no sign.
