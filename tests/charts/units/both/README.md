# Sheets with inch and mm at a size: which one counts?

One of the two numbers is the one that the designer meant. The other one was converted and rounded: `1.18 [30.0]` is a part of 30 mm, `0.50 [12.7]` one of half an inch. These made-up sheets ask which of them the reader takes ([#301](https://github.com/mkinney/pdf2sc/issues/301), skill 3). What it does today stands in [decision 201](../../../../docs/decisions/201-ends-and-units.md). No PDF is kept here: the command draws them. **Do not make parts from these sheets.**

| First letter | What is on the sheets |
|---|---|
| a | one sign alone: brackets, a note, the title block, a tolerance, round numbers, more digits, or only the place |
| b | two signs that agree |
| c | signs against each other, a bought thread of the other unit, converted numbers that are rounded far or cut off |
| d | the two numbers of one size do not agree |
| e | a tolerance in both units |
| f | other forms: only some sizes have both, a table of conversions, three rows, a fraction, `30 (30)`, two sizes that only look like a pair |

    python3 tests/charts/units/both/score.py --list      all sheets, and each that is not right or marked
    python3 tests/charts/units/both/score.py --rule      the rule in rule.py beside the reader
    python3 tests/charts/units/both/score.py --only "a-inch-a [b]"    one sheet, with all that the reader says
    python3 -I tests/charts/units/both/pairs.py          only the PDFs and truth.json, in target/charts/units-both
    python3 -I tests/charts/units/both/chance.py         the arithmetic of the rule (steps 2 and 3) on parts by chance

In the names `a` is the main number and `b` the converted one, so `b [a]` has the main number in the brackets.

**What is true.** Each sheet knows its main unit, because the part was thought out in it, each main number, and why. On some sheets nobody can know it: then a mark or a question is right.

**The score:** the main unit is taken (**right**), the same with "check this" (**marked**), no unit is taken (**asked**), the converted numbers are taken with a mark or without one (**second, marked** and **second**), one unit is taken without a word where nobody can know it (**guessed**), and two numbers that do not agree are taken without a word (**disagree, unmarked**). A slip counts as marked when one of its two numbers is shown with a doubt, also when that doubt has another reason.

[known.json](known.json) has all that is not right or marked today, with the reason. The run fails when a sheet does worse, and also when it does better: then take it off the list. That a sheet stands there does not say that it may stay so.

[rule.py](rule.py) is the rule of decision 201 as it was proposed, and a second look at it: it shares no code with the reader, which has the rule in Rust ([main_unit.rs](../../../../reader/src/sizes/main_unit.rs)). It gets the true words of the sheet, so its score says nothing about how well they are read, and it was written with these sheets in view. [chance.py](chance.py) tries its arithmetic on other numbers. Neither was tried on real drawings.
