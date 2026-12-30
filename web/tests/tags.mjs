// The tags on the drawing (#31): the value as it stands there, a sign only where the page is not sure, and never over
// a number of the drawing. On all drawings of tests/drawings, as large as on a phone and on a desktop.
// Usage: node web/tests/tags.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { app, from, mayConfirm, newWork, propose } from "./sheet.mjs";
import { oldReader, pageReader } from "./pdf.mjs";

const [{ drawMarks, numbers, picture }, { apply, circle, distance, viewMatrix }, { doubt, partners }, { showShort }, { gripsOf }] = [await from("paint.js"), await from("geometry.js"), await from("judge.js"), await from("values.js"), await from("grips.js")];

const [readOld, readPdf] = [await oldReader(process.argv[2]), await pageReader(process.argv[2])];
const folder = new URL("../../tests/drawings/", import.meta.url);
async function open(name) {
  const bytes = await readFile(new URL(name, folder));
  const { found: { texts }, width, height } = await readOld(bytes);
  const result = await readPdf(bytes);
  const work = newWork({ sha256: "0".repeat(64), kind: "pdf", pages: 1 }, 1, { width, height, unit: "pt" });
  propose(work, result);
  app.work = work;
  return { work, texts, reading: app.reading };
}

// Draws the marks as the page does and writes down what is written and how many lines are dashed.
function draw({ work, reading }, [w, h], more = 1, chosen = null, gripped = false) {
  const written = [];
  const lines = []; // [from, to]
  let [dashed, last] = [0, null];
  const own = { moveTo: (...p) => { last = p; }, lineTo: (...p) => { lines.push([last, p]); last = p; }, measureText: (t) => ({ width: t.length * 9 }), fillText: (t) => written.push(t), setLineDash: (d) => { dashed += d.length > 0; } };
  const c = new Proxy(own, { get: (o, k) => o[k] ?? (() => {}), set: () => true });
  const { page, turn } = work.drawing;
  const lies = Math.abs(turn) % 180 === 90;
  const zoom = Math.min(w / (lies ? page.height : page.width), h / (lies ? page.width : page.height)) * 0.96 * more;
  const m = viewMatrix(turn, zoom, [page.width / 2, page.height / 2], [w / 2, h / 2]);
  const { others, joined = [] } = reading.result;
  const d = gripped && work.dimensions.find((o) => o.id === chosen);
  const boxes = [...others.map((o) => o.box), ...joined];
  const grips = d ? gripsOf(m, d.points, d.kind, [w, h], numbers(m, reading.places, boxes)) : [];
  const labels = drawMarks(c, m, work, { chosen, grips, room: [w, h], places: reading.places, avoid: [...others.map((o) => o.box), ...joined], reading });
  return { grips, labels, written, dashed, lines, m };
}

// The box of the letters of a text on the screen; without a pixel at each side.
function letters({ at: [x, y], along: [u, v], width, height }, m) {
  const p = [[0, 0], [width, 0], [width, 0.7 * height], [0, 0.7 * height]].map(([a, b]) => apply(m, [x + a * u + b * v, y + a * v - b * u]));
  const [xs, ys] = [p.map((q) => q[0]), p.map((q) => q[1])];
  return [Math.min(...xs) + 1, Math.min(...ys) + 1, Math.max(...xs) - 1, Math.max(...ys) - 1];
}

const PHONE = [364, 386];
const DESK = [830, 760];
const SIGN = / [?!≠]$/;
let failed = 0;
async function check(name, body) {
  try {
    await body();
  } catch (e) {
    failed += 1;
    console.error(`${name}: ${e.message.split("\n").slice(0, 14).join("\n   ")}`);
  }
}

const names = (await readdir(folder)).filter((n) => n.endsWith(".pdf")).sort();
const drawings = new Map();
for (const name of names) drawings.set(name.slice(0, 2), { name, ...(await open(name)) });

await check("the value as on the drawing, a sign only at a doubt", () => {
  const { written, dashed } = draw(drawings.get("01"), DESK);
  assert.deepEqual([...written].sort(), ["100", "130", "15", "4x Ø9", "50", "80", "Ø32 ?"].sort());
  assert.equal(dashed, 1, "only the line of the doubt is dashed");
});

await check("short, and with the signs of the drawing", () => {
  const short = (kind, text, value, more = {}) => showShort({ kind, text, value, count: 1, unit: kind === "angle" ? "degree" : "mm", ...more });
  assert.equal(short("length", "120 mm", 120), "120");
  assert.equal(short("length", "12,5", 12.5), "12,5");
  assert.equal(short("length", "3 7/16", 3.4375, { unit: "inch" }), "3 7/16");
  assert.equal(short("diameter", "9", 9, { count: 4 }), "4x Ø9");
  assert.equal(short("radius", "R8", 8), "R8");
  assert.equal(short("angle", "45", 45), "45°");
  assert.equal(short("angle", "45° 30'", 45.5), "45° 30'");
  assert.equal(short("length", null, null), "no value");
  assert.equal(short("note", "ALL HOLES DRILLED THROUGH", null), "ALL HOLES DRILLED...");
});

await check("a sign at each doubt and at nothing else", () => {
  for (const { name, work, reading } of drawings.values()) {
    const { written, labels } = draw({ work, reading }, DESK, 1);
    const unsure = work.dimensions.filter((d) => labels.has(d.id) && doubt(d, work.drawing, reading)).length;
    assert.equal(written.filter((t) => SIGN.test(t)).length, unsure, `${name}: ${written.join(", ")}`);
  }
});

await check("no tag over a number of the drawing", () => {
  for (const drawing of drawings.values()) {
    for (const [view, size, more] of [["phone", PHONE, 1], ["phone, nearer", PHONE, 2.5], ["desktop", DESK, 1], ["desktop, nearer", DESK, 2.5]]) {
      for (const chosen of [null, ...drawing.work.dimensions.map((d) => d.id)]) {
        const { labels, m } = draw(drawing, size, more, chosen);
        for (const t of drawing.texts.filter(({ text }) => text.trim())) {
          const [x0, y0, x1, y1] = letters(t, m);
          if (x1 < 0 || y1 < 0 || x0 > size[0] || y0 > size[1]) continue;
          for (const [id, { x, y, w, h }] of labels) {
            assert.ok(x + w / 2 <= x0 || x - w / 2 >= x1 || y + h / 2 <= y0 || y - h / 2 >= y1, `${drawing.name}, ${view}: the tag of ${id} covers "${t.text}"`);
          }
        }
      }
    }
  }
});

await check("on a phone each doubt has its tag, and so has nearly each size", () => {
  for (const { name, work, reading } of drawings.values()) {
    const { labels } = draw({ work, reading }, PHONE);
    for (const d of work.dimensions) if (doubt(d, work.drawing, reading)) assert.ok(labels.has(d.id), `${name}: ${d.text} has no tag`);
    assert.ok(labels.size >= 0.9 * work.dimensions.length, `${name}: ${labels.size} of ${work.dimensions.length}`);
  }
});

await check("the chosen one has its tag, also when all its words have no room", () => {
  for (const { name, work, reading } of drawings.values()) {
    for (const d of work.dimensions) assert.ok(draw({ work, reading }, PHONE, 1, d.id).labels.has(d.id), `${name}: ${d.text}`);
  }
});

// A small hole is what the person has to see: neither its own tag nor a grip lies on it (#58).
await check("the tag of a chosen hole lies on no hole of it and on no grip", () => {
  let seen = 0;
  for (const { name, work, reading } of drawings.values()) {
    for (const [size, more] of [[PHONE, 1], [PHONE, 2.5], [DESK, 1]]) {
      for (const d of work.dimensions.filter((o) => o.kind === "diameter" && o.points.length)) {
        for (const gripped of [false, true]) {
          const { labels, grips, m } = draw({ work, reading }, size, more, d.id, gripped);
          const { centre, radius } = circle(...d.points.map((q) => apply(m, q)));
          if (centre[0] < 0 || centre[1] < 0 || centre[0] > size[0] || centre[1] > size[1] || radius > 60) continue;
          const { x, y, w, h } = labels.get(d.id);
          const away = ([a, b]) => Math.hypot(Math.max(0, Math.abs(a - x) - w / 2), Math.max(0, Math.abs(b - y) - h / 2));
          const where = `${name}: ${d.text}, ${size}, ${more}`;
          for (const hole of [centre, ...partners(d, reading).map((q) => apply(m, q))]) assert.ok(away(hole) > radius, `${where}: its tag lies on a hole`);
          for (const { grip } of grips) {
            assert.ok(away(grip) > 11, `${where}: its tag lies on a grip`);
            assert.ok(Math.abs(distance(grip, centre) - radius) > 14, `${where}: a grip lies on the line of the hole`);
            const own = reading.places.get(d.id).map((q) => apply(m, q));
            const [xs, ys] = [own.map((q) => q[0]), own.map((q) => q[1])];
            assert.ok(grip[0] < Math.min(...xs) - 10 || grip[0] > Math.max(...xs) + 10 || grip[1] < Math.min(...ys) - 10 || grip[1] > Math.max(...ys) + 10, `${where}: a grip lies on its number`);
          }
          seen += 1;
        }
      }
    }
  }
  assert.ok(seen > 60, `${seen}`);
});

await check("a count shows as many holes as it says", () => {
  let seen = 0;
  for (const { name, work, reading } of drawings.values()) {
    for (const d of work.dimensions.filter((o) => o.kind === "diameter" && o.count > 1)) {
      assert.equal(partners(d, reading).length, d.count - 1, `${name}: ${d.text}`);
      // Once the mark is at another circle, the page does not know which others belong to it.
      assert.deepEqual(partners({ ...d, points: d.points.map(([x, y]) => [x + 5, y]) }, reading), []);
      seen += 1;
    }
  }
  assert.ok(seen >= 8, `${seen}`);
});

await check("what is not sure is said at one place", () => {
  const { work, reading } = drawings.get("01");
  const { drawing, dimensions } = work;
  const good = dimensions.find((d) => d.text === "130");
  const sign = (change, r = reading) => doubt({ ...good, ...change }, drawing, r)?.sign ?? null;
  assert.equal(sign({}), null, "read, joined and fits: not confirmed yet is no doubt");
  assert.equal(sign({ confirmed: true }), null);
  assert.equal(sign({ confidence: 0.5 }), "?", "hard to read");
  assert.equal(sign({ doubtful: true }), "?");
  assert.equal(sign({ other_readings: ["180"] }), "?", "two readings");
  assert.equal(sign({ value: 150, text: "150" }), "≠", "does not fit");
  assert.equal(sign({ value: null, text: null }), "!", "no value");
  assert.equal(sign({ points: [] }), "!", "not joined");
  assert.equal(sign({ name: "H7" }), "?", "a word that can change it");
  assert.equal(sign({ words: "H7" }), "?", "the same in the field for the words beside it");
  assert.equal(sign({ words: "THRU" }), null, "a word that changes nothing");
  // Marked by hand on another drawing (other-drawing.js), and also when that work is opened again.
  const byHand = { read_by: { who: "person", name: null }, confidence: null };
  assert.equal(sign(byHand), "?", "nobody has confirmed it here");
  assert.equal(sign(byHand, null), "?");
  assert.equal(sign({ ...byHand, confirmed: true }), null);
  assert.equal(sign({}, null), "?", "not read on this drawing");
  assert.equal(sign({ confirmed: true, value: 150, text: "150" }), "≠", "a confirmed one that does not fit");
  // One press takes no size that has a sign.
  for (const { work: w, reading: r } of drawings.values()) {
    app.reading = r;
    for (const d of w.dimensions) assert.equal(mayConfirm(d, w.drawing), d.kind !== "note" && !doubt(d, w.drawing, r), `${d.text}`);
  }
});

// The thin line from a tag leads to its own mark, and not to a dimension beside it.
await check("the line of a tag starts at its mark", () => {
  let seen = 0;
  for (const { name, work, reading } of drawings.values()) {
    for (const quarter of [0, 90]) {
      const turned = { ...work, drawing: { ...work.drawing, turn: work.drawing.turn + quarter } };
      const { labels, lines, m } = draw({ work: turned, reading }, PHONE);
      for (const [id, { x, y }] of labels) {
        const line = lines.find(([, to]) => to[0] === x && to[1] === y);
        if (!line) continue;
        seen += 1;
        const d = work.dimensions.find((o) => o.id === id);
        const p = d.points.map((q) => apply(m, q));
        const where = `${name}, turned by ${quarter}: ${d.kind} ${d.text}`;
        const [from] = line;
        if (d.kind === "length") assert.ok(distance(from, [(p[0][0] + p[1][0]) / 2, (p[0][1] + p[1][1]) / 2]) < 1, where);
        else if (d.kind === "diameter" && p.length) {
          const { centre, radius } = circle(...p);
          const off = distance(from, centre) - radius; // the ring stands around a small circle (#58)
          assert.ok(off > -1 && off < 6, where);
        } else if (p.length) assert.ok(p.some((q) => distance(from, q) < 1), where);
      }
    }
  }
  assert.ok(seen > 10, `${seen} lines`);
});

// All that is written in the saved picture, without a browser: the canvas that becomes the file.
async function written(work, reading) {
  let words = "";
  globalThis.document = { createElement: () => {
    const own = [];
    const c = new Proxy({ measureText: (t) => ({ width: t.length * 9 }), fillText: (t) => own.push(t) }, { get: (o, k) => o[k] ?? (() => {}), set: () => true });
    return { getContext: () => c, toBlob: (done) => { words = own.join(" "); done({}); } };
  } };
  const { others, joined = [] } = reading.result;
  await picture({ width: 1684, height: 1190 }, work, reading.places, [...others.map((o) => o.box), ...joined], reading);
  delete globalThis.document;
  return words;
}

await check("the saved picture leaves no size and no tolerance out", async () => {
  const { work, reading } = drawings.get("01");
  const more = Array.from({ length: 80 }, (_, i) => {
    const [x, y] = [100 + 22 * (i % 10), 100 + 9 * Math.floor(i / 10)];
    return { id: `x${i}`, kind: "length", name: null, text: `${200 + i}`, value: 200 + i, unit: "mm", tolerance: { upper: 0.1, lower: -0.1 }, count: 1, points: [[x, y], [x + 20, y]], read_by: { who: "person", name: null }, other_readings: [], confirmed: true, doubtful: false };
  });
  const loose = { ...more[0], id: "loose", name: "thickness", text: "12", value: 12, count: 2, points: [] };
  const full = { ...work, dimensions: [...work.dimensions, ...more, loose] };
  // What stands beside a number is in the picture too: at a size with a place, at one without, and when it is long.
  const [long, thru] = [work.dimensions.find((d) => d.text === "130"), work.dimensions.find((d) => d.text === "80")];
  const besides = { ...work, dimensions: [...work.dimensions.map((d) => (d === long ? { ...d, words: `${"AS CAST ".repeat(10)}END` } : d === thru ? { ...d, words: "H7" } : d)), { ...loose, words: "TYP" }] };
  const told = await written(besides, reading);
  assert.match(told, /80 mm \(H7\) \?/);
  assert.match(told, /130 mm \((AS CAST ){10}END\) \?/);
  assert.match(told, /thickness, 2 x 12 mm ±0\.1 \(TYP\)/);
  const words = await written(full, reading);
  const lost = more.filter((d) => !words.includes(`${d.text} mm ±0.1`));
  assert.deepEqual(lost.map((d) => d.text), [], "these are not written in full");
  assert.match(words, /No room on the drawing for all of:/);
  assert.match(words, /Not marked on the drawing: 88: thickness, 2 x 12 mm ±0\.1/);
  // Where all have room there is no such line.
  assert.doesNotMatch(await written(work, reading), /No room/);
});

if (failed) process.exit(1);
console.log("the tags on the drawing: ok");
