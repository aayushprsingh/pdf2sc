# What the drawing standards allow, and the case for each way

The standards for drawings allow 338 ways of writing a size that were looked at for [#301](https://github.com/mkinney/pdf2sc/issues/301). 95 of them had a case already. The other 243 are here: 198 had none, and 45 had one only in part. Each has its case now, in the files `cases/s*.txt`.

**All words are our own and all numbers are made up.** Only facts and paragraph numbers come from the standards; no sentence, table or figure of them is copied. The numbers in brackets say where the way stands. They were taken from a list that was made beside the books, and were not looked up a second time for this file.

Each line: the way, an example, what it means, what goes wrong when it is misread, the source, and the case. `(both)`, `(mm)` and `(inch)`: on which sheets it is used. "We have" says what the older cases show of it.

A case tries whether the reader takes the sizes of such a drawing as they are meant. Where the way says nothing about the shape, the case tries that it disturbs nothing: that is not the same as being understood. The ways that give a wrong part have whole sheets too, in [whole](whole/standard_parts.py).

## Had no case (198)

### Numbers and units

- **Space between thousands** `2 350` (mm): one number, not two. Mistake: reads 2 and 350 as two sizes. [NTC 1960:1996 (ISO 129:1985) figures of cl.4] Case: `std-thousands-space`.
- **Unit written after one odd size: IN on a mm sheet** `1.375 IN` (both): this one size is in inches, the rest is mm. Mistake: makes a 1.375 mm feature. [ASME Y14.5-2009 1.5.4, p.8] Case: `std-odd-unit-inch`.
- **Unit written after one odd size: mm on an inch sheet** `8 mm` (both): this one size is in mm, the rest is inch. Mistake: makes an 8 inch feature. [ASME Y14.5-2009 1.5.4, p.8] Case: `std-odd-unit-mm`, `std-odd-unit-mm-hole`.
- **Title block word for the unit system (METRIC, HYBRID)** `METRIC / HYBRID` (both): says which unit the sheet uses; hybrid means both are there. Mistake: misses the only sign of the unit. [NASA X-673-64-1F:1994 fig. 2b, p.6] Case: `std-unit-word-metric`, `std-unit-word-hybrid`.
- **Angle below one degree with decimals** `0.4°` (both): zero is written before the point, on inch sheets too. Mistake: takes the sheet for mm because of the zero. [ASME Y14.5-2009 1.5.5, p.9] Case: `std-angle-below-one-decimals`, `std-angle-below-one-inch`.
- **Conversion rounded inward** `.512/.508 -> 13.00/12.91` (both): the second unit is rounded so that it stays inside the first limits. Mistake: calls the two values a conflict. [NASA X-673-64-1F:1994 10.2.2.2d, p.92; Krulikowski, GD&T Pocket Guide, 2nd ed. p.112] Case: `std-converted-inward`.
- **Decimal point at half height** `41·7` (mm): the raised dot is the decimal point, not a times sign. Mistake: reads 417, or 41 times 7. [SP 46:2003 fig. 13.3-13.8, p.134-135; fig. 13.16, p.136] Case: `std-raised-point-length`, `std-raised-point-diameter`.
- **Angle in radians** `0.4 rad` (mm): the word rad stands for the unit; one full turn is about 6.28. Mistake: takes it for degrees or for a radius. [SP 46:2003 Table 14.1, p.137] Case: `std-radians`.

### Dimension lines, arrows and text place

- **Number at a leader that ends on the dimension line** `3 with a line to the size` (both): no room, so a thin line points at the dimension line; no arrow, no dot. Mistake: takes it for a note to an edge. [NTC 1960:1996 (ISO 129:1985) 4.4.2; NTC 1777:2001 (ISO 128:1982) 3.5] Case: `std-number-at-leader`.
- **Helper line broken where it crosses an arrow** `broken line` (both): still one line. Mistake: ends the size at the break. [ASME Y14.5-2009 1.7.2.1, p.11] Case: `std-broken-helper-line`.
- **Point fixed by two crossing helper lines** `41 to the crossing` (both): size goes to a corner that is not there (round or cut away). Mistake: measures to the start of the round. [ASME Y14.5-2009 1.7.2.2, p.11, fig. 1-12; NTC 1960:1996 (ISO 129:1985) 4.2.3] Case: `std-crossing-of-round-corner`.
- **Broken view, unbroken dimension line** `640 over a broken shaft` (both): the number is the full true length. Mistake: makes the part as short as drawn. [NTC 1960:1996 (ISO 129:1985) 4.2.5; NTC 1777:2001 (ISO 128:1982) 5.6; NASA X-673-64-1F:1994 3.2.3.4, p.28] Case: `std-broken-view-shaft`.
- **Leader dot inside a face** `dot + 6 THK` (both): the note is for the whole face, not for an edge. Mistake: takes the dot for a small hole. [ASME Y14.5-2009 1.7.4, p.12; NTC 1777:2001 (ISO 128:1982) 3.5; NASA X-673-64-1F:1994 3.2.3.3, p.28] Case: `std-leader-dot`.
- **Leader ending in a wavy line** `wavy end + note` (inch): also a leader. Mistake: takes the wave for a break. [NASA X-673-64-1F:1994 3.2.3.3, p.28] Case: `std-leader-wavy`.
- **One leader through several layers, one row of text for each** `3 dots on one line, 3 rows` (both): the first row is for the first layer that the leader names, and so on in order. Mistake: gives all rows to one part. [SP 46:2003 6.12 and fig. 6.55, p.28] Case: `std-leader-layers`.
- **Several leaders that start at one note** `one note, 3 arrows` (both): the note holds at each place that is touched. Mistake: uses the note once. [SP 46:2003 6.10 and fig. 6.38, p.26] Case: `std-leaders-from-one-note`.
- **Arrow to a short stroke beside a thick pipe line** `310 to a short stroke` (mm): the size goes to the outside or inside face of the pipe, not to its middle. Mistake: measures to the middle line, wrong by half the pipe. [SP 46:2003 9.1.3.2 and fig. 9.3, p.87] Case: `std-pipe-face`.

### Chains, base lines, ordinates, tables

- **Running sizes in two directions from one zero** `15 . 0 . 22` (both): left and right or X and Y from the same point. Mistake: puts both on one side. [NTC 1960:1996 (ISO 129:1985) 5.2.3, fig. 36] Case: `std-running-two-ways`.
- **Table of holes with X, Y (and Z)** `B2: X 1.1 Y .6 Z .4` (both): letter on the view, place and size in the table; Z is depth or THRU. Mistake: makes no holes at all. [ASME Y14.5-2009 1.9.3, p.20; NTC 1960:1996 (ISO 129:1985) 5.3.1] Case: `std-hole-table-x-y`, `std-hole-table-z`.
- **Table with columns +X -X +Y -Y** `col -X: 1.35` (inch): side of the zero is given by the column, not by a sign. Mistake: puts holes on the wrong side. [DOD-STD-00100D(AR):1987 fig. 100-7, p.100-9] Case: `std-hole-table-sides`.
- **X and Y written beside each point** `X=14 Y=8` (both): place of the point from zero. Mistake: takes them for two lengths. [NTC 1960:1996 (ISO 129:1985) 5.3.2] Case: `std-x-and-y-at-points`.
- **Station table for a curved outline** `ST 3: 9.4` (both): points of the curve, joined smoothly. Mistake: draws straight lines or nothing. [ASME Y14.5-2009 1.8.7, p.16, fig. 1-34] Case: `std-curve-stations`.
- **Offsets along a curve** `6 steps of 8` (both): upright sizes at steps along a line. Mistake: makes steps. [ASME Y14.5-2009 1.8.7, p.16, fig. 1-33] Case: `std-curve-offsets`.
- **Grid over an outline** `grid 10 mm` (both): each square has a given size; read the shape from it. Mistake: makes grooves of the grid. [ASME Y14.5-2009 1.8.8, p.16] Case: `std-curve-grid`.
- **Table of variants (same view, letters for sizes)** `A = 2.2 for -3` (both): one drawing, many parts; pick the row. Mistake: reads the letter A as a datum. [NASA X-673-64-1F:1994 4.16, p.56] Case: `std-variants`.
- **One step in brackets beside the equal-steps note** `(14)` (both): shows what one space is; not a new size. Mistake: makes an extra hole or space. [ASME Y14.5-2009 1.9.5, p.23; NTC 1960:1996 (ISO 129:1985) 6.2.1] Case: `std-step-in-brackets`.
- **Holes on a full circle with no angles** `8 holes, only Ø circle` (mm): spaced equally when it is plain to see. Mistake: stops because the angle is not there. [NTC 1960:1996 (ISO 129:1985) 6.2.2; ISO 1101:2017 (preview) 3.7] Case: `std-circle-without-angles`.
- **Chain of angles round a circle** `50°, 70°, 50°, 70°` (both): each angle goes from one hole to the next. Mistake: measures all from the same zero line. [IS 11669:1986 (ISO 129:1985) fig. 51, p.11] Case: `std-angle-chain`.
- **Equal steps along a curve: count X arc length** `3 x 70 with an arc sign` (mm): the arc sign over the number: steps are measured along the curve. Mistake: puts the holes at straight distances. [SP 46:2003 fig. 16.5, p.151] Case: `std-arc-steps`.
- **Length written on a thick line of a frame, no dimension line** `2 640 on a bar` (mm): straight distance between the two crossing points of the middle lines, not the cut length of the bar. Mistake: cuts the bars to this length, or drops the number. [SP 46:2003 17.3, p.152 and fig. 17.4, p.155] Case: `std-length-on-bar`.

### Rounds

- **Number without Ø on a plain circle or half view** `32 on a circle` (mm): the sign may be left out in ISO work if the shape is clear. Mistake: makes a square end or half size. [NTC 1960:1996 (ISO 129:1985) 4.4.4] Case: `std-circle-bare-number`.
- **CR** `CR4` (both): radius that must be smooth, no flats or dents; harder than R. Mistake: reads C as a chamfer or drops the size. [ASME Y14.5-2009 2.15.2, p.36; Krulikowski, Fundamentals of GD&T, 1997 p.37] Case: `std-controlled-radius`.
- **Size to a moved middle, with a zigzag in its line** `96 with zigzag` (both): the place size is also not as drawn. Mistake: puts the middle where it is drawn. [ASME Y14.5-2009 1.8.2.2, p.14] Case: `std-moved-middle`.
- **TRUE R** `TRUE R1.5` (both): true radius in a view that shows the round askew. Mistake: uses the drawn, flattened curve. [ASME Y14.5-2009 1.8.2.3, p.14-15] Case: `std-true-radius`.
- **FULL RADIUS in words** `FULL RADIUS` (inch): same as R alone. Mistake: leaves square ends. [DOD-STD-00100D(AR):1987 fig. 100-10, p.100-12] Case: `std-full-radius-words`.
- **R TO TWO R OF n MIN** `R TO TWO R OF .09 MIN` (inch): maker may choose: one full round, or two corner rounds of at least n. Mistake: makes n the only radius. [DOD-STD-00100D(AR):1987 fig. 100-9, p.100-12] Case: `std-one-or-two-radii`.
- **Chord** `31 straight line` (both): straight distance between arc ends. Mistake: uses it as arc length. [ASME Y14.5-2009 1.8.3, p.15; NTC 1960:1996 (ISO 129:1985) 6.1.1] Case: `std-chord`.
- **Two arrows where one end is a datum triangle** `Ø16 with a triangle` (both): the triangle takes the place of an arrow. Mistake: finds only half a size. [NTC 1831:2001 (ISO 1101) 8.2 note, p.10] Case: `std-triangle-for-arrow`.
- **Arc length with a radius in brackets** `740 with an arc sign (R 1 250)` (mm): the bracket names the curve along which the arc is measured. Mistake: measures the arc on the wrong edge. [SP 46:2003 fig. 17.2, p.154 and fig. 16.5, p.151] Case: `std-arc-with-its-radius`.

### Slots, flats, squares, keys, stock

- **Slot with partly round ends** `12 wide, R9` (both): ends have an R with a number bigger than half the width. Mistake: makes full round ends. [ASME Y14.5-2009 1.8.4, p.15, fig. 1-30] Case: `std-slot-flat-ends`.
- **Thin crossed lines on a face** `X in thin lines` (both): this face is flat (square end on a shaft, square opening). Mistake: cuts grooves along the cross. [NTC 1777:2001 (ISO 128:1982) 5.3] Case: `std-crossed-lines-shaft`, `std-crossed-lines-opening`.
- **FULL KNURL with a length** `.50 FULL KNURL` (both): length of full teeth only. Mistake: takes .50 for a step. [ASME Y14.5-2009 1.8.18, p.20] Case: `std-full-knurl`.
- **Bent rod or tube by crossing points** `90, 60, R15` (both): sizes go to where the straight middle lines meet; R at each bend. Mistake: joins the points with sharp corners or too long. [ASME Y14.5-2009 1.8.19, p.20; DOD-STD-00100D(AR):1987 201.2.4, fig. 200-4, p.200-6] Case: `std-bent-rod`.
- **Tube bend table** `pt 2: 40, 90°, 45°` (both): length, turn, bend for each point. Mistake: makes a straight tube. [ASME Y14.5-2009 1.8.19, p.20; DOD-STD-00100D(AR):1987 201.2.4.1, p.200-6] Case: `std-bend-table`.
- **Tube as OD X WALL** `.50 OD X .049 WALL` (inch): outside round and wall thickness. Mistake: takes .049 for a length. [DOD-STD-00100D(AR):1987 fig. 200-4, p.200-6] Case: `std-tube-od-wall`.
- **First outline before bending** `thin outline` (mm): thin line shows the blank before forming. Mistake: adds a second part. [NTC 1777:2001 (ISO 128:1982) 5.9] Case: `std-blank-outline`.
- **Profile: letter or small sign, sizes, hyphen, length** `L 60 x 40 x 5 - 750` (mm): L, T, I, H, U, Z give the shape; the last number is the cut length. Mistake: makes a solid block, or subtracts 750. [SP 46:2003 17.2, p.152 and Table 17.2, p.154] Case: `std-profile-by-letter`.
- **Profile by trade name and length** `IPE 120 - 900` (mm): a table gives the shape; the number is a name and the height. Mistake: finds no thickness and guesses. [SP 46:2003 fig. 16.5, p.151] Case: `std-profile-by-name`.
- **Tube or hollow bar without words** `Ø 48 x 3 ; □ 40 x 3` (mm): outside size first, wall last. Mistake: takes 3 for a length and makes a solid bar. [SP 46:2003 Table 17.1, p.153 and 9.1.3.1, p.87] Case: `std-tube-round`, `std-tube-square`.
- **DN and a number** `DN 80` (mm): trade size of a pipe, not a true diameter. Mistake: bores or turns 80. [SP 46:2003 9.1.3.1 and fig. 9.1, p.87] Case: `std-dn`.
- **Two DN with a stroke** `DN 150/DN 80` (mm): a piece that goes from one pipe size to another. Mistake: builds a fraction. [SP 46:2003 9.3.2.2 and fig. 9.13, p.89] Case: `std-dn-two`.
- **Pipe drawn as one thick line** `thick line, Ø 48 x 3` (mm): the line is the middle of the pipe; lengths go from middle to middle or to the end face. Mistake: makes a wire or a plate edge. [SP 46:2003 9.1, p.86 and 9.1.3, p.87] Case: `std-pipe-one-line`.
- **Sharp corner of a one-line pipe with R and an angle** `R25, 40°` (mm): the pipe is bent with this radius though the picture has a corner. Mistake: makes a mitred corner. [SP 46:2003 9.1.1, p.86 and fig. 9.4, p.88] Case: `std-pipe-bend`.
- **Hatched triangle or thin box beside a pipe in a 3D view** `triangle with 90 and 120` (mm): the pipe does not run along an axis; the sides of the triangle give its parts. Mistake: makes a plate out of the triangle. [SP 46:2003 9.6, p.91, fig. 9.28-9.30, p.92 and fig. 9.35, p.94] Case: `std-pipe-triangle`.
- **Height of a pipe with an arrow** `+2 700` (mm): height of the middle of the pipe; arrow at a short stroke: of its bottom or top. Mistake: takes +2 700 for a tolerance. [SP 46:2003 9.1.3.4, p.87 and fig. 9.5, 9.8, p.88] Case: `std-pipe-height`.

### Holes

- **Depth sign after two limits in one row** `Ø8.1 - 8.4 ↧ 17` (both): limits first, then depth. Mistake: takes 17 for a third limit. [ASME Y14.5-2009 3.3.15, fig. 3-17, p.43] Case: `std-limits-then-depth`.
- **Counterbore with corner radius** `⌴ Ø.60 ↧ .25 R.03` (both): R after the depth is the bottom round. Mistake: takes R for a new feature. [ASME Y14.5-2009 1.8.11, p.17] Case: `std-cbore-with-radius`.
- **Counterbore by what is left** `⌴ Ø18, 6 left in the side view` (both): thickness that stays, not the depth. Mistake: cuts 6 deep. [ASME Y14.5-2009 1.8.11, p.17] Case: `std-cbore-by-what-is-left`.
- **Countersink by depth and angle** `3 deep, 90°` (mm): ISO way: depth in place of the Ø. Mistake: takes the depth for the Ø. [NTC 1960:1996 (ISO 129:1985) 6.4.2] Case: `std-csk-by-depth`.
- **Countersink on a curved face** `⌵ on a round bar` (both): Ø counts at the lowest edge of the cut. Mistake: cuts too deep. [ASME Y14.5-2009 1.8.13, p.17] Case: `std-csk-on-bar`.
- **Counterdrill** `Ø.25, CDRILL Ø.50 ↧ .30` (both): wider drilled step with a cone at its floor. Mistake: makes a flat floor. [ASME Y14.5-2009 1.8.12, p.17; MIL-STD-12D:1981 p.20] Case: `std-counterdrill`.
- **Count in words of another language** `8 agujeros Ø 6` (mm): same meaning. Mistake: makes one hole. [NTC 1960:1996 (ISO 129:1985) 6.3; NTC 1831:2001 (ISO 1101) 5.2, p.5] Case: `std-count-spanish`.
- **Other side: CBOREO, CSKO, SFO** `CSK O` (inch): the wide part is on the far face. Mistake: cuts on the near face. [MIL-STD-12D:1981 p.20, p.68] Case: `std-other-side`.
- **Near side, far side** `NS / FS` (inch): face on which the feature is. Mistake: cuts the wrong face. [MIL-STD-12D:1981 p.49, p.29] Case: `std-far-side`.
- **Centre hole mark** `ISO 6411 - A 3,15/6,7` (mm): centre holes: must stay, may stay, must not stay. Mistake: makes a real hole 3.15 or drops a wanted one. [NTC 2048:1988 (ISO 6411)] Case: `std-centre-hole`.
- **Distance between middles by CRS** `45 CRS` (mm): 45 is from middle to middle. Mistake: reads "cold rolled steel" as in the American list. [IS 11670:1993 Table 1, p.2] Case: `std-crs`.
- **Count alone at a leader, the size stands beside** `6x` (mm): n equal features; their size is in the dimension lines at one of them. Mistake: waits for a number, or makes one. [IS 11669:1986 (ISO 129:1985) 6.2.3 and fig. 49, p.10] Case: `std-count-alone`.
- **Bare cross in steelwork** `thick cross, Ø15` (mm): a cross is a hole, a bolt or a rivet; the note at the leader tells which. Mistake: takes the cross for a middle mark and makes no hole. [SP 46:2003 16.2.1 and Table 16.1, p.149] Case: `std-steel-cross`.
- **V strokes on the hole cross** `cross with a V` (mm): V up: countersunk on this side; V down: on the far side; both: on both sides. Mistake: loses the countersink, or cuts the wrong face. [SP 46:2003 Table 16.1, p.149] Case: `std-steel-cross-v-near`, `std-steel-cross-v-far`, `std-steel-cross-v-both`.
- **Small flag at a hole cross, or a flag beside a bolt** `cross with a flag` (mm): drilled or fitted on site, not in the shop. Mistake: drills it in the shop. [SP 46:2003 Table 16.1, p.149 and Table 16.3, p.150] Case: `std-steel-cross-flag`.
- **Bolt or rivet with its length** `M10 x 35 ; Ø10 x 35` (mm): M: bolt size x length; Ø: rivet size x length. Mistake: takes 35 for a pitch or for the depth of a hole. [SP 46:2003 note to Table 16.1, p.149] Case: `std-bolt-with-length`, `std-rivet-with-length`.

### Angles, chamfers, tapers

- **Chamfer between faces that are not square** `4 along each face` (both): sizes follow the drawn directions. Mistake: makes a 45° cut. [ASME Y14.5-2009 1.8.16, p.19, fig. 1-45] Case: `std-chamfer-skewed`.
- **Edge break note** `EDGES BROKEN .006 + .010` (inch): all sharp edges are lightly cut; the smallest cut, then how much more is allowed. Mistake: takes the values for sizes of one edge. [DOD-STD-00100D(AR):1987 fig. 200-1, p.200-2] Case: `std-edge-break`.
- **Taper by two Ø and a length** `Ø20, Ø15, 40` (both): cone from both ends. Mistake: makes a step. [ASME Y14.5-2009 2.13, p.35] Case: `std-taper-two-ends`.
- **Taper by basic taper and basic Ø at a place** `[Ø18] at [12]` (both): Ø is true only at the marked place. Mistake: puts the Ø at the end. [ASME Y14.5-2009 2.13, p.35] Case: `std-taper-basic-place`.
- **Taper by name** `MORSE TAPER 2` (both): a table gives the cone. Mistake: reads 2 as a length. [ASME Y14.5-2009 2.13, p.35; MIL-STD-12D:1981 p.48 (MORT)] Case: `std-morse`.
- **Limited stretch beside a face, thick dash-dot line** `25 beside a thick chain line` (both): only this length gets the treatment or tolerance. Mistake: takes it for an edge or step. [ASME Y14.5-2009 1.7.3, p.11; NTC 1960:1996 (ISO 129:1985) 6.5.4] Case: `std-stretch`.
- **Hatched area in a chain outline** `patch 10 x 15` (both): only this patch is treated. Mistake: cuts a pocket. [ASME Y14.5-2009 1.7.3, p.12] Case: `std-patch`.
- **Cone by one Ø, a length and the taper or the whole angle** `Ø30, 45, 12°` (both): the other end follows from them. Mistake: says the second Ø is lost, or doubles the angle. [SP 46:2003 fig. 14.3-14.4, p.138 and Table 14.1, p.137] Case: `std-cone-whole-angle`.
- **Shaft chamfer by the end Ø and an angle** `Ø17, 30°` (both): Ø of the small end face; the angle is to the axis. Mistake: turns a step of Ø17. [IS 11669:1986 (ISO 129:1985) 6.4.1 and fig. 52, p.11] Case: `std-shaft-end`.
- **Corner sign with a number** `∟ -0.3` (mm): state of the edge; the number and its sign belong to the edge only. Mistake: takes -0.3 for a tolerance. [SP 46:2003 fig. 6.58, p.28 and Table 6.4, p.30] Case: `std-corner-sign`.

### Threads, gears, springs

- **Older series names NC, NF, NEF, NS** `1/4-28 NF-3` (inch): old names for coarse, fine, extra fine, special. Mistake: does not see a thread. [MIL-STD-12D:1981 p.49] Case: `std-thread-old-nf`, `std-thread-old-nc`.
- **Controlled root threads UNJ, UNR, MJ** `.190-32 UNJF-3A` (both): same size and pitch, rounded root. Mistake: does not see a thread. [NASA X-673-64-1F:1994 10.5 list, p.94] Case: `std-thread-rounded-root-unjf`, `std-thread-rounded-root-mj`.
- **Metric thread, many starts** `M16 X L4 - P2` (mm): L is the lead, P the pitch. Mistake: takes L4 for a length. [NTC 1993:1996 (ISO 6410-1:1993) 4.1] Case: `std-thread-many-starts`.
- **Letter after the thread class** `M9 x 1 - 6H - S` (mm): how long the threads hold each other: short, normal or long. Mistake: takes S for a spherical or side mark. [NTC 1993:1996 (ISO 6410-1:1993) 4.1, p.7] Case: `std-thread-class-letter`.
- **Fit of two threads with a stroke** `6H/6g` (mm): nut class / bolt class on an assembly. Mistake: takes it for one part. [NTC 1993:1996 (ISO 6410-1:1993) 4.1] Case: `std-thread-fit`.
- **LH** `M10 LH` (both): left-hand thread; nothing written means right-hand. Mistake: cuts a right-hand thread. [NTC 1993:1996 (ISO 6410-1:1993) 4.4; MIL-STD-12D:1981 p.42] Case: `std-thread-lh-metric`, `std-thread-lh-inch`.
- **RH written** `M10 RH` (both): only when the part has both hands. Mistake: little: the meaning stays the same or is easy to guess. [NTC 1993:1996 (ISO 6410-1:1993) 4.4] Case: `std-thread-rh`.
- **Thread length X, then drill Ø X depth** `M8 x 14/Ø6,8 x 19` (mm): short ISO form: thread / core hole. Mistake: takes 14/Ø6.8 for a fraction. [NTC 1993:1996 (ISO 6410-1:1993) 4.3] Case: `std-thread-and-drill`.
- **Thread length but no drill depth** `M8 x 16` (mm): the hole may be drawn as 1.25 times the thread length. Mistake: makes hole and thread end together. [NTC 1993:1996 (ISO 6410-1:1993) 4.3] Case: `std-thread-length-only`.
- **Thread one end, both ends** `TOE / TBE` (inch): rod threaded as named. Mistake: threads the full rod. [MIL-STD-12D:1981 p.72] Case: `std-thread-toe`, `std-thread-tbe`.
- **3/4 thin circle round a circle** `thin 3/4 ring` (both): thread in end view, not an open ring. Mistake: makes a second hole. [NTC 1993:1996 (ISO 6410-1:1993) 3.2.2] Case: `std-thread-end-view`.
- **Gear drawn as a plain disc with a chain line** `chain-line circle` (both): teeth are not drawn; a table gives them. Mistake: makes a disc of the outer Ø. [NTC 1832:1988 (ISO 2203); DOD-STD-00100D(AR):1987 fig. D-16, p.D-22] Case: `std-gear-disc`.
- **Gear or spline table** `TEETH 32, D.P. 16, 20°` (both): teeth, pitch, pressure angle, size over pins. Mistake: takes the values for part sizes. [DOD-STD-00100D(AR):1987 fig. D-15, D-16, p.D-22] Case: `std-gear-table`.
- **Spring drawn as one line, with a table** `WIRE Ø1.2, 9 COILS` (both): wire Ø, coils, free length, hand. Mistake: makes a rod. [NTC 1833:1996 (ISO 2162-1); DOD-STD-00100D(AR):1987 fig. D-1, D-3, D-4] Case: `std-spring-line`.
- **Thread length / hole depth, no drill Ø** `M8 x 14/19` (mm): full thread 14 deep, hole 19 deep. Mistake: reads the fraction 14/19. [SP 46:2003 fig. 6.50, p.27] Case: `std-thread-and-depth`.
- **Threaded hole as a crossing of middle lines only** `cross, M4 x 9` (mm): small threads need no circles; the note has all. Mistake: makes no hole. [SP 46:2003 11B.1.3 and fig. 11B.3, p.111] Case: `std-thread-bare-cross`.
- **Two pairs of dashed lines, or two dashed circles** `dashed thread` (both): a hidden threaded hole. Mistake: makes a stepped hole. [IS 10715-1:1999 (ISO 6410-1:1993) 3.2.3, p.2 and fig. 7, p.4] Case: `std-thread-hidden-side`, `std-thread-hidden-end`.
- **Thin slanted lines at the end of a thread** `18 + run-out 3` (both): run-out; it does not count in the thread length, but may have its own size. Mistake: makes a small cone, or counts it as full thread. [IS 10715-1:1999 (ISO 6410-1:1993) 3.2.6, p.3, 4.2.1, p.5 and fig. 13, p.6] Case: `std-thread-run-out`.
- **Bolt and nut drawn together** `stud in a hole` (both): the outer thread hides the inner one. Mistake: gives the hole the lines of the bolt. [IS 10715-1:1999 (ISO 6410-1:1993) 3.3, p.3 and fig. 8, p.4] Case: `std-stud-in-hole`.
- **Least thread length in words** `M10 x 1.5, 18 min. LENGTH` (mm): full thread at least this long. Mistake: loses the length, or takes 18 for the length of the part. [SP 46:2003 Annex A, example 2, p.184] Case: `std-thread-least-length`.
- **LH at a spring** `LH` (both): wound left; nothing written means right. Mistake: winds it right. [SP 46:2003 11C.3, p.113] Case: `std-spring-lh`.
- **Three short thin lines on a gear** `3 slanted lines` (both): direction of the teeth. Mistake: cuts three grooves. [SP 46:2003 11D.2.4, p.119] Case: `std-gear-slanted-lines`.

### Tolerances

- **One-sided plus in a hole table or note** `.312 +.005` (inch): hole may only be bigger. Mistake: adds .005 as a second size. [DOD-STD-00100D(AR):1987 fig. 100-7, p.100-9] Case: `std-only-plus`.
- **min., máx. in other languages** `14,5 máx.` (mm): the same, small letters with a point. Mistake: loses the word. [NTC 1722:2001 (ISO 406:1987)] Case: `std-max-spanish`, `std-min-spanish`.
- **Limits first, fit letters in brackets** `17.98/17.96 (18 f7)` (mm): same thing, other order; bracket is only a reminder. Mistake: takes 18 as a second size. [ASME Y14.5-2009 2.2.1, p.24] Case: `std-limits-then-fit`.
- **Fit with words or item numbers before each** `item 2: 18 +0.03/0` (mm): each value belongs to one part of the assembly. Mistake: gives both to one part. [NTC 1722:2001 (ISO 406:1987) cl.6] Case: `std-fit-of-two-items`.
- **General tolerance struck out and changed** `±.010 struck, ±.005` (inch): the new value under the old one holds. Mistake: uses the old one. [NASA X-673-64-1F:1994 2.4.6, p.23] Case: `std-general-struck-out`.
- **Note: untoleranced sizes are basic** `UNTOLERANCED DIMENSIONS ARE BASIC` (both): all plain sizes on the sheet are exact targets. Mistake: uses ±, and rejects or makes wrong parts. [ASME Y14.5-2009 2.1.1.2(b), p.24; Krulikowski, GD&T Pocket Guide, 2nd ed. p.18; Krulikowski, Fundamentals of GD&T, 1997 p.55] Case: `std-untoleranced-basic`.
- **Sizes hold before or after plating** `DIMENSIONS APPLY AFTER PLATING` (both): says which state is measured. Mistake: leaves no room for the coat. [ASME Y14.5-2009 2.4.1, p.26; NASA X-673-64-1F:1994 2.4.4.1, p.16; DOD-STD-00100D(AR):1987 fig. 200-1] Case: `std-after-plating`.
- **ST in a six-sided sign** `12 ±0.2 <ST>` (both): tolerance found by statistics; the maker needs process control. Mistake: reads a note flag or a nut. [ASME Y14.5-2009 2.17, p.36; Krulikowski, GD&T Pocket Guide, 2nd ed. p.5] Case: `std-st-sign`.
- **CF in a six-sided sign** `Ø20 <CF>` (both): broken surface counts as one. Mistake: reads a note flag. [ASME Y14.5-2009 2.7.5, p.29; Krulikowski, GD&T Pocket Guide, 2nd ed. p.3] Case: `std-cf-sign`.
- **Ⓘ after a size** `Ø14 Ⓘ` (both): form need not be perfect at the biggest size. Mistake: little: the meaning stays the same or is easy to guess. [ASME Y14.5-2009 2.7.3, p.28; Krulikowski, GD&T Pocket Guide, 2nd ed. p.107] Case: `std-letter-i`.
- **Ⓔ after a size** `Ø14 Ⓔ` (mm): ISO: form must be perfect at the biggest size. Mistake: reads 6 or O. [Krulikowski, Fundamentals of GD&T, 1997 p.373; Krulikowski, GD&T Pocket Guide, 2nd ed. p.107] Case: `std-letter-e`.
- **Tolerance in a table with a TOL letter** `[⌖ TOL K]` (both): frame has a letter, table gives the value. Mistake: loses the value. [ASME Y14.5-2009 3.7, p.46] Case: `std-tol-letter`.
- **Own general tolerance for cast and for machined sizes** `CAST ±2, MACHINED ±0.3` (mm): which one holds depends on how the face is made. Mistake: gives one tolerance to all sizes. [SP 46:2003 Annex A, example 1, p.183] Case: `std-cast-and-machined`.
- **Fit of two parts with a dash** `20 H8-f7` (mm): same as with a stroke: hole, then shaft. Mistake: reads limits or a minus. [SP 46:2003 B-6.4, p.187] Case: `std-fit-with-dash`.

### Frames and datums

- **Count above a frame** `5X over the frame` (both): frame is for n features. Mistake: uses it once. [NTC 1831:2001 (ISO 1101) 5.2, p.5; ASME Y14.5-2009 1.9.5] Case: `std-frame-count-above`.
- **Two frames stacked** `two boxes` (both): both hold. Mistake: keeps one. [NTC 1831:2001 (ISO 1101) 5.4, p.6; ASME Y14.5-2009 3.4.4, p.45] Case: `std-frame-two-stacked`.
- **One sign, two rows** `[⌖ two rows]` (both): upper row places the group, lower row holes to each other. Mistake: mixes the rows. [ASME Y14.5-2009 3.4.4, p.45; DOD-STD-00100D(AR):1987 fig. C-1, p.C-2] Case: `std-frame-one-sign-two-rows`.
- **Value / length in a frame** `0,02/50` (both): tolerance per this length. Mistake: makes a fraction. [NTC 1831:2001 (ISO 1101) 9.1, p.11; DOD-STD-00100D(AR):1987 fig. C-1, p.C-2] Case: `std-frame-per-length`.
- **Second value below for a short length** `0,08 over 0,03/100` (both): a finer limit inside the first. Mistake: little: the meaning stays the same or is easy to guess. [NTC 1831:2001 (ISO 1101) 9.2, p.11] Case: `std-frame-two-lengths`.
- **Old frame: datum before the value** `[⌖ A Ⓜ .010 DIA]` (inch): same meaning, older order. Mistake: takes the letter for the value. [DOD-STD-00100D(AR):1987 fig. C-1, p.C-2 (1966 and 1973 columns)] Case: `std-frame-old-order`.
- **Old frame: DIA, TOTAL, TIR or R after the value** `.010 DIA ; .008 TOTAL` (inch): says how the zone is measured. Mistake: halves or doubles the zone. [DOD-STD-00100D(AR):1987 fig. C-1, p.C-2] Case: `std-frame-old-total`.
- **Ⓢ in a frame** `[⌖ Ø.010 Ⓢ A]` (inch): regardless of size; needed for position before 1994. Mistake: reads 5 or 8. [Krulikowski, Fundamentals of GD&T, 1997 p.54; DOD-STD-00100D(AR):1987 fig. C-1, p.C-2] Case: `std-frame-letter-s`.
- **Datum letter with dashes** `[-B-]` (inch): old datum sign, up to 1982. Mistake: reads minus B, or a part mark. [DOD-STD-00100D(AR):1987 fig. 100-7, p.100-9, fig. C-1, p.C-2] Case: `std-datum-dashes`.
- **Datum sign on the dimension line** `▲ in line with Ø` (both): the middle line or middle plane is the datum, not the face. Mistake: takes the face. [ASME Y14.5-2009 3.3.2, p.38; NTC 1831:2001 (ISO 1101) 8.2, p.9] Case: `std-datum-on-size-line`.
- **Datum target circle** `Ø4 / A1` (both): upper half size of the spot, lower half name. Mistake: reads 4/A1 as a size. [ASME Y14.5-2009 3.3.3, p.38; NTC 2130:2000 (ISO 5459) 7.1, p.12] Case: `std-target-circle`.
- **Datum target point, line, area** `X` (both): cross, two crosses, hatched patch: where the fixture touches. Mistake: drills a hole. [NTC 2130:2000 (ISO 5459) 7.1.2, p.13; Krulikowski, Fundamentals of GD&T, 1997 p.371] Case: `std-target-point`, `std-target-line`, `std-target-circle`.
- **Ⓟ with a height** `Ⓟ 20` (both): zone is above the part, this high. Mistake: takes 20 for a depth. [NTC 1831:2001 (ISO 1101) 11, p.12; ASME Y14.5-2009 3.3.6, p.41; NASA X-673-64-1F:1994 app. A(o), p.108] Case: `std-frame-projected`.
- **All around circle on a leader** `o at the bend` (both): the frame is for the full outline. Mistake: reads a zero or a hole. [ASME Y14.5-2009 3.3.19, p.43; Krulikowski, Fundamentals of GD&T, 1997 p.371] Case: `std-frame-all-around`.
- **Double circle on a leader** `two circles` (both): all over: the whole part. Mistake: reads a bolt with a hole. [ASME Y14.5-2009 3.3.25, p.44; Krulikowski, GD&T Pocket Guide, 2nd ed. p.3] Case: `std-frame-all-over`.
- **Between sign** `K <-> L` (both): from point K to point L only. Mistake: reads two arrows as a size. [Krulikowski, Fundamentals of GD&T, 1997 p.371; Krulikowski, GD&T Pocket Guide, 2nd ed. p.3] Case: `std-frame-between`.
- **Words "zona común" or CZ** `0,1 CZ` (mm): one zone for several faces. Mistake: treats each alone. [NTC 1831:2001 (ISO 1101) 7.5, p.8; Krulikowski, GD&T Pocket Guide, 2nd ed. p.108] Case: `std-frame-cz`, `std-frame-zona-comun`.
- **MAJOR DIA, MINOR DIA, LD, MD, PD** `MINOR DIA` (both): which thread Ø the frame is for; without words: pitch Ø. Mistake: takes it for a new Ø. [ASME Y14.5-2009 2.9, p.31; Krulikowski, GD&T Pocket Guide, 2nd ed. p.18, p.108] Case: `std-frame-minor-dia`.
- **FIM, TIR, TIM in words** `.003 TIR` (inch): dial moves no more than this in one turn. Mistake: adds .003 to a size. [Krulikowski, Fundamentals of GD&T, 1997 p.300; MIL-STD-12D:1981 p.32, p.73] Case: `std-tir-in-words`.
- **Letter at arrows and a count with the letter above the frame** `4 x B over the frame` (mm): all faces with this letter have the tolerance; the letter is no datum. Mistake: takes B for a datum. [IS 8000-1:1985 (ISO 1101:1983) 7.4 and fig. 26, p.8] Case: `std-frame-letter-above`.
- **Words beside a frame** `not convex` (mm): limit the kind of error inside the zone. Mistake: drops the words. [IS 8000-1:1985 (ISO 1101:1983) 5.3, p.5] Case: `std-frame-words-beside`.
- **Frame joined to a datum triangle by a line, no letter** `[// 0,03] with a triangle` (mm): the triangle is the datum of this frame. Mistake: says that the datum is lost. [IS 8000-1:1985 (ISO 1101:1983) 8.3, p.9] Case: `std-frame-with-triangle`.
- **Two datum letters in one box without a dash** `[⌖ 0,03 AB]` (mm): both are datums and their order does not matter. Mistake: reads one datum "AB", or an order. [IS 8000-1:1985 (ISO 1101:1983) 8.4 and fig. 41, p.9] Case: `std-frame-two-letters`.
- **Two frames at one hole, arrows in two directions** `0,05 level and 0,15 upright` (mm): each value holds only along its own arrow. Mistake: uses the small value both ways, or keeps one. [IS 8000-1:1985 (ISO 1101:1983) 14.7.1 and fig. 78, p.16] Case: `std-frame-two-directions`.
- **Angle drawn at the arrow of a frame** `70° at the arrow` (mm): direction in which the error is measured. Mistake: takes it for an angle of the part. [IS 8000-1:1985 (ISO 1101:1983) 7.3, p.7 and 14.13.4, p.24] Case: `std-frame-angle-at-arrow`.
- **Triangle or frame arrow straight on a middle line** `▲ on the middle line` (mm): the common axis or middle plane of all features on that line. Mistake: ties it to one hole only. [IS 8000-1:1985 (ISO 1101:1983) cl.6, p.6 and 8.2, p.9] Case: `std-datum-on-middle-line`.
- **Thick chain line with a datum triangle** `25 long, ▲` (mm): only this stretch of the face is the datum. Mistake: uses the whole face. [IS 8000-1:1985 (ISO 1101:1983) 9.4 and fig. 45, p.10] Case: `std-datum-on-stretch`.

### Marks that change how a size counts

- **Line under a boxed size** `[85] with a line below` (both): the line is below the box. Mistake: takes it for a table row. [ASME Y14.5-2009 1.7.9, p.13] Case: `std-box-with-line-below`.
- **SCALE NONE** `SCALE: NONE` (both): no view may be measured. Mistake: finds a scale by itself. [NASA X-673-64-1F:1994 3.4, p.33] Case: `std-scale-none`.
- **Not mandatory (MFG DATA)** `Ø8 stock (NONMANDATORY)` (both): help for the shop, not a demand. Mistake: makes the shop size the final size. [ASME Y14.5-2009 1.4(f), p.8] Case: `std-not-mandatory`.
- **Both sides, each end, each face** `R3 BOTH SIDES ; EF` (inch): same thing again on the other side. Mistake: makes one side only. [MIL-STD-12D:1981 p.13, p.25; DOD-STD-00100D(AR):1987 fig. 200-1, p.200-2] Case: `std-both-sides-radius`, `std-both-sides-cbore`, `std-each-end`.
- **Two short strokes across the ends of a middle line** `= on the line` (both): only half is drawn; mirror it. Mistake: makes half a part. [NTC 1777:2001 (ISO 128:1982) 5.5; ASME Y14.5-2009 1.8.9, p.16, fig. 1-35] Case: `std-half-with-strokes-whole-size`, `std-half-with-strokes-half-size`.
- **Shown and opposite** `-1 SHOWN, -2 OPPOSITE` (both): one part as drawn, one mirrored. Mistake: makes two equal parts. [MIL-STD-100G:1997 406.12.2, p.44; NASA X-673-64-1F:1994 2.3.2, p.14; MIL-STD-12D:1981 p.51 (OPP HND)] Case: `std-shown-and-opposite`.
- **Model rules the missing sizes** `SEE MODEL` (both): sheet has few sizes; the CAD model has the rest. Mistake: says sizes are lost and guesses. [NASA KSC-GP-435 Vol. I Rev. H:2020 2.10.5] Case: `std-see-model`.
- **Level mark on building sheets** `+12,400` (mm): height above zero; the unit is not named, three decimals look like metres. Mistake: makes 12.4 mm or 12400 as a length. [NTC 1960:1996 (ISO 129:1985) cl.7; IS 11669:1986 (ISO 129:1985) 7.1, p.12] Case: `std-level-mark`.
- **Half-filled arrow at a level line** `half-black arrow, 0,000` (mm): the zero from which heights are measured. Mistake: takes it for a datum triangle. [IS 11669:1986 (ISO 129:1985) 7.2.1-7.2.2, p.12] Case: `std-level-zero`.

### Views and lines

- **Turned view** `ROTATED 25° CCW` (both): view is turned by the angle given. Mistake: builds the slope into the part. [DOD-STD-00100D(AR):1987 fig. 100-2, p.100-4; NASA X-673-64-1F:1994 3.5.2d, p.34] Case: `std-turned-view`.
- **Half section** `half hatched` (both): one half cut, one half outside; one part. Mistake: makes two different halves. [NTC 1777:2001 (ISO 128:1982) 4.7] Case: `std-half-section`.
- **Revolved section on the view** `thin oval in an arm` (both): cross shape turned in place, thin line. Mistake: cuts a hole or adds a boss. [NTC 1777:2001 (ISO 128:1982) 4.6] Case: `std-revolved-section`.
- **Ribs, shafts, bolts not hatched in a cut** `plain rib` (both): they are solid though not hatched. Mistake: makes a gap there. [NTC 1777:2001 (ISO 128:1982) 4.4; NASA X-673-64-1F:1994 3.5.2f, p.34] Case: `std-rib-not-hatched`.
- **Thin parts all black** `black line` (both): sheet or gasket in a cut. Mistake: loses the part. [NTC 1777:2001 (ISO 128:1982) 4.3] Case: `std-thin-part-black`.
- **Hatch stopped round a number** `24 in hatch` (both): the gap is only room for the text. Mistake: makes a hole in the material. [NTC 1777:2001 (ISO 128:1982) 4.1] Case: `std-hatch-round-a-number`.
- **Thin two-dash line: next part or other position** `double-dash outline` (both): not this part. Mistake: adds it to the part. [NTC 1777:2001 (ISO 128:1982) 5.1; NASA X-673-64-1F:1994 3.2.3.5, p.29; NASA KSC-GP-435 Vol. I Rev. H:2020 2.3f] Case: `std-next-part`.
- **Repeated detail drawn once or twice** `2 teeth drawn of 40` (both): the rest is there; count and pitch are given. Mistake: makes only the drawn ones. [NTC 1777:2001 (ISO 128:1982) 5.7; NASA X-673-64-1F:1994 fig. 8, p.29] Case: `std-repeated-teeth`.
- **Thin line that stops before the outline** `open thin line` (both): soft edge between two rounded faces. Mistake: makes a sharp edge or groove. [NTC 1777:2001 (ISO 128:1982) 5.2.2] Case: `std-soft-edge`.
- **Sizes on a 3D view** `40 along the slope of the view` (both): each line runs along an axis. Mistake: uses the length as drawn. [NASA KSC-GP-435 Vol. I Rev. H:2020 2.7d; Krulikowski, GD&T Pocket Guide, 2nd ed. p.117] Case: `std-sizes-on-3d`.
- **Small letter at the arrow, big letter at the view** `b at the arrow, B over the view` (both): the view marked with the big letter is what the arrow sees. Mistake: does not tie the two together. [SP 46:2003 8B.3.3, p.61 and fig. 8B.8, p.62] Case: `std-view-small-letter`.
- **Cone over rings with a filled arrow** `(E) under the front view` (mm): mirror view: the part is seen from above in a mirror below it; for building sheets. Mistake: takes it for first angle. [SP 46:2003 8B.3.4 and fig. 8B.10, p.62] Case: `std-mirror-view`.
- **Cut along a stepped or bent line** `A-A with two steps` (both): the picture joins several planes into one. Mistake: puts all features in one plane. [SP 46:2003 10.2.5.2-10.2.5.4 and fig. 10.13-10.14, p.100] Case: `std-stepped-cut`.
- **Hole turned into the cut** `flange with 4 holes` (both): the hole is drawn in the cut though it stands at another angle; the round view has the true place. Mistake: drills it at the wrong angle. [SP 46:2003 10.2.5.5 and fig. 10.15, p.100] Case: `std-hole-turned-into-cut`.
- **Cut shape beside the view, tied by a thin middle line** `cut of an arm` (both): cross shape at that line. Mistake: makes a second part. [SP 46:2003 10.2.6.3, p.100 and fig. 10.17, p.101] Case: `std-section-beside`.
- **Small cut inside a wavy or zigzag line** `open patch` (both): part of the view is cut open to show the inside. Mistake: makes a rough pocket. [SP 46:2003 10.2.8 and fig. 10.19, p.101] Case: `std-local-cut`.
- **Small view of one slot, tied by a middle line** `slot over a shaft` (both): shape of that slot only, placed the third-angle way. Mistake: makes a separate part. [SP 46:2003 8B.3.10, p.63-64 and fig. 10.30, p.104] Case: `std-slot-view`.
- **Half view without strokes, lines run a little over the middle** `open lines past the middle` (both): only half is drawn; mirror it. Mistake: makes half a part with small stubs. [SP 46:2003 10.3.5.2, p.104 and fig. 10.37, p.105] Case: `std-half-lines-run-over`.
- **Straight line where two round bodies meet** `cross bore in a bar` (both): a short way to draw the curve. Mistake: makes a flat or a step. [SP 46:2003 10.3.2.3, p.103] Case: `std-cross-bore`.
- **Thin two-dash line in a cut view** `outline over the cut` (both): belongs to the part, but stands in front of the cut. Mistake: drops it as "next part". [SP 46:2003 10.3.4, p.104] Case: `std-in-front-of-cut`.
- **Finished part in a thin two-dash line inside a raw part** `outline in outline` (both): the inner outline is the part after machining, the outer is the casting or forging. Mistake: makes the raw shape. [SP 46:2003 fig. 15.11, p.142 and Table 6.8, p.42] Case: `std-finished-in-raw`.
- **Slanted 3D view with short depth** `60 deep, drawn 30` (both): lines to the back are drawn at half size; the numbers are true. Mistake: takes the depth from the picture. [SP 46:2003 8C.3.3.2, p.68] Case: `std-oblique-half-depth`.

### Surface and process marks near sizes

- **Roughness class N** `N8` (mm): N8 stands for a value from a table. Mistake: reads 8. [NTC 1957:1996 (ISO 1302:1992); NASA X-673-64-1F:1994 10.2.1c, p.87] Case: `std-rough-class`.
- **Two roughness values stacked** `6,3 over 1,6` (both): upper and lower limit. Mistake: reads limits of a length. [NTC 1957:1996 (ISO 1302:1992)] Case: `std-rough-stacked`.
- **Extra stock on the roughness sign** `2 at the left of the sign` (mm): metal to leave for machining. Mistake: takes 2 for a step. [NTC 1957:1996 (ISO 1302:1992)] Case: `std-rough-stock`.
- **Roughness set on a size** `Ø14 H8 + sign` (mm): one mark for the face of this hole or chamfer. Mistake: joins the numbers. [NTC 1957:1996 (ISO 1302:1992)] Case: `std-rough-on-size`.
- **FAO, F1S, F2S** `FAO` (inch): which faces are machined. Mistake: reads letters as sizes. [MIL-STD-12D:1981 p.29; NASA X-673-64-1F:1994 2.4.4.8, p.22] Case: `std-fao`, `std-f1s`, `std-f2s`.
- **Case depth** `CASE .010 MIN` (inch): hard skin this deep. Mistake: cuts a pocket .010 deep. [DOD-STD-00100D(AR):1987 fig. 200-13, p.200-21] Case: `std-case-depth`.
- **Coating thickness** `.0004 +.0001 THK PLATE` (both): added to the face. Mistake: makes a sheet .0004 thick. [DOD-STD-00100D(AR):1987 fig. D-4; NASA X-673-64-1F:1994 2.4.4.4, p.18] Case: `std-coating`.
- **Roughness sign with a second sign in brackets** `Ra 3.2 (√)` (both): first value for all faces; the bracket says that some faces have another. Mistake: uses the bracket as a reference size. [SP 46:2003 15.5.2.1, p.145] Case: `std-rough-second-sign`.
- **Roughness sign that stands for one with a value** `√ = Ra 1.6` (both): key: the short sign on the view means the long one. Mistake: does not find the value. [SP 46:2003 15.5.2.2, p.146] Case: `std-rough-key`.
- **Numbers and a stroke before the roughness letters** `0.008-2.5 / Ra 1.6` (both): lengths used for measuring, in mm. Mistake: reads limits of a length. [SP 46:2003 Table 15.3, no. 3, p.147] Case: `std-rough-measuring-lengths`.
- **U and L before roughness** `U Ra 3.2, L Ra 0.8` (both): upper and lower limit. Mistake: reads L as a length. [SP 46:2003 Table 15.3, no. 5, p.147] Case: `std-rough-u-and-l`.
- **Letter or sign at the right of the roughness sign** `√ ⊥` (both): direction of the tool marks: = ⊥ X M C R P. Mistake: reads squareness, C as chamfer, R as radius. [SP 46:2003 Table 15.1, p.143] Case: `std-rough-direction-square`, `std-rough-direction-c`, `std-rough-direction-r`.
- **Roughness sign on a helper line or on a frame** `sign on a frame` (both): holds for the face that the line or frame belongs to. Mistake: joins the numbers. [SP 46:2003 15.5.1.3-15.5.1.4, p.144-145] Case: `std-rough-on-line`, `std-rough-on-frame`.
- **Coating code at the roughness sign** `Fe/Zn 8 c` (both): metal, coat and its numbers; no size of the part. Mistake: reads 8 as a size. [SP 46:2003 15.4.2 and fig. 15.9, p.142] Case: `std-coating-code`.
- **AS CAST EXCEPT WHERE SPECIFIED** `AS CAST EXCEPT WHERE SPECIFIED` (both): faces without a sign stay raw. Mistake: machines all faces. [SP 46:2003 Annex A, example 1, p.183] Case: `std-as-cast`.
- **Thick dashed line or thick dash-dot line beside a face** `thick line beside a shaft` (both): dashed: treatment is allowed here; dash-dot: treatment is wanted here. Mistake: treats the wrong stretch. [SP 46:2003 Table 6.8, lines 02.2 and 04.2, p.42] Case: `std-treated-allowed`, `std-treated-wanted`.

### Weld marks near sizes

- **Number behind the weld sign** `a4 (triangle) 120` (mm): length of the weld; nothing there: the full length. Mistake: takes 120 for a length of the part. [SP 46:2003 18.5.1 and 18.5.2.1, p.163] Case: `std-weld-length`.
- **s before a butt weld** `s5` (mm): how deep the weld must go; no number: right through. Mistake: reads 55. [SP 46:2003 18.5.2.2, p.163 and Table 18.5, no. 1, p.166] Case: `std-weld-s`.
- **Weld sign on the dashed line** `sign at the dashed line` (mm): weld is on the far side of the joint. Mistake: welds the near side. [SP 46:2003 18.4.5, p.163 and fig. 18.2, p.162] Case: `std-weld-far-side`.
- **Circle at the bend of a weld leader** `o at the bend` (both): weld goes all round the part. Mistake: reads a hole or a zero. [SP 46:2003 18.6.1, p.165] Case: `std-weld-all-round`.
- **Flag at the bend of a weld leader** `flag` (both): welded on site. Mistake: takes it for a note flag with a number. [SP 46:2003 18.6.2 and fig. 18.10, p.168] Case: `std-weld-on-site`.
- **Number in a fork at the end of a weld line** `<141` (mm): code of the welding process. Mistake: takes it for a size or a count. [SP 46:2003 18.6.3, p.168] Case: `std-weld-process`.
- **Spot, plug and slot welds** `6 ○ 5 (40)` (mm): size, sign, count, then distance or gap in brackets. Mistake: drills five holes of 6. [SP 46:2003 Table 18.5, no. 6-9, p.167] Case: `std-weld-spots`.

## Had a case only in part (45)

### Numbers and units

- **Note that gives the unit of the whole sheet** `ALL DIMENSIONS ARE IN MILLIMETERS` (both): all sizes without a unit are in this unit. Mistake: scales the part 25.4 times wrong. We have: tolerance sheet i1 has two units, no sheet whose only sign is this note. [ASME Y14.5-2009 1.5.3, p.8; NTC 1960:1996 (ISO 129:1985) 3.2.4; NASA X-673-64-1F:1994 2.4.4.1, p.16; NTC 1914:2001 (ISO 7200) 5.2.1] Case: `std-unit-note-mm`, `std-unit-note-inch`.
- **Fraction as a trade size** `3/8 pipe` (inch): a name for lumber or pipe, not the true size. Mistake: cuts a 0.375 round where the pipe is thicker. We have: A text has fractions, not as a trade name. [ASME Y14.5-2009 1.6, p.9; NASA KSC-GP-435 Vol. I Rev. H:2020 2.3p, 2.3t] Case: `std-trade-fraction`.
- **Small angle with a leading 0° or 0°0'** `0°20' ; 0°0'50"` (both): an angle below one degree. Mistake: reads 20 degrees. We have: tolerance sheet f1 ±0°30' only as a tolerance. [ASME Y14.5-2009 1.5.5, p.9; NTC 1722:2001 (ISO 406:1987) cl.7] Case: `std-angle-leading-zero-minutes`, `std-angle-leading-zero-seconds`.

### Dimension lines, arrows and text place

- **Middle line or outline used as helper line** `22 from the middle line` (both): allowed as an end of a size, never as the dimension line itself. Mistake: looks for a helper line and drops the size. We have: B1 between two hole middles. [NTC 1960:1996 (ISO 129:1985) 4.2.7; ASME Y14.5-2009 1.7.1 note, p.10] Case: `std-middle-line-as-helper`.
- **Size inside the outline** `14 inside the part` (both): allowed when it is clearer. Mistake: takes its lines for edges. We have: B3 radius inside, B8 between part edges. [ASME Y14.5-2009 1.7.8, p.13] Case: `std-size-inside`.

### Chains, base lines, ordinates, tables

- **Polar place: radius and angle** `R1.9, 35°` (both): hole at a distance and turned by an angle. Mistake: uses the radius as a round. We have: B4 EQ SP on a circle only. [ASME Y14.5-2009 1.9.4, p.22; NTC 1960:1996 (ISO 129:1985) 6.1.1] Case: `std-polar-place`.
- **Equal angles: count X angle (= whole)** `4X 15° (=60°)` (both): n equal turns. Mistake: makes one gap of 15°. We have: B4 EQ SP, no angle count. [ASME Y14.5-2009 1.9.5, p.23; NTC 1960:1996 (ISO 129:1985) 6.2.2] Case: `std-equal-angles`.
- **Holes: count X size inside a chain** `5 x Ø7` (mm): n features of this size. Mistake: reads 57. We have: B4 4X with leader. [NTC 1960:1996 (ISO 129:1985) 6.2.3] Case: `std-count-in-chain`.
- **Two parallel chains, one skipped size** `10, _, 12, whole 40` (both): the open space takes the error; the missing one can be worked out. Mistake: reports a lost size. We have: B2 chain + whole. [ASME Y14.5-2009 1.7.6-1.7.7, p.13] Case: `std-skipped-size`.

### Rounds

- **One note for all small rounds** `ALL FILLETS R.06` (both): every round without a size has this one. Mistake: leaves sharp corners. We have: B3 R TYP. [ASME Y14.5-2009 1.8.2.4, p.15; NASA X-673-64-1F:1994 2.4.4.8, p.22] Case: `std-all-fillets`.
- **Rounded corners, whole sizes to the outside** `60 x 40, R8` (both): lengths go to where the faces would meet. Mistake: adds the radius to the length. We have: B3, no case with overall sizes. [ASME Y14.5-2009 1.8.5, p.15] Case: `std-rounded-corners`.
- **R with MAX** `R.03 MAX` (both): anything from sharp up to this radius. Mistake: makes a fixed radius or none. We have: tolerance sheet g1 MAX. [ASME Y14.5-2009 2.5, p.26; Krulikowski, GD&T Pocket Guide, 2nd ed. p.7] Case: `std-radius-max`.
- **R with MIN** `R.09 MIN` (both): this radius or more, as the room allows. Mistake: little: the meaning stays the same or is easy to guess. We have: tolerance sheet g1 MIN. [ASME Y14.5-2009 2.5, p.26; Krulikowski, GD&T Pocket Guide, 2nd ed. p.7] Case: `std-radius-min`.
- **Angle of an arc** `48° in the arc` (both): the opening of the curve. Mistake: little: the meaning stays the same or is easy to guess. We have: B5 arc inside, not on a curved part. [ASME Y14.5-2009 1.8.3, p.15; NTC 1960:1996 (ISO 129:1985) 6.1.1] Case: `std-angle-of-arc`.

### Slots, flats, squares, keys, stock

- **Knurl with pitch, kind, Ø before and least Ø after** `0.8 PITCH DIAMOND, Ø20 before, Ø20.4 MIN after` (both): kind of pattern, how fine, and the size grown by it. Mistake: turns the shaft to the after size. We have: B7 knurl words, no before/after Ø. [ASME Y14.5-2009 1.8.18, p.20] Case: `std-knurl-before-and-after`.
- **Sheet by thickness, gauge in brackets** `.060 (16 GA)` (both): the linear size counts; gauge number is for help. Mistake: uses the gauge number as a size. We have: B7 16 GA alone. [ASME Y14.5-2009 1.4(h), p.8] Case: `std-gauge-in-brackets`.
- **Sheet part: sizes in bent form** `bent view has sizes` (inch): sizes are for the finished bent part; a flat pattern is only for help. Mistake: makes the flat pattern the part. We have: B7 bend legs. [NASA KSC-GP-435 Vol. I Rev. H:2020 2.3q] Case: `std-bent-form`.
- **Bar: sign of its section, sizes, hyphen, length** `□ 40 - 300` (mm): round, square, flat, six-sided, three-sided or half-round bar. Mistake: takes 40 - 300 for two limits. We have: B7 square sign on a view, no length behind a hyphen. [SP 46:2003 17.2, p.152 and Table 17.1, p.153] Case: `std-bar-by-sign`.
- **Plate as three numbers** `8 x 200 x 450` (mm): thickness, width, length. Mistake: turns the plate on its edge. We have: B9 PL .25 X 4 X 6 as a trap. [SP 46:2003 fig. 17.3, p.155] Case: `std-plate-three-numbers`.
- **Fall of a pipe: triangle with percent, ratio or degrees** `0.7 % ; 1:150 ; 2°` (mm): the point of the triangle shows the low end. Mistake: tilts it the wrong way. We have: B5 slope sign with a ratio only. [SP 46:2003 9.1.3.5, p.87 and fig. 9.6-9.8, p.88] Case: `std-fall-percent`, `std-fall-ratio`, `std-fall-degrees`.

### Holes

- **Hole with no depth and no view of it** `Ø.28` (both): depth must be plain from a view; else it is through. Mistake: makes it blind. We have: B4 side view. [ASME Y14.5-2009 1.8.10, p.16] Case: `std-hole-without-depth`.
- **Two or more counterbores in one note** `⌴ Ø16 ↧ 8, ⌴ Ø22 ↧ 3` (both): each row is the next step. Mistake: keeps only the first. We have: B4 four-row note. [ASME Y14.5-2009 1.8.11, p.17] Case: `std-two-cbores`.
- **Spotface sign with SF inside** `[SF] Ø22` (both): only cleans the face; with no depth: as little as gives a flat. Mistake: takes it for a counterbore without depth and stops. We have: B4 SPOTFACE in words. [ASME Y14.5-2009 1.8.14, p.17 and 3.3.13, p.42] Case: `std-spotface-sign`.
- **Spotface only in a note, not drawn** `SF Ø.9` (both): real, though no view shows it. Mistake: drops it. We have: B4 words. [ASME Y14.5-2009 1.8.14, p.18] Case: `std-spotface-not-drawn`.
- **Hole letters on the view, one note for all** `4X Ø6.4 INDICATED K` (both): all holes with this letter have this size. Mistake: takes the letter for a datum or section. We have: B4 letters and table. [ASME Y14.5-2009 1.7.4.1, p.12, fig. 1-16] Case: `std-hole-letters-one-note`.
- **Hole letters with a key** `K = 4 x Ø6` (mm): key says count and size; holes need no leader. Mistake: makes one hole. We have: B4 letters and table. [NTC 1960:1996 (ISO 129:1985) 6.5.1] Case: `std-hole-letters-key`.
- **Local note without a count** `Ø.19 at one of 4` (both): is for the one feature at the leader, unless each has a leader. Mistake: spreads it to all. We have: B4 leader. [NASA X-673-64-1F:1994 2.4.5, p.23] Case: `std-note-without-count`.
- **Drill number or letter in place of a size** `#7 DRILL` (inch): drill named by a list, not a length. Mistake: reads 7 inches. We have: B4 .359 DRILL. [MIL-STD-12D:1981 p.25, p.75 gives DR and the gauge name only] Case: `std-drill-number`.
- **Hole circle by PCD** `6 x Ø9 PCD 75` (mm): the holes stand on a circle of this diameter. Mistake: does not find the hole circle. We have: B4 circle of bolts says B.C.. [IS 11670:1993 Table 1, p.2] Case: `std-pcd`.

### Angles, chamfers, tapers

- **No angle written where lines are square** `(nothing)` (both): 90°, with the general angle tolerance. Mistake: reports a missing angle. We have: B5 right angle is written. [ASME Y14.5-2009 1.4(i), p.8; Krulikowski, Fundamentals of GD&T, 1997 p.12, p.178] Case: `std-square-unwritten`.
- **Chamfer in a hole by Ø and angle** `Ø14 X 90°` (both): Ø at the face, whole angle. Mistake: uses 14 as a leg. We have: B5 csk angle. [ASME Y14.5-2009 1.8.16, p.19, fig. 1-44] Case: `std-chamfer-in-hole`.
- **Taper as percent, stroke or number to one** `25 %` (both): 1:4, 1/4, 0.25:1 and 25 % are the same cone. Mistake: makes a slope of 25 degrees. We have: B5 taper sign with 1:5 only. [SP 46:2003 Table 14.1, p.137] Case: `std-taper-percent`, `std-taper-stroke`, `std-taper-to-one`.

### Threads, gears, springs

- **Trapezoid, pipe and other letters** `Tr 32 x 6; G 1/2` (mm): other thread shapes. Mistake: makes a plain round. We have: A text G1/4, no Tr. [NTC 1993:1996 (ISO 6410-1:1993) 4.1] Case: `std-thread-tr`, `std-thread-g`.

### Tolerances

- **One-sided tolerance in the row, no second value** `.640-.008` (inch): only one way; the other is zero. Mistake: takes it for limits .640 to .008 or a chain. We have: B6 40.0 -0.2 in mm; not on inch sheets. [DOD-STD-00100D(AR):1987 fig. 200-1, p.200-2; fig. D-16, p.D-22] Case: `std-only-minus`.
- **Class of the general tolerance as a word** `MEDIUM IS 2102` (mm): the table of the named standard gives the tolerance by size. Mistake: sees no tolerance. We have: tolerance sheet e has ISO 2768 with a letter, no word. [SP 46:2003 D-3, p.195] Case: `std-general-class-word`.

### Views and lines

- **First-angle sheet** `cone at the left, rings at the right` (mm): top view is below the front view; right side is at the left. Mistake: mirrors the part. We have: the list of ways only; no pair of test sheets. [NTC 1777:2001 (ISO 128:1982) 2.2.1, 2.3; Krulikowski, GD&T Pocket Guide, 2nd ed. p.113; SP 46:2003 fig. 8B.4, p.60] Case: `std-first-angle`.
- **Third-angle sheet** `rings at the left, cone at the right` (both): top view above, right side at the right. Mistake: mirrors the part. We have: all charts are single views. [NTC 1777:2001 (ISO 128:1982) 2.2.2, 2.3; NASA X-673-64-1F:1994 3.2.3.12, p.30; NASA KSC-GP-435 Vol. I Rev. H:2020 2.2q; Krulikowski, GD&T Pocket Guide, 2nd ed. p.113; SP 46:2003 fig. 8B.7, p.61] Case: `std-third-angle`.
- **Arrow and letter views** `B with an arrow` (mm): view is put anywhere; the arrow says from where. Mistake: places it by its spot on the sheet. We have: B9 section letters as traps. [NTC 1777:2001 (ISO 128:1982) 2.2.3; Krulikowski, GD&T Pocket Guide, 2nd ed. p.113] Case: `std-arrow-view`.
- **Detail with its own scale** `DETAIL C, SCALE 5/1` (both): sizes are true; picture is bigger. Mistake: makes the feature 5 times too big. We have: B9 scale and detail letters as traps. [NTC 1777:2001 (ISO 128:1982) 5.8; NASA X-673-64-1F:1994 3.4c, p.33; NASA KSC-GP-435 Vol. I Rev. H:2020 2.3k] Case: `std-detail-scale`.
- **Scale with a stroke or a colon** `1/4 ; 1:4` (both): 2/1 and 2:1 both mean bigger than life. Mistake: reads 1/4 as a size. We have: B9 scale as trap. [NASA X-673-64-1F:1994 3.4a, p.32; NTC 1580:1988 (ISO 5455)] Case: `std-scale-stroke`, `std-scale-colon`.
- **Thin line across a flat blank** `thin line on sheet` (both): here it is bent. Mistake: cuts or scores along it. We have: B7 bend note, not a blank with a bend line. [SP 46:2003 Table 6.8, line 01.1.11, p.41] Case: `std-bend-line`.
- **Item number in large digits, no circle** `a tall 7` (both): number of a part in the list, about twice as high as the sizes. Mistake: reads 7 as a size. We have: B9 part numbers in circles. [SP 46:2003 2.3.2, p.5] Case: `std-tall-item-number`.

### Surface and process marks near sizes

- **Rz, Rp and other letters** `Rz 12` (both): other ways to measure; not the same number as Ra. Mistake: compares it with Ra. We have: B9 Ra 1.6 only. [SP 46:2003 15.2.5, p.139 and fig. 15.12, p.144] Case: `std-rough-rz`, `std-rough-rp`.

### Weld marks near sizes

- **a or z before the weld triangle** `a4 ; z6` (mm): a: height of the weld; z: its leg. Mistake: makes the weld 1.4 times too big or too small. We have: B9 a weld as a trap, inch form without a letter. [SP 46:2003 18.5.2.3, p.163-164 and fig. 18.7, p.165] Case: `std-weld-a`, `std-weld-z`.
- **Broken weld: count x length (gap)** `4 x 30 (50)` (mm): n pieces, each this long, with this gap between. Mistake: takes (50) for a reference size. We have: B9 weld 2-6 is the American form. [SP 46:2003 Table 18.5, no. 4, p.166] Case: `std-weld-broken`.
