"""The tiny tests of all signs (#311), by the run of finish.py. With --all: every test, as the CI runs it. Without: one of twelve, in seconds.
Usage: python3 tests/signs/every_sign.py <built page> <example program "sizes" of reader/> [--all] [--write] [--show <words of a name>] [--case <name>]
Original code, no packages.
"""

import json
import sys
import types

import every_cases
import every_judge
import finish
import red
import signs
from every_known import WHY, why

KNOWN = signs.HERE / "known-every"  # a folder: one file for each cause, so that each stays short
RESULTS = signs.HERE.parents[1] / "target/signs/every.json"


def row_of(c):
    family = signs.rows()[c["sign"]]["family"] if c["sign"] else "no sign"
    return f"{family}, {c['door']}: {c['part']}"


def read(names):
    """The list as finish.py wants it, one test under its name, and only what was run: in the files there is one line for each sign under a cause."""
    out = {}
    for cause, group in red.read_list(KNOWN).items():
        tests = {f"{sign or 'no sign'}, {rest}": is_now.split(": ", 1) for sign, some in group["tests"].items() for rest, is_now in some.items()}
        out[cause] = {"says": group["says"], "tests": {name: is_now for name, is_now in tests.items() if name in names}}
    return out


def write(now):
    groups = {}
    for cause, group in now.items():
        by_sign = {}
        for name, is_now in group["tests"].items():
            sign, rest = name.split(", ", 1)
            by_sign.setdefault(sign, {})[rest] = ": ".join(is_now)
        tests = ",\n".join(f"  {json.dumps(sign)}: {json.dumps(some, ensure_ascii=False)}" for sign, some in by_sign.items())
        groups[cause] = f"{json.dumps(cause)}: {{\n \"says\": {json.dumps(group['says'], ensure_ascii=False)},\n \"tests\": {{\n{tests}}}}}"
    red.write_list(KNOWN, groups)


def main():
    everything = "--all" in sys.argv
    sys.argv = [a for a in sys.argv if a != "--all"]
    if "--write" in sys.argv and not everything:
        sys.exit("--write needs --all")
    chosen = every_cases.every() if everything or "--case" in sys.argv else every_cases.small()
    finish.main(types.SimpleNamespace(every=lambda: chosen, pages="every_page", judges=every_judge.JUDGES, row=row_of, misread=every_judge.is_misread, whys=WHY, why=why, results=RESULTS,
                                      name="every", script="every_sign.py", right=every_judge.right, read=read, write=write))


if __name__ == "__main__":
    main()
