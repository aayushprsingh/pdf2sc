// Loads what the page needs to open a drawing, once, and keeps the worker that does it (#2). After the
// loading the page gives up its own right to make a request: a second security policy, which nothing
// can take back, and which the worker inherits (W3C Content Security Policy Level 3: a further
// policy can only add limits, and a worker from a blob: address has the policy of its page).
// Original code.

import { kindOf } from "./pictures.js";
import { bring } from "./rules.js";

const MB = 1024 * 1024;
export const LIMITS = {
  bytes: 32 * MB, // of a file
  pages: 100, // of a PDF
  pixels: 64e6, // of a picture, also of one inside a PDF
  long: 100_000, // pixels of a side of a picture: a longer one is in no file (docs/format.md)
  points: 20_000, // of a side of a PDF page, 1/72 inch each
  base: 12e6, // pixels of the page's own picture of a page
  side: 6000,
};
const SECONDS = { init: 60, start: 30, page: 30, detail: 20, read: 20, scan: 120 };
// The modules that read a page, each after the ones that it imports.
const READING = ["geometry.js", "values.js", "read-near.js", "symbols.js", "read-box.js", "read-circled.js", "read-arcs.js", "read-brackets.js", "read-level.js", "read-limits.js", "read-slanted.js", "read-one-side.js", "read-twice.js", "read-twin.js", "read-words.js", "read-texts.js", "read-unit.js", "read-callouts.js", "read-count.js", "read-times.js", "read-lines.js", "read-frames.js", "read-signs.js", "read-parts.js", "read-balloons.js", "read-sheet.js", "read-drawn.js", "read-own.js", "read-join.js", "read-depth.js", "read-bare.js", "read-none.js", "read-notes.js", "read-beside.js", "read-limited.js", "read-agree.js", "read-general.js", "read-title.js", "read.js", "read-pdf.js", "scan-picture.js", "scan-shade.js", "scan-cut.js", "scan-words.js", "scan-thin.js", "scan-lines.js", "scan-exact.js", "scan-arrows.js", "scan-digits.js", "scan-letters.js", "scan-frames.js", "scan-two.js", "scan-ocr.js", "scan-beside.js", "scan-crop.js", "scan-fraction.js", "scan-doubt.js", "scan-way.js", "scan-work.js", "scan-best.js", "scan.js", "flat-sum.js", "flat-holes.js", "flat-edges.js", "flat-more.js", "flat-solve.js", "flat.js", "pictures.js"];

let assets = null;
let worker = null;
let calls = new Map();
let last = 0;

// Resolves to the example drawing.
export async function load() {
  const get = async (name, read) => {
    const answer = await fetch(name);
    if (!answer.ok) throw new Error(`${name}: ${answer.status}`);
    return answer[read]();
  };
  // Without the rules of the plugin the page works, and says that it cannot know what the plugin builds.
  const rules = Promise.all([get("rules.bin", "arrayBuffer"), get("rules-worker.js", "text")]).catch(() => []);
  const [own, main, painter, engine, reader, example, core, letters] = await Promise.all([
    get("drawing-worker.js", "text"), get("pdf.min.mjs", "text"), get("pdf.worker.min.mjs", "text"), get("engine.bin", "arrayBuffer"), get("reader.bin", "arrayBuffer"), get("example.pdf", "blob"),
    get("tesseract-core.mjs", "text"), get("letters.bin", "arrayBuffer"),
  ]);
  const address = (text) => URL.createObjectURL(new Blob([text], { type: "text/javascript" }));
  // A module from a blob: address cannot name its neighbors: their names become their addresses.
  const texts = await Promise.all(READING.map((name) => get(name, "text")));
  const at = {};
  const plain = (name) => name.replace(/\?.*$/, "");
  // By the plain name and by the one with the version (web/stamp.py).
  READING.forEach((name, i) => { at[name] = at[plain(name)] = address(texts[i].replace(/(from ")\.\/([^"?]+)[^"]*(?=")/g, (_, from, other) => from + at[other])); });
  const [bytes, asks] = await rules; // before the page gives up its right to make a request
  bring(bytes, asks && address(asks));
  assets = { own: address(own), scripts: { main: address(main), worker: address(painter), read: at["read-pdf.js"], pictures: at["pictures.js"] }, engine,
    reader: await WebAssembly.compile(reader), // once: each worker gets it ready to run
    // The core is a plain script. As a module it has to say what it gives.
    scan: { scripts: { scan: at["scan.js"], flat: at["flat.js"], ocr: at["scan-ocr.js"], picture: at["scan-picture.js"], core: address(`${core}\nexport default TesseractCore;`) }, letters } };
  return example;
}

export function lock() {
  const policy = document.createElement("meta");
  policy.httpEquiv = "Content-Security-Policy";
  policy.content = "connect-src 'none'";
  document.head.append(policy);
}

export function stop(reason = "Stopped.") {
  worker?.terminate();
  worker = null;
  for (const { fail } of calls.values()) fail(new Error(reason));
  calls = new Map();
}

const LATE = {
  page: "This drawing takes too long to open, so the page stopped it. Save the page with your drawing as a PNG picture and try that.",
  read: "This page takes too long to read.",
  scan: "It took too long, so the page stopped.",
};

function call(name, args, transfer = []) {
  return new Promise((ok, fail) => {
    last += 1;
    const id = last;
    const late = setTimeout(() => stop(LATE[name] ?? LATE.page), SECONDS[name] * 1000);
    const end = (f) => (x) => {
      clearTimeout(late);
      f(x);
    };
    calls.set(id, { ok: end(ok), fail: end(fail) });
    worker.postMessage({ id, call: name, args }, transfer);
  });
}

function begin() {
  stop();
  worker = new Worker(assets.own, { type: "module" });
  const mine = worker;
  worker.onmessage = ({ data: { id, result, error, cause } }) => {
    const waiting = calls.get(id);
    if (mine !== worker || !waiting) return;
    calls.delete(id);
    if (error) waiting.fail(new Error(error, { cause }));
    else waiting.ok(result);
  };
  worker.onerror = () => {
    if (mine === worker) stop("This drawing cannot be opened here. Your browser may be too old: please update it, or try another one.");
  };
  return call("init", { scripts: assets.scripts, engine: assets.engine, reader: assets.reader, limits: LIMITS });
}

export const running = () => worker !== null;

// Opens a drawing in a fresh worker: {sha256, kind, pages, several}.
export async function openDrawing(blob, kind) {
  await begin();
  const bytes = await blob.arrayBuffer();
  return call("start", { bytes, kind }, [bytes]);
}

export const openPage = (number) => call("page", { number });
export const readPage = () => call("read", {});
// The same from the picture of the page (scan.js), with the text recognition. `quarter`: how a person has turned it.
export const readScan = (quarter = null) => call("scan", { ...assets.scan, quarter });
export const openDetail = (matrix, width, height) => call("detail", { matrix, width, height });

const starts = (b, ...bytes) => bytes.every((x, i) => b[i] === x);
const word = (b, at, s) => [...s].every((c, i) => b[at + i] === c.charCodeAt(0));

// What a file is, by its first bytes, not by its name: {kind} or {error}.
export async function sniff(file) {
  if (!file.size) return { error: "This file is empty." };
  const b = new Uint8Array(await file.slice(0, 1024).arrayBuffer());
  const text = new TextDecoder("latin1").decode(b);
  if (/^(?:ï»¿)?\s*\{/.test(text)) return { kind: "work", holds: /^[^{]*\{\s*"format"\s*:\s*"pdf2sc-work"/.test(text) };
  if (file.size > LIMITS.bytes) {
    return { error: `This file has ${Math.ceil(file.size / MB)} MB. The page opens up to ${LIMITS.bytes / MB} MB. Save only the page with your drawing, or save it smaller, and try again.` };
  }
  if (text.includes("%PDF-")) return { kind: "pdf" };
  const kind = kindOf(b);
  if (kind) return { kind };
  const other = (name) => ({ error: `This is a ${name} file. The page opens PDF files and pictures. Save your drawing as PDF, PNG or JPEG and try again.` });
  if (starts(b, 0x49, 0x49, 0x2a, 0) || starts(b, 0x4d, 0x4d, 0, 0x2a)) return other("TIFF");
  if (word(b, 4, "ftyp")) return other("video");
  if (word(b, 0, "AC10")) return other("DWG");
  return { error: "This is not a PDF, and no picture that the page knows. Save your drawing as PDF, PNG or JPEG and try again." };
}
