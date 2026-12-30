// licences.txt names each library that the text recognition carries inside (#6), with its own notice.
// Usage: node web/tests/licences.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const dir = process.argv[2];
const binary = (await readFile(join(dir, "letters.bin"))).toString("latin1");
const text = (await readFile(join(dir, "licences.txt"), "utf8")).replace(/\s+/g, " ");

// [name, a text of it in the binary, a sentence of its notice].
const PARTS = [
  ["Tesseract", "/src/third_party/tesseract/", "Apache License"],
  ["Leptonica", "leptonica-%d.%d.%d", "Copyright (C) 2001-2020 Leptonica. All rights reserved."],
  ["libpng", "libpng error: %s", "PNG Reference Library License version 2"],
  ["libtiff", "LIBTIFF_STRILE_ARRAY_MAX_RESIZE_COUNT", "Copyright (c) 1988-1997 Sam Leffler"],
  ["zlib", "unsupported zlib version", "Jean-loup Gailly and Mark Adler"],
  ["libjpeg", "Copyright (C) 2014, Thomas G. Lane, Guido Vollbeding", "this software is based in part on the work of the Independent JPEG Group"],
  ["libwebp", "WEBPVP8L", "Copyright (c) 2010, Google Inc. All rights reserved."],
  ["giflib", "GIF89a", "The GIFLIB distribution is Copyright (c) 1997 Eric S. Raymond"],
  ["Emscripten", "/emsdk/emscripten/", "Emscripten authors"],
  ["libc++", "libcxxabi", "LLVM Exceptions"],
];
for (const [name, trace, notice] of PARTS) {
  assert.ok(binary.includes(trace), `${name} is in the binary; when it is not any more, its notice can go`);
  assert.ok(text.includes(name), `licences.txt names ${name}`);
  assert.ok(text.includes(notice), `licences.txt has the notice of ${name}`);
}
// What leaves no name in the binary, but is built into it.
for (const notice of ["musl as a whole is licensed under the following standard MIT license", "OpenLibm code derives from the FreeBSD msun"]) assert.ok(text.includes(notice), notice);
// The language data: what its package says, and what its source says.
assert.match(text, /@tesseract\.js-data\/eng.*MIT.*tessdata_best.*Apache-2\.0/);
// The rules of the plugin: what is built into them.
assert.ok(/The rules of the SolidCraft plugin as WebAssembly.*- serde_json .*- zmij .*UNICODE LICENSE V3/.test(text), "licences.txt has the notices of the rules");
// The reader of PDFs: what is built into it.
assert.ok(/The reader of PDFs as WebAssembly.*- brotli .*- hayro-interpret .*- kurbo /.test(text), "licences.txt has the notices of the reader");
assert.ok(!/both Apache-2\.0/.test(text));
assert.ok(!/GNU (?:Lesser )?General Public License/i.test(text), "nothing under the GPL or LGPL");
console.log("licences: ok");
