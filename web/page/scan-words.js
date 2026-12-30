// Tells the letters of a scan from its lines, and puts them into rows as they are read: level, or upright from below
// (#6). It looks only at the size and place of the pieces of ink, not at what they say. Common practice. Original code.

const wide = (p) => p.x1 - p.x0 + 1;
const high = (p) => p.y1 - p.y0 + 1;

// The height of the capital letters and digits, in pixels: the most common one among the pieces that can be letters.
export const letterHeight = (list) => heightsOf(list)[0] ?? 0;

// All heights that many letters have, the most common one first: the notes of a sheet are often smaller than its sizes.
export function heightsOf(list) {
  const seen = new Float64Array(400);
  for (const p of list) {
    const [w, h] = [wide(p), high(p)];
    const [long, short] = [Math.max(w, h), Math.min(w, h)];
    if (long < 9 || long > 390 || short < 0.12 * long || p.n < 0.08 * w * h || p.n > 0.8 * w * h || short > 0.95 * long) continue;
    seen[long] += 1;
  }
  const all = [];
  for (let v = 9; v < 390; v += 1) {
    const r = Math.max(1, Math.round(v * 0.06));
    let n = 0;
    for (let k = v - r; k <= v + r; k += 1) n += seen[k] ?? 0;
    all.push({ at: v, n });
  }
  const out = [];
  for (const { at, n } of all.sort((a, b) => b.n - a.n)) {
    if (n < 4 || (out.length && n < 0.05 * all[0].n) || out.length === 4) break;
    if (out.every((v) => Math.max(v, at) > 1.3 * Math.min(v, at))) out.push(at);
  }
  return out;
}

// What a piece can be, for letters of the height `cap`: "letter", "small" (a point, a sign, a bar) or null: a line.
function roleOf(p, cap) {
  const [w, h] = [wide(p), high(p)];
  const [long, short] = [Math.max(w, h), Math.min(w, h)];
  if (long > 1.75 * cap || p.n < 4) return null;
  if (long >= 0.55 * cap) {
    // A straight stroke is a 1, or a dash of a centre line. Its row decides.
    if (short < 0.3 * long) return "stroke";
    return p.n > 0.85 * w * h && short > 0.5 * cap ? null : "letter";
  }
  return "small";
}

const overlap = (a0, a1, b0, b1) => Math.min(a1, b1) - Math.max(a0, b0) + 1;

// Rows of pieces that stand beside each other. `up`: the letters stand on their side, and are read from below.
function rowsOf(items, cap, up) {
  // The same in both ways: u along the row, v across it.
  const at = items.map((p) => (up ? { p, u0: -p.y1, u1: -p.y0, v0: p.x0, v1: p.x1 } : { p, u0: p.x0, u1: p.x1, v0: p.y0, v1: p.y1 }));
  at.sort((a, b) => a.u0 - b.u0);
  const rows = [];
  for (const a of at) {
    let best = null;
    for (const r of rows) {
      const gap = a.u0 - r.u1;
      if (gap > 0.95 * cap || gap < -1.3 * cap) continue;
      const share = overlap(a.v0, a.v1, r.v0, r.v1) / Math.min(a.v1 - a.v0 + 1, r.v1 - r.v0 + 1);
      // A comma hangs half below its row, and the bar of a ± stands at its foot.
      if (share > (a.p.role === "small" || a.v1 - a.v0 < 0.3 * cap ? 0.25 : 0.6) && (!best || gap < best.gap)) best = { r, gap };
    }
    if (best) {
      const { r } = best;
      r.items.push(a.p);
      r.u1 = Math.max(r.u1, a.u1);
      if (a.v1 - a.v0 >= 0.5 * cap) [r.v0, r.v1] = [Math.min(r.v0, a.v0), Math.max(r.v1, a.v1)];
    } else rows.push({ items: [a.p], u0: a.u0, u1: a.u1, v0: a.v0, v1: a.v1 });
  }
  // The bar of a ± can begin a row before its + is there: what holds no letter goes to the row that it stands in.
  const empty = (r) => r.items.every((p) => p.role === "small" || (up ? wide(p) : high(p)) < 0.3 * cap);
  for (const e of rows.filter(empty)) {
    const home = rows.find((r) => !empty(r) && e.u0 >= r.u0 - 0.3 * cap && e.u0 <= r.u1 + 0.95 * cap && overlap(e.v0, e.v1, r.v0, r.v1) > 0.25 * (e.v1 - e.v0 + 1));
    if (!home) continue;
    home.items.push(...e.items);
    home.u0 = Math.min(home.u0, e.u0);
    e.items = [];
  }
  return rows.filter((r) => r.items.length).map(({ items: list }) => list);
}

const boxOf = (list) => ({ x0: Math.min(...list.map((p) => p.x0)), y0: Math.min(...list.map((p) => p.y0)), x1: Math.max(...list.map((p) => p.x1)), y1: Math.max(...list.map((p) => p.y1)) });

// Does this row look like letters that stand (more than 0) or like letters on their side (less than 0)?
const standing = (list) => list.reduce((n, p) => n + Math.max(-1, Math.min(1, (high(p) - wide(p)) / Math.max(high(p), wide(p)) * 2)), 0);

// The bars of fractions among the pieces: a short level (or upright) stroke with letters close on both sides.
function barsOf(strokes, letters, cap, up) {
  const flip = (p) => (up ? { u0: p.y0, u1: p.y1, v0: p.x0, v1: p.x1 } : { u0: p.x0, u1: p.x1, v0: p.y0, v1: p.y1 });
  const all = letters.map((p) => ({ p, ...flip(p) }));
  const out = [];
  for (const s of strokes) {
    const b = flip(s);
    const long = b.u1 - b.u0 + 1;
    if (b.v1 - b.v0 + 1 > 0.3 * cap || long < 0.35 * cap || long > 3.2 * cap) continue;
    const beside = (o) => overlap(o.u0, o.u1, b.u0, b.u1) > 0.5 * (o.u1 - o.u0 + 1);
    const above = all.filter((o) => beside(o) && o.v1 < b.v0 + 2 && b.v0 - o.v1 < 0.6 * cap);
    const below = all.filter((o) => beside(o) && o.v0 > b.v1 - 2 && o.v0 - b.v1 < 0.6 * cap);
    if (above.length && below.length) out.push({ bar: s, above: above.map((o) => o.p), below: below.map((o) => o.p) });
  }
  return out;
}

// The rows of letters: {items, up, x0, y0, x1, y1}, the bars of fractions, and the ids of all pieces that are taken.
export function wordsOf(list, cap) {
  const all = list.map((p) => ({ ...p, role: roleOf(p, cap) })).filter((p) => p.role);
  const letters = all.filter((p) => p.role === "letter");
  const strokes = all.filter((p) => p.role === "stroke" || (p.role === "small" && Math.max(wide(p), high(p)) > 0.3 * cap));
  const words = [];
  const bars = [];
  const gone = new Set();
  const take = (items, up) => {
    for (const p of items) gone.add(p.id);
    words.push({ items, up, ...boxOf(items) });
  };
  for (const up of [false, true]) {
    for (const f of barsOf(strokes, [...letters, ...strokes.filter((s) => (up ? wide(s) > 2 * high(s) : high(s) > 2 * wide(s)))], cap, up)) {
      if ([f.bar, ...f.above, ...f.below].some((p) => gone.has(p.id))) continue;
      // 8 over 8 on its side is no fraction: the letters have to stand the same way as the bar lies.
      if (standing([...f.above, ...f.below]) * (up ? -1 : 1) <= 0) continue;
      take(f.above, up);
      take(f.below, up);
      gone.add(f.bar.id);
      bars.push({ ...f.bar, up });
    }
  }
  const rest = all.filter((p) => !gone.has(p.id));
  const in2 = [false, true].map((up) => {
    const of = new Map();
    for (const items of rowsOf(rest, cap, up)) for (const p of items) of.set(p.id, items);
    return of;
  });
  const weight = (items, up) => {
    const big = items.filter((p) => p.role !== "small");
    return big.length + (up ? -1 : 1) * standing(big);
  };
  const best = (p) => {
    const [a, b] = in2.map((of) => of.get(p.id));
    return weight(b, true) > weight(a, false) ? [b, true] : [a, false];
  };
  const seen = new Set();
  // From the largest pieces on, so that a point goes to the row of its number.
  for (const p of [...rest].sort((a, b) => b.n - a.n)) {
    if (p.role === "small") break;
    const [items, up] = best(p);
    if (gone.has(p.id) || seen.has(items)) continue;
    seen.add(items);
    const free = items.filter((o) => !gone.has(o.id));
    const across = (o) => (up ? wide(o) : high(o));
    const along = (o) => (up ? high(o) : wide(o));
    // Strokes that lie along the row, alone or among themselves, are dashes of a line.
    const real = free.filter((o) => o.role === "letter" || (o.role === "stroke" && across(o) > 2 * along(o)));
    if (!real.length || (real.every((o) => o.role === "stroke") && free.length > real.length)) continue;
    if (!real.some((o) => across(o) > 0.5 * cap)) continue;
    take(free, up);
  }
  return { words, bars, taken: gone };
}

// Which projection the texts of the page name: "third", "first", or null when none or both are named.
export function projection(texts) {
  const named = ["third", "first"].filter((which) => texts.some(({ text }) => new RegExp(`\\b${which}[ -]?angle\\b`, "i").test(text)));
  return named.length === 1 ? named[0] : null;
}
