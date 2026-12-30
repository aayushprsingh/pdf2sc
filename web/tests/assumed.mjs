// What the reader assumed about the whole sheet reaches the rules, the file of the work and the saved design (#303): the projection from
// a symbol, one of two units, the mark of an origin; and a row of a table of holes without its circle makes no part. The sheets are made
// up here. Usage: node web/tests/assumed.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { pages } from "./files.mjs";
import { pageReader } from "./pdf.mjs";
import { app, from, newWork, propose } from "./sheet.mjs";

const dir = process.argv[2];
const read = await pageReader(dir);
const { chosen } = await from("assumed.js");
const { why } = await from("unit.js");
const { problems } = await from("check.js");
const { default: schemas } = await from("schema.js");
const module = await WebAssembly.compile(await readFile(join(dir, "rules.bin")));

// The rules, as rules-worker.js asks them.
async function rules(call, question) {
  const all = (await WebAssembly.instantiate(module, {})).exports;
  const bytes = new TextEncoder().encode(JSON.stringify(question));
  const at = all.room(bytes.length) >>> 0; // first: it can move the memory
  new Uint8Array(all.memory.buffer, at, bytes.length).set(bytes);
  const length = all[call](bytes.length) >>> 0;
  const said = Buffer.from(all.memory.buffer, all.said() >>> 0, length);
  return call === "save" ? said.toString("utf8") : JSON.parse(said.toString("utf8"));
}

const text = (t, x, y) => `BT /F1 10 Tf 1 0 0 1 ${x} ${y} Tm (${t}) Tj ET\n`;
const head = (x, y, way) => `${x} ${y} m ${x - 7 * way} ${y + 1.2} l ${x - 7 * way} ${y - 1.2} l f\n`;
function level(number, x, y, long, below = "") {
  const at = x + long / 2 - 2.5 * number.length;
  const posts = [x, x + long].map((p) => `${p} ${y - 30} m ${p} ${y + 4} l S\n`).join("");
  return `${x} ${y} m ${x + long} ${y} l S\n${posts}${head(x, y, -1)}${head(x + long, y, 1)}${text(number, at, y + 3)}${below && text(below, at - 5, y - 12)}`;
}
const upright = (number, x, y, long) => `q 0 1 -1 0 ${x} ${y} cm\n${level(number, 0, 0, long)}Q\n`;
function round(x, y, r) {
  const k = 0.5523 * r;
  return `${x + r} ${y} m ${x + r} ${y + k} ${x + k} ${y + r} ${x} ${y + r} c ${x - k} ${y + r} ${x - r} ${y + k} ${x - r} ${y} c ${x - r} ${y - k} ${x - k} ${y - r} ${x} ${y - r} c ${x + k} ${y - r} ${x + r} ${y - k} ${x + r} ${y} c S\n`;
}

// A plate of 120 x 80 mm, two points for a mm. Its holes have their places and sizes only in the table.
const HOLES = [["H1", -25, 25, 10], ["H2", 60, 25, 10], ["H3", 60, -25, 8], ["H4", -25, -25, 8]];
const SYMBOL = `0.5 w ${round(480, 350, 3)}${round(480, 350, 6)}492 347 m 507 344 l 507 356 l 492 353 l h S\n`;
function plate({ without = "", symbol = "" } = {}) {
  const drawn = HOLES.filter(([name]) => name !== without).map(([, x, y, d]) => round(200 + 2 * x, 160 + 2 * y, d)).join("");
  const table = [["NO", "X", "Y", "\\330"], ...HOLES.map(([n, x, y, d]) => [n, x, y, `\\330${d}`])];
  const cells = table.flatMap((row, i) => row.map((t, k) => text(t, [420, 455, 490, 530][k], 280 - 16 * i))).join("");
  const axes = "0.5 w [12 3 3 3] 0 d 112 160 m 368 160 l S 200 72 m 200 248 l S [] 0 d\n";
  const sizes = level("120", 120, 300, 240) + level("40", 120, 274, 80) + upright("80", 60, 80, 160) + upright("40", 88, 80, 80);
  return `1.6 w 120 80 240 160 re S\n1.2 w ${drawn}${axes}${sizes}${text("ALL DIMENSIONS IN MM", 400, 60)}1.2 w ${round(200, 160, 2)}0.5 w ${text("REF \\(0,0\\)", 206, 163)}${cells}${symbol}`;
}

// The work as the page has it for this sheet, with a thickness that the person has typed.
async function work(content) {
  const font = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>";
  const result = await read(pages(1, Buffer.from(`10 10 m 200 10 l S\n${content}`, "latin1"), { resources: "/Font << /F1 4 0 R >>", more: [font] }));
  assert.equal(result.state, "read");
  const own = newWork({ sha256: "0".repeat(64), kind: "pdf", pages: 1 }, 1, { width: 600, height: 400, unit: "pt" });
  app.work = own;
  propose(own, result);
  own.dimensions.push({ id: "d900", kind: "length", about: null, name: "thickness", text: "5", words: null, belongs_to: null, value: 5, unit: own.drawing.unit, tolerance: null, count: 1, points: [], view: null, read_by: { who: "person", name: null }, confidence: null, doubtful: false, other_readings: [], corrected_from: null, confirmed: true });
  assert.deepEqual(problems(own, schemas), []);
  return { result, own };
}
const topics = ({ drawing }) => (drawing.assumed ?? []).map(({ about }) => about);
const parameters = (file) => JSON.parse(file.slice(file.indexOf('"text_params":') + 14).match(/^\[.*?\}\]/s)[0]);
const MARK = "?? check this: ";

// The symbol, and the mark of the origin.
{
  const { own, result } = await work(plate({ symbol: SYMBOL }));
  assert.equal(result.projection, "third");
  assert.deepEqual(topics(own), ["projection", "origin"]);
  const can = await rules("look", { file: own });
  assert.equal(can.state, "can", JSON.stringify(can));
  assert.equal(can.measures, "120 x 80 x 5 mm");
  for (const words of ["If the symbol is wrong, the part is mirrored", 'The small circle at "REF (0,0)" is no hole']) assert.ok(can.assumed.some((t) => t.includes(words)), `${words}: ${JSON.stringify(can.assumed)}`);
  const all = parameters(await rules("save", { file: own }));
  assert.deepEqual(all.map(({ name }) => name), ["drawing_unit", "drawing_projection", "table_origin"]);
  for (const { name, comment } of all.slice(1)) assert.ok(comment.startsWith(MARK), `${name}: ${comment}`);
  assert.match(all[1].comment, /the part is mirrored/);
  // The person has said it: nothing is assumed about it any more.
  chosen(own, "projection");
  assert.deepEqual(topics(own), ["origin"]);
  chosen(own, "origin");
  assert.ok(!("assumed" in own.drawing));
}

// A hole that the table has and the view does not show: no part, from the page and from the file, and the row is named.
{
  const { own } = await work(plate({ without: "H3" }));
  const row = own.dimensions.findIndex((d) => d.words === "H3: X 60, Y -25, Ø8");
  assert.ok(row >= 0, JSON.stringify(own.dimensions.map((d) => d.words)));
  const cannot = await rules("look", { file: own });
  assert.deepEqual([cannot.state, cannot.rule, cannot.about, cannot.sizes], ["cannot", "a row of the table of holes that fits no circle", "H3: X 60, Y -25, Ø8", [row]]);
  const file = structuredClone(own);
  assert.equal((await rules("answer", file)).state, "open", "nobody has looked at it");
  for (const d of file.dimensions) d.confirmed = true;
  assert.equal((await rules("answer", file)).state, "cannot");
  // Who takes the row out gets the part, and the design names the row.
  own.dimensions.splice(row, 1);
  assert.equal((await rules("look", { file: own })).state, "can");
  const its = parameters(await rules("save", { file: own })).find(({ name }) => name === "table_of_holes");
  assert.ok(its?.comment.startsWith(MARK) && its.comment.includes("H3: X 60, Y -25, Ø8"), its?.comment);
}

// Each size in both units: which one was taken, and how far they are apart.
{
  const { own, result } = await work(level('.39"', 60, 340, 144, "10 mm") + level('3.00"', 60, 250, 216, "76.20 mm"));
  assert.deepEqual([own.drawing.unit, own.drawing.unit_from, topics(own)], ["inch", "drawing", ["unit"]]);
  const { text: said, check } = why(own.drawing, result);
  assert.equal(said, 'From the drawing. It gives sizes in both units, up to 0.094 mm apart (.39" and 10 mm), and inches were taken. Please check.');
  assert.equal(check, true);
  assert.ok(result.lost.some((t) => t.startsWith("Assumed: The sheet gives sizes in both units, up to 0.094 mm apart")), "also beside the button of the part");
  const unit = async () => parameters(await rules("save", { file: own }))[0].comment;
  assert.match(await unit(), /^\?\? check this: The sheet gives sizes in both units, up to 0\.094 mm apart/);
  own.drawing.unit_from = "person";
  chosen(own, "unit");
  assert.match(await unit(), /^A person chose this unit\./);
}
console.log("What was assumed about the whole sheet: ok, on the page, in the file and in the design.");
