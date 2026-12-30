// What a page has that the reader does not look into (#88): pictures, also in bands, in tiles and as many small ones that pdf.js puts
// together, and filled shapes of many corners. Made-up PDF files. Original code, no packages.
// Usage: node web/tests/opaque.mjs <built page>

import assert from "node:assert/strict";
import { pages } from "./files.mjs";
import { oldReader } from "./pdf.mjs";

const readOld = await oldReader(process.argv[2]);

const grey = ["/Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceGray /BitsPerComponent 8", Buffer.from([90])];
const mask = ["/Type /XObject /Subtype /Image /ImageMask true /Width 2 /Height 2 /BitsPerComponent 1", Buffer.from([64, 128])];
// The page is 400 x 300 points, y up in the file and down in what the reader gets.
async function boxes(...drawn) {
  const bytes = pages(1, drawn.join("\n"), { box: "0 0 400 300", resources: "/XObject << /I 4 0 R /M 5 0 R >>", more: [grey, mask] });
  const { found: got } = await readOld(bytes);
  return (got.opaque ?? []).map((b) => b.map(Math.round));
}
const picture = (x, y, w, h, name = "I") => `q ${w} 0 0 ${h} ${x} ${y} cm /${name} Do Q`;
const row = (n, one) => Array.from({ length: n }, (_, i) => one(i));

assert.deepEqual(await boxes("10 10 50 50 re f"), [], "a filled box is no picture");
assert.deepEqual(await boxes(picture(100, 50, 200, 100)), [[100, 150, 300, 250]], "one picture");
assert.deepEqual(await boxes("q 150 60 50 40 re W n", picture(100, 50, 200, 100), "Q"), [[150, 200, 200, 240]], "only what the clip path leaves of it");
assert.deepEqual(await boxes(picture(10, 10, 50, 50), picture(200, 10, 50, 50)), [[10, 240, 60, 290], [200, 240, 250, 290]], "two pictures");
for (const name of ["I", "M"]) for (const n of [2, 5, 12]) {
  assert.deepEqual(await boxes(...row(n, (i) => picture(100, 50 + 10 * i, 200, 10, name))), [[100, 250 - 10 * n, 300, 250]], `${n} bands of one picture, ${name}`);
}
assert.deepEqual(await boxes(...row(4, (j) => row(3, (i) => picture(100 + 50 * i, 50 + 20 * j, 50, 20))).flat()), [[100, 170, 250, 250]], "tiles");
assert.deepEqual(await boxes(...row(12, (i) => picture(100, 50 + 10 * i, 200, 9.5 + 0.1 * (i % 5), "M"))), [[100, 130, 300, 250]], "bands of several heights");
assert.equal((await boxes(...row(12, (i) => picture(10 + 30 * i, 50, 10, 10)))).length, 12, "small pictures apart");
// A ring of many corners is not kept as a shape.
const round = row(90, (i) => `${200 + 50 * Math.cos((Math.PI * i) / 45)} ${150 + 30 * Math.sin((Math.PI * i) / 45)} ${i ? "l" : "m"}`).join(" ");
assert.deepEqual(await boxes(`${round} f`), [[150, 120, 250, 180]], "a filled shape of many corners");
console.log("what the reader does not look into: ok");
process.exit(0);
