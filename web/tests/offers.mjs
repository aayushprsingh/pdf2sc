// What is offered for a size that a person marks (#32), without a browser: the number of the marked line comes with
// all that stands beside it, no number of another line takes its place, and a round number is offered only when it is
// clearly the nearest. A wrong offer is worse than none. Usage: node web/tests/offers.mjs <built page>. Original code,
// no packages.

import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { pageReader } from "./pdf.mjs";

const from = (name) => import(pathToFileURL(resolve(process.argv[2], name)).href);
const { offerFor, offerWords } = await from("offer.js");
const { agrees, measure } = await from("judge.js");
const { parseValue, showTolerance } = await from("values.js");
const { Stage } = await from("stage.js");

const A4 = { unit: "mm", page: { width: 842, height: 595 }, scale: { from: [0, 0], to: [300, 0], distance: 100 } }; // 3 points are 1 mm
const read = (kind, text, value, points = [], more = {}) => ({ kind, text, value, points, at: points[0] ?? [0, 0], tolerance: null, count: 1, words: null, reference: false, hints: [], ...more });
const reading = (...sizes) => ({ sizes, others: [] });
const line = (a, b) => ({ kind: "length", points: [a, b] });
const text = (d, r = null, on = A4) => offerFor(d, on, r)?.text ?? null;
const words = (d, r = null, on = A4) => offerWords(offerFor(d, on, r), d.kind, on.unit);
const sum = (p, q) => [p[0] + q[0], p[1] + q[1]];

// 1. What stands beside the number comes with it, is named, and goes into the fields.
const PLATE = [[100, 400], [400, 400]];
const full = read("length", "100", 100, PLATE, { tolerance: { upper: 0.1, lower: -0.1 }, count: 4, words: "H7", hints: ["A fit stands beside it: H7. Its limits are not read."] });
for (const by of [[0, 0], [1, -1]]) {
  const d = line(sum(PLATE[1], by), PLATE[0]); // from its other end, too
  const got = offerFor(d, A4, reading(full));
  assert.deepEqual([got.text, got.tolerance, got.count, got.words], ["100", "±0.1", 4, "H7"]);
  const { button, note } = words(d, reading(full));
  assert.match(button, /4 x 100 mm ±0\.1 \(H7\)\?/);
  assert.match(note, /A fit stands beside it: H7/, "the doubt of the reader is told");
}
assert.equal(offerFor(line(...PLATE), A4, reading(read("length", "100", 100, PLATE, { reference: true }))).words, "for reference");
// The edge of the part instead of its dimension line: the same ends, some way beside it.
assert.equal(offerFor(line([100, 330], [400, 330]), A4, reading(full)).tolerance, "±0.1");
// Then the page says that the line stands beside the marks. Far from them the ends can be those of another feature or of
// another view: only the number is offered, with what stands beside it there.
assert.doesNotMatch(words(line(...PLATE), reading(full)).note, /beside your marks/);
assert.match(words(line([100, 330], [400, 330]), reading(full)).note, /line beside your marks, with the same ends/);
const away = offerFor(line([100, 150], [400, 150]), A4, reading(full));
assert.deepEqual([away.text, away.where, away.tolerance, away.count, away.words], ["100", "other", "", 1, null]);
assert.match(offerWords(away, "length", "mm").note, /another line.*4 x ±0\.1 \(H7\).*[Oo]nly the number/);
// Two sizes with the same ends that say different things: the page cannot know which one is meant. The same twice is one.
const again = read("length", "100", 100, [[100, 100], [400, 100]]);
for (const y of [130, 250, 370]) assert.equal(text(line([100, y], [400, y]), reading(full, again)), null, `two sizes, marked at ${y}`);
assert.equal(text(line([100, 370], [400, 370]), reading(full, read("length", null, null, again.points))), null, "one of them could not be read");
assert.equal(offerFor(line([100, 370], [400, 370]), A4, reading(full, { ...full, points: again.points })).tolerance, "±0.1");
assert.equal(offerFor(line(...PLATE), A4, reading(full, again)).tolerance, "±0.1", "at the line itself its own number counts");
// What stands beside the number of another line belongs to that line: it is told, and not taken.
const there = offerFor(line([500, 100], [500, 400]), A4, reading(full));
assert.deepEqual([there.text, there.tolerance, there.count, there.words], ["100", "", 1, null]);
assert.match(offerWords(there, "length", "mm").note, /another line.*4 x ±0\.1 \(H7\).*[Oo]nly the number/);
assert.match(words(line(...PLATE), reading({ ...full, points: [] })).note, /stands at no line/);
assert.equal(words(line(...PLATE)).button, "100 mm measured. Take it?");
assert.equal(words(line(...PLATE)).note, "");

// 2. Inches. A letter page, `of` inches of the part for one of the paper; exact marks.
const letter = (of) => ({ unit: "inch", page: { width: 792, height: 612 }, scale: { from: [0, 0], to: [720, 0], distance: 10 * of } });
const inches = (value, of) => text(line([0, 0], [(value / of) * 72, 0]), null, letter(of));
for (const [value, of, want] of [
  [15 / 16, 4, "15/16"], [5 + 15 / 16, 2, "5 15/16"], [1 + 1 / 32, 2, null], [1 + 1 / 32, 1, null], [1 + 1 / 64, 1, null], [3.4375, 1, "3 7/16"], [6, 1, "6"], [0.25, 1, "1/4"],
  [1 + 1 / 32, 0.25, "1 1/32"], [17 / 64, 0.25, "17/64"], [1, 0.25, "1"], [0.26, 0.25, null], [1, 16, null],
]) assert.equal(inches(value, of), want, `${value} inch at 1:${of}`);
assert.notEqual(inches(5 + 15 / 16, 4), "6");
// All sixty-fourths at usual scales: what is offered is the size itself, or nothing.
for (const of of [0.25, 0.5, 1, 2, 4, 8]) for (let n = 8; n <= 640; n += 1) {
  const got = inches(n / 64, of);
  if (got !== null) assert.equal(parseValue(got, "length", "inch").value, n / 64, `${n}/64 at 1:${of}: ${got}`);
}
assert.match(words(line([0, 0], [16.875, 0]), null, letter(4)).button, /^0\.94 inch measured: 15\/16 inch\?$/);

// 3. This line has a number of its own, which does not fit; another one that fits is not offered in its place.
const [mine, other] = [read("length", "200", 200, [[100, 100], [460, 100]]), read("length", "120", 120, [[100, 300], [460, 340]])];
const marked = line([101, 100], [460, 101]);
const got = offerFor(marked, A4, reading(other, mine));
assert.deepEqual([got.text, got.fits], ["200", false]);
assert.match(offerWords(got, "length", "mm").button, /^119\.\d+ mm measured, but the drawing says 200 mm here\. Take 200 mm\?$/);
assert.equal(text(line([100, 160], [460, 160]), reading(other, mine)), null, "between the same ends as 200: it may be its size");
assert.equal(text(marked, reading(other, read("length", null, null, mine.points))), null, "a number that could not be read");
assert.equal(text(marked, reading(other, mine, read("length", "210", 210, mine.points))), null, "two numbers at the line, and none fits");
const round = (r) => [[300 + r, 300], [300, 300 + r], [300 - r, 300]];
assert.equal(text({ kind: "radius", points: round(30) }, reading(read("diameter", "Ø20", 20, round(30)), read("radius", "R10", 10, [[600, 100], [630, 130], [660, 100]]))), null, "the circle has a diameter");
assert.equal(text(line([270, 300], [330, 300]), reading(read("diameter", "Ø20", 20, round(30)))), null, "a length across the circle of Ø20");
assert.equal(text({ kind: "diameter", points: round(30) }, reading(read("diameter", "Ø20", 20, round(30)), read("diameter", "Ø26", 26, round(39)))), "Ø20", "of two circles with one middle");
// The unit was changed after the page had read 200 mm.
assert.equal(text(line(...PLATE), reading({ ...full, text: "100 mm" }), { ...A4, unit: "inch" }), null);

const slope = (degrees, side = 300) => ({ kind: "angle", points: [[0, 0], [side, 0], [side * Math.cos((degrees * Math.PI) / 180), side * Math.sin((degrees * Math.PI) / 180)]] });
const long = reading(read("angle", "216°", 216, slope(144, 60).points), read("angle", "144°", 144, [[500, 500], [600, 500], [420, 558]]));
assert.deepEqual([text(slope(144), long), offerFor(slope(144), A4, long).fits], ["216°", true]);
assert.match(words(slope(144), long).button, /^144° measured, 216° the long way round\. Take 216°\?$/);

// 4. With sides of 5 points a hand is wrong by many degrees: nothing is near then.
const far = reading(read("angle", "30°", 30, [[700, 500], [760, 500], [752, 530]]), read("angle", "31°", 31));
assert.equal(text(slope(45, 5), far, letter(1)), null);
assert.equal(text(slope(45), far), "45");
assert.equal(text(slope(30, 5), reading(read("angle", "30°", 30, slope(30, 60).points))), "30°", "its own number is offered with short sides, too");

// Each size of the drawings, marked at its own place by a hand that is not exact: its own number, with all beside it.
const readPdf = await pageReader(process.argv[2]);
const folder = new URL("../../tests/drawings/", import.meta.url);
let [n, offers, beside, crowded] = [0, 0, 0, false];
for (const name of (await readdir(folder)).filter((f) => f.endsWith(".pdf"))) {
  const result = await readPdf(await readFile(new URL(name, folder)));
  const { width, height } = result;
  const perPoint = result.scale.perPoint ?? result.scale.perWords;
  if (!perPoint) continue;
  const drawing = { unit: result.unit ?? result.scale.unit ?? "mm", page: { width, height }, scale: { from: [0, 0], to: [500, 0], distance: 500 * perPoint } };
  if (name === "12-crowded.pdf") {
    // The width of the right view is 20.02 0 -0.02 at its top and 20 at its bottom.
    assert.equal(offerFor(line([1220, 330], [1333, 330]), drawing, result), null, "two sizes with the same ends");
    crowded = true;
  }
  if (name === "02-bracket.pdf") {
    const far = offerFor(line([120, 464], [165, 464]), drawing, result); // 250 points from the line of 1.250 0 -0.005
    assert.deepEqual([far.text, far.where, far.tolerance, far.there.tolerance], ["1.250", "other", "", "0 -0.005"]);
  }
  for (const s of result.sizes.filter((x) => x.kind !== "note" && x.points.length)) {
    const d = { kind: s.kind, points: s.points.map((p, i) => sum(p, [[0.6, -0.5], [-0.5, 0.6], [0.4, 0.5]][i])) };
    const g = offerFor(d, drawing, result);
    n += 1;
    if (!g) continue;
    offers += 1;
    const same = result.sizes.filter((x) => x.kind === s.kind && x.text === g.text);
    assert.ok(same.length && g.where === "own", `${name}: ${s.text} is marked, ${g.text} is offered (${g.where})`);
    if (g.text !== s.text) assert.equal(agrees({ ...d, value: parseValue(g.text, s.kind, drawing.unit).value }, drawing), true, `${name}: ${s.text} is marked, ${g.text} is offered`);
    const all = (x) => JSON.stringify([showTolerance(x.tolerance), x.count, Boolean(x.words || x.reference)]);
    assert.ok(same.some((x) => all(x) === JSON.stringify([g.tolerance, g.count, Boolean(g.words)])), `${name}: ${g.text} comes without what stands beside it`);
    if (g.tolerance || g.count > 1 || g.words) beside += 1;
    assert.ok(measure(d, drawing) > 0);
  }
}
assert.ok(crowded && n > 100 && offers > 0.9 * n && beside > 30, `${offers} offers for ${n} sizes, ${beside} with something beside`);

// 5. After the arrow keys the line goes to the mouse again as soon as the mouse moves; a browser also reports a mouse
// that has not moved, when something changes under it.
globalThis.ResizeObserver = class { observe() {} };
const canvas = { getContext: () => ({}), addEventListener() {}, getBoundingClientRect: () => ({ left: 0, top: 0 }), clientLeft: 0, clientTop: 0 };
const stage = new Stage(canvas, {});
Object.assign(stage, { page: { width: 842, height: 595 }, work: { drawing: { turn: 0 } }, w: 842, h: 595, zoom: 1, centre: [421, 297.5], tool: true, draw() {} });
const mouse = (x, y) => stage.slide({ pointerType: "mouse", pointerId: 1, clientX: x, clientY: y });
mouse(100, 100);
stage.walk([0, 0]);
mouse(100, 100);
assert.ok(stage.cursor, "the mouse lies still: the cross stays");
mouse(130, 100);
assert.equal(stage.cursor, null, "the mouse has moved: the line and the tip follow it");
assert.deepEqual(stage.pointer.map(Math.round), [130, 100]);
console.log(`offers: ok (${offers} of ${n} sizes of the drawings, ${beside} with something beside the number)`);
