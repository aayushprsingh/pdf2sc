// The Rust reader on the page with broken and hostile files (#303): each one ends soon, with a state that the page has words for
// and no size, and the next drawing is read as if nothing had been. Files that the painter opens too are in hostile.mjs.
// Usage: node web/tests/broken.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { deflateSync } from "node:zlib";
import { pages, pdf } from "./files.mjs";
import { pageReader } from "./pdf.mjs";

const dir = process.argv[2];
const read = await pageReader(dir);
const example = await readFile(join(dir, "example.pdf"));
const good = JSON.stringify(await read(example));
assert.equal(JSON.parse(good).state, "read");

const packed = (data) => pdf(["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
  "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 400] /Contents 4 0 R /Resources << >> >>", ["/Filter /FlateDecode", deflateSync(data)]]);
const noise = Buffer.from(Array.from({ length: 5000 }, (_, i) => (i * 7919) % 251));
// "scan": nothing but an empty page is left of the file, and the page then looks at its picture.
const STATES = ["failed", "too much", "scan"];
const MOST = 20_000; // ms, as SECONDS.read in engine.js
const files = {
  "nothing": Buffer.alloc(0),
  "no PDF": Buffer.from("hello"),
  "a file that was cut": example.subarray(0, 300),
  "noise": Buffer.concat([Buffer.from("%PDF-1.7\n"), noise]),
  "a page too wide": pages(1, "0 0 m 300 200 l S", { box: "0 0 900000 10" }),
  "too many lines": pages(1, Array.from({ length: 70_000 }, (_, i) => `${i % 600} 0 m ${(i * 7) % 600} 400 l S\n`).join("")),
  "a packed page of 300 MB": packed(Buffer.alloc(300 << 20, "0 0 m 9 9 l S ")),
};
for (const [name, bytes] of Object.entries(files)) {
  const began = performance.now();
  const got = await read(bytes);
  const spent = performance.now() - began;
  assert.ok(STATES.includes(got.state), `${name}: ${got.state}`);
  assert.deepEqual(got.sizes, [], name);
  if (got.state === "failed") assert.match(got.tell[0], /^This PDF was not read: .+\.$/, name);
  assert.ok(spent < MOST, `${name}: ${spent} ms`);
  assert.equal(JSON.stringify(await read(example)), good, `the example after ${name}`);
}
assert.equal((await read(example, 9)).state, "failed", "a page that is not there");

// The end of the program itself, as when the memory is full: a module whose `room` only traps.
const { readPdf } = await import(pathToFileURL(resolve(dir, "read-pdf.js")).href);
const parts = ["0061736d01000000", "0106" + "0160017f017f", "0302" + "0100", "0503" + "010001", "0708" + "0104726f6f6d0000", "0a05" + "010300000b"];
const traps = await WebAssembly.compile(Buffer.from(parts.join(""), "hex"));
const ended = await readPdf(traps, new Uint8Array(example), 1);
assert.deepEqual([ended.state, ended.sizes], ["failed", []]);
// Places for a page of another size than the one that is painted would lie beside the drawing.
const module = await WebAssembly.compile(await readFile(join(dir, "reader.bin")));
assert.equal((await readPdf(module, new Uint8Array(example), 1, { width: 100, height: 100 })).state, "failed");
console.log(`${Object.keys(files).length} broken files: each ends with a message, and the next drawing is read`);
