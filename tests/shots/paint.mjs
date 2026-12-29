// Paints the made-up drawings of make.py as pictures of the screen, at 100, 150 and 200 dots per inch, with the built page in
// headless Chrome (#163). Usage: node tests/shots/paint.mjs <built page> <folder for the browser> <chrome> <folder with the PDFs> [folder for the pictures]
// Original code, no packages.

import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { painter, pngOf } from "../../web/tests/scan-hands.mjs";

const [from, to = from] = process.argv.slice(5);
export const DPI = [100, 150, 200];
const { paint, end } = await painter("shots");
try {
  for (const name of Object.keys(JSON.parse(await readFile(join(from, "truth.json"), "utf8")))) {
    for (const dpi of DPI) await writeFile(join(to, `${name}-${dpi}.png`), pngOf(await paint(join(from, `${name}.pdf`), "pdf", dpi)));
  }
} finally {
  await end();
}
