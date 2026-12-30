"""Tolerances that do not simply stand at their size (#301, skill 4): the general note in its many forms, angles, MAX and BASIC, classes of
threads, two units, and words that only look like a tolerance. All sizes are made up. The values of ISO 2768-m are those of ISO 2768-1:1989,
table 1, page 2, as docs/decisions/56-general-tolerance.md of this repository names them with its source. DIN 7168 has no values here,
because no source for them was at hand. Original code, no packages.
"""

from words import boxed, limits, line, rows, stack, under  # first: it adds the small letters
from letters import DEG, DIA, PM
from truths import Sheet, dev, lim, one, only, pm

UNLESS = "UNLESS OTHERWISE SPECIFIED"


def inch_parts(two=.01, three=.005, angle=1.0, whole=False):
    """Six sizes without a tolerance of their own, and two that have their own say. Each limit is what the note gives; None: it gives none.
    `whole`: a note for all lengths, whatever their decimals are."""
    by = lambda value, n: pm(value, n, "note") if n else dev(value)
    return [
        one("bar", line("1.75"), "two decimals", by(1.75, two)),
        one("bar", line("1.625"), "three decimals", by(1.625, three)),
        one("post", line("1.125"), "three decimals, standing", by(1.125, three)),
        one("disc", line(f"{DIA}.875"), "a diameter, three decimals", by(.875, three)),
        one("corner", line("R.38"), "a radius, two decimals", by(.38, two)),
        one("wedge", line(f"30{DEG}"), "an angle", by(30, angle)),
        one("bar", line(f"1.500 {PM}.002"), "its own tolerance wins", pm(1.5, .002)),
        one("bar", line("(1.875)"), "for reference: no tolerance", only(1.875, "reference")),
        one("holes", line(f"4X {DIA}.156"), "four holes, three decimals", by(.156, three), count=4),
    ]


def mm_parts(small=.1, middle=.2, large=.3):
    """`small`: up to 6 mm, `middle`: over 6 to 30, `large`: over 30 to 120. None: the sheet names a table that is not on it."""
    by = lambda value, n: pm(value, n, "note") if n else {**dev(value), "source": "note", "table": "DIN 7168"}
    return [
        one("bar", line("45"), "a length over 30", by(45, large)),
        one("bar", line("30"), "a length of just 30", by(30, middle)),
        one("post", line("22"), "a length over 6", by(22, middle)),
        one("disc", line(f"{DIA}20"), "a diameter over 6", by(20, middle)),
        one("bar", line("5"), "a length up to 6", by(5, small)),
        one("holes", line(f"4X {DIA}4"), "four holes up to 6", by(4, small), count=4),
        one("bar", line(f"40 {PM}0.05"), "its own tolerance wins", pm(40, .05)),
        one("bar", line("(48)"), "for reference: no tolerance", only(48, "reference")),
        one("bar", line("36.5"), "a length over 30 with a decimal", by(36.5, large)),
    ]


def fraction_parts():
    return [
        one("bar", line("1 3/4"), "a fraction", pm(1.75, 1 / 64, "note")),
        one("bar", line("1 5/8"), "a fraction", pm(1.625, 1 / 64, "note")),
        one("post", line("7/8"), "a fraction, standing", pm(.875, 1 / 64, "note")),
        one("disc", line(f"{DIA}3/4"), "a diameter as a fraction", pm(.75, 1 / 64, "note")),
        one("bar", line("1.75"), "two decimals beside fractions", pm(1.75, .01, "note")),
        one("bar", line("1.625"), "three decimals beside fractions", pm(1.625, .005, "note")),
        one("wedge", line(f"30{DEG}"), "an angle", pm(30, .5, "note")),
        one("bar", line(f"1 1/2 {PM}1/32"), "its own tolerance wins", pm(1.5, 1 / 32)),
        one("corner", line("R3/8"), "a radius as a fraction", pm(.375, 1 / 64, "note")),
    ]


def hole_parts():
    return [
        one("bar", line("1.750"), "a length: the note for the rest", pm(1.75, .01, "note")),
        one("disc", line(f"{DIA}.875"), "a disc is no hole: the note for the rest", pm(.875, .01, "note")),
        one("bar", line("1.625"), "a length: the note for the rest", pm(1.625, .01, "note")),
        one("holes", line(f"4X {DIA}.156"), "four holes: the note for holes", dev(.156, .003, -.001, "note"), count=4),
        one("post", line("1.125"), "a length: the note for the rest", pm(1.125, .01, "note")),
        one("hole", line(f"{DIA}.375 THRU"), "a hole: the note for holes", dev(.375, .003, -.001, "note")),
    ]


GENERAL = [
    Sheet("e01-places-in-title", "e", "BLOCKS AND HOLES", "inch", inch_parts(), about=".XX and .XXX in the title block",
          block=(UNLESS, "TOLERANCES ARE:", f".XX {PM}.01", f".XXX {PM}.005", f"ANGLES {PM}1{DEG}")),
    Sheet("e02-places-as-note", "e", "BLOCKS AND HOLES", "inch", inch_parts(), about=".XX and .XXX in one line of the notes",
          notes=("NOTES:", f"1. {UNLESS} TOLERANCES ARE .XX {PM}.01 .XXX {PM}.005 ANGLES {PM}1{DEG}", "2. BREAK SHARP EDGES")),
    Sheet("e03-places-by-words", "e", "BLOCKS AND HOLES", "inch", inch_parts(), about="TWO PLACE DECIMALS in the title block",
          block=(UNLESS, f"TWO PLACE DECIMALS {PM}.01", f"THREE PLACE DECIMALS {PM}.005", f"ANGULAR {PM}1{DEG}")),
    Sheet("e04-fractions", "e", "BLOCKS AND HOLES", "inch", fraction_parts(), about="fractions and decimals in the title block",
          block=(UNLESS, f"FRACTIONS {PM}1/64", f"DECIMALS .XX {PM}.01", f".XXX {PM}.005", f"ANGLES {PM}0{DEG}30'")),
    Sheet("e05-one-for-all", "e", "BLOCKS AND HOLES", "inch", inch_parts(.005, .005, None), about="one value for all sizes, as a note",
          notes=("NOTES:", f"1. ALL DIMENSIONS {PM}.005 {UNLESS}", "2. REMOVE ALL BURRS")),
    Sheet("e06-one-place", "e", "BLOCKS AND HOLES", "inch", [
        one("bar", line("1.8"), "one decimal", pm(1.8, .03, "note")), *inch_parts()[:6],
        one("disc", line(f"{DIA}.8750"), "four decimals: the note gives none", dev(.875)), inch_parts()[8]], about=".X, .XX and .XXX, each in a row of the title block",
        block=("TOLERANCES", UNLESS, f".X {PM}.03", f".XX {PM}.01", f".XXX {PM}.005", f"ANGLES {PM}1{DEG}")),
    Sheet("e07-iso-in-title", "e", "BLOCKS AND HOLES", "mm", mm_parts(), about="ISO 2768-m in the title block", block=("GENERAL TOLERANCES", "ISO 2768-m")),
    Sheet("e08-iso-as-note", "e", "BLOCKS AND HOLES", "mm", mm_parts(), about="ISO 2768-mK as a note",
          notes=("NOTES:", "1. GENERAL TOLERANCES ISO 2768-mK", "2. BREAK SHARP EDGES")),
    Sheet("e09-din-7168", "e", "BLOCKS AND HOLES", "mm", mm_parts(None, None, None), about="DIN 7168-m in the title block: its table is not on the sheet",
          block=("GENERAL TOLERANCES", "DIN 7168-m")),
    Sheet("e10-table-of-ranges", "e", "BLOCKS AND HOLES", "mm", mm_parts(), about="a table of ranges in mm",
          table=((UNLESS,), ("OVER", "UP TO", "TOLERANCE"), ("0.5", "6", f"{PM}0.1"), ("6", "30", f"{PM}0.2"), ("30", "120", f"{PM}0.3"))),
    Sheet("e11-holes-and-rest", "e", "BLOCKS AND HOLES", "inch", hole_parts(), about="one note for holes and another one for the rest",
          notes=("NOTES:", "1. TOLERANCE ON HOLES +.003 -.001", f"2. ALL OTHER DIMENSIONS {PM}.010")),
    Sheet("e12-all-in-mm", "e", "BLOCKS AND HOLES", "mm", mm_parts(.2, .2, .2), about="one value for all sizes in the title block",
          block=("TOLERANCE", f"{PM}0.2 {UNLESS}")),
    Sheet("e13-no-note", "e", "BLOCKS AND HOLES", "inch", inch_parts(None, None, None), about="no general note: no tolerance, and none made up"),
]

angles = Sheet("f1-angles", "f", "WEDGES", "inch", [
    one("wedge", line(f"30{DEG} {PM}1{DEG}"), "±1°", pm(30, 1)),
    one("wedge", line(f"35{DEG}{PM}1{DEG}"), "±1° without a space", pm(35, 1)),
    one("wedge", line(f"30{DEG} {PM}0{DEG}30'"), "±0°30'", pm(30, .5)),
    one("wedge", line(f"40{DEG} {PM}30'"), "±30'", pm(40, .5)),
    one("wedge", line(f"30{DEG} {PM}.5 DEG"), "±.5 DEG", pm(30, .5)),
    one("wedge", line(f"45{DEG} {PM}0.5{DEG}"), "±0.5°", pm(45, .5)),
    one("wedge", stack(f"30{DEG}", f"+1{DEG}", f"0{DEG}"), "unequal stacked", dev(30, 1, 0)),
    one("wedge", limits(f"30.5{DEG}", f"29.5{DEG}"), "limits stacked", lim(30.5, 29.5)),
    one("wedge", line(f"35{DEG} +1{DEG} -2{DEG}"), "unequal in line", dev(35, 1, -2)),
    one("wedge", under(f"40{DEG}", f"{PM}1{DEG}"), "±1° on a second line", pm(40, 1)),
    one("wedge", line(f"30{DEG}15' {PM}5'"), "with minutes in the size", pm(30.25, 5 / 60)),
    one("wedge", line(f"30{DEG}"), "an angle without a tolerance", dev(30)),
])
words_inch = Sheet("g1-words", "g", "BLOCKS WITH WORDS", "inch", [
    one("bar", line("1.750 MAX"), "MAX", only(1.75, "max")),
    one("bar", line("1.750 MIN"), "MIN", only(1.75, "min")),
    one("bar", line("1.625 MAX."), "MAX with a point", only(1.625, "max")),
    one("bar", line("1.500 +.005 MAX"), "+.005 MAX", dev(1.5, .005, 0), asks="the sheet does not say how much smaller it may be"),
    one("bar", line("1.750 REF"), "REF", only(1.75, "reference")),
    one("bar", line("(1.750)"), "in brackets", only(1.75, "reference")),
    one("bar", boxed("1.625"), "BASIC in a box", only(1.625, "basic")),
    one("bar", line("1.625 BSC"), "BSC", only(1.625, "basic")),
    one("bar", line("1.625 BASIC"), "BASIC as a word", only(1.625, "basic")),
    one("corner", line("R.38 MAX"), "MAX on a radius", only(.38, "max")),
    one("disc", boxed(f"{DIA}.875"), "BASIC in a box, a diameter", only(.875, "basic")),
    one("bar", line("1.875"), "the general note holds only here", pm(1.875, .005, "note")),
], notes=("NOTES:", f"1. ALL DIMENSIONS {PM}.005 {UNLESS}"), about="a general note that must not reach MAX, REF and BASIC")
words_mm = Sheet("g2-words-mm", "g", "BLOCKS WITH WORDS", "mm", [
    one("bar", line("45 MAX"), "MAX", only(45, "max")),
    one("bar", line("45 MIN"), "MIN", only(45, "min")),
    one("bar", line("MAX 42"), "MAX in front", only(42, "max")),
    one("bar", line("45 REF"), "REF", only(45, "reference")),
    one("bar", line("(45)"), "in brackets", only(45, "reference")),
    one("bar", boxed("45"), "BASIC in a box", only(45, "basic")),
])


def thread(shape, words, form, major, count=1):
    """The words of a thread and its class; its limits stand in a table and not on the sheet. `major`: how wide it is drawn."""
    said = line(words)
    return one(shape, said, form, {"value": None, "upper": None, "lower": None, "source": "thread", "words": words}, count=count, long=major)


threads_inch = Sheet("h1-threads-inch", "h", "THREADS", "inch", [
    thread("tapped", "1/4-20 UNC-2B", "2B", .25),
    thread("tapped", "3/8-16 UNC - 2B THRU", "2B with spaces, THRU", .375),
    thread("tapped", "1/2-13 UNC-3B", "3B", .5),
    thread("stud", "1/2-13 UNC-2A", "2A", .5),
    thread("tapped", ".250-20 UNC-2B", "2B, the size with decimals", .25),
    thread("taps", "4X 10-32 UNF-2B", "2B, four times", .19, 4),
])
threads_mm = Sheet("h2-threads-mm", "h", "THREADS", "mm", [
    thread("tapped", "M6-6H", "6H", 6),
    thread("tapped", "M8 X 1.25 - 6H", "6H with the pitch", 8),
    thread("stud", "M10 X 1.5-6g", "6g", 10),
    thread("taps", "4X M4-6H", "6H, four times", 4, 4),
    thread("tapped", "M8X1-6H", "6H, a fine pitch, no spaces", 8),
    thread("tapped", "M6 - 6H THRU", "6H with spaces, THRU", 6),
])
units_inch = Sheet("i1-two-units-inch", "i", "TWO UNITS", "inch", [
    one("bar", line(f"2.500 {PM}.005 [63.50 {PM}0.13]"), "mm in square brackets, in line", pm(2.5, .005)),
    one("bar", under(f"1.750 {PM}.005", f"[44.45 {PM}0.13]"), "mm in square brackets, below", pm(1.75, .005)),
    one("bar", under(f"1.500 {PM}.005", f"(38.10 {PM}0.13)"), "mm in round brackets, below", pm(1.5, .005)),
    one("bar", under("1.750 +.005/-.002", "[44.45 +0.13/-0.05]"), "unequal, mm below", dev(1.75, .005, -.002)),
    one("bar", under("1.755/1.745", "[44.58/44.32]"), "limits, mm below", lim(1.755, 1.745)),
    one("disc", rows(line(f"{DIA}.875 {PM}.005"), line(f"[{DIA}22.23 {PM}0.13]")), "a diameter, mm below", pm(.875, .005)),
    one("bar", under("1.750", "[44.45]"), "no tolerance in both units", dev(1.75)),
    one("post", under(f"1.000 {PM}.005", f"[25.40 {PM}0.13]"), "standing, mm below", pm(1, .005)),
    one("bar", line(f"1.750 {PM}.005 [44.45]"), "a tolerance in inches only", pm(1.75, .005)),
], says_unit="INCHES [MM]")
units_mm = Sheet("i2-two-units-mm", "i", "TWO UNITS", "mm", [
    one("bar", line(f"45 {PM}0.1 [1.772 {PM}.004]"), "inches in square brackets, in line", pm(45, .1)),
    one("bar", under(f"45 {PM}0.1", f"[1.772 {PM}.004]"), "inches in square brackets, below", pm(45, .1)),
    one("bar", under(f"40 {PM}0.1", f"(1.575 {PM}.004)"), "inches in round brackets, below", pm(40, .1)),
    one("bar", under("45.2/44.8", "[1.780/1.764]"), "limits, inches below", lim(45.2, 44.8)),
    one("disc", rows(line(f"{DIA}22 {PM}0.1"), line(f"[{DIA}.866 {PM}.004]")), "a diameter, inches below", pm(22, .1)),
    one("bar", under("40", "[1.575]"), "no tolerance in both units", dev(40)),
], says_unit="MM [INCHES]")


def trap(words, form, at="below", value=1.75, shown="1.750"):
    return one("bar", line(shown), form, dev(value), trap=words, trap_at=at)


traps_inch = Sheet("k1-traps", "k", "BLOCKS WITH OTHER WORDS", "inch", [
    trap(f"FLAT WITHIN {PM}.002 OVER FULL LENGTH", "a ± in a sentence"),
    trap(f"QTY 100 {PM}5", "a quantity with a ±"),
    trap("QTY 10-25", "a range of quantities"),
    trap("SCALE 1/1", "a scale with a slash"),
    trap("SCALE 1:1", "a scale with a colon"),
    trap("DATE 12-05-26", "a date with dashes"),
    trap("P/N 1204/2", "a part number with a slash"),
    trap("P/N 1.750-2", "a part number that begins as the size"),
    trap("HRC 28-32", "a range of hardness"),
    trap(f"HEAT TO 350 {PM}25 DEG F", "a temperature with a ±"),
    trap("LOT 12-05", "a dash number right over the size", "over"),
    trap("P/N 1204/2", "a part number right over the size", "over"),
], about="no general note: each size has no tolerance at all")
traps_mm = Sheet("k2-traps-mm", "k", "BLOCKS WITH OTHER WORDS", "mm", [
    trap(f"PARALLEL WITHIN {PM}0.05 OVER 40", "a ± in a sentence", value=45, shown="45"),
    trap("QTY 40-50", "a range of quantities around the size", value=45, shown="45"),
    trap("2026-12-05", "a date with dashes", value=45, shown="45"),
    trap("P/N 45/2", "a part number with a slash that begins as the size", value=45, shown="45"),
    trap("SCALE 1:1", "a scale with a colon", value=40, shown="40"),
    trap(f"TORQUE 12 {PM}2 NM", "a torque with a ±", value=40, shown="40"),
], about="no general note: each size has no tolerance at all")

SHEETS = [*GENERAL, angles, words_inch, words_mm, threads_inch, threads_mm, units_inch, units_mm, traps_inch, traps_mm]
