## #90 - What follows from the sheet without a number of its own

**Proposed** in the pull request that adds this file.

**Why.** An ordinary shop sheet leaves out what a reader of drawings can work out. The builder asked for each of these numbers, and the person could not find them on the sheet, because they are not there. So the builder works them out where the sheet itself proves them, and asks as before where it does not.

| On the sheet | What is taken | When it is a question |
|---|---|---|
| A small round in several paths ([#90](https://github.com/mkinney/pdf2sc/issues/90)) | One whole circle: the pieces go on from end to end and lie on one circle | A piece is missing. If a thread note points there, the question names the thread |
| `2X` at one of two equal places ([#91](https://github.com/mkinney/pdf2sc/issues/91)): two ribs or gaps, or two straight sides of the outline, such as the feet beside ribs that slope, or the flat places beside a round | The other one has the same length. When the count does not fit the ribs or the gaps, but exactly all straight sides of the outline that are as long, it stands for these, an upper and a lower one with the same ends as one ([#157](https://github.com/mkinney/pdf2sc/issues/157)): `5X` over three ribs and two gaps, or `3X` at the tallest of three steps. "Assumed" says so | Not exactly as many equal places as the count says, or one of them has another size. Also when no place lacks a size. And when the count fits both the ribs or gaps and other straight sides, and one of these places lacks a size |
| `CENTERED` beside a length ([#92](https://github.com/mkinney/pdf2sc/issues/92)) | Both of its sides lie evenly about the middle of the view | They are not drawn so, or other sizes give another place. Also when no place lacks a size, and on a turned part |
| A round that touches the outer end ([#93](https://github.com/mkinney/pdf2sc/issues/93)) | Its middle lies one radius from that end | A straight piece at the same height, or no size for the end |
| Two rounds about one middle, the inner one with a size ([#108](https://github.com/mkinney/pdf2sc/issues/108)) | The outer radius is how far that middle lies from the outer side: the wall and the inner radius. A wall there that has no size is the rest of that radius | Another middle, no size for the wall, or a round that is drawn larger or smaller. Also when the marks of the inner size do not lie exactly on its round and can mean the outer one |
| A depth at its own dimension line in a section ([#74](https://github.com/mkinney/pdf2sc/issues/74)) | The depth of the hole whose two walls end at that line | No such line or more than one, or another hole that can be the one in the section |
| A section cut beside the middle of a hole | Where the cut is follows from how close its two walls stand | One wall alone, or walls that are not evenly about the middle |
| No hidden line in any view | What no view shows is not there | The built part has a hidden line at a place that no other view shows |

- **A word or a count that the drawing contradicts is a question, never silence.** It does not matter whether the builder needs it: when `CENTERED` stands at a rib that is not in the middle, or `5X` where the view has two, somebody has read or drawn something wrong, and nobody knows what. So nothing is built, also when each place has a size of its own.
- **What cannot be checked is named.** A count at a length that the builder finds no equal places for, as from one hole to another, stands under "Not built", and in the question when a place of that view lacks a size. So does each count on a turned part, and `CENTERED` there when it is drawn so: no place follows from them.
- **A size for reference is no exception.** No place goes by it, but a count or `CENTERED` beside such a length is a question when the drawing contradicts it. A count that cannot be checked, and every other word beside it, is named. So is all of it when nobody has confirmed the size.
- **A flat part ([#31](31-outline-to-part.md)), from a picture or from a PDF with one view and a typed thickness, goes by the same rule.** `CENTERED` beside a length is a question when the sizes put it off the middle of the outline, by more than their rounding, and else it is named: its places come from the sizes alone. Beside the length from an edge to a hole the word can also mean the hole ([#162](https://github.com/mkinney/pdf2sc/issues/162)): when the hole is in the middle of the outline, the word is true. From one hole to another, or when an edge and a hole stand at one end of it, it means the length. A count above one at a length was a question there before. What stands beside a size for reference is named. That one view shows no hidden lines stands under "Assumed".
- **The search comes to an end.** One place that follows can give the next one what it needs, so the builder looks again, but only as long as it reached a new place. The first form went on for as long as it had something to say, and one valid sheet with a round kept it busy for ever.
- **Said before and after.** The count, `CENTERED`, the middle of a round and a sheet without hidden lines stand under "Assumed". That is said for every sheet without hidden lines, also for a turned part and for a part without holes. A depth from the section is called so in the line of its hole.
- **The paper gives no size.** ([Changed](201-assumed.md) for a size that is missing.) How close two lines are on the page says only which place is meant. Each number of the part comes from a size on the sheet.
- **That something looks centered or equal is nothing.** Without the word or the count it is a question, as before. **Changed later by the owner:** a single hole in the middle of its view, and equal rounds with one size, are [taken and marked](201-assumed.md) when nothing speaks against it.
- **The look at the built part stays.** Each view is drawn again and compared, also the section, which is cut where the sheet cuts it.

**No hidden lines.** Before, a part with a hole was refused when its sheet had no hidden lines. Now each hidden line of the built part has to lie where another view shows an edge or the side of a round. A hole that is seen from above has its walls there; the floor of a blind hole has to stand in a section. When only some of the views lack hidden lines, one that is missing still means that the part is another one, and nothing is built. **Changed by [201](201-assumed.md#what-the-look-at-the-finished-part-lets-pass):** a view without any hidden line is taken when another view shows each edge that it lacks, and the report names it. A view that has some still has to have them all.

**What can still go wrong.** A sheet without hidden lines can leave out a thing that no view shows, and nobody can see that from the sheet. So the line under "Assumed" says it.

**What the questions cost.** A sheet is refused when `2X` also counts a place in another view, or when `CENTERED` means the middle of something else than the whole view. The person then corrects the count or takes the word out on the web page. That is better than a wrong part without a word.

**Dropped.**
- To pass over a word or a count in silence when all sizes are there. The first form of these rules did: `CENTERED` at a rib beside the middle was in no list any more.
- To take the depth of a hole from the distance on the paper. It would be a guess with the precision of the page.
- To take a missing size when the part looks even. Many parts are nearly even.

**Known gaps.** The [test builder](../../tools/roundtrip/README.md#rules-of-the-builder) does not have these rules: the drawings that it is measured with have a number and hidden lines for each of these. The tests of the rules are [follows.rs](../../plugin/tests/follows.rs), [contradicts.rs](../../plugin/tests/contradicts.rs), [rounds_end.rs](../../plugin/tests/rounds_end.rs), [shared_ends.rs](../../plugin/tests/shared_ends.rs) and, in SolidCraft, [test_follows.py](../../tools/roundtrip/test_follows.py), all on made-up sheets.

**Added later:** what follows from hidden walls, chamfer notes and extension lines is in [#102](102-one-part-of-a-sheet.md).

**Cost to change.** None for others: the file format is the same.
