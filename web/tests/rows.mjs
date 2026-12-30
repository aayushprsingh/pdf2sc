// What the round trip (#8) found that the reader took wrongly: a line that goes over its arrow to the number, numbers
// in rows close together, the number of the sheet as a scale, and a result that changed with the order in the file.
// The small pages are made here, in points, y down; no PDF is needed for them. Original code.
// Usage: node web/tests/rows.mjs <built page>

import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { oldReader } from "./pdf.mjs";

const dir = process.argv[2];
const load = (name) => import(pathToFileURL(resolve(dir, name)).href);
const { readPage } = await load("read.js");
const PAGE = { width: 600, height: 400 };
const EM = 14;

const text = (t, x, y, height = EM) => ({ text: t, at: [x, y], along: [1, 0], width: 0.52 * height * t.length, height });
const circle = (x, y, radius) => ({ centre: [x, y], radius, from: 0, sweep: 2 * Math.PI, ends: [[x + radius, y], [x + radius, y]], dash: false });
// A quarter of a round, from the right side to the lower one.
const quarter = (x, y, radius) => ({ centre: [x, y], radius, from: 0, sweep: Math.PI / 2, ends: [[x + radius, y], [x, y + radius]], dash: false });
// A filled arrow with its tip at p, that points along the unit way w.
const arrow = ([x, y], [u, v]) => [[x, y], [x - 8 * u - 1.4 * v, y - 8 * v + 1.4 * u], [x - 8 * u + 1.4 * v, y - 8 * v - 1.4 * u]];
const page = (parts) => readPage({ lines: [], arcs: [], fills: [], texts: [], pictures: 0, unseen: 0, comments: [], ...parts }, PAGE);
const said = (got) => got.sizes.map((s) => [s.kind, s.value, s.points.length]).sort((a, b) => a[1] - b[1]);

// A level dimension from x0 to x1 at y, between two upright lines; its number stands above it, at x.
const level = (t, x0, x1, y, x, top = 20) => ({
  lines: [[[x0, top], [x0, y + 5]], [[x1, top], [x1, y + 5]], [[x0 + 8, y], [x1 - 8, y]]],
  fills: [arrow([x0, y], [-1, 0]), arrow([x1, y], [1, 0])],
  texts: [text(t, x, y - 3)],
});
const both = (...parts) => Object.fromEntries(["lines", "arcs", "fills", "texts"].map((k) => [k, parts.flatMap((p) => p[k] ?? [])]));

let count = 0;
function check(name, body) {
  count += 1;
  try {
    body();
  } catch (e) {
    e.message = `${name}: ${e.message}`;
    throw e;
  }
}

check("a radius whose line runs from the middle over the arrow to the number", () => {
  const [u, v] = [Math.cos(0.6), Math.sin(0.6)];
  const got = page({ arcs: [quarter(100, 100, 40)], lines: [[[100, 100], [100 + 90 * u, 100 + 90 * v]]], fills: [arrow([100 + 40 * u, 100 + 40 * v], [u, v])], texts: [text("R20", 178, 156)] });
  assert.deepEqual(said(got), [["radius", 20, 3]]);
});

check("a radius whose line ends at its arrow, as before", () => {
  const [u, v] = [Math.cos(0.6), Math.sin(0.6)];
  const got = page({ arcs: [quarter(100, 100, 40)], lines: [[[100 + 40 * u, 100 + 40 * v], [100 + 90 * u, 100 + 90 * v]]], fills: [arrow([100 + 40 * u, 100 + 40 * v], [-u, -v])], texts: [text("R20", 178, 156)] });
  assert.deepEqual(said(got), [["radius", 20, 3]]);
});

check("a diameter whose slanted line ends under the middle of its text", () => {
  const [u, v] = [Math.cos(0.6), -Math.sin(0.6)];
  const [a, b] = [[100 - 40 * u, 200 - 40 * v], [100 + 40 * u, 200 + 40 * v]];
  const end = [100 + 130 * u, 200 + 130 * v];
  const got = page({ arcs: [circle(100, 200, 40)], lines: [[a, end]], fills: [arrow(a, [-u, -v]), arrow(b, [u, v])], texts: [text("4× Ø40 THRU", end[0] - 40, end[1] - 1.5)] });
  assert.deepEqual(said(got), [["diameter", 40, 3]]);
  assert.equal(got.sizes[0].count, 4);
});

check("two sizes in rows close together are two sizes, not two limits", () => {
  const got = page(both(level("83.75", 50, 217, 100, 120), level("76.25", 60, 212, 122.7, 122)));
  assert.deepEqual(said(got), [["length", 76.25, 2], ["length", 83.75, 2]]);
  assert.ok(got.sizes.every((s) => !s.tolerance && !s.words));
});

// A short dimension with its number beside it: the arrows point inwards, and the piece of line under the number is drawn
// for itself, as in the PDFs of SolidCraft.
const beside = (t, x0, x1, y) => ({
  lines: [[[x0, 20], [x0, y + 5]], [[x1, 20], [x1, y + 5]], [[x0 - 16, y], [x1 + 10, y]], [[x1 + 10, y], [x1 + 50, y]]],
  fills: [arrow([x0, y], [1, 0]), arrow([x1, y], [-1, 0])],
  texts: [text(t, x1 + 12, y - 4)],
});
check("two short sizes in rows with their numbers beside them are two sizes", () => {
  const got = page(both(beside("1.635", 100, 104.6, 122), beside("1.768", 98, 103, 100)));
  assert.deepEqual(got.sizes.map((s) => [s.text, s.points.length, s.tolerance ?? null]).sort(), [["1.635", 2, null], ["1.768", 2, null]]);
});

// A place that is shorter than its arrows, as a small hole: their backs stick out on both sides.
check("a place shorter than its arrows", () => {
  const got = page({
    lines: [[[100, 20], [100, 105]], [[105, 20], [105, 105]], [[88, 100], [117, 100]], [[117, 100], [150, 100]]],
    fills: [arrow([100, 100], [1, 0]), arrow([105, 100], [-1, 0])], texts: [text("2.5", 120, 96)],
  });
  assert.deepEqual(said(got), [["length", 2.5, 2]]);
});

// Upright lines at these places, and one line through all of them with arrows [place, way], in pieces.
const row = (xs, arrows, pieces, texts, y = 100) => ({
  lines: [...xs.map((x) => [[x, 20], [x, y + 5]]), ...pieces.map(([a, b]) => [[a, y], [b, y]])],
  fills: arrows.map(([x, way]) => arrow([x, y], [way, 0])), texts: texts.map(([t, x, up = 4]) => text(t, x, y - up)),
});
const scaled = both(level("100", 50, 250, 300, 130, 280), level("60", 300, 420, 300, 350, 280)); // 0.5 for a point
const at = (got) => Object.fromEntries(got.sizes.map((s) => [s.text, s.points.map(([x]) => Math.round(x)).sort((a, b) => a - b)]));
check("the number between two narrow places belongs to the one that it fits", () => {
  const got = page(both(scaled, row([100, 120, 200, 224], [[100, 1], [120, -1], [200, 1], [224, -1]], [[85, 92], [128, 163], [185, 192], [232, 270]], [["10", 146], ["12", 250]])));
  assert.deepEqual(at(got), { 60: [300, 420], 100: [50, 250], 10: [100, 120], 12: [200, 224] });
});
check("and to the wide one when it fits that", () => {
  const got = page(both(scaled, row([100, 120, 200, 224], [[100, 1], [120, -1], [200, 1], [224, -1]], [[62, 92], [128, 163], [185, 192], [232, 270]], [["40", 167, -5]])));
  assert.deepEqual(at(got)[40], [120, 200]);
});
check("two sizes side by side can share an arrow", () => {
  const got = page(both(scaled, row([100, 120, 200], [[100, 1], [120, -1], [200, 1]], [[62, 92], [92, 192]], [["10", 66], ["40", 153]])));
  assert.deepEqual(at(got), { 60: [300, 420], 100: [50, 250], 10: [100, 120], 40: [120, 200] });
});
check("a line between two sizes takes no number from the edge of the sheet", () => {
  const chain = row([100, 120, 200, 224], [[100, 1], [120, -1], [200, 1], [224, -1]], [[12, 92], [92, 232], [232, 270]], [["10", 40], ["12", 240]], 200);
  const frame = { lines: [[[8, 8], [592, 8]], [[592, 8], [592, 392]], [[8, 392], [592, 392]], [[8, 8], [8, 392]]], texts: [text("4", 0, 203, 7)] };
  const got = page(both(scaled, chain, frame));
  assert.deepEqual(at(got), { 60: [300, 420], 100: [50, 250], 10: [100, 120], 12: [200, 224] });
});

// What stands at the left end of a chain belongs to the place at the left, whatever the number says. The hints that the
// page shows with it are UNFIT and "Another dimension line is as near".
const four = [[100, 1], [120, -1], [200, 1], [224, -1]];
const places = (got) => got.sizes.map((s) => [s.text, s.tolerance?.upper ?? 0, ...s.points.map(([x]) => x).sort((a, b) => a - b), s.fits, s.look]).filter(([t]) => !["100", "60"].includes(t)).sort((a, b) => a[2] - b[2]);
const small = (part) => ({ ...part, texts: part.texts.map((t) => text(t.text, ...t.at, 10)) });
check("a line through a whole chain gives each narrow place its own number, with its tolerance", () => {
  const got = page(both(scaled, small(row([200, 218, 298, 316], [[200, 1], [218, -1], [298, 1], [316, -1]], [[160, 335.2]], [["9±0.1", 161, 3], ["40", 253, 3], ["9", 329, 3]]))));
  assert.deepEqual(places(got), [["9", 0.1, 200, 218, true, false], ["40", 0, 218, 298, true, false], ["9", 0, 298, 316, true, false]]);
});
check("and two places of nearly the same length do not change sides", () => {
  const got = page(both(scaled, small(row([200, 220, 300, 320.4], [[200, 1], [220, -1], [300, 1], [320.4, -1]], [[160, 345]], [["10", 165, 3], ["40", 255, 3], ["10.2", 333, 3]]))));
  assert.deepEqual(places(got), [["10", 0, 200, 220, true, false], ["40", 0, 220, 300, true, false], ["10.2", 0, 300, 320.4, true, false]]);
});
check("a number that does not fit its own narrow place is not hidden at the other one", () => {
  const got = page(both(scaled, row([100, 120, 200, 224], four, [[62, 92], [92, 232], [232, 270]], [["12", 66], ["10", 240]])));
  assert.deepEqual(places(got), [["12", 0, 100, 120, false, true], ["10", 0, 200, 224, false, true]]);
});
check("a number whose nearest place went to another number asks for a look", () => {
  const got = page(both(row([100, 120, 200], four.slice(0, 3), [[62, 192]], [["30", 124], ["12", 170]])));
  assert.deepEqual(got.sizes.map((s) => [s.text, s.points.length, s.look, s.hints.some((h) => h.startsWith("Another dimension line"))]).sort(), [["12", 2, true, true], ["30", 2, true, true]]);
});
for (const [name, more] of [["missing", []], ["not readable", [["?#", 153]]]]) check(`the line of a chain whose number is ${name} is told`, () => {
  const got = page(both(scaled, row([100, 120, 200], four.slice(0, 3), [[62, 92], [92, 192]], [["10", 66], ...more])));
  assert.deepEqual(got.others.filter((o) => o.why === "line").map((o) => o.text), ["a line of 80 points"]);
  assert.ok(got.tell.some((t) => t.startsWith("1 line with two arrows has no number")), got.tell.join());
});

// A line with a gap for the number of the wide place. What stands in the gap is the number of that line.
const lined = (got) => got.others.filter((o) => o.why === "line").map((o) => o.text);
const gapped = [[62, 92], [128, 131], [189, 192], [232, 270]];
check("a number in a gap that does not fit its line is not offered at the narrow place beside it", () => {
  const got = page(both(scaled, row([100, 120, 200, 224], four, gapped, [["10", 66], ["10±0.1", 138, -5], ["12", 240]])));
  const [wide, narrow] = [got.sizes.find((s) => s.tolerance), got.sizes.find((s) => s.text === "10" && !s.tolerance)];
  assert.ok(wide.look && narrow.look, "both ask for a look");
  assert.ok(wide.points[0]?.[0] === 120 || lined(got).includes("a line of 80 points"), "the wide line is told");
  assert.deepEqual(places(got).at(-1), ["12", 0, 200, 224, true, false]);
});
check("and with the right number each place of that chain has its own", () => {
  const got = page(both(scaled, row([100, 120, 200, 224], four, [[62, 92], [128, 145], [175, 192], [232, 270]], [["10", 66], ["40", 153, -5], ["12", 240]])));
  assert.deepEqual(places(got), [["10", 0, 100, 120, true, false], ["40", 0, 120, 200, true, false], ["12", 0, 200, 224, true, false]]);
  assert.deepEqual(lined(got), []);
});
for (const [name, chain, narrow] of [
  ["left", row([100, 120, 200], four.slice(0, 3), [[62, 92], [128, 145], [175, 192]], [["10", 66], ["40", 153, -5]]), [100, 120]],
  ["right", row([100, 180, 200], [[100, -1], [180, 1], [200, -1]], [[108, 125], [155, 172], [208, 238]], [["40", 133, -5], ["10", 220]]), [180, 200]],
]) check(`a narrow place at the ${name} of a wide one with a gap keeps its number`, () => {
  const got = page(both(scaled, chain));
  assert.deepEqual([at(got)[10], places(got).every(([, , , , fits, look]) => fits && !look)], [narrow, true]);
});
for (const [name, middle, y] of [["in the gap of", [[128, 145], [175, 192]], -5], ["above", [[128, 192]], 4]]) check(`two numbers that changed places ask for a look, the one ${name} the wide line too`, () => {
  const got = page(both(scaled, row([100, 120, 200], four.slice(0, 3), [[62, 92], ...middle], [["40", 66], ["10", 153, y]])));
  assert.deepEqual(got.sizes.filter((s) => ["40", "10"].includes(s.text)).map((s) => s.look), [true, true]);
  assert.ok(lined(got).length || at(got)[10][0] === 120, "the wide line is told");
});
check("a narrow place without a number is told, and one with a number between the arrows is not", () => {
  assert.deepEqual(lined(page(both(scaled, row([100, 120, 200], four.slice(0, 3), [[62, 92], [128, 145], [175, 192]], [["40", 153, -5]])))), ["a line of 20 points"]);
  assert.deepEqual(lined(page(both(scaled, row([100, 120, 200, 224], four, [[85, 92], [128, 163], [185, 192], [232, 270]], [["10", 146], ["12", 250]])))), []);
});
// A line with a gap in which the page finds no text (#23): the number is missing there, or is drawn as lines.
for (const [name, part, points] of [
  ["beside a narrow place", row([100, 120, 200], four.slice(0, 3), [[62, 92], [128, 145], [175, 192]], [["10", 66]]), 80],
  ["by itself", row([100, 200], [[100, -1], [200, 1]], [[108, 135], [165, 192]], []), 100],
  ["between two narrow places", row([100, 120, 200, 224], four, [[62, 92], [128, 145], [175, 192], [232, 270]], [["10", 66], ["12", 240]]), 80],
]) check(`a line ${name} with an empty gap is told`, () => {
  const got = page(both(scaled, part));
  assert.deepEqual(lined(got), [`a line of ${points} points`]);
  assert.ok(got.tell.some((t) => t.startsWith("1 line with two arrows has no number")), got.tell.join());
});
check("two leaders that point away from each other are no line with a gap", () => {
  const got = page(both(scaled, { lines: [[[108, 100], [150, 100]], [[250, 100], [292, 100]]], fills: [arrow([100, 100], [-1, 0]), arrow([300, 100], [1, 0])], texts: [text("GRIND", 152, 104, 10), text("PAINT", 220, 104, 10)] }));
  assert.deepEqual(lined(got), []);
});
// A narrow place between two wide ones: both of its arrows are also theirs.
const middle = (...says) => page(both(scaled, small(row([100, 180, 204, 290], [[100, -1], [180, 1], [204, -1], [290, 1]], [[108, 172], [212, 282]], says.map((t, i) => [t, [134, 186, 241][i], 3]).filter(([t]) => t)))));
check("a number over a narrow place between two wide ones is joined to it", () => {
  assert.deepEqual(places(middle("40", "12", "43")), [["40", 0, 100, 180, true, false], ["12", 0, 180, 204, true, false], ["43", 0, 204, 290, true, false]]);
  assert.deepEqual(lined(middle("40", null, "43")), [], "without a number it is no missing size");
});
check("and one that belongs to the wide place beside it asks for a look", () => {
  assert.ok(middle("40", "43", "12").sizes.filter((s) => ["43", "12"].includes(s.text)).every((s) => s.look));
});
check("sizes in a row with gaps for their numbers have no other places between them", () => {
  const cut = (t, x0, x1) => { const m = (x0 + x1) / 2; return row([x0, x1], [[x0, -1], [x1, 1]], [[x0 + 8, m - 12], [m + 12, x1 - 8]], [[t, m - 7, -5]]); };
  const got = page(both(scaled, cut("35", 60, 130), cut("40", 130, 210), cut("30", 210, 270)));
  assert.deepEqual(places(got), [["35", 0, 60, 130, true, false], ["40", 0, 130, 210, true, false], ["30", 0, 210, 270, true, false]]);
});

check("the arrows of two sizes on one height make no narrow place across a third arrow", () => {
  // 40 has its arrows inside; far to the right 10 has them outside. Nothing is measured between the two.
  const got = page(both(scaled, row([100, 180, 400, 420], [[100, -1], [180, 1], [400, 1], [420, -1]], [[108, 172], [382, 392], [428, 460]], [["40", 133], ["10", 440]])));
  assert.deepEqual(places(got), [["40", 0, 100, 180, true, false], ["10", 0, 400, 420, true, false]]);
  assert.deepEqual(lined(got), []);
});

check("a line that goes on almost straight from a narrow place still leads to its number", () => {
  const got = page(both(scaled, { ...row([100, 109], [[109, 1], [100, -1]], [], []), texts: [text("4.5", 230, 96)] }, { lines: [[[60, 100], [109, 100]], [[109, 100], [236, 100.55]]] }));
  assert.deepEqual(at(got)["4.5"], [100, 109]);
});

check("nor the parts of a fraction, when the line of one is short", () => {
  const got = page(both(level("160", 60, 124, 100, 80), level("190", 50, 126, 122.7, 78)));
  assert.deepEqual(said(got), [["length", 160, 2], ["length", 190, 2]]);
});

check("two limits above each other stay limits", () => {
  const one = page({ ...level("20.10", 50, 250, 118, 130), texts: [text("20.10", 130, 97), text("20.05", 130, 114)] });
  assert.deepEqual([one.sizes.length, one.sizes[0].value, one.sizes[0].tolerance?.lower], [1, 20.1, -0.05]);
});

check("a fraction with its bar stays a fraction", () => {
  const got = page({ ...level("3", 50, 250, 120, 146), lines: [...level("3", 50, 250, 120, 146).lines, [[145, 101], [155, 101]]], texts: [text("3", 146, 98.5), text("8", 146, 114)] });
  assert.deepEqual(got.sizes.map((s) => s.text), ["3/8"]);
});

check("a fraction whose bar a centre line crosses is one fraction, and is asked about", () => {
  const base = level("3", 50, 250, 120, 146);
  const got = page({ ...base, lines: [...base.lines, [[145, 101], [155, 101]], [[150, 60], [150, 180]]], texts: [text("3", 146, 98.5), text("8", 146, 114)] });
  assert.deepEqual(got.sizes.map((s) => [s.text, s.points.length, s.look]), [["3/8", 2, true]]);
  assert.ok(got.sizes[0].hints.some((h) => h.includes("through the bar of this fraction")));
});
check("two sizes in rows are no fraction when an upright line crosses the piece of line under a number", () => {
  const got = page(both(beside("10", 100, 104.6, 100), beside("16", 98, 103, 122), { lines: [[[128, 20], [128, 200]]] }));
  assert.deepEqual(got.sizes.map((s) => s.text).sort(), ["10", "16"]);
});
check("R1 above Ø16.5 is not the same size in inches", () => {
  const got = page({ texts: [text("4× R1", 200, 100), text("Ø16.5", 200, 125.5)], lines: [[[20, 300], [90, 300]]] });
  assert.deepEqual(got.sizes.map((s) => s.text).sort(), ["R1", "Ø16.5"]);
});

check("25.40 above 1.000 is", () => {
  const got = page({ texts: [text("25.40", 200, 100), text("1.000", 200, 118), text("DIMENSIONS IN MM", 20, 350)], lines: [[[20, 300], [90, 300]]] });
  assert.deepEqual(got.sizes.filter((s) => s.value).map((s) => s.value), [25.4]);
});

// A title block in the lower right corner, with a cell for the sheet and maybe one for the scale.
function block(cells) {
  const lines = [[[300, 320], [590, 320]], [[300, 390], [590, 390]], [[300, 320], [300, 390]], [[590, 320], [590, 390]], [[300, 355], [590, 355]], [[400, 320], [400, 390]], [[500, 320], [500, 390]]];
  const texts = [text("Title", 304, 330, 8), text("Material", 404, 330, 8), ...cells.flatMap(([head, value], i) => [text(head, 304 + 100 * i, 364, 8), text(value, 320 + 100 * i, 382, 10)])];
  return readPage({ lines, arcs: [], fills: [], texts: [...texts, text("A NOTE ON THE PAGE", 40, 60)], pictures: 0, unseen: 0, comments: [] }, PAGE).scale.said;
}
check("the number of the sheet is no scale", () => {
  assert.equal(block([["Scale", "1:2"], ["Sheet", "1/1"]])?.text, "1:2");
  assert.equal(block([["Sheet", "1/2"], ["Mass", "3 kg"]]), null);
});
check("a scale with a slash stays one below its word", () => {
  assert.deepEqual([block([["Scale", "1/2"], ["Sheet", "1/1"]])].map((s) => s && s.of / s.to), [0.5]);
});

// The cells above with their values `at` points right of the labels, two dimension lines of another scale when `dims`,
// and without the line between the first two cells when `open`.
function titled(cells, at, { dims = true, open = false } = {}) {
  const lines = [[[300, 320], [590, 320]], [[300, 390], [590, 390]], [[300, 320], [300, 390]], [[590, 320], [590, 390]], [[300, 355], [590, 355]], [[400, 320], [400, open ? 355 : 390]], [[500, 320], [500, 390]]];
  const texts = [text("Title", 304, 330, 8), text("Material", 404, 330, 8), text("DIMENSIONS IN MM", 40, 300, 10), ...cells.flatMap(([head, value], i) => [text(head, 304 + 100 * i, 364, 8), text(value, 304 + at + 100 * i, 382, 10)])];
  return page(both({ lines, texts }, ...(dims ? [level("100", 50, 250, 118, 130), level("50", 300, 400, 118, 340)] : [])));
}
for (const at of [10, 40, 50, 60, 74]) {
  check(`a scale 1/2 that stands ${at} points right in its cell is asked about when the lengths say something else`, () => {
    for (const sheet of ["1 of 1", "1/1"]) {
      const { scale } = titled([["Scale", "1/2"], ["Sheet", sheet]], at);
      assert.deepEqual([scale.state, scale.said?.text], ["differ", "1:2"], sheet);
    }
  });
  check(`and is offered without lengths, ${at} points right`, () => {
    const { scale } = titled([["Scale", "1/2"], ["Sheet", "1 of 1"]], at, { dims: false });
    assert.deepEqual([scale.state, scale.said?.text], ["words", "1:2"]);
  });
  check(`the number of the sheet is none, ${at} points right in its cell`, () => {
    assert.equal(titled([["Mass", "3 kg"], ["Sheet", "1/2"]], at).scale.said, null);
  });
}
check("a value in a cell with both words is kept", () => {
  assert.equal(titled([["Scale", "1/2"], ["Sheet", "1 of 1"]], 60, { open: true }).scale.said?.text, "1:2");
});
check("a pair with a slash outside of the cell of the sheet is not dropped in silence", () => {
  const got = titled([["Scale", "1:2"], ["Stock", "3/8"]], 40);
  assert.equal(got.scale.said, null);
  assert.ok(got.tell.some((t) => t.startsWith("The sheet names more than one scale") && t.includes("1:2") && t.includes("3:8")), got.tell.join());
});

// Two limits, their bar or a dimension line between them. `more`: other parts of the page.
const MM = { texts: [text("DIMENSIONS IN MM", 40, 380, 10)] };
const limits = (y, low, more) => page(both(MM, more, { texts: [text("20.10", 130, y), text("20.05", 130, low)] }));
const bare = (...level_) => ({ ...level(...level_), texts: [] });
const oneSize = (got) => assert.deepEqual(got.sizes.map((s) => [s.text, s.tolerance?.upper, s.tolerance?.lower, s.points.length]), [["20.10", 0, -0.05, 2]]);
check("two limits with a bar between them stay limits", () => {
  oneSize(limits(96, 114, both(bare("", 128, 168.2, 118, 0), { lines: [[[129, 99.5], [167, 99.5]]] })));
});
check("two limits with a bar, in a box", () => {
  const box = [[[126, 82], [170, 82]], [[126, 117], [170, 117]], [[126, 82], [126, 117]], [[170, 82], [170, 117]], [[126, 99.5], [170, 99.5]]];
  oneSize(limits(96, 114, both(bare("", 60, 240, 120, 0), { lines: box })));
});
check("one limit above and one below their dimension line stay limits", () => {
  oneSize(limits(115, 131, bare("", 60, 240, 118, 0)));
});
check("two sizes in rows with open arrows are two sizes", () => {
  const open = (t, x0, x1, y, x) => {
    const legs = [[x0, 1], [x1, -1]].flatMap(([tip, s]) => [[[tip, y], [tip + 8 * s, y + 1.6]], [[tip, y], [tip + 8 * s, y - 1.6]]]);
    return { lines: [[[x0, 20], [x0, y + 5]], [[x1, 20], [x1, y + 5]], [[x0, y], [x1, y]], ...legs], texts: [text(t, x, y - 3)] };
  };
  const got = page(both(open("83.75", 50, 217, 100, 120), open("76.25", 60, 212, 122.7, 122)));
  assert.deepEqual(said(got), [["length", 76.25, 2], ["length", 83.75, 2]]);
});

for (const [mm, inch] of [["0.8", "[.03]"], ["0.4", "[.02]"], ["0.3", "[.01]"], ["0.2", "[.01]"], ["4", "[.2]"], ["1.5", "[.06]"]]) check(`${mm} over ${inch} is one size in two units`, () => {
  const got = page(both(MM, bare("", 60, 240, 120, 0), { texts: [text(mm, 140, 101), text(inch, 140, 117)] }));
  assert.deepEqual(got.sizes.map((s) => [s.value, s.points.length]), [[Number(mm), 2]]);
  assert.ok(got.sizes[0].hints.some((h) => h.includes("the same size in inches")));
});
check("R0.4 over [R.02] is one radius", () => {
  assert.deepEqual(page(both(MM, { texts: [text("R0.4", 140, 101), text("[R.02]", 140, 117)], lines: [[[20, 300], [90, 300]]] })).sizes.map((s) => s.text), ["R0.4"]);
});

// The same page in another order, and with its lines drawn from the other end, is read in the same way.
const readOld = await oldReader(dir);
let seed = 8;
const chance = () => (seed = (seed * 48_271) % 2_147_483_647) / 2_147_483_647;
function mixed(list) {
  const out = [...list];
  for (let i = out.length - 1; i > 0; i -= 1) {
    const k = Math.floor(chance() * (i + 1));
    [out[i], out[k]] = [out[k], out[i]];
  }
  return out;
}
const folder = fileURLToPath(new URL("../../tests/drawings/", import.meta.url));
for (const name of (await readdir(folder)).filter((n) => n.endsWith(".pdf"))) {
  const { found, width, height } = await readOld(await readFile(join(folder, name)));
  const first = readPage(found, { width, height });
  check(`${name}, in another order`, () => {
    for (let i = 0; i < 5; i += 1) {
      const lines = mixed(found.lines).map((l) => (chance() < 0.5 ? l : Object.assign([...l], { 0: l[1], 1: l[0] })));
      assert.deepEqual(readPage({ ...found, lines, arcs: mixed(found.arcs), fills: mixed(found.fills), texts: mixed(found.texts) }, { width, height }), first);
    }
  });
}
console.log(`rows, lines over their arrow, sheet numbers and another order: ${count} checks ok`);
