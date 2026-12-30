"""THIRD-PARTY.txt names each crate that is built into the plugin, with its version and licence, and nothing else; each
licence is one that AGENTS.md allows: python3 -I notices.py [folder of the plugin [name of its package]]

Cargo says which crates those are: the ordinary dependencies for WebAssembly, without the macros, which run only while it is
built. The rules that the web page gets (page/) may have no others: its licences.txt has the same text. So it is with the
reader of the page (reader/page) and the importer. Cargo does not see what is inside of Rust's own library: that part and the texts of the licences are put there by hand,
and only the notice of its Unicode tables is looked for here. Original code."""

import json
import pathlib
import re
import subprocess
import sys

PLUGIN = pathlib.Path(__file__).resolve().parents[1]
# The last three ask for their notice only, as MIT does (docs/decisions/166-open-a-pdf.md).
ALLOWED = {"MIT", "Apache-2.0", "BSD-3-Clause", "Zlib", "Unicode-3.0"}
# Rust's REUSE.toml has these tables under Unicode-3.0 only. It asks for the copyright and the permission notice.
UNICODE = ("of Rust {rust} (Unicode-3.0)", "UNICODE LICENSE V3", "Copyright © 1991-2024 Unicode, Inc.",
           "Permission is hereby granted, free of charge, to any person obtaining a\ncopy of data files",
           "authorization of the copyright holder.")


def built_in(metadata):
    """{(name, version, licence)} of the crates whose code is in the plugin, without the plugin itself."""
    packages = {p["id"]: p for p in metadata["packages"]}
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    root = metadata["resolve"]["root"]
    seen, todo = set(), [root]
    while todo:
        this = todo.pop()
        if this in seen or any("proc-macro" in t["kind"] for t in packages[this]["targets"]):
            continue
        seen.add(this)
        todo += [d["pkg"] for d in nodes[this]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    # A package without a source is one of this repository.
    return {(p["name"], p["version"], p["license"]) for p in map(packages.get, seen - {root}) if p.get("source", "") is not None}


def allowed(licence):
    return any(set(way.split(" AND ")) <= ALLOWED for way in (licence or "").replace("/", " OR ").split(" OR "))


def problems(crates, text, rust):
    listed = set(re.findall(r"^- (\S+) (\S+) \((.+)\)$", text.split("\nCrates\n")[-1].split("\nRust\n")[0], flags=re.M))
    out = [f"not in THIRD-PARTY.txt: {' '.join(map(str, c))}" for c in sorted(crates - listed)]
    out += [f"in THIRD-PARTY.txt, but not in the plugin: {' '.join(c)}" for c in sorted(listed - crates)]
    out += [f"{name}: the licence {licence} needs a look" for name, _, licence in sorted(crates)
            if not allowed(licence)]
    if f"\n- Rust {rust}:" not in text:
        out.append(f"THIRD-PARTY.txt is for another Rust than {rust}: its library is in the plugin too. Read its REUSE.toml, "
                   "library/Cargo.lock and COPYRIGHT-library.html again")
    out += [f"the notice of Rust's Unicode tables lacks: {words}" for words in (u.replace("{rust}", rust) for u in UNICODE)
            if words not in text]
    return out


def main(plugin=PLUGIN, name="pdf2sc-plugin"):
    def of(folder, name):
        ask = ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", "wasm32-unknown-unknown"]
        metadata = json.loads(subprocess.run(ask, cwd=folder, check=True, capture_output=True, text=True).stdout)
        metadata["resolve"]["root"] = next(p["id"] for p in metadata["packages"] if p["name"] == name)
        return built_in(metadata)

    plugin = pathlib.Path(plugin).resolve()
    rust = subprocess.run(["rustc", "--version"], cwd=plugin, check=True, capture_output=True, text=True).stdout.split()[1]
    crates = of(plugin, name)
    found = problems(crates, (plugin / "THIRD-PARTY.txt").read_text(encoding="utf-8"), rust)
    if plugin == PLUGIN:
        more = of(PLUGIN / "page", "pdf2sc-page") - crates
        found += [f"in the rules of the page, but not in the plugin: {' '.join(map(str, c))}" for c in sorted(more)]
    if name == "pdf2sc-importer":
        more = of(PLUGIN.parent / "reader/page", "pdf2sc-reader-page") - crates
        found += [f"in the reader of the page, but not in the importer: {' '.join(map(str, c))}" for c in sorted(more)]
    print("\n".join(found) or f"notices: ok, {len(crates)} crates and Rust {rust}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
