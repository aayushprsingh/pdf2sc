// The page gets from the Rust reader (read-pdf.js, #303) what its reader before gave, on each page of each PDF: the same sizes,
// each with its kind, value, tolerance, count and place, and the same unit and scale. A size that the old one asked about is asked
// about still. What only asks more, or says it in other words, is printed and does not fail. sizes.mjs compares the doubts one by one.
// Usage: node web/tests/same.mjs <built page> <file.pdf or folder>... Original code, no packages.

import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { oldReader, pageReader } from "./pdf.mjs";

const [dir, ...given] = process.argv.slice(2);
const inFolder = (g) => readdirSync(g, { recursive: true }).filter((n) => n.endsWith(".pdf")).sort().map((n) => join(g, n));
const files = given.flatMap((g) => (statSync(g).isDirectory() ? inFolder(g) : [g]));
assert.ok(files.length, "no PDF is given");
const [old, now] = [await oldReader(dir), await pageReader(dir)];
const PAGES = 6; // of one file

const near = (a, b, by) => a === b || (typeof a === "number" && typeof b === "number" && Math.abs(a - b) <= by);
const away = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]);
const own = (s) => `${s.kind} ${s.about ?? ""} ${s.text} at ${s.at.map(Math.round).join(",")}`;

// The nearest pairs first, and of two at one place the one with the same text.
function pairs(before, after) {
  const all = before.flatMap((s) => after.map((t) => ({ s, t, d: away(s.at, t.at) + (s.kind === t.kind && s.about === t.about ? 0 : 5) + (s.text === t.text ? 0 : 5) })));
  const [seen, left] = [new Map(), new Set(after)];
  for (const { s, t } of all.filter(({ d }) => d < 14).sort((x, y) => x.d - y.d)) if (!seen.has(s) && left.delete(t)) seen.set(s, t);
  return { seen, left };
}

// What is another size: this fails.
function other(s, t) {
  const out = [];
  for (const f of ["kind", "about", "count", "counted", "basic", "reference"]) if ((s[f] || null) !== (t[f] || null)) out.push(`${f} ${t[f]}, not ${s[f]}`);
  if (!near(s.value, t.value, 1e-9)) out.push(`value ${t.value}, not ${s.value}`);
  const [a, b] = [s, t].map((x) => x.tolerance ?? null);
  if (Boolean(a) !== Boolean(b) || (a && !(near(a.upper, b.upper, 1e-9) && near(a.lower, b.lower, 1e-9)))) out.push(`tolerance ${JSON.stringify(b)}, not ${JSON.stringify(a)}`);
  const asks = (x) => Boolean(x.look || x.hints.length);
  if (asks(s) && !asks(t)) out.push(`no doubt, and before: ${s.hints.join(" ")}`);
  return out;
}

const samePoints = (p, q) => p.length === q.length && p.every((x, i) => away(x, q[i]) < 0.5);
const sameLine = (s, t) => samePoints(s.points, t.points) || samePoints(s.points, [...t.points].reverse());

const sum = { pages: 0, same: 0, sizes: 0, faults: 0, told: 0 };
for (const file of files) {
  const bytes = readFileSync(file);
  for (let number = 1, pages = 1; number <= Math.min(pages, PAGES); number += 1) {
    const was = await old(bytes, number);
    pages = was.pages;
    const before = was.read();
    const after = await now(bytes, number);
    const [faults, told] = [[], []];
    if (after.state !== before.state) faults.push(`state ${after.state}, not ${before.state}`);
    if (!near(after.width, was.width, 0.5) || !near(after.height, was.height, 0.5)) faults.push(`a page of ${after.width} x ${after.height}, not ${was.width} x ${was.height}`);
    for (const f of ["unit", "turn", "foreign"]) if ((before[f] ?? null) !== (after[f] ?? null)) faults.push(`${f} ${after[f]}, not ${before[f]}`);
    if (before.scale.state !== after.scale.state) faults.push(`scale ${after.scale.state}, not ${before.scale.state}`);
    const [p, q] = [before.scale.perPoint, after.scale.perPoint];
    if (Boolean(p) !== Boolean(q) || (p && Math.abs(p / q - 1) > 0.002)) faults.push(`scale ${q} for a point, not ${p}`);
    const { seen, left } = pairs(before.sizes, after.sizes);
    for (const s of before.sizes) {
      const t = seen.get(s);
      if (!t) {
        faults.push(`gone: ${own(s)}`);
        continue;
      }
      faults.push(...other(s, t).map((what) => `${own(s)}: ${what}`));
      // Another line is no other size, when it is asked about.
      if (!sameLine(s, t)) (t.look ? told : faults).push(`${own(s)}: at another line`);
      if ((t.words || null) !== (s.words || null)) (t.look ? told : faults).push(`${own(s)}: with the words ${t.words}, not ${s.words}`);
      if (t.look && !s.look) told.push(`${own(s)}: it asks now: ${t.hints.join(" ")}`);
    }
    for (const t of left) faults.push(`only the new one has: ${own(t)}`);
    sum.pages += 1;
    sum.sizes += seen.size;
    sum.faults += faults.length;
    sum.told += told.length;
    if (!faults.length && !told.length) sum.same += 1;
    for (const what of faults) console.error(`${file}, page ${number}: ${what}`);
    for (const what of told) console.log(`told: ${file}, page ${number}: ${what}`);
  }
}
console.log(`${sum.pages} pages, ${sum.sizes} sizes, ${sum.same} pages the same; ${sum.told} only told, ${sum.faults} faults`);
process.exit(sum.faults ? 1 : 0);
