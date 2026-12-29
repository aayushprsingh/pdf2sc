// The page's reader of scans on the untidy made-up sheets (#266): the clean screenshot of each part, or the rough scan of the same sheet, made by
// tests/sheets/make.py, against the sizes in their labels. The page builds no part from a picture before a person has compared each size, so
// here the sizes are counted. It fails when a size comes without a mark, or when the numbers get worse than in KNOWN.
// Usage: node web/tests/made-sheets.mjs <built page> <folder> <chrome, not used> screenshot|scan [-v]
// Original code, no packages.

import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { inflateSync } from "node:zlib";
import { add, count, HEAD, row, zero } from "./scan-count.mjs";
import { readScan, recognizer } from "./scan-hands.mjs";

const [, , , out, , style] = process.argv;
const verbose = process.argv.includes("-v");
const python = (...args) => promisify(execFile)("python3", ["-I", fileURLToPath(new URL("../../tests/sheets/make.py", import.meta.url)), ...args]);
// At least so many right, and at most so many wrong or invented without a doubt of their own: what was measured, a little looser.
const KNOWN = { screenshot: [25, 0], scan: [31, 0] };
// The same parts and seeds as plugin/importer/ci/test_styles.py.
const PARTS = ["washer", "bushing", "pin", "plate", "bracket", "block"];

/** The picture in a file of tests/sheets/raster.py: {w, h, g}. */
function pictureOf(bytes, { width: w, height: h }) {
  if (bytes.subarray(1, 4).toString("latin1") === "PNG") {
    const at = bytes.indexOf("IDAT");
    const rows = inflateSync(bytes.subarray(at + 4, at + 4 + bytes.readUInt32BE(at - 4)));
    const g = new Uint8Array(w * h);
    for (let y = 0; y < h; y += 1) g.set(rows.subarray(y * (w + 1) + 1, (y + 1) * (w + 1)), y * w);
    return { w, h, g };
  }
  const image = bytes.indexOf("/Subtype /Image");
  const data = bytes.subarray(bytes.indexOf("stream\n", image) + 7);
  if (bytes.indexOf("/BitsPerComponent 8", image) > 0) return { w, h, g: new Uint8Array(data.subarray(0, w * h)) };
  const long = Math.ceil(w / 8);
  return { w, h, g: Uint8Array.from({ length: w * h }, (_, i) => ((data[Math.floor(i / w) * long + ((i % w) >> 3)] >> (7 - ((i % w) & 7))) & 1) * 255) };
}

const recognize = await recognizer();
let all = zero();
let slow = 0;
const lines = [];
console.log(HEAD);
for (const [seed, part] of PARTS.entries()) {
  const { stdout } = await python(part, style, "--seed", String(seed), "--out", join(out, "made-sheets"));
  const file = stdout.trim();
  const { sizes, picture } = JSON.parse(await readFile(file.replace(/\.(png|pdf)$/, ".labels.json"), "utf8"));
  const pic = pictureOf(await readFile(file), picture);
  const [k, [a, b, c, d, e, f]] = [72 / picture.dots_per_inch, picture.matrix];
  const page = { width: pic.w * k, height: pic.h * k, unit: "pt" };
  const start = performance.now();
  let got = readScan(pic, page, recognize);
  if (got.state === "way") got = readScan(pic, page, recognize, 0);
  slow = Math.max(slow, performance.now() - start);
  // The page has a depth as a note.
  const truth = sizes.map(({ kind, value, count: n, box: [x1, y1, x2, y2] }) => ({ ...(kind === "depth" ? { kind: "note", about: "depth" } : { kind, value }), count: n, tolerance: null, at: [(x1 + x2) / 2, (y1 + y2) / 2] }));
  const n = count(truth, got, ([x, y]) => [(a * x + c * y + e) * k, (b * x + d * y + f) * k], 16, (s) => lines.push(`  ${part}: ${s}`));
  console.log(row(`${part}, ${style}`, n));
  assert.equal(n.silent, 0, `${part}: a size without a mark`);
  all = add(all, n);
}
console.log(row(`all, ${style}`, all));
if (verbose) console.log(lines.join("\n"));
const [right, bare] = KNOWN[style];
assert.ok(all.right + all.rightDoubt >= right, `${style}: only ${all.right + all.rightDoubt} right, ${right} before`);
assert.ok(all.wrongBare + all.inventedBare <= bare, `${style}: ${all.wrongBare + all.inventedBare} wrong without a doubt of their own, ${bare} before`);
console.log(`made-up sheets, ${style}: ok, the slowest took ${Math.round(slow)} ms`);
process.exit(0); // the core keeps a handle open
