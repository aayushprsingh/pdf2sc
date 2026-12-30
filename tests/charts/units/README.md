# Unit sheets: inch or mm, when the sheet does not say it

Made-up sheets that do not name their unit, each with an easy part and enough sizes ([#301](https://github.com/mkinney/pdf2sc/issues/301), skill 3). No PDF is kept here: the command draws them. **Do not make parts from these sheets.**

| First letter | What is on the sheets |
|---|---|
| a | one sign alone |
| b | two signs that agree |
| c | signs against each other: a metric thread on an inch sheet, an old title block |
| d | both units at the sizes, in brackets and one above the other |
| e | old habits: inches with two decimals, mm with three |

What kind of sheet it is, inch, mm, both or mixed, has its own sheets and score in [kinds](kinds).

    python3 tests/charts/units/run.py            all sheets, as the CI runs them with each pull request
    python3 tests/charts/units/run.py --small    the small part, quick at the desk
    python3 tests/charts/units/run.py --only "c-mm-only 1-4-20 and .XXX"    one sheet, with all that the reader says
    python3 tests/charts/units/run.py --write "<why>"    writes known.json new; the reason is for the rows that it does not have yet
    python3 -I tests/charts/units/sheets.py      only the PDFs and truth.json, in target/charts/units

The score: **right** (the true unit is taken), **marked** (the same, with "check this"), **asked** (the person has to say it), **wrong** (the other unit, marked) and **wrong, unmarked**.

[known.json](known.json) has all that is asked or wrong today, each with its reason. The run fails when a sheet does worse than the list says. It fails too when one does better: then take it off the list. An unmarked wrong unit can not be put on the list. A better score is not always the aim: where the signs are against each other, to ask is right.

[probe](probe) is a small program around the reader and gives its answer as JSON. It is a crate of its own, so that the other builds do not know it. It repeats the order of `taken` in [plugin/importer/src/unit.rs](../../../plugin/importer/src/unit.rs): when that changes, change it here too.
