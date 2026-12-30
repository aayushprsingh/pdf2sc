// Counts what the page reads on ten old sheets of the US government, each as a scan and drawn new (#115), against the
// truth.json beside them (tests/old-us-sheets/README.md). The table in docs/old-us-sheets.md is the limit: a row that gets
// worse fails, and so does a size that is wrong and that the page would let pass without a look. Two more scans are too
// blotted for a truth.json (#140): there no size at all may pass without a look.
// Usage: node web/tests/old-us.mjs <built page> <folder> <chrome> <clean|scans-1|scans-2> [-v]
// Original code, no packages.

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { painter, readScan, recognizer } from "./scan-hands.mjs";
import { pageReader } from "./pdf.mjs";

const verbose = process.argv.includes("-v");
const [dir, , , part] = process.argv.slice(2);
assert.ok(["clean", "scans-1", "scans-2"].includes(part), "which part: clean, scans-1 or scans-2");
const place = (name) => fileURLToPath(new URL(`../../${name}`, import.meta.url));
const SHEETS = place("tests/old-us-sheets");

// Scans without a truth.json, on purpose: nobody can read them for certain. By the part of the test that reads them.
const BLOTTED = { "scans-1": ["32-box-exploded"], "scans-2": ["33-box-the-views"] };

// Entries of truth.json that hold a size. The rest are notes, tables, tolerance frames, surface signs and the form.
const SIZES = ["size", "hole", "angle", "basic", "thread"];
// Sizes that truth.json has in pieces, by the numbers of their entries, in the order in which they are read.
const PIECES = {
  "16-sleeve-bolt": [[4, 5, 6, 7]],
  "31-arm-with-gdt": [[89, 90], [91, 92]],
  "41-changed-bolt": [[79, 80]],
  "49-spur-gear": [[114, 115], [121, 122], [136, 137]],
  "50-double-gear": [[132, 133], [139, 140]],
};

// The words that change what a size means, as the page writes them beside it. Whole words only: MINIMUM in a note is no MIN.
const whole = (word) => new RegExp(`(?<![\\p{L}\\d])${word}(?![\\p{L}\\d])`, "u");
const KNOWN = { "X45°": /(?<!\p{L})X ?45 ?°/u, ...Object.fromEntries(["THRU", "HEX", "MAX", "MIN"].map((w) => [w, whole(w)])) };

// What a text of truth.json says: {kind, value, tolerance, count, reference, words}. A piece of it that is not understood
// is an error here, never left out in silence.
export function sizeOf(text, thread = false) {
  if (thread) return { kind: "note", about: "thread", says: text, count: 1 };
  let rest = text;
  const take = (pattern) => {
    const m = rest.match(pattern);
    if (m) rest = rest.replace(pattern, " ").trim();
    return m;
  };
  const count = Number(take(/^(\d+) ?X /)?.[1] ?? take(/ (\d+) PLACES$/)?.[1] ?? 1);
  const words = [take(/ X 45°$/i) && "X45°", ...Object.keys(KNOWN).slice(1).map((w) => take(new RegExp(` ${w}$`)) && w)].filter(Boolean);
  const reference = Boolean(take(/ REF$/));
  const both = take(/ ?± ?(\d*\.?\d+)°?/);
  const [plus, minus] = [take(/ ?\+ ?(\d*\.\d+)/), take(/ ?- ?(\d*\.\d+)/)];
  const tolerance = both ? [Number(both[1]), -Number(both[1])] : [Number(plus?.[1] ?? 0), -Number(minus?.[1] ?? 0)];
  const kind = take(/Ø ?| DIA\b/) ? "diameter" : take(/^\s*R ?/) ? "radius" : /°/.test(rest) ? "angle" : "length";
  const value = Number(take(/\d*\.?\d+°?/)?.[0].replace("°", "") ?? NaN);
  assert.ok(Number.isFinite(value) && !rest.trim(), `not understood: ${text} (${rest})`);
  return { kind, value, tolerance, count, reference, words, says: text };
}

// The sizes of a sheet. On a scan an entry that a person cannot read with certainty is left out, with the size that it
// is a piece of; `boxes` stay, so that a reading there counts as neither right nor wrong.
export function truthOf(name, entries, scan) {
  const groups = PIECES[name] ?? [];
  const inGroup = new Set(groups.flat());
  const byId = new Map(entries.map((e) => [e.id, e]));
  const all = [...groups.map((ids) => ids.map((id) => byId.get(id))), ...entries.filter((e) => SIZES.includes(e.kind) && !inGroup.has(e.id)).map((e) => [e])];
  const [sizes, unclear] = [[], []];
  for (const list of all) {
    const boxes = list.map((e) => e.box);
    if (scan && list.some((e) => e.sure === "no")) unclear.push({ boxes });
    else sizes.push({ ...sizeOf(list.map((e) => e.drawn ?? e.text).join(" "), list[0].kind === "thread"), boxes });
  }
  return { sizes, unclear };
}

const same = (a, b) => Math.abs((a ?? 0) - (b ?? 0)) < 1e-6;
const bare = (text) => (text ?? "").replace(/\s+/g, "").toUpperCase();

// Are the words of a reading those of the sheet? Each word of the sheet has to be there, and no other known word. What else
// is left, such as a note nearby or a tolerance that was not taken, is right only where the page asks for a look.
function sameWords(t, g, free) {
  let left = (g.words ?? "").toUpperCase();
  for (const word of t.words ?? []) {
    if (!KNOWN[word].test(left)) return false;
    left = left.replace(KNOWN[word], " ");
  }
  return !Object.values(KNOWN).some((known) => known.test(left)) && !(free && /[^\s,]/.test(left));
}

// What is wrong about a reading; "" when it says what the sheet says. `free`: the page would let it pass without a look.
export function fault(t, g, free) {
  if (t.kind !== g.kind) return "kind";
  if (g.count !== t.count) return "count";
  if (t.kind === "note") return g.about === t.about && bare(g.text) === bare(t.says) ? (sameWords(t, g, free) ? "" : "words") : "text";
  if (g.value === null || !same(g.value, t.value)) return "value";
  if (!same(g.tolerance?.upper, t.tolerance[0]) || !same(g.tolerance?.lower, t.tolerance[1])) return "tolerance";
  if (!sameWords(t, g, free)) return "words";
  return Boolean(g.reference) === t.reference ? "" : "reference";
}

// Would the page let it pass without a look? The rule of public.mjs.
const passes = (g, scan) => (scan ? !g.look || g.sure >= 0.8 : !g.look && (g.kind === "note" || (g.points.length > 0 && g.fits === true && g.sure >= 0.8)));

// How far a place is from the boxes, or Infinity when that is more than the height of a letter.
function away({ boxes }, [x, y]) {
  return Math.min(...boxes.map(([x0, y0, x1, y1]) => {
    const d = Math.hypot(Math.max(x0 - x, 0, x - x1), Math.max(y0 - y, 0, y - y1));
    return d <= Math.min(x1 - x0, y1 - y0) ? d : Infinity;
  }));
}

// `k`: pixels of the scan for one unit of the page that was read.
export function count({ sizes, unclear }, got, k, scan, tell = () => {}) {
  const n = { sizes: sizes.length, right: 0, doubt: 0, marked: 0, silent: 0, missed: 0, extra: 0 };
  const at = (g) => g.at.map((v) => v * k);
  const show = (g) => `${g.count}x ${g.kind} ${g.says ?? g.text}${g.tolerance && !g.says ? ` ${JSON.stringify(g.tolerance)}` : ""}`;
  const pairs = sizes.flatMap((t) => got.map((g) => ({ t, g, d: away(t, at(g)), bad: fault(t, g, passes(g, scan)) }))).filter(({ d }) => d < Infinity);
  pairs.sort((a, b) => Boolean(a.bad) - Boolean(b.bad) || a.d - b.d);
  const [seen, used] = [new Set(), new Set()];
  for (const { t, g, bad } of pairs) {
    if (seen.has(t) || used.has(g)) continue;
    seen.add(t);
    used.add(g);
    const free = passes(g, scan);
    n[bad ? (free ? "silent" : "marked") : free ? "right" : "doubt"] += 1;
    if (bad) tell(`${bad} | ${show(g)} | is ${show(t)}${free ? " | NO MARK" : ""}`);
  }
  for (const g of got) if (!used.has(g)) {
    const free = passes(g, scan);
    if (!free && unclear.some((u) => away(u, at(g)) < Infinity)) continue;
    n[free ? "silent" : "extra"] += 1;
    tell(`no size | ${show(g)}${free ? " | NO MARK" : ""}`);
  }
  for (const t of sizes) if (!seen.has(t)) tell(`missed | ${show(t)}`);
  n.missed = sizes.length - seen.size;
  return n;
}

// What is worse in `now` than in `then`. A size may only climb: missed, wrong with a mark, right with a mark, right.
export function worse(now, then) {
  const steps = { right: (n) => -n.right, "right, with or without a mark": (n) => -(n.right + n.doubt), missed: (n) => n.missed, "wrong, no mark": (n) => n.silent, "not a size, marked": (n) => n.extra };
  return Object.entries(steps).filter(([, of]) => of(now) > of(then)).map(([name, of]) => `${name}: ${Math.abs(of(now))}, before ${Math.abs(of(then))}`);
}

const KEYS = ["sizes", "right", "doubt", "marked", "silent", "missed", "extra"];
const row = (sheet, from, n) => `| ${[sheet, from, ...KEYS.map((k) => n[k])].join(" | ")} |`;

// The rows of the table in the docs: Map("sheet, from" -> numbers).
async function table() {
  const lines = (await readFile(place("docs/old-us-sheets.md"), "utf8")).split("\n");
  const found = lines.map((l) => l.match(/^\| \**([\w-]+)\** \| (clean|scan) \| ([\d |]+) \|$/)).filter(Boolean);
  return new Map(found.map(([, sheet, from, numbers]) => [`${sheet}, ${from}`, Object.fromEntries(numbers.split(" | ").map((v, i) => [KEYS[i], Number(v)]))]));
}

// The files are the 43 that were approved, no more and no less, and unchanged.
async function files() {
  const sums = (await readFile(place("tests/old-us-sheets.sha256"), "utf8")).trim().split("\n").map((l) => l.split(/ [ *](?:\.\/)?/));
  const there = (await readdir(SHEETS, { recursive: true, withFileTypes: true })).filter((f) => f.isFile()).map((f) => join(f.parentPath, f.name).slice(SHEETS.length + 1));
  assert.deepEqual(there.sort(), sums.map(([, name]) => name).sort(), "the files in tests/old-us-sheets are those of the list of sums");
  assert.equal(sums.length, 43);
  for (const [sum, name] of sums) assert.equal(createHash("sha256").update(await readFile(join(SHEETS, name))).digest("hex"), sum, `${name} was changed`);
}

// The count itself, on made-up readings.
function selfCheck() {
  const two = sizeOf("2X Ø.46-.01");
  assert.deepEqual([two.kind, two.value, two.tolerance, two.count], ["diameter", 0.46, [0, -0.01], 2]);
  assert.deepEqual(sizeOf(".323 + .006 - .001 DIA THRU"), { kind: "diameter", value: 0.323, tolerance: [0.006, -0.001], count: 1, reference: false, words: ["THRU"], says: ".323 + .006 - .001 DIA THRU" });
  assert.throws(() => sizeOf(".5 ABOUT"), /not understood/);
  const t = { ...sizeOf("1.275"), boxes: [[0, 0, 50, 10]] };
  const g = { kind: "length", text: "1.275", value: 1.275, tolerance: null, count: 1, words: null, reference: false, look: false, points: [[0, 0], [1, 1]], fits: true, sure: 0.98, at: [20, 5] };
  const of = (reading, scan = false) => count({ sizes: [t], unclear: [] }, [reading], 1, scan);
  assert.equal(of(g).right, 1);
  assert.equal(of({ ...g, look: true }).doubt, 1);
  assert.equal(of({ ...g, value: 1.215 }).silent, 1, "a wrong size without a mark is found");
  assert.equal(of({ ...g, value: 1.215, look: true }).marked, 1);
  assert.equal(of({ ...g, at: [200, 5] }).silent, 1, "a size that is not on the sheet is found");
  assert.equal(of({ ...g, value: 1.215 }, true).silent, 1, "also on a scan");
  // Words that the reader adds: a known one is always a fault, any other one when no look is asked for.
  for (const words of ["THRU", "MAX", "MIN", "HEX", "X 45°", "-.010", "SEE NOTE", "MAX?"]) {
    assert.equal(of({ ...g, words }).silent, 1, `${words} is not on the sheet, and not marked`);
    assert.equal(of({ ...g, words }, true).silent, 1, `${words}, also on a scan`);
  }
  for (const words of ["THRU", "-.010, MAX?", "+.01 X 45°"]) assert.equal(of({ ...g, words, look: true }).marked, 1, `${words} is not on the sheet, and marked`);
  for (const words of ["SECTION A-A?", "MINIMUM, MAXWELL, HEXAGON"]) assert.equal(of({ ...g, words, look: true }).doubt, 1, `${words}: a text nearby, and marked`);
  const max = { ...sizeOf("1.275 MAX"), boxes: t.boxes };
  const ofMax = (reading) => count({ sizes: [max], unclear: [] }, [{ ...g, ...reading }], 1, false);
  assert.equal(ofMax({ words: "MAX" }).right, 1);
  for (const words of [null, "MIN", "MAXIMUM", "MAX, THRU", "MAX, MAX", "MAX, -.010"]) assert.equal(ofMax({ words }).silent, 1, `${words} for MAX`);
  const thread = { ...sizeOf("NO. 2-56UNC-2B", true), boxes: t.boxes };
  const ofThread = (words) => count({ sizes: [thread], unclear: [] }, [{ ...g, kind: "note", about: "thread", text: thread.says, words }], 1, false);
  assert.deepEqual([ofThread(null).right, ofThread("THRU").silent], [1, 1]);
  const n = of(g);
  assert.deepEqual(worse(n, n), []);
  assert.equal(worse(of({ ...g, look: true }), n).length, 1, "right, but marked now");
  assert.ok(worse(of({ ...g, value: 1.215, look: true }), n).length > 0);
  assert.ok(worse(count({ sizes: [t], unclear: [] }, [], 1, false), n).length > 0);
}

async function pdfReader() {
  const readPdf = await pageReader(dir);
  return async (file) => {
    const { sizes, width } = await readPdf(await readFile(file));
    return { sizes, width };
  };
}

// As the page does it with a picture. When the sheet does not prove which way is up, the answer is: as it lies.
async function scanReader(paint) {
  const recognize = await recognizer();
  return async (file) => {
    const pic = await paint(file, "png");
    const page = { width: pic.w, height: pic.h, unit: "px" };
    const got = readScan(pic, page, recognize);
    return { sizes: got.state === "way" ? readScan(pic, page, recognize, 0).sizes : got.sizes, width: pic.w };
  };
}

selfCheck();
await files();
const known = await table();
const blotted = Object.values(BLOTTED).flat();
const names = (await readdir(SHEETS)).filter((f) => /^\d/.test(f) && !blotted.includes(f)).sort();
const scan = part !== "clean";
const from = scan ? "scan" : "clean";
const { paint, end } = scan ? await painter(`old-us-${part}`) : { end: () => {} };
const [problems, better] = [[], []];
try {
  const read = scan ? await scanReader(paint) : await pdfReader();
  for (const name of names.filter((_, i) => !scan || (i < names.length / 2) === (part === "scans-1"))) {
    const truth = JSON.parse(await readFile(join(SHEETS, name, "truth.json"), "utf8"));
    const { sizes, width } = await read(join(SHEETS, name, scan ? truth.scan : "clean.pdf"));
    const n = count(truthOf(name, truth.entries, scan), sizes, truth.scan_size[0] / width, scan, (s) => verbose && console.log(`  ${name}: ${s}`));
    console.log(row(name, from, n));
    const then = known.get(`${name}, ${from}`);
    if (!then) problems.push(`${name}, ${from}: no row in docs/old-us-sheets.md`);
    else {
      if (then.sizes !== n.sizes) problems.push(`${name}, ${from}: ${n.sizes} sizes, the table says ${then.sizes}`);
      problems.push(...worse(n, then).map((w) => `${name}, ${from}: ${w}`));
      if (KEYS.some((k) => n[k] !== then[k])) better.push(name);
    }
    if (n.silent) problems.push(`${name}, ${from}: ${n.silent} wrong and not marked`);
  }
  for (const name of BLOTTED[part] ?? []) {
    const { sizes } = await read(join(SHEETS, name, "scan.png"));
    const sure = sizes.filter((g) => passes(g, true));
    console.log(`${name}, blotted scan: ${sizes.length} offered as sizes, ${sure.length} of them sure`);
    if (verbose) for (const g of sizes) console.log(`  ${name}: ${g.count}x ${g.kind} ${g.text} | sure ${g.sure}, look ${g.look}`);
    problems.push(...sure.map((g) => `${name}: ${g.kind} ${g.text} is called sure, and nobody can read this sheet for certain`));
  }
} finally {
  await end();
}
assert.deepEqual(problems, [], "worse than the table in docs/old-us-sheets.md, or sure on a blotted scan");
if (!scan) {
  // Each sheet has both rows, and the last two rows are the sums of the others.
  assert.equal(known.size, 2 * names.length + 2, "the rows of the table in docs/old-us-sheets.md");
  for (const f of ["clean", "scan"]) for (const k of KEYS) assert.equal(known.get(`all, ${f}`)[k], names.reduce((n, s) => n + known.get(`${s}, ${f}`)[k], 0), `the table: all, ${f}, ${k}`);
}
if (better.length) console.log(`The table in docs/old-us-sheets.md is not of today any more, bring it up to date: ${better.join(", ")}`);
console.log(`old US sheets, ${part}: ok`);
process.exit(0); // the text recognition keeps a handle open
