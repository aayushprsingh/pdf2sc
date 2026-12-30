// Writes the file of docs/format.md for each PDF, with the modules of the built page itself: what a person saves who
// has confirmed each size that is joined to its lines and does not contradict them. For the tests of the plugin (#7).
// Original code. Usage: node tools/roundtrip/pagefile.mjs <built page> <out folder> <pdf>...

import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [built, out, ...files] = process.argv.slice(2);
const load = (path, version = "") => import(pathToFileURL(resolve(path)).href + version);
// By the address with the version that the modules use for each other (web/stamp.py).
const version = (await readFile(join(built, "proposals.js"), "utf8")).match(/work\.js(\?[^"]*)?"/)[1] ?? "";
const names = ["read-pdf.js", "proposals.js", "filled-in.js", "work.js", "judge.js", "check.js", "schema.js"];
const [{ readPdf }, { propose }, { setUnit }, { app, newWork }, { agrees }, { problems, write }, { default: schemas }] = await Promise.all(names.map((name) => load(join(built, name), version)));
const reader = await WebAssembly.compile(await readFile(join(built, "reader.bin")));

await mkdir(out, { recursive: true });
for (const file of files) {
  const bytes = await readFile(file);
  const sha256 = createHash("sha256").update(bytes).digest("hex");
  const result = await readPdf(reader, new Uint8Array(bytes), 1);
  const { width, height } = result;
  const work = newWork({ sha256, kind: "pdf", pages: 1 }, 1, { width, height, unit: "pt" });
  app.work = work;
  propose(work, result);
  const said = work.drawing.unit_from !== "drawing";
  if (said) { // the page has filled one in and asks for a look, and the person says mm
    setUnit(work, "mm");
    work.drawing.unit_from = "person";
  }
  // A key is random on the page. Here it is made from the place in the list, so that a file written again is the same.
  for (const [i, d] of work.dimensions.entries()) {
    d.key = (i + 1).toString(16).padStart(16, "0");
    d.confirmed = d.kind === "note" || (d.points.length > 0 && agrees(d, work.drawing) !== false);
  }
  const wrong = problems(work, schemas);
  if (wrong.length) throw new Error(`${basename(file)}: ${wrong[0]}`);
  const name = `${basename(file, ".pdf")}.pdf2sc.json`;
  await writeFile(join(out, name), write(work));
  const n = (work.drawing.lines ?? []).reduce((sum, l) => sum + l.lines.length + l.arcs.length, 0);
  console.log(`${name}: ${work.dimensions.filter((d) => d.confirmed).length} of ${work.dimensions.length} confirmed, scale ${result.scale.state}, projection ${work.drawing.projection}, ${n} lines${said ? ", the person said mm" : ""}`);
}
