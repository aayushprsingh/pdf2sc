"""One pull request, one slice (#301, docs/decisions/301-slices.md): which slices does a change touch?

    python3 -I scripts/one_slice.py <old commit> <new commit>   the slices of a pull request; ends with 1 when it has two
    python3 -I scripts/one_slice.py                             the files of today that stand in no slice, or in two

The list is slices/today.txt. A change of the seam types in `sheet/` may touch every slice: it is a pull request of its own.
A line that only names a module (`mod x;`) does not count. No workflow runs this yet. Original code."""
import pathlib, re, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FOLDERS = ("reader/src", "reader/src/sizes", "plugin/src/build", "plugin/importer/src")
MOD = re.compile(r"[+-]\s*(#\[cfg\(test\)\]|(pub(\(crate\))? )?mod \w+;)?\s*")
LATER = re.compile(r"slices/0?(\d+b?)-[a-z]+/")
ORDER = ("1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "10b", "11", "12", "road", "seam")


def read(text):
    """(the slice of each file, the files that stand there twice)"""
    slices, twice = {}, []
    for line in text.splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        head, names = line.split(":")
        which, folder = head.split()
        for name in names.split():
            path = f"{folder}/{name}"
            if path in slices:
                twice.append(path)
            slices[path] = which
    return slices, twice


def slice_of(path, slices):
    """The slice of a file, `road`, `seam`, or None for a file of no slice."""
    if path.startswith("sheet/"):
        return "seam"
    later = LATER.match(path)
    if later:
        return later[1]
    if path in slices:
        return slices[path]
    folder, _, name = path.rpartition("/")
    if name.endswith("_tests.rs"):
        return slices.get(f"{folder}/{name[:-9]}.rs")
    # body/extent.rs goes with body.rs
    return slices.get(f"{folder}.rs")


def touched(files, slices, only_mods=()):
    """The files of a change by their slice. Not those of no slice, and not a list of modules that only got a line."""
    found = {}
    for path in files:
        which = slice_of(path, slices)
        if which and path not in only_mods:
            found.setdefault(which, []).append(path)
    return found


def verdict(found):
    """(is it one slice, one sentence)"""
    names = sorted(found, key=lambda name: ORDER.index(name) if name in ORDER else len(ORDER))
    if "seam" in found:
        return True, "a change of the seam types, which may touch every slice: " + ", ".join(names)
    if len(names) > 1:
        parts = "; ".join(f"{name}: {', '.join(found[name][:3])}{' and more' if found[name][3:] else ''}" for name in names)
        return False, f"{len(names)} slices in one pull request, make one for each. {parts}"
    return True, f"one slice: {names[0]}" if names else "no file of a slice"


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True).stdout.decode()


def is_only_mods(diff):
    """Does a diff without context change nothing but lines that name a module?"""
    lines = [l for l in diff.splitlines() if l[:1] in "+-" and not l.startswith(("+++", "---"))]
    return bool(lines) and all(MOD.fullmatch(l) for l in lines)


def of_change(old, new):
    for commit in (old, new):
        if not re.fullmatch(r"[0-9a-f]{40}", commit):
            raise ValueError(f"no commit to compare with: {commit!r}")
    files = git("diff", "--name-only", "--no-renames", "-z", f"{old}...{new}", "--").split("\0")[:-1]
    lists = [f for f in files if f.endswith(("/mod.rs", "/lib.rs"))]
    only_mods = [f for f in lists if is_only_mods(git("diff", "-U0", "--no-renames", f"{old}...{new}", "--", f))]
    return verdict(touched(files, read((ROOT / "slices/today.txt").read_text(encoding="utf-8"))[0], only_mods))


def of_today():
    """(is each file of today in one slice, what is not)"""
    slices, twice = read((ROOT / "slices/today.txt").read_text(encoding="utf-8"))
    gone = [path for path in slices if not (ROOT / path).is_file()]
    here = [str(f.relative_to(ROOT)) for folder in FOLDERS for f in sorted((ROOT / folder).glob("*.rs"))]
    none = [path for path in here if not path.endswith(("/tests.rs", "_tests.rs")) and slice_of(path, slices) is None]
    said = [f"twice: {p}" for p in twice] + [f"gone, so take it off the list: {p}" for p in gone] + [f"in no slice: {p}" for p in none]
    return not said, "\n".join(said) or f"{len(slices)} files, each in one slice"


if __name__ == "__main__":
    try:
        fine, why = of_change(*sys.argv[1:]) if sys.argv[1:] else of_today()
    except (OSError, TypeError, ValueError, subprocess.CalledProcessError) as wrong:
        fine, why = False, f"not looked at: {wrong}"
    print(why)
    sys.exit(0 if fine else 1)
