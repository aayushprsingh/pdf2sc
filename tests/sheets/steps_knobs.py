"""One thing on a sheet gets harder at a time (#266), for steps.py: each knob has its levels from easy to hard, and each level says what it
sets in the look of the style `tidy`, or how it changes the part's sizes on the sheet. The part itself stays the same. A size of 72 points
is an inch of the paper. Original code, no packages.
"""

import dataclasses
import functools
import itertools

from parts import Long
from solid import VIEWS, dot

SIDE = {"side": "right"}
ALONG = {"below": 1, "above": 1, "left": 2, "right": 2}


def along(one, p):
    """Where a point lies along the dimension line of this size."""
    return round(dot(p, VIEWS[SIDE.get(one.view, one.view)][ALONG[one.side]]), 6)


def rows(part):
    """The lengths of a part by the side of the view at which they stand. A diameter that is seen from the side is not among them."""
    out = {}
    for one in part.sizes:
        if isinstance(one, Long) and not one.round:
            out.setdefault((one.view, one.side), []).append(one)
    return out


def with_sizes(part, change):
    """The part with other sizes on its sheet: `change` maps a size to those that take its place."""
    return dataclasses.replace(part, sizes=tuple(new for one in part.sizes for new in change.get(one, (one,))))


def inside(part, n):
    """The first `n` lengths stand in the view, on rows that go inwards as they went outwards: no two of them on one place."""
    some = [one for ones in rows(part).values() for one in ones][:n]
    return with_sizes(part, {one: (dataclasses.replace(one, row=-2 - one.row),) for one in some})


def chained(part, n):
    """At `n` sides of the views the lengths stand in one line, each from the end of the one before."""
    changes = []
    for ones in [o for o in rows(part).values() if any(one.row for one in o)]:
        at = {along(one, p): p for one in ones for p in (one.a, one.b)}
        ends = sorted(at)
        if len(ends) - 1 == len(ones):  # else one of them follows from the others, or two do not touch
            new = [dataclasses.replace(ones[0], a=at[a], b=at[b], row=0) for a, b in zip(ends, ends[1:])]
            changes.append({one: (made,) for one, made in zip(ones, new)})
    return with_sizes(part, {one: made for change in changes[:n] for one, made in change.items()})


def crossed(part, n):
    """At `n` sides the longer lengths stand nearer to the view, so that extension lines cross dimension lines."""
    change = {}
    for ones in [o for o in rows(part).values() if len({one.row for one in o}) > 1][:n]:
        most = max(one.row for one in ones)
        change |= {one: (dataclasses.replace(one, row=most - one.row),) for one in ones}
    return with_sizes(part, change)


def more(part, n):
    """`n` more lengths that follow from the others, each on a row of its own."""
    new = []
    for ones in rows(part).values():
        there = {tuple(sorted((along(one, one.a), along(one, one.b)))) for one in ones}
        at = {along(one, p): p for one in ones for p in (one.a, one.b)}
        most = max(one.row for one in part.sizes if isinstance(one, Long) and (one.view, one.side) == (ones[0].view, ones[0].side))
        free = [pair for pair in itertools.combinations(sorted(at), 2) if pair not in there]
        new.append([dataclasses.replace(ones[0], a=at[a], b=at[b], row=most + 1 + i) for i, (a, b) in enumerate(free)])
    new = [one for some in itertools.zip_longest(*new) for one in some if one][:n]
    return dataclasses.replace(part, sizes=(*part.sizes, *new))


ROW = {"first": 30, "step": 24}


def look(**said):
    return said, None


def sizes(change, n, **said):
    return said, functools.partial(change, n=n)


# What gets harder, its unit, and its levels. The size of the letters is 10 where it matters.
KNOBS = {
    "closer": ("lengths stand closer together: points from one dimension line to the next, with letters of 10 points",
               {n: look(size=10, step=n) for n in (24, 19, 16, 14, 12, 10, 8)}),
    "extension": ("extension lines go farther beyond their dimension line, in points", {n: look(over=n, beyond=5) for n in (5, 12, 20, 30, 45, 60)}),
    "centre": ("centre lines go farther beyond their round, in points", {n: look(over=5, beyond=n) for n in (5, 7, 9, 12, 20, 30, 45, 60)}),
    "inside": ("so many lengths stand in the view", {n: sizes(inside, n, **ROW) for n in (0, 1, 2, 3, 4)}),
    "chain": ("at so many sides the lengths are a chain", {n: sizes(chained, n) for n in (0, 1, 2, 3)}),
    "touch": ("points between all that belongs to one view and to the next; below 0 their sizes run into each other", {n: look(space=n) for n in (30, 16, 8, 4, 1, -8, -16)}),
    "small": ("letters of so many points", {n: look(size=n, step=24) for n in (10, 8, 6, 5, 4, 3, 2)}),
    "crossing": ("at so many sides extension lines cross dimension lines", {n: sizes(crossed, n) for n in (0, 1, 2, 3)}),
    "more": ("so many more lengths, which follow from the others", {n: sizes(more, n) for n in (0, 1, 2, 4, 6)}),
    "far": ("points from the view to its first dimension line", {n: look(first=n) for n in (30, 45, 60, 90, 130, 180)}),
}
