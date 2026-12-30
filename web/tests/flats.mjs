// A round of short strokes with a flat, as the end of a D-shaped shaft, stays a round with a flat (#45): the flat is a
// line of the drawing, and a size at it is a length and no diameter. A round without a flat stays one whole round, also
// with rounded places (#41). The small PDFs are made here. Original code, no packages.
// Usage: node web/tests/flats.mjs <built page>

import assert from "node:assert/strict";
import { pages } from "./files.mjs";
import { oldReader, pageReader } from "./pdf.mjs";

const readOld = await oldReader(process.argv[2]);
const readPdf = await pageReader(process.argv[2]);

const file = (body) => pages(1, Buffer.from(`0.5 w\n${body}`, "latin1"), { resources: "/Font << /F1 4 0 R >>", more: ["<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"] });
const look = async (body) => (await readOld(file(body))).found;
const text = (t, x, y) => `BT /F1 10 Tf 1 0 0 1 ${x} ${y} Tm (${t}) Tj ET\n`;
const line = (a, b, c, d) => `${a} ${b} m ${c} ${d} l S\n`;
const HEADS = {
  filled: (x, y, u) => `${x} ${y} m ${x - 8 * u} ${y + 1.4} l ${x - 8 * u} ${y - 1.4} l h f\n`,
  open: (x, y, u) => line(x, y, x - 8 * u, y + 1.6) + line(x, y, x - 8 * u, y - 1.6),
};
const level = (t, x0, x1, y) => line(x0, y, x1, y) + HEADS.filled(x0, y, -1) + HEADS.filled(x1, y, 1) + line(x0, y - 5, x0, y + 20) + line(x1, y - 5, x1, y + 20) + text(t, (x0 + x1) / 2 - 3, y + 3);
const SHEET = text("DIMENSIONS IN INCHES", 40, 8) + level("4", 40, 328, 30) + level("2", 400, 544, 30);

// The corners of a round with radius 1 inch around (200, 250), without the parts within `half` of each angle of `flats`:
// there a straight side goes from one end to the other. `first`: at which corner the path begins.
const [CX, CY, R] = [200, 250, 72];
const HALF = Math.acos(0.875); // the flat stands .875 from the middle
function corners(n, flats, { half = HALF, digits = 4, first = 0 } = {}) {
  const part = (2 * Math.PI) / Math.max(1, flats.length);
  const all = (flats.length ? flats : [0]).flatMap((a) => {
    const [from, long] = flats.length ? [a + half, part - 2 * half] : [a, part];
    const steps = Math.round(n / Math.max(1, flats.length));
    return Array.from({ length: flats.length ? steps + 1 : steps }, (_, i) => from + (long * i) / steps);
  });
  return all.map((_, i) => all[(i + first) % all.length]).map((a) => [CX + R * Math.cos(a), CY + R * Math.sin(a)].map((v) => v.toFixed(digits)));
}
const round = (...how) => corners(...how).map((p, i) => `${p.join(" ")} ${i ? "l" : "m"}`).join(" ") + " h S\n";
const sweep = (got) => got.arcs.reduce((n, a) => n + a.sweep, 0);
const FLAT = 2 * R * Math.sin(HALF);
const long = (got) => got.lines.filter(([a, b]) => Math.abs(Math.hypot(a[0] - b[0], a[1] - b[1]) - FLAT) < 0.3).length;

for (const digits of [4, 1]) for (const first of [0, 1, 17, 40]) for (const flats of [[0], [0.4], [0, Math.PI]]) {
  const what = `${flats.length} flats, begun at corner ${first}, ${digits} digits`;
  const got = await look(round(40, flats, { digits, first }));
  assert.equal(long(got), flats.length, `${what}: each flat is a line`);
  assert.equal(got.arcs.length, flats.length, `${what}: the round between them`);
  assert.ok(Math.abs(sweep(got) - (2 * Math.PI - 2 * HALF * flats.length)) < 0.03, `${what}: ${sweep(got)}`);
  assert.ok(got.arcs.every((a) => Math.abs(a.radius - R) < 0.3), what);
}
for (const n of [12, 24, 40, 100, 300]) for (const digits of [4, 1]) {
  const got = await look(round(n, [], { digits }));
  assert.deepEqual([got.arcs.length, got.lines.length], [1, 0], `a whole round of ${n} strokes, ${digits} digits`);
  assert.ok(Math.abs(sweep(got) - 2 * Math.PI) < 1e-6);
}
// A file can write each corner twice or more: steps of no length are no measure for the others.
for (const times of [2, 3]) for (const flats of [[], [0]]) {
  const each = corners(40, flats).flatMap((p) => Array(times).fill(p));
  const got = await look(`${each.map((p, i) => `${p.join(" ")} ${i ? "l" : "m"}`).join(" ")} h S\n`);
  assert.deepEqual([got.arcs.length, long(got)], [1, flats.length], `each corner ${times} times, ${flats.length} flats`);
}
// Small rings with their places on a grid of 0.12 are one circle too (#201), as in reader/tests/rounds.rs; one that is longer
// than wide is none.
const grid = (v) => (Math.round(v / 0.12) * 0.12).toFixed(2);
const ring = (x, y, wide, high, n) => `${Array.from({ length: n }, (_, i) => (2 * Math.PI * i) / n).map((t, i) => `${grid(x + wide * Math.cos(t))} ${grid(y + high * Math.sin(t))} ${i ? "l" : "m"}`).join(" ")} h S\n`;
for (let i = 0; i < 40; i += 1) {
  const at = [200 + 0.017 * i, 150 + 0.031 * i];
  for (const r of [3.54, 4.26, 5.66]) for (const n of [20, 21, 24]) {
    const [got, what] = [await look(ring(...at, r, r, n)), `a ring of ${r} on a grid, ${n} strokes, ${i}`];
    assert.deepEqual([got.arcs.length, got.lines.length], [1, 0], what);
    assert.ok(Math.abs(got.arcs[0].radius - r) < 0.06 && Math.abs(sweep(got) - 2 * Math.PI) < 0.01, what);
  }
  const long = await look(ring(at[0], 150, 5, 4.4, 24));
  assert.ok(!long.arcs.some((a) => a.sweep > 2 * Math.PI - 0.02), `longer than wide, ${i}`);
}
// More than half of such a ring, as around a thread, is one arc, with the same rings as in reader/tests/rounds.rs.
const open = (x, y, r, sweep, n) => `${Array.from({ length: n + 1 }, (_, i) => 0.4 + (sweep * i) / n).map((t, i) => `${grid(x + r * Math.cos(t))} ${grid(y + r * Math.sin(t))} ${i ? "l" : "m"}`).join(" ")} S\n`;
for (let i = 0; i < 40; i += 1) for (const [r, share, n] of [[3.54, 0.75, 18], [4.26, 0.75, 18], [5.66, 0.75, 18], [3.54, 0.6, 30]]) {
  const [got, what] = [await look(open(200 + 0.017 * i, 150 + 0.031 * i, r, share * 2 * Math.PI, n)), `${share} of a ring of ${r} on a grid, ${n} strokes, ${i}`];
  assert.deepEqual([got.arcs.length, got.lines.length], [1, 0], what);
  assert.ok(Math.abs(got.arcs[0].radius - r) < 0.08 && Math.abs(sweep(got) - share * 2 * Math.PI) < 0.1, what);
}

// The .125 from the flat to where the round would be, with its arrows from outside, one of them right at the flat.
const FLATTED = CX + 0.875 * R;
for (const [name, head] of Object.entries(HEADS)) for (const digits of [4, 1]) {
  const size = head(FLATTED, CY, 1) + line(FLATTED - 30, CY, FLATTED, CY) + head(CX + R, CY, -1) + line(CX + R, CY, CX + R + 28, CY) + line(CX + R, CY - 20, CX + R, CY + 20) + text(".125", CX + R + 31, CY - 3.5);
  const got = await readPdf(file(SHEET + round(40, [0], { digits }) + size));
  const s = got.sizes.find((o) => o.value === 0.125);
  assert.deepEqual([s.kind, s.points.length, s.fits], ["length", 2, true], `a length at a flat, ${name} arrows, ${digits} digits`);
}
console.log("Rounds with a flat: all as they should be.");
