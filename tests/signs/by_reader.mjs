// What the page says to a PDF (#311): the page reads it with the Rust reader as WebAssembly (read-pdf.js, reader.bin, #303). same.py holds
// this against the example program of reader/, for a share of the tiny sheets. No rule of the reader is written again here.
// Usage: node tests/signs/by_reader.mjs <built page> <file.pdf>...   prints one line of JSON for each file. Original code, no packages.

import { readFileSync } from "node:fs";
import { pageReader } from "../../web/tests/pdf.mjs";

const [dir, ...files] = process.argv.slice(2);
const read = await pageReader(dir);
for (const file of files) {
  let said;
  try {
    const got = await read(readFileSync(file));
    const one = (s) => ({ kind: s.kind, about: s.about ?? null, text: s.text, value: s.value ?? null, count: s.count, reference: Boolean(s.reference), basic: Boolean(s.basic), tolerance: s.tolerance ?? null, hints: s.hints ?? [], look: Boolean(s.look) });
    said = { state: got.state, sizes: (got.sizes ?? []).map(one) };
  } catch (error) {
    said = { refused: String(error?.message ?? error) };
  }
  process.stdout.write(`${JSON.stringify(said)}\n`);
}
