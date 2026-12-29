// Opens and paints the drawing, in a worker of its own (#2): a PDF with pdf.js (Mozilla, Apache-2.0,
// its public API), a picture with the browser. A drawing is hostile input: when it takes too long,
// the page ends this worker (engine.js) and stays alive. No scripts of a PDF run: the part of pdf.js
// that could run them is not in the page. Original code.

let limits;
let pdfjs = null;
let reader = null; // content.js, linework.js and read.js
let pictures = null; // pictures.js
let data = null; // of pdf.js: name -> bytes
let open = null; // {kind, bytes, doc, page, turning, picture, task}; page: the last one that was shown

// pdf.js leaves out what it cannot draw and only warns. The person has to know it (AGENTS.md, no silent
// guess), so the worker listens to these warnings.
const LEFT_OUT = /Image exceeded|Image dimensions|Unable to decode|Dependent image|Invalid stream|Skipping invalid|ignoring (?:XObject|Shading|shading|pattern|errors|annotation|ExtGState|sub-stream|the rest|character|\S+ glyph)/;
let leftOut = false;
console.warn = (message) => {
  leftOut ||= LEFT_OUT.test(String(message));
};

class Plain extends Error {} // a message for the person

const canvas = (w, h) => new OffscreenCanvas(Math.max(1, Math.round(w)), Math.max(1, Math.round(h)));

class CanvasFactory {
  create(w, h) {
    const c = canvas(w, h);
    return { canvas: c, context: c.getContext("2d") };
  }
  reset(entry, w, h) {
    entry.canvas.width = w;
    entry.canvas.height = h;
  }
  destroy(entry) {
    entry.canvas.width = 0;
    entry.canvas.height = 0;
  }
}
// Color filters need a document, which a worker does not have; the drawing is painted without them.
class FilterFactory {
  addFilter() { return "none"; }
  addHCMFilter() { return "none"; }
  addAlphaFilter() { return "none"; }
  addLuminosityFilter() { return "none"; }
  addKnockoutFilter() { return "none"; }
  addHighlightHCMFilter() { return "none"; }
  destroy() {}
}
// Fonts, character maps and decoders come from the file that the page has loaded, never from the net.
class BinaryDataFactory {
  async fetch({ kind, filename }) {
    const folder = { cMapUrl: "cmaps/", standardFontDataUrl: "standard_fonts/", wasmUrl: "wasm/" }[kind];
    // For Helvetica and Arial pdf.js asks for its Liberation Sans, which is not in this page (GPL,
    // web/vendor.py). Arimo has the same widths; slanted letters are drawn upright.
    const name = filename.replace(/^LiberationSans-(Bold)?.*$/, (_, bold) => `Arimo-${bold ?? "Regular"}.ttf`);
    const found = data.get(folder + name);
    if (!found) throw new Error(`${filename} is not in this page`);
    return found.slice();
  }
}

function unpack(buffer) {
  const n = new DataView(buffer).getUint32(0, true);
  const index = JSON.parse(new TextDecoder().decode(new Uint8Array(buffer, 4, n)));
  return new Map(Object.entries(index).map(([name, [at, length]]) => [name, new Uint8Array(buffer, 4 + n + at, length)]));
}

async function init({ scripts, engine, limits: l }) {
  limits = l;
  data = unpack(engine);
  await import(scripts.worker); // pdf.js then does its reading in this same worker
  pdfjs = await import(scripts.main);
  reader = { ...(await import(scripts.content)), ...(await import(scripts.lines)), ...(await import(scripts.read)) };
  pictures = await import(scripts.pictures);
}

async function openPdf() {
  open.doc = await pdfjs.getDocument({
    data: open.bytes,
    maxImageSize: limits.pixels,
    disableFontFace: true, // letters are drawn as shapes; no font of a file reaches the browser
    useSystemFonts: false,
    useWorkerFetch: false,
    enableXfa: false,
    disableWorkerRendering: true,
    cMapUrl: "cmaps/",
    standardFontDataUrl: "standard_fonts/",
    wasmUrl: "wasm/",
    CanvasFactory,
    FilterFactory,
    BinaryDataFactory,
    verbosity: 1, // warnings
  }).promise;
}

// The largest picture of w x h that stays in memory for the whole page.
const reduce = (w, h) => Math.min(1, limits.side / Math.max(w, h), Math.sqrt(limits.base / (w * h)));

function fits(w, h) {
  if (w * h > limits.pixels) {
    throw new Plain(`This picture is too large: ${w} x ${h} pixels. The page opens up to ${Math.floor(limits.pixels / 1e6)} million pixels. Save it smaller and try again.`);
  }
  if (Math.max(w, h) > limits.long) throw new Plain(`This picture is too long: ${w} x ${h} pixels. The page opens up to ${limits.long} on a side. Cut it and try again.`);
}

async function openPicture() {
  const { kind, bytes } = open;
  const name = pictures.NAMES[kind];
  const [w, h] = pictures.sizeOf(kind, bytes) ?? [];
  if (!w || !h) throw new Plain(`This ${name} picture is damaged.`);
  fits(w, h);
  try {
    open.picture = await createImageBitmap(new Blob([bytes], { type: `image/${kind}` }));
  } catch {
    if (["heic", "avif"].includes(kind)) {
      throw new Plain(`Your browser cannot show this ${name} picture. Open it in a program that shows it and save or export it there as PNG or JPEG, or take a screenshot of it and paste that here.`);
    }
    throw new Plain("This picture is damaged, or your browser cannot open it. Open it in a picture program, save it again as PNG and try that.");
  }
  fits(open.picture.width, open.picture.height); // what the file said may not be true
}

const hex = (buffer) => [...new Uint8Array(buffer)].map((x) => x.toString(16).padStart(2, "0")).join("");

async function start({ bytes, kind }) {
  open = { bytes: new Uint8Array(bytes), kind, doc: null, page: null, turning: false, picture: null, task: null };
  const sha256 = hex(await crypto.subtle.digest("SHA-256", open.bytes));
  if (kind === "pdf") await openPdf();
  else await openPicture();
  const pages = open.doc?.numPages ?? 1;
  if (pages > limits.pages) {
    throw new Plain(`This PDF has ${pages} pages. The page opens up to ${limits.pages}. Save the page with your drawing as a PDF of its own and try that.`);
  }
  return { sha256, kind, pages, several: Boolean(open.picture) && pictures.several(kind, open.bytes) };
}

async function paint(c, matrix, sheet = open.page, keep = false) {
  // Painted here and now, not later by the browser for the whole page: only so can the page stop it.
  const context = c.getContext("2d", { alpha: false, willReadFrequently: true });
  context.fillStyle = "#fff";
  context.fillRect(0, 0, c.width, c.height);
  if (open.picture) {
    context.setTransform(...matrix);
    context.imageSmoothingQuality = "high";
    context.drawImage(open.picture, 0, 0);
  } else {
    open.task?.cancel();
    const task = sheet.render({ canvas: null, canvasContext: context, viewport: sheet.getViewport({ scale: 1 }), transform: matrix });
    open.task = task;
    await task.promise.finally(() => { if (open.task === task) open.task = null; });
  }
  context.getImageData(0, 0, 1, 1); // waits until all of it is painted
  return keep ? null : c.transferToImageBitmap();
}

// A page that is refused does not become the open one: the page before it is still on the screen.
async function page({ number }) {
  open.turning = true;
  try {
    return await turnTo(number);
  } finally {
    open.turning = false;
  }
}

async function turnTo(number) {
  let sheet = null;
  let [width, height] = [open.picture?.width, open.picture?.height];
  let scale = open.picture ? reduce(width, height) : 0;
  if (!open.picture) {
    leftOut = false;
    sheet = await open.doc.getPage(number);
    ({ width, height } = sheet.getViewport({ scale: 1 }));
    if (!(width >= 1 && height >= 1 && width <= limits.points && height <= limits.points)) {
      throw new Plain("This page of the PDF has a size that cannot be right.");
    }
    scale = Math.min(limits.side / Math.max(width, height), Math.sqrt(limits.base / (width * height)));
  }
  const bitmap = await paint(canvas(width * scale, height * scale), [scale, 0, 0, scale, 0, 0], sheet);
  open.page = sheet;
  return { width, height, unit: open.picture ? "px" : "pt", bitmap, incomplete: leftOut, sharp: !open.picture || scale < 1 };
}

// The part of the page that is on the screen, as sharp as the screen is; null when a newer one came.
async function detail({ matrix, width, height }) {
  if (open.turning) return null; // it would stop the painting of the new page
  try {
    return await paint(canvas(width, height), matrix);
  } catch (e) {
    if (e.name === "RenderingCancelledException") return null;
    throw e;
  }
}

// What the open page says by itself (#5, #6): the texts and lines of a PDF, put together by read.js.
async function read() {
  if (!open.page) return { state: "picture", sizes: [], others: [], scale: { state: "none" }, unit: null, turn: 0, tell: [] };
  const { width, height } = open.page.getViewport({ scale: 1 });
  const layers = await open.doc.getOptionalContentConfig();
  const found = await reader.content(open.page, pdfjs.OPS, layers);
  const result = reader.readPage(found, { width, height });
  // For the plugin (#7). Without them the page still does all of its own work.
  const lines = result.state === "read" ? await reader.linework(open.page, pdfjs.OPS, layers).catch(() => null) : null;
  return { ...result, lines, projection: reader.projection(found.texts) };
}

let recognize = null;
// The same for a page that is only a picture (#5, #6): its picture in grey, read by scan.js.
async function scan({ scripts, letters, quarter }) {
  const { greyOf, MOST_PIXELS } = await import(scripts.picture);
  const { readScan } = await import(scripts.scan);
  if (!recognize) {
    const files = unpack(letters);
    const plain = new Blob([files.get("eng.traineddata.gz")]).stream().pipeThrough(new DecompressionStream("gzip"));
    const language = new Uint8Array(await new Response(plain).arrayBuffer());
    recognize = await (await import(scripts.ocr)).startOcr((await import(scripts.core)).default, files.get("core.wasm"), language);
  }
  const { width, height } = open.picture ?? open.page.getViewport({ scale: 1 });
  const scale = Math.min(open.picture ? 1 : 300 / 72, Math.sqrt(MOST_PIXELS / (width * height)));
  const c = canvas(width * scale, height * scale);
  await paint(c, [scale, 0, 0, scale, 0, 0], open.page, true);
  const { data: rgba } = c.getContext("2d").getImageData(0, 0, c.width, c.height);
  let seen = null;
  const result = readScan(greyOf(rgba, c.width, c.height), { width, height, unit: open.picture ? "px" : "pt" }, recognize, quarter, (found) => { seen = found; });
  // Only a picture of its own can be a flat outline that is taken as a whole (#31); all of it stays by hand when that fails.
  if (!open.picture || !seen) return result;
  const { readFlat } = await import(scripts.flat);
  try {
    const flat = readFlat(result, seen);
    // An outline that is taken as a whole has a way of its own to the part.
    return { ...result, flat, lines: flat.state === "outline" ? null : result.lines };
  } catch {
    return { ...result, flat: { state: "none", why: "failed" } };
  }
}

const words = (e) => {
  if (e instanceof Plain) return e.message;
  if (e.name === "PasswordException") return "This PDF is locked with a password. Save a copy without the password and try that.";
  if (open?.kind === "pdf") return "This PDF is damaged and cannot be opened. Print it to a new PDF, or take a picture of the page, and try that.";
  return "This drawing cannot be shown here. Save it again as PNG or PDF and try that.";
};

self.onmessage = async ({ data: { id, call, args } }) => {
  try {
    const result = await { init, start, page, detail, read, scan }[call](args);
    const bitmap = result instanceof ImageBitmap ? result : result?.bitmap;
    self.postMessage({ id, result }, bitmap ? [bitmap] : []);
  } catch (e) {
    self.postMessage({ id, error: words(e), cause: String(e?.message ?? e).slice(0, 200) });
  }
};
