// Reads a PDF in Node: as the page does it, with the Rust reader (read-pdf.js and reader.bin, #303), or as it did before, for the
// tests that compare both and for those of the rules that scans still need (read.js). Original code, no packages.

import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { content } from "./old-reader/content.js";
import { linework } from "./old-reader/linework.js";

const loader = (dir) => (name) => import(pathToFileURL(resolve(dir, name)).href);

// `dir`: the built page. Gives (bytes, number of the page from 1) -> what the page gets.
export async function pageReader(dir) {
  const { readPdf } = await loader(dir)("read-pdf.js");
  const reader = await WebAssembly.compile(await readFile(resolve(dir, "reader.bin")));
  return (bytes, number = 1) => readPdf(reader, new Uint8Array(bytes), number);
}

// The reader before #303: the texts and lines come from pdf.js. Gives (bytes, number) -> {found, width, height, pages, read, lines};
// read(): the sizes from what was found.
export async function oldReader(dir) {
  const load = loader(dir);
  const warn = console.warn;
  console.warn = () => {}; // pdf.js misses the canvas of a browser, which reading does not need
  const pdfjs = await load("pdf.min.mjs");
  console.warn = warn;
  pdfjs.GlobalWorkerOptions.workerSrc = pathToFileURL(resolve(dir, "pdf.worker.min.mjs")).href;
  const { readPage } = await load("read.js");
  return async (bytes, number = 1, lined = false) => {
    const doc = await pdfjs.getDocument({ data: new Uint8Array(bytes), verbosity: 0 }).promise;
    try {
      const page = await doc.getPage(number);
      const { width, height } = page.getViewport({ scale: 1 });
      const layers = await doc.getOptionalContentConfig();
      const found = await content(page, pdfjs.OPS, layers);
      const lines = lined ? await linework(page, pdfjs.OPS, layers) : null;
      return { found, width, height, pages: doc.numPages, lines, read: () => readPage(found, { width, height }) };
    } finally {
      await doc.loadingTask.destroy();
    }
  };
}
