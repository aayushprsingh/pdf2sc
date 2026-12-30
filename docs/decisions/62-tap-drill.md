## #62 - A thread without a drill gets the usual one, and what else is assumed

**Proposed** in the pull request that adds this file. That a tap drill may be assumed, from a published table, was said in [this comment](https://github.com/mkinney/pdf2sc/issues/62#issuecomment-8116486168).

**Why.** Shop drawings write `4X #4-40 UNC-2B THRU` and no drill. Until now such a hole was a diameter without a size, and the whole part was refused.

**The table** is in [thread_table.rs](../../plugin/src/build/thread_table.rs): 33 inch threads from #0-80 to 1-8, 18 metric ones from M1.6 to M14.
- **From two public charts, read on 2026-12-27:** [Drill and Tap Chart](https://medesign.seas.upenn.edu/index.php/Guides.TapDrillChart), University of Pennsylvania, and [Tap & Drill Chart](https://web.mae.ufl.edu/designlab/Lab%20Assignments/EML2322L%20Tap%20Drill%20Chart.pdf), LittleMachineShop.com, pages 1 and 2.
- **Only what stands in both, with the same drill,** for the metric threads and the inch ones as far as 1/2-20.
- **13 more inch threads by a published standard** (proposed for [#74](https://github.com/mkinney/pdf2sc/issues/74)): [Screw Threads and Tap-Drill Sizes](https://nvlpubs.nist.gov/nistpubs/Legacy/CS/cs24-43.pdf), Commercial Standard CS24-43, National Bureau of Standards, 1943, tables 122 (pages 43 and 44) and 123 (pages 45 and 46), read on 2026-12-29. Taken is the drill that the standard and the second chart both have, or the only one of the standard: 9/16-18, 5/8-18 and 3/4-10. #10-24 is #25 in one chart and #22 in the other; only #25 lies between the least and the greatest minor diameter of the standard, .1449 and .1559 in.
- **Left out:** 7/8-14, #3-48, #3-56, #1-64 and #1-72, where the drill of the chart is not one of the standard, and 1-14.
- **The columns for 75 % of the thread.** The second chart also has a column for 50 % and recommends it for steel. A person who wants that changes the size.
- **Charts differ.** A [third one](https://tameson.com/pages/tap-drill-chart) has 0.1 mm less for M8x1.25, M10x1.25, M12x1.75 and M14x2. For a drill that is no fault, but it is one more reason to show the number.
- `M8` without a pitch is the coarse one ([ISO metric screw thread](https://en.wikipedia.org/wiki/ISO_metric_screw_thread)).

**Shown and changeable.**
- The panel says "Assumed", the thread, the drill and where it is from, before the part is built. The result says it again, and so does the comment of the parameter.
- A drill in the note wins, also for a thread that is not in the table. So does one that the person changed in the design before building: the part gets it and is compared with it.
- **A drill has to fit its thread:** wider than the core, narrower than the outside. The core is the outside less 1.082532 pitches, and a numbered size has an outside of 0.060 in and 0.013 in more for each number ([Unified Thread Standard](https://en.wikipedia.org/wiki/Unified_Thread_Standard), [ISO metric screw thread](https://en.wikipedia.org/wiki/ISO_metric_screw_thread)). Another number in the note is a question. In the design it is the choice of the person: the part gets it, and the panel and the result say that it does not fit.
- **The hole on the drawing has to be one of that thread:** drawn at the drill, the core or the outside. The builder compares them when it chooses the holes, by the scale in the file or else by the longest size, and again after building. A hole of another size is refused. It may be 2 % smaller than the core or larger than the outside, the share that a size and its marks may differ ([#2](2-web-page.md)). That is a share of the hole and not a length on the paper, which would be much on the part at 1:5.
- **A hole that has its size already** and fits the thread as well, beside an open one that fits it: which one is meant is a question. When no open hole fits, the note is the one of the hole with the size.
- **How many:** `4X` or `4-` before the thread (`4-1/4-20`) in the text of the note counts when the file has the note once, and that is said. Two different numbers are a question, and so is `1-1/4-20`, which can be a thread of 1 1/4 inches.
- **A thread with a depth** (proposed for [#74](https://github.com/mkinney/pdf2sc/issues/74)):
  - `.50 DEEP, DRILL .62 DEEP`: the hole is as deep as the drill. `.50 DEEP, DRILL THRU`: it goes through. Neither is marked.
  - `.50 DEEP` alone: the hole is that deep, and it says "check this:", because the drill often goes deeper than the thread and nobody says how far. The depth is a parameter.
  - A question: `THRU` and a depth without the word DRILL, two depths of one kind, a drill less deep than its thread, a depth in another unit, one that does not fit the size that the hole has itself, and views that show the hole from face to face though the note says less.
- **A question, never an assumption:** a thread that is not in the table and has no drill, until the person says yes to [its drawn hole](#a-thread-that-no-table-has), a thread that is not said to go through and that no view shows [going through](102-one-part-of-a-sheet.md), another word in the note (`HELICOIL`), a thread that fits no group of equal holes or more than one.
- The thread is not cut. The hole has the size of the drill and carries the name of the thread.

### A thread that no table has

**Proposed** in [#248](https://github.com/mkinney/pdf2sc/pull/248). It replaces the first line under "Dropped" for these threads only. The owner has decided since that [a diameter may be measured when the scale is sure, always marked "check this"](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8171675093). That this holds for the hole of a thread too is how this file reads it.

- **When:** neither the note nor our table has a drill, such as `M16` or `#3-48`, and exactly one group of equal holes fits the thread and the count of the note.
- **What:** the hole as it is drawn, by [the rules for measuring](201-assumed.md) and only after the yes to [the list of missing sizes](201-asked.md). It says "check this:", and "Assumed" says that neither the drawing nor a table of ours has this drill.
- **How wide it can be:** from the core of the thread to 2 % less than its outside. When nobody says the pitch, from 0.75 of the outside: no thread in our table goes deeper.
- **Drawn at its outside** it stays a question, because the outside is no drill. Drawn at its core, the hole comes out a little smaller than a drill would make it. The drawing does not say which of the two it shows, so the person has to look.
- A thread in the table still gets the drill of the table, and a drill in the note still wins.

### A note at one of several equal holes

**Proposed** in the pull request that adds this part ([#201](https://github.com/mkinney/pdf2sc/issues/201)). A note such as `M6 THRU` without a count, when no single hole fits it and exactly one group of equal holes does, is taken for all of them, as [a size at one of several equal rounds](201-assumed.md) is. It is marked "is it for all 4 equal rounds?". The scale has to be known. `1X` or any other count in the note is kept, and so is the question when the holes are drawn in two widths of line, or when a second group fits. It is also a question when another note about a thread can be for the same holes (`M16 THRU` and `M16 x 5 DEEP` at two equal ones): nobody could tell which note is for which hole. That other note cannot be for them when there are holes, as many as it says, that fit it and no other note.

### A hole that is seen only from the side

**Proposed** in [#255](https://github.com/mkinney/pdf2sc/pull/255), for threads and for diameters ([#105](https://github.com/mkinney/pdf2sc/issues/105)).

- **When two pairs of dashed lines are a round hole:** no view looks along the hole, two views show a pair, both pairs are equally wide and run from face to face, and that width fits the thread or the diameter. The drawing shows no circle, so without such a note or size it is a question.
- **Which hole a note is for:** the one that it or its leader points at. When it points at none, the only one that fits, and "Assumed" says so. The same holds for a diameter without a place, and for `TYP` at several of them.
- **It stays a question:**
  - a hole with its size that fits the thread as well, unless the note points at the side hole and at no other,
  - more than one way to put the pairs together, unless the count says which,
  - a pair in one view only, walls that end inside of the part, and a thread with a depth,
  - no size to its middle: it is measured only after the yes to [the list of missing sizes](201-asked.md).
- **A note at dashed lines along which a view looks** is for the circle in that view, as before.
- **After building** the two walls are compared with the drawing in both views, and each size to the middle of the hole with the middle of the built walls.

**Other things that are taken for granted, and said the same way.**
- `TYP` at a round counts for the equal rounds of its view that have no size of their own.
- A round without a place on the drawing goes to the only group of rounds that it fits. The scale of the paper says which one, never how large it is; on a sheet without a scale, the longest size gives it.
- A size for reference is left out. Only a round without another size is made with it, or a place that no other size gives, and that is said.

**What belongs to the sheet.** The frame, what touches it or lies outside of it, and lines that enclose nothing are no views, also when they are as wide as the outlines. They are counted and said. A frame is taken for one only when lines run along all four edges of the page and every mark of a size is inside. If a part is ever taken for a frame, its sizes have no lines, and it is refused.

**Dropped.**
- To take the diameter from the paper. (Replaced for [threads that no table has](#a-thread-that-no-table-has).) A drawing shows a tapped hole at its drill, its core or its outside, and the paper is not true enough for any of them.
- A rule in place of a table (the major diameter less the pitch). Both charts have numbers that differ from it, such as .0890 for #4-40, where it gives .0870.

**Known gaps.** The drawn hole of a thread that no table has, in a turned part. Metric threads over M14 and pipe threads, for which no source was found that may be cited. A metric thread with a depth in a PDF, such as `M6 12 DEEP`: the reader takes it for a diameter that it cannot read, so it has to be written as a note on the web page. A depth that stands at a dimension line of its own.

**Cost to change.** One row of a table for each thread.
