// What stands on a sheet and is in no size is said beside the button of the part (#189, unused.js): on the sheets of unused.py
// each text is there, and on our sample drawings nothing that says nothing. passed-over.mjs looks at the page itself.
// Usage: node web/tests/unused.mjs <built page> <folder> [-v]. Original code, no packages.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdir, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { pageReader } from "./pdf.mjs";

const [dir, out, list] = process.argv.slice(2);
const load = (name) => import(pathToFileURL(resolve(dir, name)).href);
const { ofThickness, unused } = await load("unused.js");
const readPdf = await pageReader(dir);

async function said(file) {
  const result = await readPdf(await readFile(file));
  if (list) console.log(file.split("/").at(-1), JSON.stringify([unused(result), ofThickness(result)]));
  return { all: unused(result), without: unused(result, "2. ALL HOLES THROUGH"), thick: Object.values(ofThickness(result)).flat() };
}

const here = (name) => fileURLToPath(new URL(name, import.meta.url));
const made = spawnSync("python3", ["-I", here("unused.py"), out], { encoding: "utf8" });
assert.equal(made.status, 0, made.stderr);
const known = JSON.parse(await readFile(join(out, "unused.json"), "utf8"));
for (const [name, words] of Object.entries(known)) {
  const { all, thick } = await said(join(out, `${name}.pdf`));
  // Two of the sheets have a chamfer and lines that only the builder misses: passed-over.mjs.
  if (!words) assert.deepEqual(all, [], name);
  else if (!name.endsWith("-left")) assert.ok(all.some((t) => t.includes(words)), `${name}: ${words} is not in ${JSON.stringify(all)}`);
  assert.equal(thick.length, /THICK|THK|T=|\/\d/.test(words) ? 1 : 0, `${name}: ${thick}`);
}
for (const [i, words] of JSON.parse(await readFile(join(out, "materials.json"), "utf8")).entries()) {
  const { thick } = await said(join(out, `material-${i + 1}.pdf`));
  assert.ok(thick.length === 1 && thick[0].endsWith(words), `${words}: ${JSON.stringify(thick)}`);
}

const OWN = {
  "01-plate": ['"1. BREAK SHARP EDGES 0.5 MAX"', '"2. ALL HOLES THROUGH"'],
  "02-bracket": [],
  "15-shop-sheet": [],
};
const drawings = here("../../tests/drawings/");
for (const file of (await readdir(drawings)).filter((n) => n.endsWith(".pdf")).sort()) {
  const { all, without } = await said(join(drawings, file));
  // The note that the part went by, as the rules name it, is no longer one that nobody used.
  if (file === "01-plate.pdf") assert.deepEqual(without, [OWN["01-plate"][0]]);
  const right = OWN[file.replace(".pdf", "")];
  if (right) assert.deepEqual(all, right, file);
  for (const idle of ["SECTION A-A", "BY A SCRIPT", "SHEET 1 OF 1", "REV 3", "DIMENSIONS IN", '"NOTES:"']) assert.ok(!all.some((t) => t.includes(idle)), `${file}: ${idle}`);
}
console.log(`What stands on the sheet and is in no size: said on ${Object.values(known).filter(Boolean).length} sheets, and nothing on those that have nothing.`);
