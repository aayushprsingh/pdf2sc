# 301: The outer body, from several candidates that are each compared with the drawing

**Status: proposed** on the branch that adds this file, for slice 9 (Outline) of [#301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8197724416): *what kind of part is it, and how large outside?* Nothing here is decided by the owner but what has a link.

## Today

One path of rules. `build/plan.rs` asks once whether a view is the side of a turned part, then one builder gives each line of each view its place from the sizes. The first place without a size, the first round without one, the first two rows that differ stop everything, and the outer size goes with it, though it almost never hangs on that place. The ways that are tried side by side (both projections in `plan.rs`, views or plate in `importer/tried.rs`) do not know each other, and each is the whole builder again.

## The fewest facts

The outer body is a kind and a box. **At most three lengths fix it, and each is one statement: from the outermost edge of a view to its other outermost edge.**

| Kind | Lengths | Where they stand |
|---|---|---|
| turned | 2: along the axis, and the largest diameter | the side view both ways; the outer circle of an end view |
| prismatic: block, stepped block | 3 | each of them in two of three views; two views that line up have all three |
| flat | 2, and the thickness | one view; the thickness from a word, from a view of the edge, or from the person |
| bent, mixed (a round part with flats, a block with a round boss) | 3 | as prismatic; they differ only inside of the box |

Nothing inside of the outline is needed: no hole, no step, and no round corner, because the box ends where its straight sides end. Which side a view is seen from is not needed either: the mirrored part has the same box. So the body asks neither for the projection nor for a radius.

Each length has up to four witnesses, and they are kept apart: a number from end to end; a row of numbers that adds up from end to end; the same in the other view of that axis; and the lines themselves, as long as they are drawn, times the scale of their view. The scale of a view is the one that most of its sizes fit, and it is sure [as 201 says](201-assumed.md#when-the-scale-is-sure).

## Candidates side by side

Each kind is a candidate, and none is dropped early. A candidate says four things: its box, what each view has to look like if it is true, what on the sheet speaks against it, and how many of its lengths are guesses.

| Candidate | What every view has to show | Against it |
|---|---|---|
| turned | the other views are circles about one middle, or there is one view with a diameter across it; that view is as high as the circle is wide | a view with straight edges that is no side view; a radius at the outline |
| prismatic | the views line up, and a length that two views share is as long in both | views that do not line up; fewer than two views |
| flat | one outline; every other view is a plain rectangle, all as thick | a view that shows more than an edge; no thickness |

They are compared by what speaks against them first, then by the number of guesses. The best one is taken when the next is worse, or has the same box: then the kind stays open and the outer size is known all the same. Two that are equally good with different boxes are a question that names both, as `tried.rs` does today for views and plate. This is the narrow "side by side" of [the plan](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8197724416): a few candidates, counted first, and the look at the finished part last.

## What a missing size costs

For each of the three lengths alone, so one that is open does not take the others with it:

| The sheet has | The length is | It says |
|---|---|---|
| numbers that agree, and lines that fit them or prove nothing | the number | nothing |
| a number, and lines of a sure scale that are shorter or longer | the number: [a size of the drawing wins](201-assumed.md#what-speaks-against-it) | "check this": a piece is left out, or it is not to scale ([rule 1 of the sanity check](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8198681222)) |
| numbers that contradict each other, and lines that fit just one | that one | "check this", with both numbers |
| numbers that contradict each other, and lines that cannot tell | open | a question that names them |
| no number, and a sure scale | what the lines measure, as a neat number by [the rule of 201](201-assumed.md#the-number-that-is-taken) | "check this: measured". Measuring with a mark is [the owner's decision](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8171675093), and so is [building with every guess marked](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8187397863) |
| no number, no sure scale | open | a question about this one length |

A size that is missing inside (a round without a size, a hole without a place) costs the body nothing. It is a doubt of the next slice, which gets the body and may not change the outside.

## What is built, in this order

1. `plugin/src/body.rs`: the witnesses, the three lengths with their marks, the candidates. No part changes. Its score is the box against `truth.json`: right, marked, asked, wrong with a mark, **wrong without one, which has to be 0**.
2. `importer/odd_size.rs`, **proposed, and off:** sizes that contradict each other stop the builder, and the body names the one whose own lines are not as long as its number says, in the scale that the other sizes of its view prove. When that is just one size, "Build it" could leave it out as one for reference and build the part from the others, with a row "One size contradicts the others and was left out: 50 mm", `CHECK: ` before the name of the design, and "check this" at each size that it contradicted. **Today a sheet with one wrong number never gives a part, whatever is chosen, and `ci/test_import.py` holds that.** To change it is to accept a new guess without a person's look: only the owner can. Until then one constant, `LEAVE_OUT`, keeps it off, and nothing that a person gets is different.
3. Later: the builder gets the body as a second witness, and a part whose box is another one keeps a mark. On the made-up sheets the two never differ today, so this waits for a sheet that shows it.
4. Later, with the owner's yes: the report names the outer size also when there is no part, and the features are built into a body that is already known.

Not here: which lines are a view (`issue-301-views`); the flange, the slot and long centre lines (`issue-301-builder`).

**What can go wrong.** With `LEAVE_OUT` on: a size that is right, in a view that is drawn out of scale just there, is left out in place of the wrong one, and the part then follows the lines, with its marks. And a number that was read wrong (a 3 for an 8) is left out like one that the draughtsman wrote wrong: the part is the same, the row names the number as it was read. A number that was joined to the wrong two edges and happens to run from end to end is a second "number" for that length: it costs a mark or a question, never a silent box, as long as another number or a sure scale stands against it. A sheet with one number and no sure scale has no second witness; the number is taken only when it can be read in one way. Bent and mixed parts are not told apart from prismatic ones yet: their box is right, their name is not.

**Dropped.** One score in per cent for each candidate: two witnesses that agree are sure, two that differ are a mark, and no number between says more. Letting the builder call the body again when a feature does not fit: a slice that is called back has no input that a test can hold still.

**Cost to change.** Small: new files, and no file format.
