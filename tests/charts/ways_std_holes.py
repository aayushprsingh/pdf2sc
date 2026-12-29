"""Holes, threads, gears and springs as the drawing standards allow them (#301, STANDARDS.md). All shapes and values are made up. Original code, no
packages.
"""

import math

from hand import CHAIN, DASH, THIN
from mark import clear, dims, grid, its_rounds, letters, note, ray, rig, know, words
from single import drawer


@drawer("nested")
def nested(b, *rounds, wide=0, high=0, dx=-44, dy=-30, angle=58, say=""):
    """A plate with rounds inside each other, the largest last, and one note for all: `nested 8 16 22 say=...`."""
    big = max(rounds)
    b.place(dx, dy)
    b.block(-(wide or big + 10) / 2, -(high or big + 6) / 2, (wide or big + 10) / 2, (high or big + 6) / 2)
    for i, d in enumerate(rounds):
        b.ring(0, 0, d, centre=i == len(rounds) - 1)
    out = clear(b, say, (high or big + 6) / 2 * b.k, big, angle, 20)
    note(b, *ray(b, (0, 0), big, angle, out), say, its_rounds(b, 0, 0, *rounds), shoulder=5)


@drawer("cut_hole")
def cut_hole(b, d, wide, left, form="bore", deep=22, turn=90, say=""):
    """A plate cut through its hole. `bore`: a counterbore whose size line gives what is left under it; `sink`: a countersink by its depth and its angle."""
    b.place(-34, -14)
    rows, r, w, half = say.split(" // "), d / 2, wide / 2, 24
    if form == "sink":
        w, left = r + left * math.tan(math.radians(turn / 2)), deep - left
    for side in (-1, 1):
        if form == "bore":
            some = (side * half, 0), (side * r, 0), (side * r, left), (side * w, left), (side * w, deep), (side * half, deep)
        else:
            some = (side * half, 0), (side * r, 0), (side * r, left), (side * w, deep), (side * half, deep)
        b.shape(*some)
        b.hatch(*some)
    b.shape((-w, deep), (w, deep), close=False)
    b.shape((-r, 0), (r, 0), close=False)
    if form == "bore":
        b.shape((-w, left), (w, left), close=False)
    else:
        b.shape((-r, left), (r, left), close=False)
    b.axis((0, -3), (0, deep + 3))
    if form == "bore":
        x, y = b.on((w * 0.7, deep))
        note(b, (x, y), (x + 14, y + 26), rows[0], {"points": [b.s.shown(*b.on((e * w, deep))) for e in (-1, 1)]}, shoulder=5)
        b.s.line(*b.on((w, left)), *b.on((half + 1, left)), THIN)
        dims(b, (half, 0), (half, left), -26, rows[1], 1, turn=0, text="outside", arrows="out", tail=12)
        return
    dims(b, (half, left), (half, deep), -22, rows[0], 0, turn=0, text="outside", arrows="out", tail=12)
    b.s.line(*b.on((r + 0.5, left)), *b.on((half, left)), THIN)
    apex = left - r / math.tan(math.radians(turn / 2))
    b.angle((0, apex), (deep - apex) * b.k + 24, 90 - turn / 2, 90 + turn / 2, rows[1], turn, sides=False)
    for side in (-1, 1):
        long = (deep - apex) + 13
        b.s.line(*b.on((side * w * 1.05, deep + 0.6)), *b.on((side * long * math.sin(math.radians(turn / 2)), apex + long * math.cos(math.radians(turn / 2)))), THIN)


@drawer("on_a_bar")
def on_a_bar(b, d, wide, say="", bar=20):
    """A countersunk hole in the side of a round bar, seen from above, and the bar from its end."""
    b.place(-20, -26)
    b.block(-24, -bar / 2, 14, bar / 2)
    b.axis((-26, 0), (16, 0))
    b.ring(0, 0, wide, centre=False)
    b.ring(0, 0, d)
    b.ring(30, 0, bar)
    note(b, *ray(b, (0, 0), wide, 62, 46), say, its_rounds(b, 0, 0, wide, d), shoulder=5)


@drawer("one_of_all")
def one_of_all(b, count, d, step=12, say=""):
    """The size stands at one of the holes, and the count alone at the leader to another one."""
    b.place(-count * step / 2 * b.k + 16, -10)
    b.block(0, -8, count * step, 8)
    for i in range(count):
        b.ring((i + 0.5) * step, 0, d)
    first, *second = say.split(" // ")
    x = 0.5 * step
    tips, _ = rig(b, (x - d / 2, 0), (x + d / 2, 0), 40, "out")
    know(b, 0, first, b.write(tips[0][0] - 22, tips[0][1], first, at="right"), circle=(x, 0, d), tips=tips)
    if second:
        note(b, *ray(b, ((count - 0.5) * step, 0), d, 100, 40), second[0], shoulder=4, side=-1)


@drawer("cross_hole")
def cross_hole(b, say="", v="", flag=False, thick=True, d=0):
    """A hole that is only a cross, as in steelwork or for a small thread. `v`: strokes for a countersink on this side, the far side, or both; `flag`: made on site."""
    b.place(-40, -26)
    b.block(-14, -9, 16, 9)
    s, (x, y), r, w = b.s, b.on((0, 0)), 10, 1.4 if thick else 0.5
    s.line(x - r, y, x + r, y, w, "" if thick else "6 2 2 2")
    s.line(x, y - r, x, y + r, w, "" if thick else "6 2 2 2")
    for side, name in ((1, "up"), (-1, "down")):
        if v in (name, "both"):
            s.path([(x - 6, y + side * 6), (x, y), (x + 6, y + side * 6)], w)
    if flag:
        s.path([(x, y + r), (x, y + r + 9), (x + 7, y + r + 5.5), (x, y + r + 2)], 0, close=True, fill=True)
    t = math.radians(38)
    start = x + 3 * math.cos(t), y + 3 * math.sin(t)
    note(b, start, (x + 54, y + 48), say, b.circle(0, 0, d) if d else {}, shoulder=5)


# Threads
@drawer("thread_end")
def thread_end(b, d, say="", dashed=False):
    """A threaded hole from its end: a thin circle of which a quarter is left out. `dashed`: it is hidden, two dashed circles."""
    b.place(-36, -24)
    b.block(-13, -10, 13, 10)
    if dashed:
        b.ring(0, 0, d, dash=DASH, width=0.7)
        b.ring(0, 0, d * 0.83, centre=False, dash=DASH, width=0.7)
    else:
        b.ring(0, 0, d * 0.83)
        b.ring(0, 0, d, centre=False, width=THIN, start=-80, end=190)
    tip, bend = ray(b, (0, 0), d, 52, 46)
    note(b, tip, bend, say, shoulder=5)


@drawer("thread_side")
def thread_side(b, d, form="hidden", long=18, say=""):
    """A thread from its side. `hidden`: two pairs of dashed lines; `runout`: slanted thin lines behind the thread, with its length and theirs; `stud`: a stud
    in its hole, cut, where the outer thread hides the inner one."""
    rows, r, q = say.split(" // "), d / 2, d / 2 * 0.83
    if form == "hidden":
        b.place(-30, -30)
        b.block(-14, 0, 14, 22)
        for x, dash in ((r, DASH), (q, DASH)):
            for side in (-1, 1):
                b.shape((side * x, 22 - long), (side * x, 22), close=False, dash=dash, width=0.7)
        b.shape((-r, 22 - long), (r, 22 - long), close=False, dash=DASH, width=0.7)
        b.axis((0, 22 - long - 4), (0, 25))
        x, y = b.on((r, 22))
        note(b, (x, y), (x + 18, y + 26), rows[0], shoulder=5)
        return
    if form == "runout":
        out = 3
        b.place(-22 * b.k, -6)
        b.block(0, -r, 44, r)
        b.axis((-3, 0), (47, 0))
        a = 44 - long
        for side in (-1, 1):
            b.shape((44, side * q), (a, side * q), (a - out, side * r), close=False, width=THIN)
        b.shape((a, -r), (a, r), close=False)
        dims(b, (a, -r), (44, -r), -24, rows[0], 0)
        dims(b, (a - out, -r), (a, -r), -24, rows[1], 1, text="outside", arrows="out", out=-1, tail=14, extend=(True, False))
        return
    b.place(-20, -40)
    for side in (-1, 1):
        block = (side * r, 0), (side * 16, 0), (side * 16, 20), (side * r, 20)
        b.shape(*block)
        b.hatch(*block)
    b.shape((-16, 0), (-16, -5), (16, -5), (16, 0), close=False)
    b.block(-r, 4, r, 32)
    for side in (-1, 1):
        b.shape((side * q, 4), (side * q, 32), close=False, width=THIN)
    b.axis((0, -7), (0, 35))
    x, y = b.on((r, 27))
    note(b, (x, y), (x + 24, y + 14), rows[0], shoulder=5)


# Gears and springs
@drawer("gear")
def gear(b, d, pitch, bore, slants=False, say=""):
    """A gear without its teeth: a plain disc with a dash-dot circle, and a table of its teeth. `slants`: three short lines for the direction of the teeth."""
    b.place(-54, 14 if slants else -2)
    first, second, *rows = say.split(" // ")
    if slants:
        b.block(-6, -d / 2, 6, d / 2)
        for y in (-pitch / 2, pitch / 2):
            b.axis((-8, y), (8, y))
        b.axis((-9, 0), (9, 0))
        for i in (-1, 0, 1):
            b.shape((-3, i * 2 - 1 + 6), (3, i * 2 + 1 + 6), close=False, width=THIN)
        dims(b, (-6, -d / 2), (-6, d / 2), 24, first, 0, turn=0)
        dims(b, (-6, -d / 2), (6, -d / 2), -22, second, 1)
    else:
        b.ring(0, 0, d)
        b.ring(0, 0, pitch, centre=False, width=0.35, dash=CHAIN)
        b.ring(0, 0, bore, centre=False)
        note(b, *ray(b, (0, 0), d, 62, 14), first, b.circle(0, 0, d), shoulder=4)
        note(b, *ray(b, (0, 0), bore, -52, d / 2 * b.k), second, b.circle(0, 0, bore), first=1, shoulder=4)
    grid(b, b.frame[2] - 100, b.frame[1] + 100, (62, 34), [r.split(" ; ") for r in rows], row=13, size=6.5)


@drawer("spring_line")
def spring_line(b, d, free, say="", coils=6):
    """A spring as one line, with its free length and a list of the rest."""
    b.place(-free / 2 * b.k, 28)
    r, n = d / 2, 2 * coils
    points = [(free * i / n, r if i % 2 else -r) for i in range(1, n)]
    b.shape((0, -r), (0, r), points[0], *points[1:], (free, r), (free, -r), close=False, width=0.9)
    b.axis((-3, 0), (free + 3, 0))
    first, *rows = say.split(" // ")
    dims(b, (0, -r), (free, -r), -20, first, 0)
    for i, row in enumerate(rows):
        words(b, -88, -38 - 13 * i, row, size=8, at="left")


@drawer("centre_mark")
def centre_mark(b, say=""):
    """The end of a shaft with the sign for a centre hole, and its standard name at the shoulder of a leader."""
    b.place(-104, -14)
    b.block(0, -7, 30, 7)
    b.axis((-3, 0), (33, 0))
    x, y = b.on((30, 0))
    b.s.path([(x + 12, y + 7), (x, y), (x + 12, y - 7)], 0.8)
    b.s.line(x, y, x + 20, y + 40, THIN)
    b.s.line(x + 20, y + 40, x + 26, y + 40, THIN)
    with letters(b, 9):
        b.other(x + 28, y + 40, say, "centre hole", at="left")
