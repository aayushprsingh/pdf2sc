#!/bin/sh
# Builds the reader of PDFs as WebAssembly for the page (#303): reader/page, which needs Rust with the target
# wasm32-unknown-unknown and nothing else.
# Usage: sh web/reader.sh <file to write>   (run from anywhere). Original script.
set -eu
out=${1:?usage: reader.sh <file to write>}
mkdir -p "$(dirname "$out")"
out=$(cd "$(dirname "$out")" && pwd)/$(basename "$out")
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
# As in web/rules.sh: no folder of the person who builds stands in the file.
# A file that needs more than 1 GB is hostile: the reader ends there, and read-pdf.js says so.
flags=$(printf -- '-Clink-arg=--max-memory=1073741824\037--remap-path-prefix=%s=/crates\037--remap-path-prefix=%s=/pdf2sc\037--remap-path-prefix=%s=/rust' \
  "${CARGO_HOME:-$HOME/.cargo}/registry/src" "$root" "$(rustc --print sysroot)")
CARGO_ENCODED_RUSTFLAGS=$flags cargo build --locked --package pdf2sc-reader-page --lib --release --target wasm32-unknown-unknown
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/pdf2sc_reader_page.wasm" "$out"
