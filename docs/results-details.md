# The round trip in detail: the rounds before, the causes, private parts

**What holds now stands in [results.md](results.md).** This page keeps the earlier runs. All of its numbers are those of the programs of `07c9fac` and, unless a row says otherwise, of the reader of `2650b57`; only the [second pass over the private parts](#private-parts-second-pass) and the count for [#99](https://github.com/mkinney/pdf2sc/issues/99) are newer. That reader is an early state of [#22](https://github.com/mkinney/pdf2sc/pull/22) that never was on the page.

STEP file → drawing (PDF) → the page's reader → sizes → part → compared with the STEP file. The reader and the builder see **only the PDF**. How it works and how to repeat it: [tools/roundtrip](../tools/roundtrip/README.md). The rules: [decision file](decisions/8-round-trip.md). The first trial, with 100 parts: [round-trip.md](round-trip.md).

Measured on 2026-12-26 with the programs of commit `07c9fac`, the reader of commit `2650b57`, solidcraft-cli 0.68.0 and the FreeCAD library at commit `398e2846`.

## The score of that time

One part in five was set aside by a rule that stood in the repository before the first run ([family.py](../tools/roundtrip/family.py)). Nobody looked at a single result of it. It was read once at that time, after the last repair.

The same 262 sheets with the reader of `main` (`9b80c0f`), as the [review of #21](https://github.com/mkinney/pdf2sc/pull/21#issuecomment-8109032218) measured them: 1493 right, 2 joined to the wrong line, 259 of 262 drawings without a fault, every size right in 23 of 25 families.

### Library: 271 parts set aside

| Sizes set | Right | Right, not joined to its line | Wrong | Wrongly joined | Missed | Invented | Wrong, yet offered as fitting | Drawings without a fault |
|---|---|---|---|---|---|---|---|---|
| 1497 | **1495 (99.9 %)** | 2 | 0 | 0 | 0 | 0 | 0 | 260 of 262 |

| Built from | Same part | **Another part** | Not built | SolidCraft refused |
|---|---|---|---|---|
| what was read | 240 | **3** | 18 | 1 |
| the sizes as they were set | 243 | 3 | 15 | 1 |

9 of the 271 got no full drawing. By families: every size right in 24 of 25; every part built in 8 of 25, some in 1, none in 16. Sizes right with each family counted once: 99.9 %.

**Three parts came out as another part, without a word.** That is what must not happen. The parts that we worked on have none, so only the fifth shows it. It happens just as often with the sizes as they were set, which points to our drawing maker, builder or comparison and not to the reading. Which parts they are is not looked at. What was done about it stands in [results.md](results.md).

An earlier run over this fifth was stopped after 80 drawings, before anything was read. Those drawings were not used.

## What these numbers do not say

- **One look only.** SolidCraft drew every sheet, clean and to scale. Drawings of other programs, scans and old drawings are not measured here.
- **The library has few shapes.** 1224 of its 1417 simple parts belong to six families: round bars and plain cylinders 458, flat and square bars 249, hollow sections 188, angle bars 152, H and I beams 90, washers and rings 87. 87 of the 113 families have one part only. So read the line for families, not only the one for sizes.
- **The repairs were made with these sheets.** The four fifths that we worked on are close to perfect because we worked on them.
- **No tolerances, threads or notes** are on the sheets.
- **The builder is a measuring tool**, not what will build parts in SolidCraft for a person. It builds plates, turned parts and stepped blocks, and is meant to say why it builds nothing else. With these programs it did not always.

## What is simple enough, and what is not

Simple: one closed body of flat faces and cylinders, at most 60 faces, each shape and size once. A program sorts all 2911 STEP files of the library:

| Files | |
|---|---|
| **1417** | **simple, in 113 families** |
| 965 | free, ball or ring faces (threads are among them) |
| 278 | more than one body |
| 150 | the same shape in the same size as another file |
| 58 | cones |
| 30 | more than 60 faces |
| 8 | SolidCraft does not open or measure it |
| 4 | the body is not closed |
| 1 | not opened and measured within a minute |

Of the simple ones, 1146 were worked on (93 families, some of them in both groups) and 271 set aside: 233 are known shapes in other sizes, 38 are 20 whole families that nobody has worked on.

A simple part still gets no drawing when its sheet would not fix it. In the last round that was 31 of 1146: a detail too small for the paper (7), a face slanted in two directions (7), 4 each for a size that no view can carry, too many sizes for one side of a view, and a rounding that ends aslant at both ends, and 5 for three rarer reasons. With the programs of `3a19801`, a size that no view can carry stops 4 of all 1417 ([#99](https://github.com/mkinney/pdf2sc/issues/99)). In 2 of them two places lie less than 0.002 mm apart, and each view draws them as one line: a step of 0.001 mm on a memory card, and the middles of a retaining ring. They are now left out as "a step or an offset too small to be seen". The other 2 are pipe tees with nothing else within 5 mm of the place that has no size.

## The rounds

Each round ran over the same 1146 parts. Between two rounds the most frequent causes were mended, in the reader (#19, #20, #22, and #24 from its review) and in the drawing maker and the builder (#21).

| | Programs | Reader | Full drawings | Sizes set | Right | Not joined | Wrong | Wrongly joined | Missed | Invented | Drawings without a fault |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Before | `2578eac` | `7a798e0` | 1077 | 5331 | 4496 (84.3 %) | 731 | 51 | 0 | 53 | 0 | 650 (60 %) |
| Round 1 | `2578eac` | `00bb4b1` | 1077 | 5331 | 5330 (99.98 %) | 1 | 0 | 0 | 0 | 0 | 1076 (99.9 %) |
| Round 2 | `bd033a1` | `00bb4b1` | 1112 | 6018 | 6007 (99.8 %) | 3 | 1 | 6 | 1 | 0 | 1107 (99.6 %) |
| Round 3 | `3d420cb` | `7910898` | 1115 | 6050 | 6050 (100 %) | 0 | 0 | 0 | 0 | 0 | 1115 (100 %) |
| Last run | `07c9fac` | `2650b57` | 1115 | 6050 | 6050 (100 %) | 0 | 0 | 0 | 0 | 0 | 1115 (100 %) |

No round offered a wrong size of the library as fitting.

| | Same part / another / not built, from what was read | The same, from the sizes as they were set | Families: every size right | Families: every part built | Sizes right, each family once |
|---|---|---|---|---|---|
| Before | 639 / 0 / 438 | 872 / 0 / 205 | 11 of 38 | 6 of 38 | 88.2 % |
| Round 1 | 871 / 0 / 206 | 872 / 0 / 205 | 37 of 38 | 14 of 38 | 99.8 % |
| Round 2 | 1068 / 0 / 44 | 1069 / 0 / 43 | 62 of 67 | 29 of 67 | 99.0 % |
| Round 3 | 1070 / 0 / 45 | 1071 / 0 / 44 | 68 of 68 | 29 of 68 | 100 % |
| Last run | 1069 / 0 / 46 | 1070 / 0 / 45 | 68 of 68 | 28 of 68 | 100 % |

The last run follows one more repair, after the third round, that the private parts asked for: some parts came out as another part without a word. The builder now says that it cannot tell. That cost one library part, which is no longer built.

"Same part" means: the box, each hole and both bodies laid on each other agree within what the rounding of the numbers on the sheet can make (limits in the decision file). **By parts it looks solved, by families it is not:** only 28 of 68 shapes are built in every size that has a drawing.

The reader of `main` that day (`9b80c0f`, without #22) reads 6047 of the 6050 sizes of the last run right and does not join 3 diameters; the parts built are the same.

## The ten most frequent causes

Before the first repair, by parts (families in brackets):

| | Whose | Cause | Parts | Now |
|---|---|---|---|---|
| 1 | reader | "Sheet 1/1" taken for a second scale | 798 (37) | 0 |
| 2 | reader | a radius read, but not joined to its round | 422 (22) | 0 |
| 3 | builder | lines inside a view: a pocket, a rib or a step that no outline shows | 166 (10) | 9 (9) |
| 4 | reader | a length missed | 43 (8) | 0 |
| 5 | reader | the number beside a length taken as its words | 39 (7) | 0 |
| 6 | builder | a place without a size | 30 (5) | 5 (4) |
| 7 | drawing | no full drawing: a slanted face that runs into a round | 24 (20) | 0 |
| 8 | drawing | no full drawing: a round that no view shows from its open side | 12 (12) | 0 |
| 9 | reader | a diameter read, but not joined to its circle | 10 (5) | 0 |
| 10 | drawing | no full drawing: too many sizes for one side of a view | 9 (9) | 4 (4) |

What is left in the last run, all of it in the builder or the drawing maker: lines inside a view 9, a round that only dashed lines show 8, a detail too small for the paper 7, views that do not line up with one front view 7, a face slanted in two directions 7, a place without a size 5, an outline that is not the outermost one 4, a size that no view can carry 4, too many sizes for one side 4, a rounding that ends aslant 4, and 17 parts with nine rarer causes.

## Private parts, first pass

A second source, with far more kinds: 1624 private STEP files, with a sheet for each body up to ten. They stay private, so only totals stand here, and nobody else can check them. The program that chose them, split the files into bodies and made these tables is not in this repository either. Here a sheet is drawn even when it cannot say everything about the part; only sheets that do are built. A fifth is set aside by the same rule.

| | Sheets tried | Drawings | Sizes set | Right | Not joined | Wrong | Wrongly joined | Missed | Invented | Wrong, yet offered as fitting | Drawings without a fault |
|---|---|---|---|---|---|---|---|---|---|---|---|
| First run (`3d420cb`, reader `7910898`) | 2963 | 2878 | 48781 | 47933 (98.3 %) | 206 | 2 | 461 | 179 | 1 | 52 | 2622 (91 %) |
| Last run (`07c9fac`, reader `2650b57`) | 2963 | 2888 | 49138 | 48325 (98.3 %) | 207 | 2 | 425 | 179 | 1 | 10 | 2645 (92 %) |
| **Set aside** (same as the last run) | 591 | 564 | 10281 | **10121 (98.4 %)** | 24 | 4 | 110 | 22 | 0 | 0 | 520 (92 %) |

| | Same part / another / not built / refused, from what was read | The same, from the sizes as they were set | Families: every size right | Families: every part built | Sizes right, each family once |
|---|---|---|---|---|---|
| First run | 623 / **17** / 343 / 2 | 629 / 18 / 336 / 2 | 862 of 1036 | 96 of 1036 | 98.7 % |
| Last run | 637 / 0 / 347 / 2 | 645 / 2 / 337 / 2 | 872 of 1038 | 97 of 1038 | 98.8 % |
| **Set aside** | 91 / 0 / 56 / 4 | 92 / 0 / 55 / 4 | 175 of 206 | 10 of 206 | 99.2 % |

- **In about one sheet of twelve something is not read right**, mostly a number that the page joins to another line, does not join, or misses.
- **10 of 49138 sizes were wrong or joined to another line and still offered as fitting.** That is the fault that a person is least likely to notice. It is not mended.
- The first run counted 52 of them. Between the runs the score itself was corrected too: a circle that lies on its own round was counted as wrong when the points on it stood close together. So not all of the difference is a repair.
- 13 of the 2963 and 1 of the 591 were not finished within a minute, each tried twice.
- Left out before any drawing: 939 of the 2563 files, among them 350 with more than ten bodies and 280 without a solid body, and 269 that are not to be used or whose name is not clear.

## Private parts, second pass

Measured on 2026-12-26 and 27 with the programs and the reader of `60419be`, which `main` had then, and solidcraft-cli 0.68.0. The program for this pass is not in this repository either, so nobody else can check these numbers.

What is different from the first pass:

- **No limit on the number of bodies.** The limit of ten was a choice, not a technical one. 350 files have more; 320 of them have drawings now.
- **Each different body of a file gets one sheet**, equal ones only once. Two bodies are equal when a turn and a shift bring the faces of one onto the other; a mirror image is another body. The 967 files with several bodies have 99628 of them, 34289 different ones. 21365 of those are closed solids, the others are mostly open surfaces.
- **Ten minutes for measuring a file, and ten for all of its sheets**, the largest bodies first. 36 files had not opened within a minute; 22 of them have drawings now.
- 42 files that were left out before were tried too; 32 have drawings now.

| | Files with a sheet tried | Sheets tried | Drawings | Sizes set | Right | Not joined | Wrong | Wrongly joined | Missed | Invented | Wrong, yet offered as fitting | Drawings without a fault |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| May be looked at | 1649 | 18408 | 11510 | 178443 | 176050 (98.7 %) | 810 | 15 | 1085 | 483 | 2 | 69 | 10656 (92.6 %) |
| Set aside | 352 | 4015 | 2615 | 43034 | 42462 (98.7 %) | 214 | 4 | 297 | 57 | 0 | 46 | 2412 (92.2 %) |
| **Of these, files never read before** | 78 | 3513 | 2136 | 33888 | **33443 (98.7 %)** | 176 | 1 | 233 | 35 | 0 | 46 | 1974 (92.4 %) |

| | Same part / another / not built / refused, from what was read | The same, from the sizes as they were set | Families: every size right | Families: every part built | Sizes right, each family once |
|---|---|---|---|---|---|
| May be looked at | 1401 / **1** / 874 / 1 | 1416 / 1 / 859 / 1 | 1013 of 1312 | 98 of 1312 | 98.8 % |
| Set aside | 343 / 0 / 173 / 4 | 343 / 0 / 173 / 4 | 208 of 280 | 10 of 280 | 99.0 % |
| **Of these, files never read before** | 275 / 0 / 123 / 4 | 275 / 0 / 123 / 4 | 34 of 76 | 1 of 76 | 98.4 % |

- **One part came out as another part, without a word.** The likely cause is known and not mended, see [results.md](results.md#what-may-still-go-wrong).
- **115 of 221477 sizes were wrong or joined to another line and still offered as fitting**, about 1 in 1900. In the first pass it was 10 of 49138, about 1 in 4900, on fewer kinds of files.
  One cause was found with made-up sheets (#78): a number between two equally long places on one line, of which only one has a number. On 2800 crowded made-up sheets, 3 of 29852 sizes that were offered as fitting stood at the wrong line, all for this cause. Now none of 29827 does, and 22 right ones ask for a look. Whether it explains all 115 is not known: the private parts were not read again.
- The last row is the fairest score: what is set aside was fixed by the rule before the first sheet, and no reader or program was changed because of these files. The other files that are set aside had been read once before, by older programs.
- **The files are not independent.** More than twenty seem to hold the same assembly, going by their names and counts of bodies. Of the 14125 drawings, 8440 differ in their faces and sizes.
- 8298 of the 22423 sheets tried gave no drawing: for 6658 the ten minutes of their file were over (30 files), 1296 have no size that a view can carry, 214 have a flat face whose direction SolidCraft does not give, and 130 have rarer reasons.
- 1966 of the 2563 files have at least one drawing. Of the other 597, 370 have a technical reason (287 of them have no solid body), and 227 are not to be used or their name is not clear.
- 16 files that had a drawing in the first pass have none now, because the programs refuse more since.

## Sources

Parts of the [FreeCAD library](https://github.com/FreeCAD/FreeCAD-library), CC-BY 3.0. [sources.json](../tools/roundtrip/sources.json) names each of the 1417 with its authors, commits and licence. None of them, and no drawing made from one, is in this repository.
