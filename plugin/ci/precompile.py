"""Compiles a plugin once for all starts of solidcraft-cli that follow (#328):
python3 -I precompile.py <package folder> <empty folder> [solidcraft-cli]

SolidCraft keeps the compiled code in a folder of the person, not of the installation (its docs/plugins.md, "Precompile for
repeated CLI imports"). Two things are looked at here, so that no test runs on something else than its package: a second
installation in other folders, as each test makes one, finds the code; and a package with other bytes is compiled anew. The
tests install the package themselves. Original code."""

import json
import os
import pathlib
import sys
import zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from install import SolidCraft  # noqa: E402


def with_other_bytes(component):
    """The same component with a custom section at its end that no one had before: it does the same, and is another file."""
    section = b"\x07changed" + os.urandom(16)
    return component + bytes([0, len(section)]) + section


def compiled(cli, package, scratch, change=lambda component: component):
    """What SolidCraft says about the code of this package, installed in folders of its own."""
    manifest = json.loads((package / "plugin.json").read_text(encoding="utf-8"))
    app = SolidCraft(cli, scratch)
    with zipfile.ZipFile(scratch / "package.zip", "w") as file:
        for path in sorted(p for p in package.rglob("*") if p.is_file()):
            name = path.relative_to(package).as_posix()
            if not name.startswith("tests/"):
                data = path.read_bytes()
                file.writestr(name, change(data) if name == manifest["runtime"]["module"] else data)
    _, done, why = app.install(scratch / "package.zip")
    assert why is None and done["installed"] is True, why
    return app.do("plugin.precompile", {"plugin": manifest["id"]})


def main(package, scratch, cli="solidcraft-cli"):
    package, scratch = pathlib.Path(package).resolve(), pathlib.Path(scratch).resolve()
    first = compiled(cli, package, scratch / "first")
    print(f"{first['plugin']} {first['version']}: {first['cached']}, {first['seconds']:.1f} s")
    again = compiled(cli, package, scratch / "again")
    assert again["cached"] == "already", f"another installation of the same package does not find the code: {again}"
    print(f"the same package, installed in other folders: {again['cached']}, {again['seconds']:.1f} s")
    other = compiled(cli, package, scratch / "other", with_other_bytes)
    assert other["cached"] == "written", f"a changed package gets the code of the old one: {other}"
    print(f"a package with other bytes: {other['cached']}, {other['seconds']:.1f} s")


if __name__ == "__main__":
    main(*sys.argv[1:])
