"""The tables of what the reader made of the charts (#266), as Markdown: by font, by form, by kind of text, by sign, by family and by box.
Original code, no packages.
"""

import collections

from compare import STATES


def share(part, whole):
    return f"{100 * part / whole:.0f} %" if whole else "–"


def table(head, rows):
    return "\n".join([f"| {' | '.join(head)} |", "|" + "---|" * len(head), *(f"| {' | '.join(map(str, r))} |" for r in rows)])


def counted(rows, key, tied=False):
    """One line for each value of `key`: how many of each state. Of what is asked for, not of what is invented, comes the share."""
    by = collections.OrderedDict()
    for r in rows:
        by.setdefault(key(r), []).append(r)
    out = []
    for name, some in [*by.items(), ("**all**", rows)]:
        n = collections.Counter(r.state for r in some)
        asked = sum(n[s] for s in STATES if s != "invented")
        silent = sum(r.state in ("wrong", "invented") and not r.marked for r in some)
        line = [name, *(n[s] for s in STATES), silent, share(n["right"], asked), share(n["right"] + n["marked"], asked)]
        if tied:
            ends = [r.tied for r in some if r.tied is not None]
            line.append(f"{sum(ends)} of {len(ends)}")
        out.append(line)
    return out


HEAD = [*STATES, "wrong or invented without a mark", "right", "right or marked"]


def cell(words):
    return str(words).replace("|", "\\|")


def tables(rows):
    texts, boxes = [r for r in rows if r.chart == "A"], [r for r in rows if r.chart != "A"]
    out = []
    if texts:
        real = [r for r in texts if r.form == "text"]
        out += ["## Text", "### By form of the letters", table(["form", *HEAD], counted(texts, lambda r: r.form)),
                "### By font, where the text is text", table(["font", *HEAD], counted(real, lambda r: r.font)),
                "### By height and direction, where the text is text", table(["height, direction", *HEAD], counted(real, lambda r: f"{r.high:g} mm, {r.turn}")),
                "### By kind, where the text is text", table(["kind", *HEAD], counted(real, lambda r: r.family)), "### Signs that did not come through, where the text is text"]
        there, lost = collections.Counter(), collections.defaultdict(collections.Counter)
        for r in real:
            there.update(set(r.words) - {" "})
            for c in r.lost:
                lost[c][r.font] += 1
        out.append(table(["sign", "lost", "in the fonts"], [(f"`{cell(c)}`", f"{sum(n.values())} of {there[c] or '?'}", ", ".join(f"{f} {k}" for f, k in n.most_common())) for c, n in
                                                            sorted(lost.items(), key=lambda p: -sum(p[1].values()))]) if lost else "None: each letter and sign was read.")
        out += ["### Rows that are not right, where the text is text", listed(real)]
    if boxes:
        out += ["## Dimensions", "### By family", table(["family", *HEAD, "tied to the right places"], counted(boxes, lambda r: f"{r.chart} {r.family}", tied=True))]
        if len({r.font for r in boxes}) > 1:
            out += ["### By font", table(["font", *HEAD, "tied to the right places"], counted(boxes, lambda r: r.font, tied=True))]
        out += ["### Boxes that are not right", listed(boxes)]
    return "\n\n".join(out) + "\n"


def listed(rows):
    """Each box or row that is not right, with how often and why."""
    by = collections.OrderedDict()
    for r in rows:
        by.setdefault((r.chart, r.box, r.name), []).append(r)
    out = []
    for (chart, box, name), some in by.items():
        for state in STATES[1:]:
            mine = [r for r in some if r.state == state]
            if mine:
                why, _ = collections.Counter(r.why for r in mine).most_common(1)[0]
                words = collections.Counter(r.words for r in mine).most_common(3)
                out.append((f"{chart} {box}", cell(name), cell(", ".join(w for w, _ in words)), state + (" with a mark" if state in ("wrong", "invented") and all(r.marked for r in mine) else ""),
                            f"{len(mine)} of {len(some)}", cell(why)))
    return table(["box", "what it tries", "on the chart", "came out", "how often", "why"], out) if out else "None."
