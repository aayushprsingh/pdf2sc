// What the page's own reader says to one picture or one group of strokes (#301). It calls the steps of web/page/scan.js one after the
// other, as `readOnce` and `lettersOf` there do; no rule of the reader is written again here. Original code, no packages.
// Usage: node tests/signs/by_page.mjs <built page> <pack>   prints one line of JSON for each case of the pack (doors.py makes it)

import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { recognizer } from "../../web/tests/scan-hands.mjs";

const [dir, file] = process.argv.slice(2);
const load = (name) => import(pathToFileURL(resolve(dir, name)).href);
const { straight } = await load("scan.js");
const { evened, inkBelow, inkOf, pieces } = await load("scan-picture.js");
const { wordsOf } = await load("scan-words.js");
const { readRow, UNKNOWN } = await load("scan-letters.js");
const { chainsOf, thinned } = await load("scan-thin.js");
const { symbolLike } = await load("symbols.js");

const recognize = await recognizer();
recognize.learn(false); // one picture, one answer: what stood in the picture before must not change it

const CAP = 24; // scan.js makes letters at least this high
const worth = (r) => (r ? r.sure - 0.12 * r.doubts.length - (r.text.includes(UNKNOWN) ? 0.4 : 0) - 0.1 * r.notes.length : -1);

// A picture as rows of letters: [{text, doubts, notes, sure, stroke}]. `cap`: how high a capital is. On a sheet the reader learns that
// from all letters; one sign alone cannot tell it, so the test does.
// `framed`: as in a cell of a tolerance frame, where a letter can stand in a circle.
function letters(first, cap, framed) {
  const k = cap < CAP ? Math.min(3, CAP / cap) : 1;
  const { pic, ink } = straight(evened(first), 0, 0, k);
  const { id, list } = pieces(ink);
  const high = Math.round(cap * k);
  const { words, bars } = wordsOf(list, high);
  const rows = words.map((found) => {
    const word = framed ? { ...found, framed } : found;
    let row = readRow(pic, id, word, high, recognize);
    if (word.up) {
      const other = readRow(pic, id, word, high, recognize, true);
      if (worth(other) > worth(row) + 0.03) row = other;
    }
    return { text: row?.text ?? "", doubts: row?.doubts.length ?? 0, notes: row?.notes.length ?? 0, sure: row?.sure ?? 0, stroke: Boolean(row?.stroke), up: word.up, at: [word.x0, word.y0] };
  });
  return { rows, bars: bars.length };
}

// The same picture as the symbol in the first cell of a tolerance frame.
function symbol(first, cap) {
  const k = cap < CAP ? Math.min(3, CAP / cap) : 1;
  const { ink } = straight(evened(first), 0, 0, k);
  const sign = symbolLike(chainsOf(thinned(ink, () => true)).map(({ points }) => points.map(([x, y]) => [x, -y])));
  if (sign !== "⏤") return sign;
  // As symbolIn in scan-frames.js: a level line is one only in one piece and long enough for its cell, which is about two letters high.
  const list = pieces(ink).list.filter((p) => p.n > 3);
  return list.length === 1 && list[0].x1 - list[0].x0 > 0.8 * cap * k ? sign : "?";
}

const all = readFileSync(file);
const n = all.readUInt32LE(0);
const cases = JSON.parse(all.subarray(4, 4 + n));
for (const c of cases) {
  const { ask, w, h, cap, at, strokes } = c;
  const pic = () => ({ w, h, g: new Uint8Array(all.subarray(4 + n + at, 4 + n + at + w * h)) });
  const said = ask === "strokes" ? { symbol: symbolLike(strokes) } : ask === "symbol" ? { symbol: symbol(pic(), cap) } : letters(pic(), cap, c.framed);
  process.stdout.write(`${JSON.stringify(said)}\n`);
}
