// What a row of letters on a scan says (#6). The text recognition reads the row; then each piece of ink has to be
// explained by a letter. Points and signs are known by their shape and place, because the recognition drops points and is
// just as sure without them. A piece that nothing explains becomes a letter that cannot be read. Original code.

import { holesIn, othersFor } from "./scan-digits.js";
import { through } from "./scan-picture.js";
import { circled } from "./symbols.js";

const SIZE = 34; // pixels of a capital letter in the picture for the text recognition
const PAD = 14;
export const UNKNOWN = "\ufffd";

// A row as it is read, from left to right: the place (u, v) on it is the place at(u, v) of the picture. `down`: letters on
// their side are read from above, level ones from the other end: the row stands on its head.
export function frameOf(word, down) {
  const { up, x0, y0, x1, y1 } = word;
  if (down && !up) return { w: x1 - x0 + 1, h: y1 - y0 + 1, at: (u, v) => [x1 - u, y1 - v], of: (p) => ({ u0: x1 - p.x1, u1: x1 - p.x0, v0: y1 - p.y1, v1: y1 - p.y0 }) };
  if (down) return { w: y1 - y0 + 1, h: x1 - x0 + 1, at: (u, v) => [x1 - v, y0 + u], of: (p) => ({ u0: p.y0 - y0, u1: p.y1 - y0, v0: x1 - p.x1, v1: x1 - p.x0 }) };
  if (up) return { w: y1 - y0 + 1, h: x1 - x0 + 1, at: (u, v) => [x0 + v, y1 - u], of: (p) => ({ u0: y1 - p.y1, u1: y1 - p.y0, v0: p.x0 - x0, v1: p.x1 - x0 }) };
  return { w: x1 - x0 + 1, h: y1 - y0 + 1, at: (u, v) => [x0 + u, y0 + v], of: (p) => ({ u0: p.x0 - x0, u1: p.x1 - x0, v0: p.y0 - y0, v1: p.y1 - y0 }) };
}

// The grey picture of this row alone, upright and in the right size. What belongs to other pieces is paper.
function cut(pic, id, items, frame, scale) {
  const ids = new Set(items.map((p) => p.id));
  const [w, h] = [frame.w + 4, frame.h + 4];
  const g = new Uint8Array(w * h).fill(255);
  for (let v = 0; v < h; v += 1) for (let u = 0; u < w; u += 1) {
    const [x, y] = frame.at(u - 2, v - 2);
    if (x < 1 || y < 1 || x >= pic.w - 1 || y >= pic.h - 1) continue;
    const i = y * pic.w + x;
    if (ids.has(id[i]) || ids.has(id[i - 1]) || ids.has(id[i + 1]) || ids.has(id[i - pic.w]) || ids.has(id[i + pic.w])) g[v * w + u] = pic.g[i];
  }
  const k = 1 / scale;
  return through({ w, h, g }, [k, 0, 0, k, -PAD * k, -PAD * k], Math.round(w * scale) + 2 * PAD, Math.round(h * scale) + 2 * PAD);
}

// Pieces above each other are one letter or sign: ±, :, %, i. {u0, u1, v0, v1, parts}.
function columnsOf(word, frame) {
  const out = [];
  for (const p of word.items.map((q) => ({ ...frame.of(q), p: q })).sort((a, b) => a.u0 - b.u0)) {
    const last = out.at(-1);
    const share = last ? Math.min(last.u1, p.u1) - p.u0 + 1 : 0;
    if (last && share > 0.5 * Math.min(p.u1 - p.u0 + 1, last.u1 - last.u0 + 1)) {
      last.parts.push(p);
      Object.assign(last, { u1: Math.max(last.u1, p.u1), v0: Math.min(last.v0, p.v0), v1: Math.max(last.v1, p.v1) });
    } else out.push({ ...p, parts: [p] });
  }
  // The two strokes of an inch sign.
  return out.filter((c, i) => {
    const next = out[i + 1];
    if (c.gone || !next || c.v1 > 0.55 * frame.h || next.v1 > 0.55 * frame.h || next.u0 - c.u1 > 0.3 * frame.h) return !c.gone;
    if ([c, next].some((o) => o.v1 - o.v0 < 1.4 * (o.u1 - o.u0) || o.v0 > 0.2 * frame.h)) return true;
    Object.assign(c, { u1: next.u1, v1: Math.max(c.v1, next.v1), parts: [...c.parts, ...next.parts], inch: true });
    next.gone = true;
    return true;
  });
}

// A round with a piece inside of it, as the M of a tolerance frame in its circle: the pieces inside, or null.
function ringed({ parts }) {
  if (parts.length < 2) return null;
  const [ring, ...rest] = [...parts].sort((a, b) => b.u1 - b.u0 - a.u1 + a.u0);
  const [w, h] = [ring.u1 - ring.u0, ring.v1 - ring.v0];
  return Math.abs(w - h) < 0.15 * h && rest.every((p) => p.u0 > ring.u0 && p.u1 < ring.u1 && p.v0 > ring.v0 && p.v1 < ring.v1) && rest.some((p) => p.v1 - p.v0 > 0.35 * h) ? rest : null;
}

// The ink of some pieces in the frame of the row, upright.
const pieceOf = (pic, id, frame, box, parts) => {
  const ids = new Set(parts.map(({ p }) => p.id));
  return { w: box.u1 - box.u0 + 1, h: box.v1 - box.v0 + 1, on: (x, y) => {
    const [a, b] = frame.at(box.u0 + x, box.v0 + y);
    return ids.has(id[b * pic.w + a]);
  } };
};

// The tall pieces of a row that are one letter each, from left to right, for a look at their shape alone.
export function piecesIn(pic, id, word, cap, down) {
  const frame = frameOf(word, down);
  return columnsOf(word, frame).filter((c) => c.parts.length === 1 && c.v1 - c.v0 > 0.5 * cap).map((c) => pieceOf(pic, id, frame, c, c.parts));
}

// A sign that is known by its shape alone, or null. `base` and `top`: where the letters of the row stand and end.
function signOf(col, piece, { base, top }) {
  if (col.inch) return '"';
  const cap = base - top;
  const [w, h] = [piece.w, piece.h];
  const middle = (col.v0 + col.v1) / 2;
  if (col.parts.length === 1) {
    if (w < 0.36 * cap && h < 0.36 * cap && w < 2.2 * h) {
      if (col.v1 > base - 0.2 * cap) return h > 1.5 * w || col.v1 > base + 0.12 * cap ? "," : ".";
      return null;
    }
    if (h < 0.22 * cap && w > 0.25 * cap && middle > top + 0.25 * cap && middle < base - 0.2 * cap) return "-";
    if (w < 0.55 * cap && h < 0.55 * cap && Math.abs(w - h) < 0.35 * w && col.v1 < top + 0.62 * cap && holesIn(piece).length === 1) return "°";
    if (w > 0.7 * cap && h > 0.85 * cap && w < 1.5 * h) {
      // Ø: a ring that a slanted stroke cuts into two holes, one up at the left, one down at the right.
      const holes = holesIn(piece);
      if (holes.length === 2) {
        const [a, b] = holes[0].x < holes[1].x ? holes : [holes[1], holes[0]];
        const like = Math.min(a.n, b.n) > 0.4 * Math.max(a.n, b.n);
        if (like && b.x - a.x > 0.12 * w && b.y - a.y > 0.01 * h) return "Ø";
      }
    }
    return plusMinus(piece, cap);
  }
  if (col.parts.length === 2) {
    const [a, b] = [...col.parts].sort((p, q) => p.v0 - q.v0);
    const flat = b.v1 - b.v0 < 0.25 * cap && b.u1 - b.u0 > 0.3 * cap;
    const cross = a.u1 - a.u0 > 0.3 * cap && a.v1 - a.v0 > 0.3 * cap && a.v1 - a.v0 < 0.95 * cap;
    if (flat && cross && b.v0 > a.v1 - 2 && h > 0.5 * cap) return "±";
    const dot = (p) => p.u1 - p.u0 < 0.36 * cap && p.v1 - p.v0 < 0.36 * cap;
    if (dot(a) && dot(b)) return ":";
  }
  return null;
}

// A plus that stands on its bar in one piece: two long rows of ink, and one long column.
function plusMinus(piece, cap) {
  const { w, h, on } = piece;
  if (w < 0.35 * cap || h < 0.55 * cap || h > 1.2 * cap || w > 1.1 * h) return null;
  const rows = Array.from({ length: h }, (_, y) => Array.from({ length: w }, (__, x) => on(x, y)).filter(Boolean).length > 0.8 * w);
  const bars = rows.map((v, y) => v && !rows[y - 1] && y).filter((y) => y !== false);
  if (bars.length !== 2 || bars[0] < 0.2 * h || bars[0] > 0.6 * h || bars[1] < 0.75 * h) return null;
  const thick = rows.filter(Boolean).length;
  const all = Array.from({ length: h }, (_, y) => Array.from({ length: w }, (__, x) => on(x, y)).filter(Boolean).length);
  return thick < 0.45 * h && Math.max(...all.slice(0, Math.max(1, bars[0] - 1))) < 0.5 * w ? "±" : null;
}

// Letters that stand for a digit when digits are beside them.
const MEANT = { O: "0", o: "0", Q: "0", D: "0", I: "1", l: "1", "|": "1", "!": "1", i: "1", Z: "2", z: "2", S: "5", s: "5", B: "8", g: "9", q: "9", A: "4", G: "6", b: "6", T: "7" };

// The sign of a letter in a circle, when it is one of a tolerance frame and clearly read.
const circledIn = (said) => (said.length === 1 && said[0].confidence >= 80 && circled(said[0].text)) || UNKNOWN;

// One straight stroke, as high as a letter.
const isStroke = (c, own) => c.parts.length === 1 && c.v1 - c.v0 > 0.7 * own && c.u1 - c.u0 < 0.36 * (c.v1 - c.v0);

const median = (list) => [...list].sort((a, b) => a - b)[list.length >> 1];

// {text, doubts: [{digit, others}], notes, sure, base, top}: `digit` counts the digits of the text from 0. null: no letters.
// stroke: it is one stroke and not read as a digit, perhaps with no text at all: scan-fraction.js knows whether it is a 1.
export function readRow(pic, id, word, cap, recognize, down = false) {
  const frame = frameOf(word, down);
  const cols = columnsOf(word, frame);
  if (word.framed) for (const c of cols) c.inner = ringed(c); // a cell of a tolerance frame (scan-frames.js)
  const high = cols.filter((c) => c.v1 - c.v0 > 0.5 * cap);
  const tall = high.some((c) => !c.inner) ? high.filter((c) => !c.inner) : high;
  if (!tall.length) return null;
  const line = { base: median(tall.map((c) => c.v1)), top: median(tall.map((c) => c.v0)) };
  const own = Math.max(6, line.base - line.top + 1);
  const scale = SIZE / own;
  const slim = cols.length === 1 && cols[0].parts.length === 1 && cols[0].u1 - cols[0].u0 < 0.36 * (cols[0].v1 - cols[0].v0);
  const nothing = slim ? { text: "", doubts: [], notes: [], sure: 0, frame, line, own, down, stroke: true } : null;
  // What is known by its shape and only confuses the recognition is not shown to it.
  for (const c of cols) c.sign = c.inner ? circledIn(recognize(cut(pic, id, c.inner.map(({ p }) => p), frame, scale))) : signOf(c, pieceOf(pic, id, frame, c, c.parts), line);
  const shown = cols.filter((c) => !c.inner && !["Ø", "±", "°", '"'].includes(c.sign)).flatMap((c) => c.parts.map(({ p }) => p));
  const symbols = recognize(cut(pic, id, shown, frame, scale)).map((s) => ({ ...s, u: ((s.x0 + s.x1) / 2 - PAD) / scale - 2 }));
  const free = new Set(symbols);
  for (const c of cols) {
    c.said = symbols.filter((s) => free.has(s) && s.u >= c.u0 - 0.12 * own && s.u <= c.u1 + 0.12 * own);
    for (const s of c.said) free.delete(s);
  }
  cols.forEach((c, i) => {
    // The I of a stroke can be recognized a little beside it, at the letter before or behind it (#84).
    if (isStroke(c, own) && !c.said.length) {
      const at = [[cols[i + 1], "shift"], [cols[i - 1], "pop"]].find(([o, end]) => o?.said.length > 1 && /^[Il|]$/.test(o.said.at(end === "pop" ? -1 : 0).text));
      if (at) c.said = [at[0].said[at[1]]()];
    }
  });
  for (const c of cols) {
    // A tall piece that the row did not explain, or explained by two letters without room for them, is shown alone.
    if (!c.sign && (!c.said.length || (c.said.length > 1 && c.u1 - c.u0 < 0.85 * own)) && c.v1 - c.v0 > 0.5 * own) c.said = recognize(cut(pic, id, c.parts.map(({ p }) => p), frame, scale)).slice(0, 1).map((s) => ({ ...s, single: true }));
  }
  if (!cols.some((c) => c.said.length)) return nothing;
  const list = [];
  cols.forEach((c, i) => {
    const gap = i ? c.u0 - cols[i - 1].u1 - 1 : 0;
    // A 1 has more room beside it than other digits.
    const slim = i && cols[i - 1].u1 - cols[i - 1].u0 < 0.45 * own && cols[i - 1].v1 - cols[i - 1].v0 > 0.7 * own;
    if (gap > (slim ? 0.62 : 0.45) * own) list.push({ t: " ", gap: gap / own });
    if (c.sign) list.push({ t: c.sign, c, by: "shape" });
    else if (c.said.length) c.said.forEach((s) => list.push({ t: s.text, c, alone: c.said.length === 1, single: s.single }));
    else if (c.v1 - c.v0 > 0.3 * own || c.u1 - c.u0 > 0.3 * own) list.push({ t: UNKNOWN, c });
  });
  const notes = [];
  // A letter between digits is a digit that was misread. So is one beside a point.
  const digitAt = (k) => /[\d.,±°Ø]/.test(list[k]?.t ?? "");
  const digits = list.filter(({ t }) => /\d/.test(t)).length;
  const letters = list.filter(({ t }) => /[A-Za-z|!]/.test(t)).length;
  list.forEach((x, k) => {
    // I.43 DIA begins with a 1.
    if (/[Il|!]/.test(x.t) && list[k + 1]?.t === "." && /\d/.test(list[k + 2]?.t ?? "") && !/[A-Za-z]/.test(list[k - 1]?.t ?? "")) {
      x.was = x.t;
      x.t = "1";
    }
    if (!MEANT[x.t] || !(digits >= letters || digitAt(k + 1) && digitAt(k - 1)) || !(digitAt(k - 1) || digitAt(k + 1))) return;
    // 6B, 12R, 4X, H7 and g6 are no numbers with a wrong letter in them.
    if (!/[OoIl|!]/.test(x.t) && !(digitAt(k - 1) && digitAt(k + 1))) return;
    x.was = x.t;
    x.t = MEANT[x.t];
  });
  // A stroke at a capital letter, and at no digit, is an I: |NCHES (#84).
  const capitalAt = (k) => /^[A-Z]$/.test(list[k]?.t ?? "");
  list.forEach((x, k) => {
    if (["|", UNKNOWN].includes(x.t) && isStroke(x.c, own) && (capitalAt(k - 1) || capitalAt(k + 1)) && !digitAt(k - 1) && !digitAt(k + 1)) x.t = "I";
  });
  const doubts = [];
  let n = 0;
  for (const x of list) {
    if (!/^\d$/.test(x.t)) continue;
    if (x.was) doubts.push({ digit: n, others: [], was: x.was });
    if (x.alone && x.c.parts.length === 1) {
      const { others, wrong } = othersFor(pieceOf(pic, id, frame, x.c, x.c.parts), x.t);
      if (others.length || wrong || x.single) doubts.push({ digit: n, others });
    } else doubts.push({ digit: n, others: [], touching: true });
    n += 1;
  }
  if (free.size) notes.push("More letters were recognized here than there are pieces of ink.");
  const spaced = list.find((x, k) => x.t === " " && x.gap < 0.7 && /\d/.test(list[k - 1]?.t ?? "") && /\d/.test(list[k + 1]?.t ?? ""));
  if (spaced) notes.push("It is not clear whether there is a space between two of these digits.");
  const text = list.map(({ t }) => t).join("").replace(/ {2,}/g, " ").trim();
  const said = symbols.filter((s) => s.text.trim());
  const sure = said.length ? said.reduce((a, s) => a + s.confidence, 0) / said.length / 100 : 0;
  // Junk: what looks like a letter in the corner of two dashes.
  if (!text || (!/[\dA-Za-z]/.test(text))) return nothing;
  return { text, doubts, notes, sure, frame, line, own, down, stroke: slim && !/\d/.test(text) };
}
