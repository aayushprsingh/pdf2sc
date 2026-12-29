// Cuts the long level and upright lines out of a clean picture before its letters are looked for (#163): a letter that a
// line touches or crosses hangs together with it, and was lost with it. Where ink goes on at both sides of the line, a
// stroke of a letter runs through it and stays. Run lengths, a textbook method. Original code.

import { pieces } from "./scan-picture.js";

const LONG = 2.6; // of the height of a letter: no stroke of a letter or a bracket is as long
const THICK = 0.45; // a thicker one is no line
const STROKE = 0.55; // the widest stroke of a letter, where it lies along the line

// Marks the runs of ink along one way that are long and thin. `step`, `across`: to the next pixel along and across.
function runsOf(b, mark, { long, wide, step, across }, least, most) {
  for (let v = 0; v < wide; v += 1) for (let u = 0; u < long; u += 1) {
    let i = v * across + u * step;
    if (!b[i]) continue;
    const from = i;
    while (u < long && b[i]) {
      i += step;
      u += 1;
    }
    if ((i - from) / step >= least) for (let k = from; k < i; k += step) mark[k] = 1;
  }
  // Runs above each other that are thicker than a line are an area.
  for (let u = 0; u < long; u += 1) for (let v = 0; v < wide; v += 1) {
    let i = v * across + u * step;
    if (!mark[i]) continue;
    const from = i;
    while (v < wide && mark[i]) {
      i += across;
      v += 1;
    }
    if ((i - from) / across > most) for (let k = from; k < i; k += across) mark[k] = 0;
  }
}

// Which pixels of the lines of one way are also strokes that run through them: they are marked in `keep`.
function strokesThrough(b, mark, other, keep, { long, wide, step, across }, most) {
  const ink = (i) => b[i] && !other[i] && !mark[i];
  const near = (i) => [-2, -1, 0, 1, 2].some((d) => ink(i + d * step));
  for (let v = 2; v < wide - 2; v += 1) {
    let run = [];
    const end = () => {
      if (run.length && run.length <= most) for (const [from, to] of run) for (let k = from; k <= to; k += across) keep[k] = 1;
      run = [];
    };
    for (let u = 2; u < long - 2; u += 1) {
      const i = v * across + u * step;
      if (!mark[i] || mark[i - across]) {
        end();
        continue;
      }
      let to = i;
      while (mark[to + across]) to += across;
      if (near(i - across) && near(to + across)) run.push([i, to]);
      else end();
    }
    end();
  }
}

// {pic, id, list, line, cut}: the picture and its pieces of ink without the lines, `line`: the pixels of the lines, `cut`: the
// ids of the pieces that hung together with one.
export function withoutLines({ pic, ink: { w, h, b } }, before, cap) {
  const ways = [{ long: w, wide: h, step: 1, across: w }, { long: h, wide: w, step: w, across: 1 }];
  const marks = ways.map((way) => {
    const mark = new Uint8Array(w * h);
    runsOf(b, mark, way, LONG * cap, Math.max(3, THICK * cap));
    return mark;
  });
  const keep = new Uint8Array(w * h);
  ways.forEach((way, k) => strokesThrough(b, marks[k], marks[1 - k], keep, way, STROKE * cap));
  const line = marks[0].map((v, i) => v | marks[1][i]);
  const rest = b.map((v, i) => (v && (!line[i] || keep[i]) ? 1 : 0));
  const g = pic.g.slice();
  for (let i = w + 1; i < g.length - w - 1; i += 1) {
    if (rest[i]) continue;
    if (line[i] || (!b[i] && [1, -1, w, -w].some((d) => line[i + d] && !rest[i + d]))) g[i] = 255;
  }
  const { id, list } = pieces({ w, h, b: rest });
  // What hung at a line, and how much of it lies along the line: half an arrow does with its whole length.
  const [cut, along] = [new Set(), new Map()];
  const held = new Set();
  for (let i = 0; i < line.length; i += 1) if (line[i]) held.add(before.id[i]);
  for (let i = w; i < id.length - w; i += 1) {
    if (!id[i]) continue;
    if (held.has(before.id[i])) cut.add(id[i]);
    if ([1, -1, w, -w].some((d) => line[i + d] && !rest[i + d])) along.set(id[i], (along.get(id[i]) ?? 0) + 1);
  }
  const isLetter =(p) => !cut.has(p.id) || (along.get(p.id) ?? 0) < 0.6 * Math.max(p.x1 - p.x0 + 1, p.y1 - p.y0 + 1);
  const letters = list.filter(isLetter);
  const dashes = dashesOf(letters, cap);
  return { pic: { ...pic, g }, id, list: letters.filter((p) => !dashes.has(p)), line, cut };
}

// Three thin strokes or more behind each other are a dashed line, and no letters.
function dashesOf(list, cap) {
  const out = new Set();
  for (const [u0, u1, v0, v1] of [["x0", "x1", "y0", "y1"], ["y0", "y1", "x0", "x1"]]) {
    const all = list.filter((p) => p[v1] - p[v0] + 1 <= 0.22 * cap && p[u1] - p[u0] > 0.25 * cap && p[u1] - p[u0] + 1 >= 2.2 * (p[v1] - p[v0] + 1)).sort((p, q) => p[u0] - q[u0]);
    const rows = [];
    for (const p of all) {
      const row = rows.find((r) => Math.abs(p[v0] + p[v1] - r.at(-1)[v0] - r.at(-1)[v1]) <= 3 && p[u0] - r.at(-1)[u1] < 1.4 * cap && p[u0] > r.at(-1)[u1]);
      if (row) row.push(p);
      else rows.push([p]);
    }
    for (const row of rows.filter((r) => r.length > 2)) row.forEach((p) => out.add(p));
  }
  return out;
}

// Rows of nothing but a few pieces that hung at a line are bits of arrows and corners, no text.
export function onlyText(found, cut) {
  const words = found.words.filter((w) => w.items.some((p) => !cut.has(p.id)) || w.items.filter((p) => p.role !== "small").length > 2);
  const kept = new Set(words);
  for (const w of found.words) if (!kept.has(w)) for (const p of w.items) found.taken.delete(p.id);
  return { ...found, words };
}

// The other way round: the picture with its lines only. `own`: the ink that is no letter.
export function withoutLetters(pic, { w, b }, own) {
  const g = pic.g.slice();
  const gone = (i) => b[i] && !own.b[i];
  for (let i = 2 * w; i < g.length - 2 * w; i += 1) if (gone(i) || (!b[i] && [1, -1, w, -w, 2, -2, 2 * w, -2 * w].some((d) => gone(i + d)))) g[i] = 255;
  return { ...pic, g };
}
