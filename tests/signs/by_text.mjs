// What the page's own reader says to a small scanned sheet with one text (#309, #310, #311): the rows of letters, and the sizes that come out
// of them. Both are of one call of `readScan`, the way each scan goes; no rule of the reader is written again here. Original code, no packages.
// Usage: node tests/signs/by_text.mjs <built page> <pack>   prints one line of JSON for each case of the pack (text_ask.py makes it)

import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { recognizer } from "../../web/tests/scan-hands.mjs";

const [dir, file] = process.argv.slice(2);
const load = (name) => import(pathToFileURL(resolve(dir, name)).href);
const { readScan } = await load("scan.js");
const { apply } = await load("geometry.js");

const recognize = await recognizer();
recognize.learn(false); // one picture, one answer: what stood in the picture before must not change it

// Where something stands, as a share of the width and height of the picture.
const middle = (box) => [0, 1].map((i) => box.reduce((n, p) => n + p[i], 0) / box.length);
const share = ([x, y], w, h) => [x / w, y / h];

const all = readFileSync(file);
const n = all.readUInt32LE(0);
for (const { w, h, width, height, at } of JSON.parse(all.subarray(4, 4 + n))) {
  const grey = { w, h, g: new Uint8Array(all.subarray(4 + n + at, 4 + n + at + w * h)) };
  let rows = [];
  let m = null;
  let said;
  try {
    // A person has said which way is up: that is another question than what a text says.
    said = readScan(grey, { width, height, unit: "pt" }, recognize, 0, (found) => { ({ rows, m } = found); });
  } catch (fault) {
    said = { state: `fault: ${fault.message}`, sizes: [], others: [] };
  }
  const letters = rows.map((r) => {
    const { x0, y0, x1, y1, up } = r.word;
    return { text: r.text, doubts: r.doubts.length, notes: r.notes.length, up, box: [x0, y0, x1, y1], at: share(apply(m, [(x0 + x1) / 2, (y0 + y1) / 2]), w, h) };
  });
  const sizes = said.sizes.map(({ kind, about, text, value, tolerance, count, reference, basic, words, hints, box }) => ({ kind, about, text, value, tolerance, count, reference, basic, words, hints, at: share(middle(box), width, height) }));
  const left = said.others.map(({ why, text, box }) => [text, why, share(middle(box), width, height)]);
  process.stdout.write(`${JSON.stringify({ state: said.state, unit: said.unit ?? null, rows: letters, sizes, left })}\n`);
}
