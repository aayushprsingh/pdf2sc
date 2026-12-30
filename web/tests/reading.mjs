// Counts what the reader of CAD PDFs reads right, wrong, not at all and too much, against the truth that
// tests/drawings/make.py writes with each drawing (#6). It uses the modules of the built page. Original code.
// It fails when a reading gets worse than the numbers in KNOWN, or when a drawing is not what the script makes.
// Usage: node web/tests/reading.mjs <built page> <folder for the drawings in other styles> [-v]

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdir, readdir, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { pageReader } from "./pdf.mjs";

const list = process.argv.includes("-v");
// Of all sizes in 19 styles these are said to be not joined to a line; none is wrong. `large`: in tests/doubts, "views" with large
// letters, the library takes a 1 of the view beside it to three sizes, and asks (reader/src/sizes, #303). Their values are right.
const KNOWN = { alone: 5, doubts: 1, large: 3 };
const [dir, out] = process.argv.slice(2).filter((a) => a !== "-v");
const load = (name) => import(pathToFileURL(resolve(dir, name)).href);
const { circle, angle } = await load("geometry.js");
const readPdf = await pageReader(dir);

const away = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]);
const NEAR = 1.5; // points

const read = async (file) => readPdf(await readFile(file));

// Is the size joined to the line, the circle or the angle that the truth names?
function placed(t, g) {
  const p = g.points;
  if (t.kind === "length") return Math.min(Math.max(away(p[0], t.points[0]), away(p[1], t.points[1])), Math.max(away(p[0], t.points[1]), away(p[1], t.points[0]))) < NEAR;
  if (t.kind === "angle") {
    const [a, b] = [angle(...p), angle(...t.points)];
    return away(p[0], t.points[0]) < NEAR && Math.abs(a - b) < 1 && Math.min(away(p[1], t.points[1]), away(p[1], t.points[2])) < 6;
  }
  const c = circle(...p);
  const [x, y, r] = t.circle ?? [(t.points[0][0] + t.points[1][0]) / 2, (t.points[0][1] + t.points[1][1]) / 2, away(...t.points) / 2];
  return Boolean(c) && away(c.centre, [x, y]) < NEAR && Math.abs(c.radius - r) < NEAR;
}

// What is not right about a reading; "" when all is.
function fault(t, g) {
  if (t.kind === "note") return g.kind === "note" && g.about === t.about ? "" : "kind";
  if (g.kind !== t.kind) return "kind";
  // null: a text that nobody can read as a number.
  if (t.value === null ? g.value !== null : Math.abs((g.value ?? Infinity) - t.value) > 1e-6) return "value";
  const [upper, lower] = t.tolerance ?? [0, 0];
  if (Math.abs((g.tolerance?.upper ?? 0) - upper) > 1e-6 || Math.abs((g.tolerance?.lower ?? 0) - lower) > 1e-6) return "tolerance";
  if (g.count !== t.count) return "count";
  if (g.reference !== t.reference) return "reference";
  if ((g.words ?? null) !== t.words) return "words";
  // What is told has to be looked at.
  if (t.words && !["THRU", "counterbore"].includes(t.words) && !g.look) return "look";
  if (!g.points.length) return "not joined";
  if (!placed(t, g)) return "line";
  if (g.fits !== t.fits) return "fits";
  return t.asks === undefined || t.asks === Boolean(g.look) ? "" : t.asks ? "does not ask" : "asks without a reason";
}

// A wrong one that the page would offer with "Confirm all that fit" is the worst that can happen.
const silent = (g) => g.kind === "note" || (g.points.length > 0 && g.fits === true && g.sure >= 0.8 && !g.look);
const zero = () => ({ sizes: 0, right: 0, asks: 0, alone: 0, wrong: 0, missed: 0, invented: 0, silent: 0, scale: 0, drawings: 0 });

function count(truth, got, name) {
  const n = zero();
  const tell = (...words) => {
    if (list) console.log(`  ${name}:`, ...words);
  };
  const show = (g) => `${g.count ?? 1}x ${g.kind} ${g.text ?? g.value ?? g.about} ${g.tolerance ? JSON.stringify(g.tolerance) : ""} ${g.words ?? ""}`;
  n.sizes = truth.sizes.length;
  n.drawings = 1;
  const pairs = [];
  for (const t of truth.sizes) {
    for (const g of got.sizes) {
      const d = away(t.at, g.at);
      if (d < 30 && (t.kind === "note") === (g.kind === "note")) pairs.push({ t, g, d, bad: fault(t, g) });
    }
  }
  // The nearest reading belongs to a size, and of two at one place the better one.
  pairs.sort((a, b) => Math.round(a.d / 6) - Math.round(b.d / 6) || Boolean(a.bad) - Boolean(b.bad));
  const [seen, used] = [new Set(), new Set()];
  for (const { t, g, bad } of pairs) {
    if (seen.has(t) || used.has(g)) continue;
    seen.add(t);
    used.add(g);
    if (!bad) {
      n.right += 1;
      n.asks += g.look ? 1 : 0;
    }
    else if (bad === "not joined") n.alone += 1;
    else {
      n.wrong += 1;
      n.silent += silent(g) ? 1 : 0;
    }
    if (bad) tell(bad, "|", show(g), "| is", show(t), silent(g) ? "SILENT" : "");
  }
  for (const t of truth.sizes) if (!seen.has(t)) tell("missed", show(t));
  for (const g of got.sizes) {
    if (used.has(g)) continue;
    n.invented += 1;
    n.silent += silent(g) ? 1 : 0;
    tell("invented", show(g), silent(g) ? "SILENT" : "");
  }
  n.missed = n.sizes - seen.size;
  const [state, unit] = truth.scale;
  if (got.scale.state === state && got.unit === unit) n.scale = 1;
  else tell("scale", got.scale.state, got.unit, "is", state, unit);
  return n;
}

const add = (a, b) => Object.fromEntries(Object.keys(a).map((k) => [k, a[k] + b[k]]));
const row = (name, n) => `| ${[name, n.sizes, n.right, n.asks, n.alone, n.wrong, n.missed, n.invented, n.silent, `${n.scale} of ${n.drawings}`].join(" | ")} |`;
const HEAD = `| | Sizes and notes | Right | of them ask for a look | Right, but said to be not joined | Wrong | Missed | Invented | Wrong or invented, yet offered as fitting | Scale right |\n${"|---".repeat(10)}|`;

async function folder(path, each, label = "") {
  const truth = JSON.parse(await readFile(join(path, "truth.json"), "utf8"));
  let all = zero();
  for (const [name, t] of Object.entries(truth)) {
    const n = count(t, await read(join(path, `${name}.pdf`)), `${label}${name}`);
    if (each) console.log(row(name, n));
    all = add(all, n);
  }
  return all;
}

const [drawings, doubts] = ["drawings", "doubts"].map((name) => new URL(`../../tests/${name}/`, import.meta.url).pathname);
const [plain, styles, asked, askedStyles] = ["plain", "styles", "doubts", "doubts in styles"].map((name) => resolve(out, name));
for (const [script, folder, ...more] of [[drawings, plain], [drawings, styles, "--styles"], [doubts, asked], [doubts, askedStyles, "--styles"]]) {
  await mkdir(folder, { recursive: true });
  const made = spawnSync("python3", ["-I", join(script, "make.py"), folder, ...more], { encoding: "utf8" });
  assert.equal(made.status, 0, made.stderr);
}
for (const name of await readdir(plain)) assert.ok((await readFile(join(plain, name))).equals(await readFile(join(drawings, name))), `${name} in tests/drawings is not what make.py draws`);

console.log(HEAD);
const own = await folder(drawings, true);
console.log(`${row("**all**", own)}\n\n${HEAD}`);
async function inStyles(path) {
  let all = zero();
  for (const name of (await readdir(path)).sort()) {
    const n = await folder(join(path, name), false, `${name} `);
    console.log(row(name, n));
    all = add(all, n);
  }
  console.log(row("**all**", all));
  return all;
}
const other = await inStyles(styles);
// Sheets that show where the page has to ask and where the sheet itself answers (tests/doubts/make.py).
console.log(`\n${HEAD}`);
const doubt = await folder(asked, true);
console.log(`${row("**all**", doubt)}\n\n${HEAD}`);
const doubtStyles = await inStyles(askedStyles);
assert.ok(own.drawings >= 15 && other.drawings >= 285, "all drawings are there");
assert.equal(own.right, own.sizes, "each size of our drawings is read right");
assert.equal(doubt.right, doubt.sizes, "each size of the sheets with doubts is read right, and asks only where it has to");
for (const n of [own, other, doubt, doubtStyles]) {
  assert.deepEqual([n.wrong, n.missed, n.invented, n.silent], [n === doubtStyles ? KNOWN.large : 0, 0, 0, 0], "wrong, missed, invented, offered as fitting");
  assert.equal(n.scale, n.drawings, "the scale");
}
assert.ok(doubtStyles.alone <= KNOWN.doubts, `${doubtStyles.alone} sizes of the sheets with doubts are not joined`);
assert.ok(other.alone <= KNOWN.alone, `${other.alone} sizes are not joined, before it were ${KNOWN.alone}`);
