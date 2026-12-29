# 188: Letters that the PDF does not name

**Status:** proposed, for [#188](https://github.com/mkinney/pdf2sc/issues/188). It is about the Rust reader, which opens a PDF in SolidCraft. The web page reads these letters as before; it takes the rule over with [#167](https://github.com/mkinney/pdf2sc/issues/167).

A PDF can write its texts with the numbers of the shapes in a font, and leave out the table that says which letter each shape is. A person sees `Ø12`, and a copy of the text is nonsense. What such a letter is, the reader takes from the first of these that says it:

| Source | Taken when | Without a mark because |
|---|---|---|
| **The shape that the font paints**: Ø ⌴ ⌵ ↧ | the whole form is there: the round with its line that goes on outside of it, the level line with an upright one at each end, the two slanted lines from one foot, the arrow down from a level line; and the font is in the PDF | the form is what a person reads too, no letter has it, and something else confirms the sign; else it asks (below) |
| **The font's own table of letters** (`cmap`), when it is one of Unicode and calls none of the four signs by a letter of a keyboard | the shape stands for one letter, or for a few that read the same | the same table is what other programs write their texts with |
| **The order of the shapes** in fonts of Windows | two words of a drawing come out with it, as before; not asked for a shape that the table gives two meanings | |

Everything else stays unknown: the text has a `�`, is in no size, and the report lists it.

**A sign that only its shape tells is confirmed, or it asks**, by [the maintainer's rule](https://github.com/mkinney/pdf2sc/pull/272#issuecomment-8192670762):

- No mark: the size fits its line at the scale of the sheet, or its line leads to a whole round and the sign is a Ø. A part of a round is not enough, and a round says nothing about ⌴ or ⌵.
- "Check this": all else, with the question whether the sign is right. Nothing in the drawing is compared with a note, so a depth with such a ↧ in the callout of a hole always asks, also when its hole is sure. The depth in the note of a thread does too.
- A size without a line, or one that does not fit, has its own question already.
- When the font's own table calls the shape by the same sign, two sources say it, and it is no sign by its shape alone.

Whether the rule also counts for the ordinary letters and digits from the font's own table is open. They have no mark now.

**A font of signs is never read by its table.** It calls its Ø an `n`, or by any other letter, and nobody promises which. So the shape comes before the table, and a table of symbols is not used at all. Neither is one of Unicode that calls a shape known as one of the four signs an `n` or another letter of a keyboard: its other letters are not true either, also that of a sign whose shape is missed. No list of letters for such fonts stands in the code: no public source that could be read here gives one.

**A font that is not in the PDF** shows no sign: another one is painted in its place, and the number of a shape means nothing there. A simple Type 1 font shows none either, because hayro does not hand it out.

**The work has a limit.** After the work that about a thousand different usual letters need, no further sign is known on that page, and no table of a further font is used.

**A shape for a digit and for something else**, such as one for `0` and `O`, or for a point and a comma, stays unknown. A shape for a small and a large letter is the large one.

**Other signs**, such as those of tolerance frames, stay unknown. They are no sizes.

**What can go wrong.** A program that cuts a font down could write a table of Unicode with letters that are not true. None of the drawings at hand had one. A font of signs with such a table is seen only by a sign that is known: when all its shapes are missed, its letters are taken. A V that is as wide as a countersink would be read as one; the letters V of common fonts are narrower than they are high.
