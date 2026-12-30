// Reads PDFs with the reader of the page (read-pdf.js and reader.bin, #303) and writes what it found as JSON, one line for
// each file. It gets nothing but the PDF. For the builder it has the lines of the sheet, apart by their kind. Original code.
// Usage: node tools/roundtrip/read.mjs <built page> <pdf>...

import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [built, ...files] = process.argv.slice(2);
const { readPdf } = await import(pathToFileURL(resolve(built, "read-pdf.js")).href);
const reader = await WebAssembly.compile(await readFile(join(built, "reader.bin")));

// The kinds of lines as the builder takes them. `more`: there are more kinds or lines than a file may hold.
const forBuilder = (kinds) => ({
  drawn: (kinds ?? []).map(({ width, dash, lines, arcs }) => ({
    width,
    chain: dash === "chain",
    lines: lines.map(([x, y, u, v]) => [[x, y], [u, v], dash !== "none"]),
    arcs: arcs.map(([x, y, radius, from, sweep]) => ({ centre: [x, y], radius, from, sweep, dash: dash !== "none" })),
  })),
  more: !kinds,
});

for (const file of files) {
  let out;
  try {
    const { lines, projection, width, height, ...read } = await readPdf(reader, new Uint8Array(await readFile(file)), 1);
    out = { page: { width, height }, read, ...forBuilder(lines), projection };
  } catch (error) {
    out = { error: String(error?.message ?? error) };
  }
  process.stdout.write(`${JSON.stringify(out)}\n`);
}
