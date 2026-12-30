// Reads a page of a PDF with the Rust reader (reader/page, as WebAssembly, #303). There are no rules here: the file goes in, and
// what the page shows comes out (reader/page/src/answer.rs). Original code.

const failed = (why) => ({ state: "failed", turn: 0, unit: null, scale: { state: "none" }, sizes: [], others: [], tell: [`This PDF was not read: ${why}.`], lines: null, projection: null });

// `reader`: reader.bin, compiled. `number`: the page, from 1. `shown`: {width, height} of the page as it is painted, when it is.
// Each call has a memory of its own, so what a broken file leaves in it cannot reach the next one.
export async function readPdf(reader, bytes, number, shown = null) {
  const all = (await WebAssembly.instantiate(reader, {})).exports;
  let got;
  try {
    const at = all.room(bytes.length) >>> 0; // first: it can move the memory
    new Uint8Array(all.memory.buffer, at, bytes.length).set(bytes);
    const length = all.read_page(number - 1) >>> 0;
    got = JSON.parse(new TextDecoder().decode(new Uint8Array(all.memory.buffer, all.said() >>> 0, length)));
  } catch (e) {
    // A trap: the file needs more memory than a drawing does, or it is broken in a way that the reader does not know.
    if (!(e instanceof WebAssembly.RuntimeError || e instanceof RangeError)) throw e;
    return failed("it is damaged, or it needs too much memory");
  }
  // All places are for a page of this size. On a page that is painted in another one they would lie beside the drawing.
  const same = (a, b) => Math.abs(a - b) < 0.5;
  if (shown && got.width && !(same(got.width, shown.width) && same(got.height, shown.height))) return failed("its page has another size for the reader than on the screen");
  return got;
}
