# 301: The outer body, from several candidates that are each compared with the drawing

**Status:** that a size which contradicts the others is left out is [decided by the owner](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8200563031), see [below](#one-size-contradicts-the-others). All else is proposed on the branch that adds this file, for slice 9 (Outline) of [#301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8197724416): *what kind of part is it, and how large outside?* Nothing here is decided by the owner but what has a link.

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
2. `importer/odd_size.rs`: one size that contradicts the others is left out, and the part is built from the others. **[Decided by the owner](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8200563031)**, and described [below](#one-size-contradicts-the-others).
3. Later: the builder gets the body as a second witness, and a part whose box is another one keeps a mark. On the made-up sheets the two never differ today, so this waits for a sheet that shows it.
4. Later, with the owner's yes: the report names the outer size also when there is no part, and the features are built into a body that is already known.

## One size contradicts the others

[The decision](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8200563031): *"when one size contradicts the others, pdf2sc builds the part and leaves that size out, clearly marked"*, and *"Only when the lines speak against exactly one of the sizes that contradict each other."* It holds for a PDF that is opened in SolidCraft and for a saved file that is opened there, with "Build it, and mark each guess". "Stop and tell me" still stops. The web page is not changed: it asks, as before.

**The part says it.** For a row of 25 + 57 + 40 under a whole length of 120, where the line under 57 is 55 long:

- the name of the design begins with `CHECK: `;
- the first line of the report: "Built, but 57 mm was left out, because it contradicts the other sizes. It stands across view 1, and they say 55 mm there.";
- the first two rows say the same;
- 25, 40 and 120 each say "?? check this:", with both numbers and what the line of 57 measures;
- 57 is no parameter. It stands on the drawing in the design.

**All of this has to be so.** Else it stays a question, with the reason that the builder gave before:

| Condition | Why |
|---|---|
| no other way gave a part, and the builder stopped at sizes that do not add up, and named them | nothing else is a contradiction. A wrong number that no other size contradicts gives no part, as before |
| all views that prove a scale prove the same one | with two scales nobody can say which size is off |
| in that scale the lines of exactly one of the named sizes are not as long as its number says | with none or two of them it is not plain which one is wrong |
| the others say, in its place, what its own lines measure | else more than this one size is off |
| without it the part is built from sizes alone: nothing is measured or taken as the middle in its place, no other guess is needed, and the builder did not use it after all | the place of a hole that only the wrong size gives is not known |
| each size that it contradicted has its mark in the part | the owner's condition |
| the drawing is no picture, and no text of it says NOT TO SCALE or DO NOT SCALE | then its lines are no witness |

The outline of a flat part from one view, and angles, stay a question too: there the builder names one size, not all that contradict each other.

**What it gives.** Counted on the 681 made-up sheets of `tests/sheets` (branch `issue-266-steps`), built by the importer and measured by `solidcraft-cli` 0.76.0 without a window:

| Sheets | Before | Now |
|---|---|---|
| 36 whose sizes contradict each other | 0 parts | **28 right, all marked**; 8 are a question |
| 564 that can be built | 148 right, 135 right with marks, 281 a question | the same |
| the 81 others that have to be asked about | 1 wrong without a mark, 4 wrong with one | the same five |
| a wrong part without a mark that was not there before | | **0** |

Of the 8, two (pin, clamp) have no scale or size that tells which one is off, and six (flange, slotted plate) stop in the builder for another reason. With one wrong number at each of 79 places where no other size contradicts it there is no part, as before.

**What can go wrong.** A size that is right, in a place that is drawn out of scale just there, is left out instead of the wrong one, when the wrong ones agree with those lines; the part then follows the lines, with its marks. A number that was read wrong (a 3 for an 8) is left out like one that the draughtsman wrote wrong: the part is the same, and the row names the number as it was read.

**Together with the sanity check** (branch `issue-301-sanity`, `sane.rs`), which names a size that is probably wrong too:

- **With a part, this rule speaks first, and alone.** It names the size in the first line, and the sanity check adds no second name.
- **Without a part, and with "Stop and tell me", only the sanity check names sizes,** behind the reason.
- **They must never name two different sizes for one sheet.** Both go by the lines and by one scale of the sheet, but count its witnesses each in its own way, so whoever joins them adds this to `without_odd`: when `sane::odd` names something else than just this one size, it is a question. When it names nothing, this rule may still speak: its witness is the contradiction.
- Tried with both joined, on a local copy: of 1568 wrong sheets of the sanity check a size was left out on 99, each time the wrong one and with the right part. On 98 the sanity check names the same one, on one it is silent. On the sheets of `tests/sheets` it names the same one on all 28. No sheet had two different names.
- Three tests of the sanity check have to learn it then: `sane::a_wrong_size_is_found`, `sane::marks_off` and `sane::whole::a_misread_digit_is_named` expect no part where there is one now, with the size named.
- A chain that is only rounded (3 x 33 = 100) is built by `rounding.rs` there, before this rule is asked. Nothing is left out then.

Not here: which lines are a view (`issue-301-views`); the flange, the slot and long centre lines (`issue-301-builder`).

**What can go wrong.** A number that was joined to the wrong two edges and happens to run from end to end is a second "number" for that length: it costs a mark or a question, never a silent box, as long as another number or a sure scale stands against it. A sheet with one number and no sure scale has no second witness; the number is taken only when it can be read in one way. Bent and mixed parts are not told apart from prismatic ones yet: their box is right, their name is not.

**Dropped.** One score in per cent for each candidate: two witnesses that agree are sure, two that differ are a mark, and no number between says more. Letting the builder call the body again when a feature does not fit: a slice that is called back has no input that a test can hold still.

**Cost to change.** Small: new files, and no file format.
