# 314: The sizes of a sheet get their places all at once

**Status: proposed** on the branch that adds this file. Nothing here is decided by the owner. It belongs to slices 6 to 8 of [301-slices.md](301-slices.md): places ([#313](https://github.com/mkinney/pdf2sc/issues/313)), ties ([#314](https://github.com/mkinney/pdf2sc/issues/314)) and settle ([#315](https://github.com/mkinney/pdf2sc/issues/315)).

## The idea

Today each number is tied to the nearest lines, one after the other, and the scale is found afterwards. A number that takes the wrong line leaves a wrong line for the next one, and nothing looks back.

The crate `slices/07-ties/` answers three questions in one go, because they decide each other:

1. **Places** (6). From the marks alone, with no look at a number: two end marks (arrow, slash, dot) on one thin line are a place between two edges; one arrow on a round is that round, and each round on the same middle with it. An extension line leads from the tip to what is meant. Each place is a candidate, not an answer.
2. **Ties** (7). A number may take a place where it *stands*: on, over or under the line, behind an arrow that comes from outside, or at the free end of a line that leads there. The numbers of one note share its line.
3. **Settle** (8). The views that stand in line have one scale. Each pair of a number and a place where it stands proposes one; the few that most numbers propose are tried side by side, and "no scale" is always one of them.

For each scale that is tried, the numbers and the places are an assignment problem: each number at most one place, each place at most one number, and the sum of the witnesses as large as it can be. It is solved exactly, by the textbook way of shortest augmenting paths. The witnesses of a tie are few and of different kinds:

- **stands**: how a person would write it there (0 to 1);
- **lies**: the words run along the line, or are level;
- **fits**: number × scale is the length on the paper, to the last digit that is written. It counts only when two numbers at two places agree on the scale, or the title block says it: one number alone always fits its own line;
- **sort**: Ø and R at a round, a plain number between two edges.

After that two checks that need no scale: the numbers of a **row** add up to the number over all of them, and the **same edges in two views** in line have the same number.

**Second best.** For each tie the whole sheet is solved again without it, in every scale that is still near: the difference is its margin. A tie is sure when the place is the only one or the next is clearly worse, the number fits, and nothing is open. Two numbers that say the same may change places: that is no second answer. What fits two ways is handed on with both and a narrow margin. A number without a place, and a place without a number, are handed on as such.

## Why it is right

- A wrong tie needs a second fault to stay hidden: the number must stand at the wrong line *and* be as long as it. One by one, standing was enough.
- The scale is no step before or after the ties. It is a reading of the whole sheet, and the count of the ties that fit chooses it ([the plan, part 2](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8197724416)).
- The same sheet gives the same answer: no random number, no clock. The limit is a count of steps; when it is used up, what is not proven is marked, never taken.
- No rule looks at a number before the places exist, and none changes what a text says (the "never" of #313 and #314).

## What was dropped

- **Improving by exchanges** (branch `issue-301-ties`, `witness/choose.rs`): fast, but it can stop at an answer that is not the best, and its second best is a guess. Its tolerance of a length and its sorts of evidence are taken over, with a note in the file.
- **A place wherever two edges are as far apart as a number says**, without marks. It finds places on a sheet without arrows, and many false ones on a part with equal steps. It can come back as a second proposer; it may never make a tie sure alone.
- **A percent.** Witnesses are counted; a margin is the count that the second best lacks.
- **A clock as the limit**: two runs would differ.
- **Rows and two views as part of the search.** Where the scale holds they follow from it. They are checks afterwards, and they raise a doubt.

## What it cannot do

- Sizes that are not drawn in their view (a depth, a thread, a note) have no length to compare. They are tied by standing alone, and `fits` stays empty: a wrong number there is seen by no rule of this slice.
- A view that is broken, or not to scale, has numbers that are longer than their lines: right place, with a mark.
- The unit, the projection and the kinds of a sheet (inch, mm, both, mixed) are not chosen here; the scale is points of the page for one unit of the numbers, whichever that is.
- Angles, half arrows on half views, sizes from a zero and letters with a table have no place yet: they are handed on without one, with a doubt.
- A number that is lost where the slice sees no place is lost in silence: at a leader that ends at no round (the slice does not get the words that are no sizes, so it cannot tell it from a leader to a note), and where a size has no place yet. A dimension line and a round with an arrow that have no number are handed on.
- A spot of dirt is taken for a dot only where a line ends or two lines cross; there it cannot be told from one.
- It does not find arrows in a picture. It gets the lines and small shapes of the page (slice 1), the numbers (slices 2 to 4) and the views (slice 5).

**How it is measured,** with the numbers before and after and with damaged input: [slices/07-ties/sheets/README.md](../../slices/07-ties/sheets/README.md).

**Cost to change.** Small: new files, no user. The seam types of `sheet` are used as they are; what they lack is named in the text for the pull request.
