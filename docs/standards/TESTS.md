# Which ways the tests have

Read in the test files of three branches: `issue-266-charts`, `issue-301-tolerances` and `issue-301-units`. "Yes" means that a sheet or a text with this way exists there. It does **not** mean that the importer reads it right: the files `known.json` say that. No test was run for this list.

Names used here: "A text" and B1 to B9 are the charts of `issue-266-charts`; "tolerance sheets" those of `issue-301-tolerances`; "unit sheets" those of `issue-301-units`; "sheets" the made-up parts in `tests/sheets`; "old US sheets", "public sheets" and "scans" the other folders in `tests`.

**Of the 25 ways of HARM.md, 20 have no test, 2 are there in part, 3 are there.** The next tests should come from the top of the first table.

Other branches have some of them already, outside of these three: `issue-301-meaning` has texts with LH, with a unit of its own at one size, with a blank between thousands and with a counterbore sign without a depth; `issue-301-views` has tests for views. They are not counted here. Three things need a look:

- By its own notes, `issue-301-meaning` still loses the left hand at inch threads without a mark (number 3 in the table).
- `issue-301-meaning` wants a question at `20 -0.1` on an mm sheet, but the tolerance sheets want `50 -0.5` read as a one-sided tolerance (number 22). The proposal in `docs/decisions/141-one-sided-tolerances.md` (status: proposed) takes such a size without a look on inch sheets only. The tests should say the same thing.
- `issue-301-meaning` takes a counterbore sign with a Ø and no depth without a mark. That fits no edition: up to 1994 it is a spotface, later a depth is missing (number 21).

## 1. The 25 of HARM.md, in its order

| No. | What | Ways | In the tests | Where, or what is missing |
|---|---|---|---|---|
| 1 | View order without a sign | way-280, way-281 | **yes** | sheets, style `angle`: first angle by its sign only, or by nothing; marked or a question; sheets, style `angle` and all others |
| 2 | One part shown, the other opposite | way-273 | **no** | no sheet has it |
| 3 | Left-hand thread | way-184 | **no** | no sheet has it |
| 4 | The unit stands only in a note | way-010 | **partly** | the title blocks name the unit, but the numbers look the same way; no sheet where the note must win |
| 5 | One size in the other unit | way-009, way-008 | **no** | no sheet has it |
| 6 | Half view with two short strokes | way-271 | **no** | no sheet has it |
| 7 | Half view without strokes | way-302 | **no** | no sheet has it |
| 8 | Do not break through | way-346 | **no** | no sheet has it |
| 9 | Two depths in one ISO hole note | way-401 | **no** | no sheet has it |
| 10 | Thread depth and hole depth behind a stroke | way-192 | **no** | no sheet has it |
| 11 | Decimal point at half height | way-020 | **no** | no sheet has it |
| 12 | Thread, then the drill | way-185 | **no** | no sheet has it |
| 13 | The other side | way-144, way-145 | **no** | no sheet has it |
| 14 | Hole turned into the cut | way-298 | **no** | no sheet has it |
| 15 | Counterbore by what is left | way-130 | **no** | no sheet has it |
| 16 | Short stroke beside thin sheet | way-418 | **no** | no sheet has it |
| 17 | Thread size as a decimal | way-338 | **partly** | tolerance sheet h1 has a fraction size as a decimal; no number size such as .164 |
| 18 | Count with blanks round the cross | way-404 | **no** | no sheet has it |
| 19 | Spaces, not holes | way-061 | **yes** | B2 4X 10 (=40) |
| 20 | Count on a half view | way-407 | **no** | no sheet has it |
| 21 | Counterbore sign without a depth | way-345 | **no** | no sheet has it |
| 22 | One-sided tolerance in the row | way-204 | **yes** | tolerance sheets b1 (inch), B6 (mm), old US sheets |
| 23 | Blank between thousands | way-006 | **no** | no sheet has it |
| 24 | Plain sizes are exact targets | way-221 | **no** | no sheet has it |
| 25 | Datum sign on the edge of a round | way-375 | **no** | no sheet has it |

## 2. All ways

Of 445 ways the tests have 111, 46 partly, and 288 not.

### Partly

| Way | How it is written | What there is |
|---|---|---|
| way-010 | Note that gives the unit of the whole sheet: ALL DIMENSIONS ARE IN MILLIMETERS | the title blocks name the unit, but the numbers look the same way; no sheet where the note must win |
| way-012 | Fraction as a trade size: 3/8 pipe | A text has fractions, not as a trade name |
| way-016 | Small angle with a leading 0° or 0°0': 0°20' ; 0°0'50" | tolerance sheets f1 ±0°30' only as a tolerance |
| way-038 | Middle line or outline used as helper line: 22 from the middle line | B1 between two hole middles |
| way-040 | Size inside the outline: 14 inside the part | B3 radius inside, B8 between part edges |
| way-056 | Polar place: radius and angle: R1.9, 35° | B4 EQ SP on a circle only |
| way-063 | Equal angles: count X angle (= whole): 4X 15° (=60°) | B4 EQ SP, no angle count |
| way-065 | Holes: count X size inside a chain: 5 x Ø7 | B4 4X with leader |
| way-066 | Two parallel chains, one skipped size: 10, _, 12, whole 40 | B2 chain + whole |
| way-085 | One note for all small rounds: ALL FILLETS R.06 | B3 R TYP |
| way-086 | Rounded corners, whole sizes to the outside: 60 x 40, R8 | B3, no case with overall sizes |
| way-087 | R with MAX: R.03 MAX | tolerance sheets g1 MAX |
| way-088 | R with MIN: R.09 MIN | tolerance sheets g1 MIN |
| way-091 | Angle of an arc: 48° in the arc | B5 arc inside, not on a curved part |
| way-103 | Knurl with pitch, kind, Ø before and least Ø after: 0.8 PITCH DIAMOND, Ø20 before, Ø20.4 MIN after | B7 knurl words, no before/after Ø |
| way-105 | Sheet by thickness, gauge in brackets: .060 (16 GA) | B7 16 GA alone |
| way-110 | Sheet part: sizes in bent form: bent view has sizes | B7 bend legs |
| way-114 | Bar: sign of its section, sizes, hyphen, length: □ 40 - 300 | B7 square sign on a view, no length behind a hyphen |
| way-116 | Plate as three numbers: 8 x 200 x 450 ; 200 × 8 over 450 | B9 PL .25 X 4 X 6 as a trap |
| way-122 | Fall of a pipe: triangle with percent, ratio or degrees: 0.7 % ; 1:150 ; 2° | B5 slope sign with a ratio only |
| way-127 | Hole with no depth in its note: Ø9 at a leader | B4 side view |
| way-131 | Two or more counterbores in one note: ⌴ Ø16 ↧ 8, ⌴ Ø22 ↧ 3 | B4 four-row note |
| way-136 | Spotface sign with SF inside: [SF] Ø22 | B4 SPOTFACE in words |
| way-137 | Spotface only in a note, not drawn: SF Ø.9 | B4 words |
| way-138 | Hole letters on the view, one note for all: 4X Ø6.4 INDICATED K | B4 letters and table |
| way-139 | Hole letters on the view with a key, with or without a count in the key: K = 4 x Ø6 ; K = Ø6 | B4 letters and table |
| way-143 | Local note without a count: Ø.19 at one of 4 | B4 leader |
| way-150 | Hole circle by PCD: 6 x Ø9 PCD 75 | B4 circle of bolts says B.C. |
| way-157 | No angle written where lines are square: (nothing) | B5 right angle is written |
| way-161 | Chamfer in a hole by Ø and angle: Ø14 X 90° | B5 csk angle |
| way-171 | Taper as percent, stroke or number to one: 25 % | B5 taper sign with 1:5 only |
| way-180 | Trapezoid, pipe and other letters: Tr 32 x 6; G 1/2 | A text G1/4, no Tr |
| way-191 | Spring drawn as one line, with a table: WIRE Ø1.2, 9 COILS | old US sheets, a torsion spring with a table |
| way-228 | Class of the general tolerance as a word: MEDIUM IS 2102 | tolerance sheet e has ISO 2768 with a letter, no word |
| way-232 | Count above a frame: 5X over the frame | old US sheets, a count beside a hole with a frame |
| way-282 | Arrow and letter views: B with an arrow | B9 section letters as traps |
| way-285 | Scale with a stroke or a colon: 1/4 ; 1:4 | B9 scale as trap |
| way-306 | Thin line across a flat blank: thin line on sheet | B7 bend note, not a blank with a bend line |
| way-308 | Item number in large digits, no circle: a tall 7 | B9 part numbers in circles |
| way-317 | Coating thickness: .0004 +.0001 THK PLATE | old US sheets, in a note |
| way-320 | Rz, Rp and other letters: Rz 12 | B9 Ra 1.6 only |
| way-328 | a or z before the weld triangle: a4 ; z6 | B9 a weld as a trap, inch form without a letter |
| way-330 | Broken weld: count x length (gap): 4 x 30 (50) | B9 weld 2-6 is the American form |
| way-338 | Inch thread size written as a decimal: .164-32 UNC-2A ; .4375-14 UNC-2B | tolerance sheet h1 has a fraction size as a decimal; no number size such as .164 |
| way-339 | Thread in decimal inches on a metric sheet: 0.375-24 UNF-2A, PD 8.7-8.8 | unit sheets `both` |
| way-398 | Number in a circle or other small frame beside each size: 14 in a circle | unit sheets |

### Yes

| Way | How it is written | Where |
|---|---|---|
| way-001 | Inch size below one, no zero before the point: .38 | A text .5 .500 |
| way-002 | mm size below one, zero before the point: 0.7 | A text 0.5 |
| way-003 | mm whole number without point: 34 | B2, B8 |
| way-004 | Inch size with zeros added to match its tolerance: 1.250 ±.004 | tolerance sheets a1, e01 |
| way-005 | Decimal comma: 7,25 | A text 12,7; B8 DIN comma |
| way-007 | Comma between thousands: 1,480.5 | A text 1,234.5 |
| way-013 | Fraction as a real size on building sheets: 7 5/8 | A text, tolerance sheets a1 |
| way-014 | Degrees with decimals: 17.4° | A text 7.5° |
| way-015 | Degrees, minutes, seconds: 12°15'30" | B5 32°30'; A text |
| way-018 | Two units together, second in brackets or below: 1.500 [38.1] | B6 two units, tolerance sheets i1 i2 |
| way-022 | Number in a gap of the line: <- 2.40 -> | B1 text in gap |
| way-023 | Number above an unbroken line: 46 over the line | B1 text over line |
| way-024 | Number turned, read from the right: 28 turned 90° | B1 upright turned |
| way-025 | Number on a slanted line, turned with it: 33 on a slope | B1 along a slope |
| way-026 | All numbers level: 33 level on an upright line | B1 upright level |
| way-027 | Arrows outside, number between or beside: ->.09<- | B1 arrows outside |
| way-028 | Dot or slash in place of arrows in a row of narrow places: 5 . 4 . 5 | B1, B8 |
| way-029 | Oblique stroke at both ends: /-- 120 --/ | B8 slashes |
| way-030 | Open, closed or filled arrowhead: -> | B8 |
| way-031 | Text on the extension of the line: <-> 6.5 on the tail | B1 text on a shoulder |
| way-033 | Only part of a dimension line is drawn, number near one arrow: Ø84 beside one arrow | B1 half a dimension; B3 one arrow |
| way-034 | Slanted extension lines: .31 with leaning lines | B1 slanted extension lines |
| way-035 | Helper line starts with a gap from the part: gap | B8 wide gap |
| way-039 | Broken view, unbroken dimension line: 640 over a broken shaft | sheets, style `broken`; gives a question |
| way-041 | Zero circle at one end: o-> 18.2 ±0.1 | B2 running sizes, B8 circle at zero |
| way-042 | Leader arrow on an edge: arrow | B4 leaders |
| way-048 | Chain of sizes: 12, 9, 15 | B2 chain |
| way-049 | All sizes from one base line: 12, 21, 36 | B2 base line |
| way-050 | Running sizes on one line from a zero circle: 0 . 12 . 21 . 36 | B2 running sizes |
| way-052 | Ordinates without dimension lines: 0, .75, 1.60 | B2 ordinates |
| way-060 | Table of variants (same view, letters for sizes): A = 2.2 for -3 | sheets, style `table`; no single right part |
| way-061 | Equal steps: count, cross, step, and the whole in brackets, with or without the equals sign, or only behind an equals sign: 5X 14 (=70) ; 5 × 14 (70) ; 5x14 = 70 | B2 4X 10 (=40) |
| way-070 | Ø before the number: Ø1.40 | B3 |
| way-072 | DIA after the number: 1.12 DIA | B3 1.00 DIA |
| way-073 | SØ before the number, or a word for ball before Ø or R: SØ18 ; Cầu Ø18 | B3 |
| way-074 | R before the number: R6 | B3 |
| way-075 | SR: SR9 | B3 |
| way-077 | Radius line bent like a Z: R140 with bend | B3 far middle |
| way-079 | Small cross at the middle of a radius: cross + sizes | B3 radius from middle |
| way-080 | Radius with no middle shown: R5 | B3 radius without middle |
| way-082 | R alone, no number: 2X R | B3 full radius |
| way-089 | Arc length: arc sign over the number or before it: 34 under an arc sign ; ⌒34 | B3 arc length |
| way-092 | Several Ø on a side view, stacked: Ø20 Ø28 Ø35 | B3 on side view |
| way-095 | Slot: width, middle to middle, 2X R: .32, 1.10, 2X R | B7 middles + 2X R |
| way-096 | Slot: width X whole length at a leader: 9 X 31, 2X R | B7 .40 X 1.00 SLOT |
| way-097 | Slot: width and whole length as sizes: 9 and 31 | B7 slot length + width |
| way-099 | Square sign before the number: □18 | B7 |
| way-101 | Across flats by words: .75 ACR FLT / WAF | B7 hexagon flats |
| way-102 | Key slot depth measured from the far side or from the axis: 21.4 from below ; 28.3 in a bore of 25 | B7 keyway rest |
| way-106 | Stock size: Ø12 STOCK | B7 stock size |
| way-124 | THRU: Ø.28 THRU | B4 THRU |
| way-125 | Depth sign: Ø6 ↧ 14 | B4 blind |
| way-128 | Counterbore sign: Ø7 THRU ⌴ Ø12 ↧ 5 | B4 |
| way-132 | Countersink sign: ⌵ Ø11 X 82° ; ⌵Ø11 × 90° | B4 |
| way-140 | Count before the size, glued to its cross: 6X Ø.19 ; 6× Ø9 | B4 4X |
| way-141 | Count in words after the size: Ø.19 6 PLACES / 7 PL | A text 4 PLCS |
| way-146 | Drill number or letter in place of a size: #7 DRILL | B4, a drill number |
| way-147 | Size only, no process: Ø.250 +.002 | B4 DRILL/REAM has both |
| way-156 | Angle in an arc: 38° | B5 |
| way-158 | Chamfer length X 45°: 2 X 45° | B5 .25 X 45° |
| way-159 | Chamfer leg X leg in a note: 1.5 X 1.5 | B5 .25 X .25 |
| way-160 | Chamfer length and other angle with lines: 3, 30° | B5 |
| way-163 | Edge break note: EDGES BROKEN .006 + .010 | old US sheets |
| way-164 | Taper sign: ▷ 0.15:1 | B5 taper sign |
| way-168 | Slope sign: ◺ 0.12:1 | B5 slope sign |
| way-175 | Unified thread: 3/8-16 UNC-2B | B4, tolerance sheets h1 |
| way-178 | Metric thread with x in small letters: M12 x 1,25 | B4 M10x1.5 |
| way-181 | Pipe thread words NPT, NPTF, NPSC: 3/8-18 NPT | A text 1/8 NPT |
| way-190 | Gear or spline table: TEETH 32, D.P. 16, 20° | old US sheets, two gears |
| way-198 | LH at a spring: LH | old US sheets, LEFT HAND in the table of a spring |
| way-200 | Plus-minus: 40 ±0.2 | B6, tolerance sheets a1 a2 |
| way-201 | Unequal plus and minus, stacked or on one line with a stroke: 30 +0.3/-0.1 | B6, tolerance sheets b1-b3 |
| way-202 | One side zero, mm: 30 +0.2/0 | B6 one is 0 |
| way-203 | One side zero, inch: .750 +.004/-.000 | tolerance sheets b1 |
| way-204 | One deviation only behind the size: .640-.008 ; .312 +.005 ; 60-0,3 | tolerance sheets b1 (inch), B6 (mm), old US sheets |
| way-205 | Limits, one over the other: 25.4/25.1 | B6, tolerance sheets c1 c2 |
| way-206 | Limits in one row: 25.1-25.4 | B6, tolerance sheets c1 |
| way-207 | MAX alone: 5 MAX | B6, tolerance sheets g1 |
| way-208 | MIN alone: 5 MIN | B6, tolerance sheets g1 |
| way-210 | Fit letters after the size: 18 H8 ; 18 f7 | B6, tolerance sheets d1 |
| way-211 | Fit letters with limits in brackets: 18 f7 (17.98/17.96) | B6 H7 (+0.021/0) |
| way-213 | Fit of two parts, stroke or stacked: 18 H8/f7 | B6 H7/g6, tolerance sheets d1 |
| way-215 | General tolerance by number of decimals: .XX ±.02 .XXX ±.005 | tolerance sheets e01 |
| way-216 | General tolerance by standard name: ISO 2768-m ; ISO 2768-m-K | tolerance sheets e ISO 2768 |
| way-218 | Angle tolerance: 25° ±0°15' | tolerance sheets f1 |
| way-219 | Boxed size: [35] | B6 basic, tolerance sheets g2 |
| way-220 | BSC or BASIC: 1.40 BSC | tolerance sheets g1 |
| way-222 | Sizes hold before or after plating: DIMENSIONS APPLY AFTER PLATING | old US sheets |
| way-231 | Tolerance frame: [⌖ Ø.012 Ⓜ A B] | A text, B6, B9 |
| way-240 | Datum letter with dashes: [-B-] | old US sheets |
| way-241 | Datum triangle, filled or open: [B]-▲ | A text datum A, B9 datum |
| way-243 | Two letters with a dash in one box: A-B | A text runout A-B |
| way-261 | Brackets round a size: (3.25) | B1, B6, tolerance sheets g1 |
| way-262 | REF after or under a size: 3.25 REF | B1 REF, tolerance sheets g1 |
| way-263 | Line under a size: 85 underlined | B1 not to scale |
| way-265 | NTS in words: NTS | B1 NTS |
| way-268 | TYP: R.05 TYP | B3, B5 TYP |
| way-269 | Both sides, each end, each face: R3 BOTH SIDES ; EF | old US sheets |
| way-270 | Equal length on both sides of a middle line: 50 across the middle | B2 same on both sides |
| way-272 | Half view, dimension line stops past the middle: Ø60 on a half | B1, B3 half shown |
| way-275 | Number in a flag, six-sided or three-sided frame at a size: 18 and a framed 4 | B9 note hexagon |
| way-276 | Change letter or triangle at a size: R.12 (was R.20) | B9 change triangle |
| way-277 | Boxed or cornered numbers next to a size: zone names: SH 2, C4 | B9 frame zones |
| way-280 | First-angle sheet: cone at the left, rings at the right | sheets, style `angle`: first angle by its sign only, or by nothing; marked or a question |
| way-281 | Third-angle sheet: rings at the left, cone at the right | sheets, style `angle` and all others |
| way-284 | Detail with its own scale: DETAIL C, SCALE 5/1 | sheets, style `detail`; gives a question |
| way-309 | Roughness sign with a value: 3,2 ; 63 ; √ 1,25 | B9 roughness |
| way-315 | Hardness with limits: RH C 45 TO 50 | B9 hardness |
| way-341 | AVG after a diameter: Ø640 ±1 AVG | public sheets |
| way-370 | +x and -y both on the plus side: 18 +0.4/+0.1 | tolerance sheets b |
| way-419 | t= at a leader with a dot: t=4 | B7 |

### No

They stand in [TESTS-NO.md](TESTS-NO.md).
