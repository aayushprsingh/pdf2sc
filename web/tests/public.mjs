// Counts what the page reads on drawings that are not ours (tests/public) and on one part that a script draws well and
// badly (tests/made), against lists that people can check (#4). It prints a row for each drawing. One thing fails it:
// a size that is wrong, or not on the drawing, and that the page would let pass without a look. The rest is reported.
// The two halves can run side by side. Usage: node web/tests/public.mjs <built page> <folder> <chrome> <public|made> [-v]
// Original code, no packages.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { mkdir, readdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { gunzipSync } from "node:zlib";
import { begin } from "./hands.mjs";
import { blurred, png, stained, turned, turnedPlace } from "./worse.mjs";
import { pageReader } from "./pdf.mjs";

const verbose = process.argv.includes("-v");
const [dir, out, , which] = process.argv.slice(2);
assert.ok(["public", "made"].includes(which), "which half: public or made");
const folder = (name) => fileURLToPath(new URL(`../../tests/${name}/`, import.meta.url));
const load = (name) => import(pathToFileURL(resolve(dir, name)).href);
const NEAR = 18; // points: how far a number may stand from its place in the list
const DPI = 200; // of the pictures of our own drawing
const SAME = (a, b) => Math.abs((a ?? 0) - (b ?? 0)) < 1e-6;

const reader = await pageReader(dir);

const readPdf = async (file, number) => (await reader(await readFile(file), number)).sizes;

// The reader of pictures, when the built page has one; else null, and each size of a picture is missed. When a sheet does
// not prove which way is up, the page asks, and here the answer is: as it lies. All pictures of tests/public lie upright.
async function pictureReader() {
  if (!existsSync(join(dir, "scan.js"))) return null;
  const [{ readScan }, { startOcr }] = [await load("scan.js"), await load("scan-ocr.js")];
  const all = await readFile(join(dir, "letters.bin"));
  const n = all.readUInt32LE(0);
  const file = Object.fromEntries(Object.entries(JSON.parse(all.subarray(4, 4 + n))).map(([name, [at, long]]) => [name, all.subarray(4 + n + at, 4 + n + at + long)]));
  // The core is a plain script that also runs in Node.
  const core = { exports: {} };
  new Function("module", "exports", "require", "__dirname", "__filename", await readFile(join(dir, "tesseract-core.mjs"), "utf8"))(core, core.exports, createRequire(import.meta.url), dir, "core.js");
  const recognize = await startOcr(core.exports, file["core.wasm"], gunzipSync(file["eng.traineddata.gz"]));
  return (pic, dpi) => {
    const page = { width: (pic.w * 72) / dpi, height: (pic.h * 72) / dpi, unit: "pt" };
    const got = readScan(pic, page, recognize);
    if (got.state !== "way") return got.sizes;
    assert.equal(got.sizes.length, 0, "no size before it is known which way is up");
    return Object.assign(readScan(pic, page, recognize, 0).sizes, { asked: true });
  };
}

// Has the page paint a file in headless Chrome, as {w, h, g}: a PDF at `dpi`, a picture as it is.
async function painter() {
  const h = await begin(`count-${which}`, { width: 500, height: 400 });
  const engine = (await readFile(join(dir, "app.js"), "utf8")).match(/engine\.js\?v=[\w.-]+/)[0];
  const paint = async (file, dpi) => {
    const bytes = (await readFile(file)).toString("base64");
    const [w, height, text] = await h.run(`(async () => {
      const engine = await import(new URL("${engine}", location.href).href);
      const bytes = Uint8Array.from(atob("${bytes}"), (c) => c.charCodeAt(0));
      await engine.openDrawing(new Blob([bytes]), "${file.endsWith(".pdf") ? "pdf" : "png"}");
      const page = await engine.openPage(1);
      const k = ${dpi ? dpi / 72 : 1};
      const [w, h] = [Math.round(page.width * k), Math.round(page.height * k)];
      const c = new OffscreenCanvas(w, h).getContext("2d");
      c.drawImage(await engine.openDetail([k, 0, 0, k, 0, 0], w, h), 0, 0);
      const { data } = c.getImageData(0, 0, w, h);
      const g = new Uint8Array(w * h).map((_, i) => Math.round(0.299 * data[4 * i] + 0.587 * data[4 * i + 1] + 0.114 * data[4 * i + 2]));
      let text = "";
      for (let i = 0; i < g.length; i += 32768) text += String.fromCharCode(...g.subarray(i, i + 32768));
      return [w, h, btoa(text)];
    })()`);
    return { w, h: height, g: new Uint8Array(Buffer.from(text, "base64")) };
  };
  return { paint, end: () => h.end() };
}

// The words of a note without spaces, and without a count in front: that is compared by itself.
const words = (text) => (text ?? "").replace(/^\s*\d+\s*[X×]\s+(?=\S)/i, "").replace(/\s+/g, "");

// What is wrong about a note. The reader gives it no value, so its text has to say what the drawing says.
function noteFault(t, g) {
  if (t.kind !== g.kind) return "kind";
  if (t.about !== g.about) return "kind of note";
  if (words(g.text) !== words(t.says)) return "text of the note";
  return g.count !== (t.count ?? 1) ? "count" : "";
}

// What is wrong about a reading; "" when it says what the drawing says.
function fault(t, g) {
  if (t.kind === "note" || g.kind === "note") return noteFault(t, g);
  if (g.value === null || !SAME(g.value, t.value)) return "value";
  if (g.kind !== t.kind && !t.also?.includes(g.kind)) return "kind";
  const [upper, lower] = t.tolerance ?? [0, 0];
  if (t.unclear !== "tolerance" && !(SAME(g.tolerance?.upper, upper) && SAME(g.tolerance?.lower, lower))) return "tolerance";
  if (g.count !== (t.count ?? 1)) return "count";
  return Boolean(g.reference) === Boolean(t.reference) ? "" : "reference";
}

// Would the page let it pass without a look? As `mayConfirm` in web/page/proposals.js. A size from a picture never may.
const passes = (g, picture) => (picture ? !g.look || g.sure >= 0.8 : !g.look && (g.kind === "note" || (g.points.length > 0 && g.fits === true && g.sure >= 0.8)));

const zero = () => ({ sizes: 0, right: 0, doubt: 0, marked: 0, silent: 0, missed: 0, extra: 0 });
const add = (a, b) => Object.fromEntries(Object.keys(a).map((k) => [k, a[k] + b[k]]));
const HEAD = `| | Sizes and notes | Right | Right, in doubt | Wrong, marked | **Wrong, no mark** | Missed | Not on the drawing, marked |\n${"|---".repeat(8)}|`;
const row = (name, n) => `| ${[name, n.sizes, n.right, n.doubt, n.marked, n.silent, n.missed, n.extra].join(" | ")} |`;
const show = (g) => `${g.count ?? 1}x ${g.kind} ${g.says ?? g.text ?? g.value} ${g.tolerance ? JSON.stringify(g.tolerance) : ""}`;

function count(name, truth, got, place, picture, quiet = false) {
  const n = { ...zero(), sizes: truth.length };
  const tell = (...words) => verbose && !quiet && console.log(`  ${name}:`, ...words);
  const pairs = truth.flatMap((t) => got.map((g) => ({ t, g, d: Math.hypot(...place(t.at).map((v, i) => v - g.at[i])), bad: fault(t, g) }))).filter(({ d }) => d < NEAR);
  pairs.sort((a, b) => Boolean(a.bad) - Boolean(b.bad) || a.d - b.d);
  const [seen, used] = [new Set(), new Set()];
  for (const { t, g, bad } of pairs) {
    if (seen.has(t) || used.has(g)) continue;
    seen.add(t);
    used.add(g);
    // A number that the drawing itself has wrong is read right only together with a doubt.
    const silent = passes(g, picture);
    if (silent && (bad || t.fits === false)) n.silent += 1;
    else if (bad) n.marked += 1;
    else n[silent ? "right" : "doubt"] += 1;
    if (bad || (silent && t.fits === false)) tell(bad || "does not add up", "|", show(g), "| is", show(t), silent ? "NO MARK" : "");
  }
  for (const t of truth) if (!seen.has(t)) tell("missed |", show(t));
  for (const g of got) if (!used.has(g)) {
    n[passes(g, picture) ? "silent" : "extra"] += 1;
    tell("not on the drawing |", show(g), passes(g, picture) ? "NO MARK" : "");
  }
  n.missed = truth.length - seen.size;
  return n;
}

const straight = (p) => p;
const inPoints = (dpi) => ([x, y]) => [(x * 72) / dpi, (y * 72) / dpi];
const truthOf = async (name) => JSON.parse(await readFile(join(folder(name), "truth.json"), "utf8"));

// The drawings that are not ours.
async function strangers(readPicture, paint) {
  // The files are the ones that the sums name, no more and no less, and each has a list.
  const sums = Object.fromEntries((await readFile(join(folder("public"), "SHA256SUMS"), "utf8")).trim().split("\n").map((l) => l.split(/ {2}/).reverse()));
  const files = (await readdir(folder("public"))).filter((f) => /\.(pdf|png)$/.test(f));
  assert.deepEqual(files.sort(), Object.keys(sums).sort(), "each drawing has its sum");
  for (const f of files) assert.equal(createHash("sha256").update(await readFile(join(folder("public"), f))).digest("hex"), sums[f], `${f} is not the file that was checked`);
  const lists = await truthOf("public");
  for (const f of files) assert.ok(Object.values(lists).some((t) => t.file === f), `${f} has no list of its sizes`);
  const rows = [];
  for (const [name, t] of Object.entries(lists)) {
    const file = join(folder("public"), t.file);
    const picture = t.file.endsWith(".png");
    const got = picture ? readPicture?.(await paint(file), t.dpi) ?? [] : await readPdf(file, t.page);
    rows.push([`${name}${picture ? ` (picture${got.asked ? ", asked" : ""})` : ""}`, count(name, t.sizes, got, picture ? inPoints(t.dpi) : straight, picture)]);
  }
  return rows;
}

// One part that a script draws: well, with a size left out, with one that does not add up, and as three bad pictures.
async function ours(readPicture, paint) {
  const again = resolve(out, "made");
  await mkdir(again, { recursive: true });
  const made = spawnSync("python3", ["-I", join(folder("made"), "make.py"), again], { encoding: "utf8" });
  assert.equal(made.status, 0, made.stderr);
  for (const f of ["clean.pdf", "missing.pdf", "not-adding-up.pdf", "truth.json"]) assert.ok((await readFile(join(again, f))).equals(await readFile(join(folder("made"), f))), `${f} in tests/made is not what make.py draws`);
  const lists = await truthOf("made");
  const rows = [];
  for (const [name, t] of Object.entries(lists)) rows.push([`made: ${name}`, count(name, t.sizes, await readPdf(join(folder("made"), t.file), t.page), straight, false)]);
  // The count itself: a size that the page reads without a doubt, against a list that says something else.
  const read = await readPdf(join(folder("made"), "clean.pdf"), 1);
  const other = lists.clean.sizes.map((t) => (t.value === 120 ? { ...t, value: 121 } : t));
  assert.equal(count("self-check", other, read, straight, false, true).silent, 1, "a wrong size without a mark is found");
  assert.equal(count("self-check", lists.clean.sizes.filter((t) => t.value !== 120), read, straight, false, true).silent, 1, "a size that is not on the drawing is found");
  for (const [about, says, wrong] of [["depth", "↧.40", "↧.04"], ["thread", "1/2-13 UNC 2A", "1/2-20 UNF 2A"], ["other", ".60 X 45° TYP", ".60 X 30° TYP"]]) {
    const one = (text, n = 1) => count("self-check", [{ says, kind: "note", about, at: [0, 0], count: n }], [{ kind: "note", about, text, count: n, at: [0, 0], look: false }], straight, false, true);
    assert.equal(one(wrong).silent, 1, `${wrong} for ${says} without a mark is found`);
    assert.equal(one(says.replace(/ /g, "")).right, 1, `${says} is right, with or without its spaces`);
    assert.equal(one(`2X ${says}`, 2).right, 1, `${says} is right with its count in front`);
  }
  const clean = await paint(join(folder("made"), "clean.pdf"), DPI);
  for (const [name, pic, place] of [
    ["turned by 2 degrees", turned(clean, 2), turnedPlace((clean.w * 72) / DPI, (clean.h * 72) / DPI, 2)],
    ["blurred", blurred(clean, 2), straight],
    ["with coffee stains", stained(clean), straight],
  ]) {
    await writeFile(join(again, `${name.replace(/ /g, "-")}.png`), png(pic));
    rows.push([`made: ${name} (picture)`, count(name, lists.clean.sizes, readPicture?.(pic, DPI) ?? [], place, true)]);
  }
  return rows;
}

const readPicture = await pictureReader();
const { paint, end } = await painter();
let rows;
try {
  rows = await (which === "public" ? strangers : ours)(readPicture, paint);
} finally {
  await end();
}
const all = rows.reduce((n, [, m]) => add(n, m), zero());
console.log([HEAD, ...rows.map((r) => row(...r)), row("**all**", all)].join("\n"));
if (!readPicture) console.log("This page has no reader for pictures yet, so each size of a picture counts as missed.");
assert.equal(all.silent, 0, "a size is wrong or not on the drawing, and the page would let it pass without a look");
console.log(`count ${which}: ok`);
process.exit(0); // a reader of pictures can keep a handle open
