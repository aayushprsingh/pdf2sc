// The lines of a PDF page apart by their kind (width; whole, dashed or a chain of long and short dashes), and which
// projection its texts name (#7). They go into the file of docs/format.md, so that the plugin can build the part. The
// kinds follow the graphics state of the PDF format (ISO 32000-1, 8.4), through the public API of pdf.js. Original code.

import { content } from "./content.js";

const MOST_KINDS = 20;
const FARTHEST = 1e6; // a place, and a radius
const WIDEST = 1e5; // a pen
export const MOST_LINES = 8000; // lines and arcs in one file (docs/format.md)

// Of the lengths of the dashes, in turn with those of the gaps.
const dashOf = (list) => (!list?.length ? "none" : new Set([...list].filter((_, k) => k % 2 === 0).map((x) => Math.round(x * 100))).size > 1 ? "chain" : "dash");

// The kind of each path of an operator list, by its index.
function kinds({ fnArray, argsArray }, OPS) {
  const out = new Map();
  const stack = [];
  let state = { scale: 1, width: 1, dash: "none" };
  const grow = (m) => { state.scale *= Math.sqrt(Math.abs(m[0] * m[3] - m[1] * m[2])); };
  for (const [i, op] of fnArray.entries()) {
    const args = argsArray[i];
    if (op === OPS.save || op === OPS.paintFormXObjectBegin) {
      stack.push({ ...state });
      if (op === OPS.paintFormXObjectBegin && args[0]) grow(args[0]);
    } else if (op === OPS.restore || op === OPS.paintFormXObjectEnd) state = stack.pop() ?? state;
    else if (op === OPS.transform) grow(args);
    else if (op === OPS.setLineWidth) [state.width] = args;
    else if (op === OPS.setDash) state.dash = dashOf(args[0]);
    else if (op === OPS.setGState) {
      for (const [key, value] of args[0]) {
        if (key === "LW") state.width = value;
        if (key === "D") state.dash = dashOf(value?.[0]);
      }
    }
    if (op === OPS.constructPath) out.set(i, `${Math.round(state.width * state.scale * 100) / 100} ${state.dash}`);
  }
  return out;
}

const round = (digits) => (n) => Math.round(n * 10 ** digits) / 10 ** digits || 0;
const [place, turn] = [round(3), round(5)];

const fits = ({ width, lines, arcs }) => width >= 0 && width <= WIDEST && [...lines, ...arcs].every((l) => l.every((n) => Math.abs(n) <= FARTHEST));

// drawing.lines of the file, or null when a file cannot hold them all (docs/format.md): too many kinds or lines, or one
// that is too far away or too wide. Some of them alone would be another drawing.
export async function linework(page, OPS, layers) {
  const list = await page.getOperatorList();
  const kind = kinds(list, OPS);
  const every = [...new Set(kind.values())].sort((a, b) => parseFloat(b) - parseFloat(a));
  if (every.length > MOST_KINDS) return null;
  const out = [];
  let n = 0;
  for (const one of every) {
    const keep = list.fnArray.map((_, i) => !kind.has(i) || kind.get(i) === one);
    const part = { fnArray: list.fnArray.filter((_, i) => keep[i]), argsArray: list.argsArray.filter((_, i) => keep[i]) };
    const only = { getViewport: (o) => page.getViewport(o), getOperatorList: async () => part, getTextContent: async () => ({ items: [] }), getAnnotations: async () => [] };
    const { lines, arcs, tooMuch } = await content(only, OPS, layers);
    n += lines.length + arcs.length;
    if (tooMuch || n > MOST_LINES) return null;
    const [width, dash] = one.split(" ");
    if (lines.length || arcs.length) {
      out.push({
        width: Number(width),
        dash,
        lines: lines.map(([a, b]) => [...a, ...b].map(place)),
        arcs: arcs.map(({ centre, radius, from, sweep }) => [...[...centre, radius].map(place), ...[from, sweep].map(turn)]),
      });
    }
  }
  return out.length && out.every(fits) ? out : null;
}
