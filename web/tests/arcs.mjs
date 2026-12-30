// The round line of an angle in a file whose points lie on a grid (#65), as of 1/600 inch: its pieces are still one arc, the
// number is joined to it, and the right number fits. From a radius of 18 points on, a number that is 3° wrong never does; on a
// small round line one that is 2° wrong can, and below 18 one that is 3° wrong, because the places of the file are no better: the table says how often. The PDFs are made here. Original code, no packages.
// Usage: node web/tests/arcs.mjs <built page>

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { pageReader } from "./pdf.mjs";

const load = (name) => import(pathToFileURL(resolve(process.argv[2], name)).href);
const { angle } = await load("geometry.js");
const readPdf = await pageReader(process.argv[2]);

const RAD = Math.PI / 180;

// A level line and a slope, the round line between them in `pieces` curves, two arrows and a number.
function drawing(degrees, r, grid, { said = degrees, pieces = 4, one = false } = {}) {
  const [x, y] = [300, 300];
  const g = (v) => (grid ? Math.round(v / grid) * grid : v).toFixed(3);
  const p = (a, b) => `${g(a)} ${g(b)}`;
  const on = (a, k = r) => [x + k * Math.cos(a * RAD), y + k * Math.sin(a * RAD)];
  const [a0, a1] = [180 - degrees, 180];
  const s = [`1 w ${p(x - 90, y)} m ${p(x, y)} l ${p(...on(a0, 120))} l S .4 w`];
  const curves = Array.from({ length: pieces }, (_, i) => {
    const [a, b] = [0, 1].map((k) => a0 + ((a1 - a0) * (i + k)) / pieces);
    const k = (4 / 3) * Math.tan(((b - a) * RAD) / 4) * r;
    const [[ax, ay], [bx, by]] = [on(a), on(b)];
    return [`${p(ax, ay)} m`, `${p(ax - k * Math.sin(a * RAD), ay + k * Math.cos(a * RAD))} ${p(bx + k * Math.sin(b * RAD), by - k * Math.cos(b * RAD))} ${p(bx, by)} c`];
  });
  if (one) s.push(`${curves[0][0]} ${curves.map(([, c]) => c).join(" ")} S`);
  else s.push(...curves.map(([m, c]) => `${m} ${c} S`));
  for (const [a, d] of [[a0, 1], [a1, -1]]) {
    const [px, py] = on(a);
    const t = (a + d * (90 + 4.5 / r / RAD)) * RAD;
    const [c, e] = [Math.cos(t), Math.sin(t)];
    s.push(`${p(px, py)} m ${p(px + 9.3 * c - 1.45 * e, py + 9.3 * e + 1.45 * c)} l ${p(px + 9.3 * c + 1.45 * e, py + 9.3 * e - 1.45 * c)} l h f`);
  }
  const [tx, ty] = on((a0 + a1) / 2, r + 12);
  s.push(`BT /F1 10 Tf ${(tx - 11).toFixed(3)} ${(ty - 3).toFixed(3)} Td (${said}\\260) Tj ET`);
  return s.join("\n");
}

function pdf(body) {
  const parts = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 612] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>",
    `<< /Length ${body.length} >>\nstream\n${body}\nendstream`, "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"];
  let out = "%PDF-1.4\n";
  const at = parts.map((o, i) => {
    const from = out.length;
    out += `${i + 1} 0 obj\n${o}\nendobj\n`;
    return from;
  });
  const start = out.length;
  out += `xref\n0 6\n0000000000 65535 f \n${at.map((a) => `${String(a).padStart(10, "0")} 00000 n \n`).join("")}trailer << /Size 6 /Root 1 0 R >>\nstartxref\n${start}\n%%EOF\n`;
  return new Uint8Array(Buffer.from(out, "latin1"));
}

async function read(...given) {
  const got = await readPdf(pdf(drawing(...given)));
  const [s, ...more] = got.sizes.filter((o) => o.kind === "angle");
  assert.equal(more.length, 0);
  return s;
}

const ANGLES = Array.from({ length: 11 }, (_, i) => 100 + 5 * i);
const faults = [];
// Here the five points of the two curves lie on a circle by chance, so nothing shows that they are rounded: 0.75° stays a misfit.
const KNOWN = (degrees, r, grid, { pieces }) => degrees === 100 && r === 18 && grid === 0.12 && pieces === 2;
console.log("| Grid | Radius | Drawn in | Joined | The right number does not fit | A number 2° beside it fits | 3° beside it |\n|---|---|---|---|---|---|---|");
for (const grid of [0, 0.1, 0.12]) for (const r of [14, 18, 27, 60]) for (const how of [{}, { one: true }, { pieces: 2 }]) {
  const n = { joined: 0, unfit: 0, two: 0, wrong: 0 };
  for (const degrees of ANGLES) {
    const s = await read(degrees, r, grid, how);
    if (s.points.length === 3) n.joined += 1;
    if (s.fits === false) {
      n.unfit += 1;
      if (!KNOWN(degrees, r, grid, how)) faults.push(`${degrees} at ${r}, grid ${grid}: measured ${angle(...s.points).toFixed(2)}`);
    }
    if (s.points.length === 3 && Math.abs(angle(...s.points) - degrees) > 2) faults.push(`${degrees} at ${r}, grid ${grid}: marked at ${angle(...s.points)}`);
    if (s.points.length === 3 && s.fits && s.look) faults.push(`${degrees} at ${r}, grid ${grid}: ${s.hints}`);
    for (const [key, more] of [["two", 2], ["wrong", 3]]) {
      const other = await read(degrees, r, grid, { ...how, said: degrees + more });
      if (other.points.length && other.fits !== false) n[key] += 1;
    }
  }
  const what = `${how.pieces ?? 4} curves${how.one ? ", one path" : ""}`;
  console.log(`| ${grid || "exact"} | ${r} | ${what} | ${n.joined} of 11 | ${n.unfit} | ${n.two} | ${n.wrong} |`);
  if (n.joined !== 11 || n.wrong > (grid && r === 14 ? 2 : 0) || (n.two && (!grid || r === 60))) faults.push(`grid ${grid}, radius ${r}, ${what}: ${JSON.stringify(n)}`);
}
// Exact points allow no more than before: 1° beside it is a misfit also on a small round line.
for (const r of [18, 27, 60]) if ((await read(120, r, 0, { said: 121 })).fits !== false) faults.push(`121 for 120 at ${r} fits`);
assert.deepEqual(faults, []);
console.log("angles on a grid: ok");
