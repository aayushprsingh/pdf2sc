# What kind of sheet: inch, mm, both or mixed

Made-up sheets that ask what kind they are, and in which unit each size is ([#301](https://github.com/mkinney/pdf2sc/issues/301)). The rule is [decision 301](../../../../docs/decisions/301-unit-kinds.md). No PDF is kept here: the command draws them. **Do not make parts from these sheets.**

| Kind | Sheets | What is on them |
|---|---|---|
| inch, mm | 16 each | one unit, and look-alikes: a bought thread, a drill, a pin or bar stock of the other unit, one size with a second unit |
| both | 16 | each size in both units, in eight forms |
| mixed | 22 | some sizes in the other unit: with a sign, without one (then a mark has to come), and two where nobody can know it (then a question is right) |

    python3 tests/charts/units/kinds/score.py --list      all sheets, and each size that is wrong or has no value
    python3 tests/charts/units/kinds/score.py --only "mixed-a thread too"    one sheet, with all that the reader says
    python3 tests/charts/units/kinds/score.py --reader <folder>    the reader of another checkout, for before and after
    python3 -I tests/charts/units/kinds/cases.py          only the PDFs and truth.json, in target/charts/units-kinds

**What is true.** Each part is drawn as large as it is, so the true length of each size is known, whatever its number says.

**The score** is a table: what the sheet is, and what the reader said. Below it stands how many sizes are in a wrong unit. One without a mark fails the run, and [known.json](known.json) cannot allow it. That list has all else that is not right today: one sheet with `4.724 (120)` at each size, where each whole number in brackets asks, because it can be a count.
