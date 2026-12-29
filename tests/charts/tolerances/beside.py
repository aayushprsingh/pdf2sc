"""Tolerances that stand at their size (#301, skill 4): equal, unequal, limits, fits, and each on another kind of size. One sheet for each
way of writing. All sizes are made up. Ø20 H7 has the limits that web/tests/kept.mjs of this repository has; no other fit has limits
here, because no source for them was at hand. Original code, no packages.
"""

from words import half, limits, line, rows, stack, under  # first: it adds the small letters
from letters import DEEP, DIA, PM
from truths import Sheet, chain, dev, fit, lim, one, pm

equal_inch = Sheet("a1-equal-inch", "a", "PLUS AND MINUS ALIKE", "inch", [
    one("bar", line(f"1.500 {PM}.005"), "± with a space", pm(1.5, .005)),
    one("bar", line(f"1.750{PM}.005"), "± without a space", pm(1.75, .005)),
    one("bar", line(f"1.625 {PM} .010"), "± with a space on both sides", pm(1.625, .01)),
    one("bar", line("1.500+/-.005"), "+/- without a space", pm(1.5, .005)),
    one("bar", line("1.875 +/- .005"), "+/- with spaces", pm(1.875, .005)),
    one("bar", line(f"1.250 {PM}0.005"), "± with a zero before the point", pm(1.25, .005)),
    one("bar", half("1.500", f"{PM}.005"), "± half as high", pm(1.5, .005)),
    one("bar", under("1.750", f"{PM}.005"), "± on a second line", pm(1.75, .005)),
    one("post", line(f"1.000 {PM}.005"), "± at a standing line", pm(1, .005)),
    one("bar", line(f"1 1/2 {PM}1/64"), "± as a fraction", pm(1.5, 1 / 64)),
    one("bar", line(f'1.625" {PM}.005"'), "± with inch signs", pm(1.625, .005)),
    one("bar", line(f".375 {PM}.003"), "± outside of a short line", pm(.375, .003)),
])
equal_mm = Sheet("a2-equal-mm", "a", "PLUS AND MINUS ALIKE", "mm", [
    one("bar", line(f"40 {PM}0.1"), "± with a space", pm(40, .1)),
    one("bar", line(f"45{PM}0.2"), "± without a space", pm(45, .2)),
    one("bar", line(f"42,5 {PM}0,1"), "± with a comma", pm(42.5, .1)),
    one("bar", line("40+/-0.1"), "+/- without a space", pm(40, .1)),
    one("bar", line("48 +/- 0.15"), "+/- with spaces", pm(48, .15)),
    one("bar", line(f"50 {PM}1"), "± a whole number", pm(50, 1)),
    one("bar", half("45", f"{PM}0.05"), "± half as high", pm(45, .05)),
    one("bar", under("40", f"{PM}0.1"), "± on a second line", pm(40, .1)),
    one("post", line(f"25 {PM}0.1"), "± at a standing line", pm(25, .1)),
    one("bar", line(f"45 {PM}0.1 mm"), "± with the unit behind", pm(45, .1)),
    one("bar", line(f"47.25 {PM}0.05"), "± with as many decimals", pm(47.25, .05)),
    one("bar", line(f"8 {PM}0.1"), "± outside of a short line", pm(8, .1)),
])
unequal_line = Sheet("b1-unequal-line", "b", "PLUS AND MINUS NOT ALIKE", "inch", [
    one("bar", line("1.875 +.005 -.002"), "unequal in line", dev(1.875, .005, -.002)),
    one("bar", line("1.875 +.005/-.002"), "unequal in line with a slash", dev(1.875, .005, -.002)),
    one("bar", line("1.750+.005-.002"), "unequal in line without a space", dev(1.75, .005, -.002)),
    one("bar", line("1.875 -.002 +.005"), "unequal in line, minus first", dev(1.875, .005, -.002)),
    one("bar", line("1.875 +.005 -.000"), "zero as .000, below", dev(1.875, .005, 0)),
    one("bar", line("1.875 +.000 -.005"), "zero as .000, above", dev(1.875, 0, -.005)),
    one("bar", line("1.750 +.005 -0"), "zero as -0", dev(1.75, .005, 0)),
    one("bar", line("1.750 +0 -.005"), "zero as +0", dev(1.75, 0, -.005)),
    one("bar", line("1.750 +.005/0"), "zero as 0 behind a slash", dev(1.75, .005, 0)),
    one("bar", line("1.500 +.005"), "only plus, with a space", dev(1.5, .005, 0)),
    one("bar", line("1.500-.005"), "only minus, without a space", dev(1.5, 0, -.005)),
    one("bar", line("1.875 +.006 +.002"), "both plus in line", dev(1.875, .006, .002)),
])
unequal_stack = Sheet("b2-unequal-stacked", "b", "PLUS OVER MINUS", "inch", [
    one("bar", stack("1.500", "+.005", "-.002"), "unequal stacked", dev(1.5, .005, -.002)),
    one("bar", stack("1.750", "+.005", "-.000"), "stacked, zero as -.000", dev(1.75, .005, 0)),
    one("bar", stack("1.750", "+.005", ".000"), "stacked, zero as .000", dev(1.75, .005, 0)),
    one("bar", stack("1.625", "+.005", "0"), "stacked, zero as 0", dev(1.625, .005, 0)),
    one("bar", stack("1.625", "0", "-.005"), "stacked, zero as 0 above", dev(1.625, 0, -.005)),
    one("bar", stack("1.500", "+.005", "-0"), "stacked, zero as -0", dev(1.5, .005, 0)),
    one("bar", stack("1.500", "+.000", "-.005"), "stacked, zero as +.000", dev(1.5, 0, -.005)),
    one("bar", stack("1.750", "+.005", ""), "stacked, nothing below", dev(1.75, .005, 0)),
    one("bar", stack("1.750", "", "-.005"), "stacked, nothing above", dev(1.75, 0, -.005)),
    one("bar", stack("1.625", "+.006", "+.002"), "stacked, both plus", dev(1.625, .006, .002)),
    one("bar", stack("1.625", "-.002", "-.006"), "stacked, both minus", dev(1.625, -.002, -.006)),
    one("post", stack("1.000", "+.005", "-.002"), "stacked at a standing line", dev(1, .005, -.002)),
])
unequal_mm = Sheet("b3-unequal-mm", "b", "PLUS AND MINUS NOT ALIKE", "mm", [
    one("bar", stack("45", "+0.2", "-0.1"), "unequal stacked", dev(45, .2, -.1)),
    one("bar", stack("40", "+0.1", "0"), "stacked, zero as 0", dev(40, .1, 0)),
    one("bar", stack("40", "0", "-0.1"), "stacked, zero as 0 above", dev(40, 0, -.1)),
    one("bar", stack("42,5", "+0,2", "-0,1"), "stacked with a comma", dev(42.5, .2, -.1)),
    one("bar", stack("45", "+0.2", ""), "stacked, nothing below", dev(45, .2, 0)),
    one("bar", stack("50", "-0.1", "-0.3"), "stacked, both minus", dev(50, -.1, -.3)),
    one("bar", line("45 +0.2 -0.1"), "unequal in line", dev(45, .2, -.1)),
    one("bar", line("45 +0.2/-0.1"), "unequal in line with a slash", dev(45, .2, -.1)),
    one("bar", line("40 +0.1/0"), "zero as 0 behind a slash", dev(40, .1, 0)),
    one("bar", line("48 0/-0.2"), "zero as 0 before a slash", dev(48, 0, -.2)),
    one("bar", line("50 +0.5"), "only plus, with a space", dev(50, .5, 0)),
    one("bar", line("50 -0.5"), "only minus, with a space", dev(50, 0, -.5)),
])
limits_inch = Sheet("c1-limits-inch", "c", "TWO NUMBERS", "inch", [
    one("bar", limits("1.505", "1.495"), "limits stacked, larger over", lim(1.505, 1.495)),
    one("bar", limits("1.745", "1.755"), "limits stacked, larger under", lim(1.755, 1.745)),
    one("bar", line("1.755 - 1.745"), "limits in line with - and spaces, larger first", lim(1.755, 1.745)),
    one("bar", line("1.745-1.755"), "limits in line with -, smaller first", lim(1.755, 1.745)),
    one("bar", line("1.755/1.745"), "limits in line with /, larger first", lim(1.755, 1.745)),
    one("bar", line("1.745 / 1.755"), "limits in line with / and spaces, smaller first", lim(1.755, 1.745)),
    one("disc", limits("1.002", "1.000", DIA), "limits stacked behind Ø", lim(1.002, 1)),
    one("disc", line(f"{DIA}.875/.873"), "limits of a diameter in line with /", lim(.875, .873)),
    one("disc", line(f"{DIA}.873-.875"), "limits of a diameter in line with -", lim(.875, .873)),
    one("shaft", limits(f"{DIA}.750", f"{DIA}.748"), "limits stacked, each with Ø", lim(.75, .748)),
    one("post", limits("1.005", "1.000"), "limits stacked at a standing line", lim(1.005, 1)),
    one("bar", limits(".380", ".370"), "limits stacked outside of a short line", lim(.38, .37)),
])
limits_mm = Sheet("c2-limits-mm", "c", "TWO NUMBERS", "mm", [
    one("bar", limits("40.1", "39.9"), "limits stacked, larger over", lim(40.1, 39.9)),
    one("bar", limits("44.8", "45.2"), "limits stacked, larger under", lim(45.2, 44.8)),
    one("bar", line("45.2 - 44.8"), "limits in line with - and spaces, larger first", lim(45.2, 44.8)),
    one("bar", line("44.8-45.2"), "limits in line with -, smaller first", lim(45.2, 44.8)),
    one("bar", line("45.2/44.8"), "limits in line with /, larger first", lim(45.2, 44.8)),
    one("bar", limits("45,2", "44,8"), "limits stacked with a comma", lim(45.2, 44.8)),
    one("disc", limits("22.05", "22.00", DIA), "limits stacked behind Ø", lim(22.05, 22)),
    one("disc", line(f"{DIA}22.05/22.00"), "limits of a diameter in line with /", lim(22.05, 22)),
    one("shaft", limits("20.0", "19.9", DIA), "limits stacked at a standing line, behind Ø", lim(20, 19.9)),
])
fits = Sheet("d1-fits", "d", "ROUND PARTS", "mm", [
    one("hole", line(f"{DIA}20 H7"), "fit of a hole", fit(20, "H7")),
    one("hole", line(f"{DIA}22H8"), "fit of a hole without a space", fit(22, "H8")),
    one("shaft", line(f"{DIA}20 g6"), "fit of a shaft", fit(20, "g6")),
    one("shaft", line(f"{DIA}18h6"), "fit of a shaft without a space", fit(18, "h6")),
    one("hole", line(f"{DIA}20 H7/g6"), "hole and shaft in line", fit(20, "H7/g6")),
    one("bar", line("40 H9"), "fit of a length", fit(40, "H9")),
    one("hole", stack(f"{DIA}20 H7", "+0.021", "0", around="()"), "fit, limits stacked in brackets", fit(20, "H7", .021, 0)),
    one("hole", line(f"{DIA}20 H7 (+0.021/0)"), "fit, limits in line in brackets", fit(20, "H7", .021, 0)),
    one("hole", line(f"{DIA}20 H7 (20.021/20.000)"), "fit, the two sizes in brackets", fit(20, "H7", .021, 0)),
    one("hole", stack(f"{DIA}20 H7", "+0.021", "0"), "fit, limits stacked without brackets", fit(20, "H7", .021, 0)),
    one("holes", line(f"4X {DIA}6 H7"), "fit of four holes", fit(6, "H7"), count=4),
    one("hole", stack(f"{DIA}20", "H7", "g6"), "hole over shaft, stacked", fit(20, "H7/g6")),
])
on_inch = Sheet("j1-on-what-inch", "j", "ALL KINDS OF SIZES", "inch", [
    one("disc", line(f"{DIA}.875 {PM}.005"), "on a diameter", pm(.875, .005)),
    one("hole", stack(f"{DIA}.875", "+.002", "-.000", tail="THRU"), "on a diameter, stacked, a word behind", dev(.875, .002, 0)),
    one("shaft", line(f"{DIA}.750 {PM}.002"), "on a shaft", pm(.75, .002)),
    one("corner", line(f"R.375 {PM}.010"), "on a radius", pm(.375, .01)),
    one("holes", line(f"4X {DIA}.156 {PM}.003"), "on four holes, 4X", pm(.156, .003), count=4),
    one("holes", rows(line(f"{DIA}.156 {PM}.003"), line("4 HOLES")), "on four holes, 4 HOLES below", pm(.156, .003), count=4),
    one("hole", line(f"{DIA}.375 {PM}.002 {DEEP} .500 {PM}.010"), "on a hole and on its depth, in line", pm(.375, .002), depth=(.5, f".500 {PM}.010")),
    one("hole", rows(line(f"{DIA}.375"), line(f"{DEEP} .500 {PM}.010")), "on the depth only, below", dev(.375), depth=(.5, f".500 {PM}.010")),
    one("bevel", line(f".125 {PM}.010 X 45{chr(176)}"), "on a chamfer", pm(.125, .01)),
    one("corner", limits("R.377", "R.373"), "limits of a radius", lim(.377, .373)),
])
on_mm = Sheet("j2-on-what-mm", "j", "ALL KINDS OF SIZES", "mm", [
    one("disc", line(f"{DIA}22 {PM}0.1"), "on a diameter", pm(22, .1)),
    one("disc", stack(f"{DIA}22", "+0.2", "0"), "on a diameter, stacked", dev(22, .2, 0)),
    one("shaft", stack(f"{DIA}18", "0", "-0.1"), "on a shaft", dev(18, 0, -.1)),
    one("corner", line(f"R10 {PM}0.5"), "on a radius", pm(10, .5)),
    one("holes", line(f"4X {DIA}4 {PM}0.1"), "on four holes, 4X", pm(4, .1), count=4),
    one("holes", stack(f"4X {DIA}4", "+0.1", "0"), "on four holes, stacked", dev(4, .1, 0), count=4),
    one("hole", line(f"{DIA}10 {PM}0.1 {DEEP} 12 {PM}0.2"), "on a hole and on its depth, in line", pm(10, .1), depth=(12, f"12 {PM}0.2")),
    one("bevel", line(f"3 {PM}0.2 X 45{chr(176)}"), "on a chamfer", pm(3, .2)),
])
chain_inch = Sheet("j3-chain-inch", "j", "STEPS IN A ROW", "inch", [
    chain([(1.5, line(f"1.500 {PM}.005"), pm(1.5, .005)), (2, line(f"2.000 {PM}.002"), pm(2, .002)), (1.75, line(f"1.750 {PM}.010"), pm(1.75, .01))], "in a chain, in line"),
    chain([(1.5, stack("1.500", "+.005", "-.000"), dev(1.5, .005, 0)), (2, line("2.000"), dev(2)), (1.75, stack("1.750", "+.000", "-.005"), dev(1.75, 0, -.005))],
          "in a chain, stacked, the middle one without"),
    chain([(1.5, limits("1.505", "1.495"), lim(1.505, 1.495)), (1, line("1.000"), dev(1)), (2, limits("2.002", "1.998"), lim(2.002, 1.998))], "in a chain, limits"),
], columns=1)
chain_mm = Sheet("j4-chain-mm", "j", "STEPS IN A ROW", "mm", [
    chain([(40, line(f"40 {PM}0.1"), pm(40, .1)), (55, line(f"55 {PM}0.05"), pm(55, .05)), (45, line(f"45 {PM}0.2"), pm(45, .2))], "in a chain, in line"),
    chain([(40, stack("40", "+0.1", "0"), dev(40, .1, 0)), (55, line("55"), dev(55)), (45, stack("45", "0", "-0.1"), dev(45, 0, -.1))], "in a chain, stacked, the middle one without"),
    chain([(40, limits("40.1", "39.9"), lim(40.1, 39.9)), (20, line("20"), dev(20)), (45, limits("45.0", "44.8"), lim(45, 44.8))], "in a chain, limits"),
], columns=1)

SHEETS = [equal_inch, equal_mm, unequal_line, unequal_stack, unequal_mm, limits_inch, limits_mm, fits, on_inch, on_mm, chain_inch, chain_mm]
