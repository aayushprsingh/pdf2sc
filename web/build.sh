#!/bin/sh
# Builds the static page (#2) into <out> (default: target/web-page). Needs Python 3; downloads pdf.js
# once from the npm registry and checks it (web/vendor.py).
# The rules of the plugin (#152) need Rust too, or a file that web/rules.sh made: PDF2SC_RULES=<file>. Without Rust the page
# is built without them and says that it cannot know what the plugin builds; the tests in CI do not pass then.
# The reader of PDFs (#303) needs Rust as well, or a file that web/reader.sh made: PDF2SC_READER=<file>. There is no page without it.
# Usage: web/build.sh [out-dir]   (run from anywhere)
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
out=${1:-target/web-page}
# The page shows the commit that it was built from.
commit=${PDF2SC_COMMIT:-$(git rev-parse --short=12 HEAD)}
rm -rf "$out"
mkdir -p "$out"
cp web/page/* format/check.js "$out/"
{
  echo "// The schemas of format/ as a module, by their version. Made by web/build.sh."
  printf 'export default { 1: '
  cat format/pdf2sc-1.schema.json
  printf ', 2: '
  cat format/pdf2sc-2.schema.json
  echo '};'
} > "$out/schema.js"
{
  echo "// The names of a thickness, as the plugin has them. Made by web/build.sh from format/thickness-names.json."
  printf 'export default '
  cat format/thickness-names.json
  echo ';'
} > "$out/thickness-names.js"
python3 -I web/vendor.py target/vendor "$out"
python3 -I web/example.py "$out/example.pdf"
if [ -n "${PDF2SC_RULES:-}" ]; then
  cp "$PDF2SC_RULES" "$out/rules.bin"
elif command -v cargo > /dev/null; then
  sh web/rules.sh "$out/rules.bin"
else
  echo "no Rust here: the page is built without the rules of the plugin" >&2
fi
if [ -n "${PDF2SC_READER:-}" ]; then
  cp "$PDF2SC_READER" "$out/reader.bin"
elif command -v cargo > /dev/null; then
  sh web/reader.sh "$out/reader.bin"
else
  echo "no Rust here: the page cannot read a PDF without web/reader.sh. Install Rust, or give a built reader as PDF2SC_READER" >&2
  exit 1
fi
python3 -I web/stamp.py "$out" "$commit"
cp format/pdf2sc-1.schema.json format/pdf2sc-2.schema.json "$out/"
if grep -rlaF -e "$HOME" "$out"; then
  echo "a path of this machine is in the files above" >&2
  exit 1
fi
wc -c "$out"/*
