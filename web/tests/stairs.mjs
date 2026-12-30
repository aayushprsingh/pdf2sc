// A round that a file writes in one path with the straight sides beside it (#89): as short strokes, as strokes with rounded places,
// as single strokes one after the other, or as a staircase from one place of a coarse grid to the next. The page finds the round and
// its sides, and joins the radius whose leader points at it. What is no round stays lines. The PDFs are made here. Original code,
// no packages.
// Usage: node web/tests/stairs.mjs <built page>

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { pdf } from "./files.mjs";
import { pageReader } from "./pdf.mjs";

const load = (name) => import(pathToFileURL(resolve(process.argv[2], name)).href);
const { circle } = await load("geometry.js");
const readPdf = await pageReader(process.argv[2]);

async function read(body) {
  const file = pdf(["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 612] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>",
    ["", Buffer.from(body, "latin1")], "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"]);
  const result = await readPdf(file);
  const all = (name) => (result.lines ?? []).flatMap((kind) => kind[name]);
  return { result, lines: all("lines").map(([x, y, u, v]) => [[x, y], [u, v]]), arcs: all("arcs").map(([x, y, radius]) => ({ centre: [x, y], radius })) };
}

// The side of a rib: a slope, a round at its top and the upright side down from it. Up is up here, as in a PDF.
const [X, Y, RAD] = [300, 300, Math.PI / 180];
const TURN = 150; // degrees where the slope meets the round, as seen from its middle
const on = (r, a) => [X + r * Math.cos(a * RAD), Y + r * Math.sin(a * RAD)];
const foot = (r) => [on(r, TURN)[0] - 80 * Math.sin(TURN * RAD), on(r, TURN)[1] + 80 * Math.cos(TURN * RAD)];
const rib = (r, n = 24) => [foot(r), ...Array.from({ length: n + 1 }, (_, i) => on(r, TURN * (1 - i / n))), [X + r, Y - 70]];
const p = ([x, y]) => `${x.toFixed(3)} ${y.toFixed(3)}`;
const path = (points) => `1 w ${p(points[0])} m ${points.slice(1).map((o) => `${p(o)} l`).join(" ")} S`;
const single = (points) => `1 w ${points.slice(1).map((o, i) => `${p(points[i])} m ${p(o)} l S`).join(" ")}`;
const onGrid = (points, grid) => points.map((o) => o.map((v) => Math.round(v / grid) * grid));
// From one place of the grid to the next, level, upright or across, along these points.
function staircase(points, grid) {
  const cells = points.map((o) => o.map((v) => Math.round(v / grid)));
  const out = [cells[0]];
  for (const [i, to] of cells.slice(1).entries()) {
    const from = cells[i];
    const n = Math.max(Math.abs(to[0] - from[0]), Math.abs(to[1] - from[1]));
    for (let k = 1; k <= n; k += 1) out.push(from.map((v, j) => Math.round(v + ((to[j] - v) * k) / n)));
  }
  return out.map((o) => o.map((v) => v * grid));
}

const tip = ([x, y], a) => `${p([x, y])} m ${p([x + 9 * Math.cos(a) - 1.5 * Math.sin(a), y + 9 * Math.sin(a) + 1.5 * Math.cos(a)])} l ${p([x + 9 * Math.cos(a) + 1.5 * Math.sin(a), y + 9 * Math.sin(a) - 1.5 * Math.cos(a)])} l h f`;
const words = (t, x, y) => `BT /F1 10 Tf ${p([x, y])} Td (${t}) Tj ET`;
// The leader of the radius points at its middle, and two dimensions say the scale 1:1.
function sheet(shape, r) {
  const a = 60;
  const [end, out] = [on(r, a), on(r + 40, a)];
  const long = [[100, 400, 60], [100, 350, 90]].map(([from, to, y]) => `${p([from, y])} m ${p([to, y])} l S ${tip([from, y], 0)} ${tip([to, y], Math.PI)} ${words(String(to - from), 190, y + 3)}`);
  return [shape, ".4 w", ...long, `${p(end)} m ${p(out)} l ${p([out[0] + 12, out[1]])} l S`, tip(end, a * RAD), words(`R${r}`, out[0] + 15, out[1] - 3.5)].join("\n");
}

const near = (a, b, by) => Math.abs(a - b) <= by;
const faults = [];
let count = 0;
const WAYS = [["one path", 0, (o) => path(o)], ["single strokes", 0, (o) => single(o)],
  ...[12, 24, 48, 90].flatMap((n) => [0.12, 0.24].map((grid) => [`${n} strokes on a grid of ${grid}`, grid, (o) => path(onGrid(o, grid)), n])),
  ["a staircase of 1/600 inch", 0.12, (o) => path(staircase(o, 0.12))], ["a staircase of 1/300 inch", 0.24, (o) => path(staircase(o, 0.24))]];
for (const [name, grid, draw, n] of WAYS) for (const r of [9, 18, 40]) for (const back of [false, true]) {
  count += 1;
  const what = `${name}, R${r}${back ? ", from the other end" : ""}`;
  const points = rib(r, n);
  const got = await read(sheet(draw(back ? points.reverse() : points), r));
  const s = got.result.sizes.find((o) => o.kind === "radius");
  const off = 0.15 + 2 * grid;
  const round = got.arcs.filter((o) => near(o.radius, r, off));
  if (round.length !== 1 || !near(round[0].centre[0], X, off) || !near(round[0].centre[1], 612 - Y, off)) faults.push(`${what}: ${JSON.stringify(got.arcs.map((o) => [o.radius, o.centre]))}`);
  // The slope and the upright side are one line each.
  for (const long of [80, 70]) if (!got.lines.some(([a, b]) => near(Math.hypot(a[0] - b[0], a[1] - b[1]), long, 2 + 6 * grid))) faults.push(`${what}: no side of ${long}`);
  if (!s || s.value !== r || s.points.length !== 3 || s.fits !== true || !near(circle(...s.points).radius, r, off)) faults.push(`${what}: ${JSON.stringify(s)}`);
}

// No round: a shape with a few corners, steps as they are on a part, a zigzag, and a straight line as a staircase.
const flat = async (name, points, lines, draw = path) => {
  count += 1;
  // Without a text the page would be a picture.
  const got = await read([draw(points), words("PART", 400, 500)].join("\n"));
  if (got.result.state !== "read" || got.arcs.length || (lines && got.lines.length !== lines)) faults.push(`${name}: ${got.arcs.length} arcs, ${got.lines.length} lines`);
};
const steps = Array.from({ length: 31 }, (_, i) => [100 + 6 * Math.ceil(i / 2), 100 + 6 * Math.floor(i / 2)]);
await flat("steps of 6 points", steps, 30);
await flat("steps in single strokes", steps, 30, single);
await flat("a box in single strokes", [[100, 100], [300, 100], [300, 200], [100, 200], [100, 100]], 4, single);
await flat("a zigzag", Array.from({ length: 30 }, (_, i) => [100 + 3 * i, 100 + 4 * (i % 2)]), 29);
await flat("a level line as a staircase", staircase([[100, 100], [220, 100]], 0.24), 1);
await flat("a slope as a staircase", staircase([[100, 100], [220, 161]], 0.24), 1);
await flat("a corner as a staircase", staircase([[100, 100], [220, 100], [220, 190]], 0.24), 2);

// Eight sides, each in three strokes, with their places on a grid.
const corners = Array.from({ length: 9 }, (_, i) => on(12, 45 * i));
const sides = corners.slice(1).flatMap((o, i) => [1, 2, 3].map((k) => corners[i].map((v, j) => v + ((o[j] - v) * k) / 3)));
await flat("a shape of eight sides on a grid", onGrid([corners[0], ...sides, [X + 12, Y - 70]], 0.12), 25);

// Rows of small teeth: a circle goes through the three places of any corner, but a corner is no round. In mm and on the grid of
// 1/300 inch, and teeth of five short sides. A corner of 30° is told by its few strokes, one of 45° by its turn.
const teeth = (n, ...way) => Array.from({ length: n * way.length }).reduce((out, _, i) => {
  const [[x, y], [u, v]] = [out.at(-1), way[i % way.length]];
  return [...out, [x + u, y + v]];
}, [[100, 100]]);
const HALF = 36 / 25.4; // 0.5 mm
await flat("teeth of 0.5 mm", teeth(6, [HALF, 0], [HALF, HALF], [HALF, 0], [HALF, -HALF]), 24);
await flat("teeth on a grid", teeth(6, [2.4, 0], [1.68, 1.68], [2.4, 0], [1.68, -1.68]), 24);
await flat("teeth with corners of 30°", teeth(6, [2.4, 0], [1.68, 0.96], [2.4, 0], [1.68, -0.96]), 24);
await flat("teeth of five sides", teeth(6, [0, 1.44], [0.96, 0.96], [1.44, 0], [0.96, -0.96], [0, -1.44], [2.4, 0]), 36);

assert.deepEqual(faults, []);
console.log(`rounds in one path with their sides: ok, ${count} drawings`);
