"""What a red test of signs and texts says, and what --write may take into a list (#311). A red case names itself, what was read, what is right
and the one command that runs it alone. A wrong answer without a mark that is new goes into no list by --write alone: a person writes its cause
into wrong-by-hand.txt first. Lists that are too long for one file are a folder with one file for each cause. Original code, no packages.
"""

import fnmatch
import json
import pathlib
import shlex
import sys

HERE = pathlib.Path(__file__).resolve().parent
BY_HAND = HERE / "wrong-by-hand.txt"
FOUND = HERE / "found.txt"
SETS = ("small", "large", "share", "finish", "every", "fuzz", "text", "text-all")
BETTER = "better than the list says: run with --write, that takes it off the list"
SHORTEST = 20  # letters of a cause
PLAIN = 6  # letters of a pattern that are no star; a seed, a name of digits only, may be shorter


def again(script, *words):
    """The command that runs one case alone, with the page and the program as they were given."""
    return " ".join(["python3", f"tests/signs/{script}", *(shlex.quote(str(w)) for w in words)])


def said(kind, name, read, right, command, known=""):
    lines = [f"{kind}: {name}", f"    read:  {read}", f"    right: {right}"]
    if known:
        lines.append(f"    known: {known}")
    return "\n".join([*lines, f"    again: {command}"])


def by_hand(file=None):
    """[(set, case or pattern, most, cause)] of wrong-by-hand.txt. `most`: at a line `door/sign = 12`, how many WRONG answers that row may have."""
    out = []
    for n, line in enumerate((file or BY_HAND).read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        parts = [p.strip() for p in line.split(" | ")]
        if len(parts) != 3 or parts[0] not in SETS:
            raise ValueError(f"{BY_HAND.name}:{n}: a line is `set | case | cause`, and the set is one of {', '.join(SETS)}")
        name, _, most = parts[1].partition(" = ")
        if len(parts[2]) < SHORTEST or not (name.isdecimal() or sum(ch not in "*?[]" for ch in name) >= PLAIN):
            raise ValueError(f"{BY_HAND.name}:{n}: the cause is too short, or the case is hardly more than a star")
        out.append((parts[0], name, int(most) if most else None, parts[2]))
    return out


def is_allowed(of, name, count=None, rows=None):
    """Did a person write a cause for this new WRONG answer? For a row of counts: for at least so many."""
    rows = by_hand() if rows is None else rows
    return any(s == of and fnmatch.fnmatchcase(name, pattern) and (count is None or (most is not None and count <= most)) for s, pattern, most, _ in rows)


def refused(of, new, rows=None):
    """The lines for what --write may not take. `new`: [(case, what was read, how many or None)], each WRONG without a mark and not WRONG in the list."""
    out = []
    for name, read, count in new:
        if not is_allowed(of, name, count, rows):
            line = f"{of} | {name}{'' if count is None else f' = {count}'} | <the cause, and the file of the reader that would repair it>"
            out.append(f"WRONG WITHOUT A MARK, and new: {name}: read {read}\n    --write does not take it alone. Write its cause by hand into tests/signs/{BY_HAND.name}:\n    {line}")
    return out


def gate(of, new, without_cause=()):
    """Ends the run before a list is written, when it would take a new WRONG answer without a cause by hand, or a fault without any cause."""
    faults = refused(of, new) + [f"NO CAUSE: {name}: name one in the file of causes of this set, then run --write again" for name in without_cause]
    if faults:
        print("\n".join(faults))
        sys.exit(f"{len(faults)} faults need a cause by hand: nothing was written")


def found(of, file=None):
    """The seeds that a run with new seeds found on main, which are fixed cases since: found.txt has `set | seed | where it was found`."""
    out = []
    for line in (file or FOUND).read_text(encoding="utf-8").splitlines():
        parts = [p.strip() for p in line.split(" | ")]
        if line.strip() and not line.startswith("#") and parts[0] == of:
            out.append(int(parts[1]))
    return tuple(dict.fromkeys(out))


def read_list(place):
    """A list of known faults {cause: {...}}: one file, or a folder with one file for each cause, in the order of their names."""
    if place.is_dir():
        return {key: group for file in sorted(place.glob("*.json")) for key, group in json.loads(file.read_text(encoding="utf-8")).items()}
    return json.loads(place.read_text(encoding="utf-8"))


def write_list(place, groups):
    """`groups`: {cause: its text as `"cause": {...}`}. A folder gets `01-cause.json`, so that the order of the causes stays."""
    if place.suffix == ".json":
        place.write_text("{\n" + ",\n".join(groups.values()) + "\n}\n", encoding="utf-8")
        return
    place.mkdir(exist_ok=True)
    for old in place.glob("*.json"):
        old.unlink()
    for n, (key, text) in enumerate(groups.items(), 1):
        (place / f"{n:02d}-{key}.json").write_text("{\n" + text + "\n}\n", encoding="utf-8")
