# #301 - What the standards allow is right, or it asks

**Status: proposed.** Nobody has accepted it yet.

**Why.** The table of the ways that the drawing standards allow ([STANDARDS.md](../../tests/charts/STANDARDS.md)) has 299 cases: 280 single ones and 19 whole parts. Nine of them came out wrong, and nothing asked for a look. That is the worst that can happen here: a silent guess. Now none does.

| On the sheet | Before | Now |
|---|---|---|
| `UNTOLERANCED DIMENSIONS ARE BASIC` | Such sizes got the general tolerance of the title block | They are exact and get no tolerance. A row of the report says it |
| `-1 SHOWN`, `-2 OPPOSITE` | One part, and nothing said which | The part that is shown. Its name and the first line of the report say that it is -1, and that -2, its mirror image, was not made |
| `M10 LH THRU` | A hole, and nothing said left-hand | A left-hand thread in the design, or the mark "left-hand thread: check this" |
| `32` across a whole circle, without Ø | A length | The diameter, with the mark "is it a diameter or a radius?" |
| `5x` alone at a leader, `Ø7` at another hole | One hole | Five |
| `1.375 IN` beside `40`, and no unit named (two cases) | 1.375 in the unit of the others | The size asks |
| `Ø8 mm` alone on a sheet | 8 mm, but judged as wrong | The same 8 mm, judged as right |

## The rules

**Exact by a note.** The sentences are a closed list (`reader/src/sizes/by_note.rs`). When a note says something like it that is not on the list, no size gets the general tolerance, and the report says why.

**One of two parts.** Only when the sheet names one number as shown and another one as opposite. It is no question and no `CHECK:`, because the sheet says it clearly. So the truth of the case `shown-and-opposite` changed: it wanted a question, and now it wants the name and the first line. Which half a person needs, only that person knows.

**Left-hand threads.**
- `LH`, `L.H.`, `LEFT HAND` and `LEFT-HAND` count, before the thread, behind it, or as a text of their own beside or below it.
- The importer puts SolidCraft's own thread on the wall of the hole. It changes nothing of the shape: the hole has the size of the drill, as [before](62-tap-drill.md). SolidCraft builds the part with it once. Only when it reports no fault is the thread kept.
- It is only marked where that is not possible: a thread on a shaft, a thread whose note gives the drill a depth of its own, because nobody knows how far it goes, and an inch thread without its series (`1/2-13` and no `UNC`), because SolidCraft takes none and we do not guess it.
- The file that the web page saves has a mark at each one. The page has no SolidCraft to ask.

**A plain number across a circle** is its diameter when the dimension line is as long as the circle is wide, stands level with it, and lines lead from both ends to the two sides of the circle. The edges of a square around the circle do not count. It always asks, because the sign is missing.

**A count alone at a leader** goes to the one size that fits the hole at the leader. When the sheet has another number of such circles, when two sizes fit, or when the size has another count, it asks.

**A unit at one size.** When the sheet names no unit, and some sizes have none, each size that names one asks. When more than half name the same unit, it is that of the sheet, as [before](187-unit-from-the-sheet.md).

## How it was measured

- The 299 cases: silent 9 before, 0 now. None of them got worse, and none of the other 1886 single cases of the table changed.
- The 70 test PDFs of the repository: each gives the same part, the same sizes and the same report as before, so there is no new question.
- **The judge changed in one place.** It compares a size in the unit that the reader names. One of the nine cases became right by that alone. No other case changed.
- The case `std-untoleranced-basic` stands only by itself, not on the large sheet: its note is about the whole page and would change the other boxes.

## What is not done

- The reader alone, as the command line has it, gives no doubt for a left-hand thread: 24 rows of [the meaning table](../../tests/meaning/known/1-unmarked.txt) say so. Three of them, such as `M8 LEFT HAND`, were asked before, because the text was not read at all.
- `ALL THREADS LEFT HAND` as a general note is not read. `LH` that stands as near to two threads is not joined to either.
- A count alone at a leader whose size is a thread is not joined.
- The JavaScript reader of the web page does not have the rules about notes, circles, counts and units. They are new, and new rules go into Rust ([decision](163-rust-first.md)).

## What was dropped

- **A mark at each left-hand thread and no thread in the design.** It is safe, but SolidCraft can say it, and then nobody has to look.
- **Building the mirror image too.** The sheet does not say that both are wanted.
- **Turning 1.375 IN into 34.925 mm.** It is right only if the others are in mm, and nobody has said that.
