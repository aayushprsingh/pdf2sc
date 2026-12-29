// Puts the texts of a CAD page together as a person sees them (#6): pieces on one line, signs that are drawn as
// lines (Ø, °, ±, depth), two limits above each other, a fraction with its bar, a box around a number. What the
// signs look like: common practice; their shapes were measured on drawings, not copied. Original code.

import { distance } from "./geometry.js";
import { frame, ringOf } from "./read-box.js";
import { ring, setAside } from "./read-brackets.js";
import { circles } from "./read-circled.js";
import { cut, zeros } from "./read-level.js";
import { stack } from "./read-limits.js";
import { boxOf, Near } from "./read-near.js";
import { slanted, staysApart } from "./read-slanted.js";
import { tidy } from "./read-words.js";

const MOST_STROKES = 200;
const AWAY = [0.5, 1, 1.5]; // how much farther from its number a drawn Ø is looked for, in heights of the letters

// A run of letters has its own axes: x along the letters, y up. `corner(x, y)` is a point of the page.
function run(item, i) {
  const [cos, sin] = item.along;
  const local = ([x, y]) => [x * cos + y * sin, x * sin - y * cos];
  const [x0, y] = local(item.at);
  return { from: [i], cell: item.cell, text: item.text.trim(), along: item.along, size: item.height, x0, x1: x0 + item.width, y, local, signs: 0, corner: (u, v) => [u * cos + v * sin, u * sin - v * cos] };
}

export const corners = (r, more = 0) => [r.corner(r.x0 - more, r.low - more), r.corner(r.x1 + more, r.low - more), r.corner(r.x1 + more, r.high + more), r.corner(r.x0 - more, r.high + more)];
export const middle = (r) => r.corner((r.x0 + r.x1) / 2, (r.low + r.high) / 2);

// Each line once: some programs write each stroke of a sign two times (#39).
const single = (lines, em) => lines.filter(([a, b], i) => {
  const slip = Math.min(0.03 * em, 0.3 * distance(a, b)); // the next stroke of a small round is no copy
  return !lines.slice(0, i).some(([p, q]) => (distance(a, p) < slip && distance(b, q) < slip) || (distance(a, q) < slip && distance(b, p) < slip));
});

// What is drawn between u0 and u1 on the line of this run: a sign, "" for nothing, "?" for something unknown.
function signIn(near, r, u0, u1) {
  const em = r.size;
  const [low, high] = [r.y - 0.3 * em, r.y + 1.1 * em];
  const box = boxOf([r.corner(u0, low), r.corner(u1, low), r.corner(u1, high), r.corner(u0, high)]);
  const inside = (p) => p[0] >= u0 && p[0] <= u1 && p[1] >= low && p[1] <= high;
  const lines = [];
  const rounds = [];
  const bows = []; // small pieces of a round, as straight strokes
  for (const { line, arc } of near.in(box)) {
    if (near.aside?.has(line ?? arc)) continue; // of a bracket (#60)
    if (line) {
      const [a, b] = [r.local(line[0]), r.local(line[1])];
      // The outline of an arrow head is no sign (#40).
      if (inside(a) && inside(b) && !near.outlined(line)) lines.push([a, b]);
      continue;
    }
    if (arc.radius >= 0.7 * em) continue;
    const c = r.local(arc.centre);
    if (arc.sweep > 2.5) {
      if (inside(c)) rounds.push({ c, r: arc.radius, sweep: arc.sweep });
      continue;
    }
    const n = Math.ceil(arc.sweep / 0.4);
    const points = Array.from({ length: n + 1 }, (_, i) => arc.from + (arc.sweep * i) / n).map((t) => r.local([arc.centre[0] + arc.radius * Math.cos(t), arc.centre[1] + arc.radius * Math.sin(t)]));
    if (points.every(inside)) for (let i = 0; i < n; i += 1) bows.push([points[i], points[i + 1]]);
  }
  // A drawing with hundreds of strokes at this place is no sign.
  if (lines.length + bows.length > MOST_STROKES) return "?";
  const once = single([...lines, ...bows], em);
  const ring = ringOf(once, em);
  if (ring) return name(once.filter((l) => !ring.own.has(l)), [...rounds, ring], r.y, em);
  // Many short strokes that make no round are no proof of nothing. Level and upright ones can be a dashed line.
  const crumbs = once.filter(([a, b]) => distance(a, b) <= 0.12 * em && Math.min(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1])) > 0.15 * distance(a, b));
  if (crumbs.length >= 6 && !rounds.length) return "?";
  return name(once.filter((l) => !bows.includes(l)), rounds, r.y, em);
}

function name(lines, rounds, base, em) {
  if (!lines.length && !rounds.length) return "";
  const long = lines.map(([a, b]) => ({ a, b, l: distance(a, b), mid: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], flat: Math.abs(a[1] - b[1]) < 0.08 * em, steep: Math.abs(a[0] - b[0]) < 0.08 * em })).filter(({ l }) => l > 0.12 * em);
  const round = rounds.find((o) => o.r > 0.18 * em);
  if (round) {
    const through = long.filter(({ mid, l }) => distance(mid, round.c) < 0.45 * round.r && l > 1.5 * round.r);
    if (through.some((o) => o.flat) && through.some((o) => o.steep)) return "⌖";
    return through.some((o) => !o.flat && !o.steep) ? "Ø" : "?";
  }
  if (rounds.length) return rounds.some((o) => o.c[1] > base + 0.4 * em) && !long.length ? "°" : "?";
  const [flat, steep, slant] = [long.filter((o) => o.flat), long.filter((o) => o.steep), long.filter((o) => !o.flat && !o.steep)];
  if (flat.length && steep.length && !slant.length) {
    const [s] = steep;
    const [low, high] = [Math.min(s.a[1], s.b[1]), Math.max(s.a[1], s.b[1])];
    // The upright line stands in the middle of the level one: at its end it is the back of an arrow.
    const across = flat.some((o) => Math.abs(o.mid[0] - s.mid[0]) < 0.15 * em && o.mid[1] > low + 0.25 * s.l && o.mid[1] < high - 0.25 * s.l);
    if (steep.length === 1 && across && flat.some((o) => o.mid[1] <= low + 0.1 * em)) return "±";
    if (steep.length === 1 && flat.length === 1 && Math.abs(flat[0].mid[1] - low) < 0.1 * em) return "⟂";
    if (steep.length === 2 && flat.length === 1 && flat[0].mid[1] < base + 0.4 * em) return "⌴";
    if (steep.length === 2 && flat.length === 2) return "□";
  }
  if (flat.length === 1 && steep.length === 1 && slant.length === 2 && flat[0].mid[1] > steep[0].mid[1] && steep[0].l > 0.45 * em) {
    const foot = Math.min(steep[0].a[1], steep[0].b[1]);
    if (slant.every((o) => Math.abs(Math.min(o.a[1], o.b[1]) - foot) < 0.1 * em)) return "↧";
  }
  if (slant.length === 2 && !flat.length && !steep.length) {
    const [down, up] = [slant.map((o) => (o.a[1] < o.b[1] ? o.a : o.b)), slant.map((o) => (o.a[1] < o.b[1] ? o.b : o.a))];
    if (distance(...down) < 0.12 * em && distance(...up) > 0.3 * em) return "⌵";
  }
  // Only level or only upright: the end of a dimension line, or an edge.
  if (!slant.length && !(flat.length && steep.length)) return "";
  return "?";
}

// Where upright lines stand between two places, as in a tolerance frame or a table.
function posts(near, r, u0, u1) {
  const v = r.y + 0.35 * r.size;
  const box = boxOf([r.corner(u0, v), r.corner(u1, v)]);
  return near.in(box).filter(({ line }) => {
    if (!line) return false;
    const [a, b] = [r.local(line[0]), r.local(line[1])];
    return Math.abs(a[0] - b[0]) < 0.05 * r.size && Math.abs(a[1] - b[1]) > 1.1 * r.size && a[0] >= u0 - 0.1 && a[0] <= u1 + 0.1 && Math.min(a[1], b[1]) < v && Math.max(a[1], b[1]) > v;
  }).map(({ line }) => r.local(line[0])[0]);
}
const parted = (...at) => posts(...at).length > 0;

// pdf.js can give two cells of a frame as one text, "0.02 A": it is cut where the upright lines stand.
function cells(near, r) {
  const words = r.text.split(/ +/);
  // 20 [0.787in] is one size in two units, also where an extension line runs through it.
  if (words.length < 2 || /^\[.*\]$/.test(words.at(-1))) return [r];
  const v = r.y + 0.35 * r.size;
  const posts = near.in(boxOf([r.corner(r.x0, v), r.corner(r.x1, v)])).filter((s) => s.line).map(({ line }) => [r.local(line[0]), r.local(line[1])])
    .filter(([a, b]) => Math.abs(a[0] - b[0]) < 0.05 * r.size && Math.abs(a[1] - b[1]) > 1.1 * r.size && a[0] > r.x0 && a[0] < r.x1).map(([a]) => a[0]).sort((a, b) => a - b).filter((x, i, all) => i === 0 || x - all[i - 1] > 0.5);
  if (posts.length !== words.length - 1) return [r];
  const e = 0.2 * r.size;
  return words.map((text, i) => ({ ...r, from: [...r.from], text, x0: i ? posts[i - 1] + e : r.x0, x1: i < posts.length ? posts[i] - e : r.x1 }));
}

const append = (r, sign, next, gap) => {
  const piece = (o) => o.pieces ?? [{ text: o.text, x0: o.x0, x1: o.x1, size: o.size, from: [...o.from] }];
  r.pieces = [...piece(r), ...piece(next)];
  r.text += sign === "°" ? "°" : sign ? ` ${sign}` : gap > 0.13 * r.size ? " " : "";
  r.text += next.text;
  r.x1 = next.x1;
  r.from.push(...next.from);
  if (next.cell === false) r.cell = false;
  if (next.crossed) r.crossed = true;
  r.signs += (sign ? 1 : 0) + next.signs;
};

// A sign for a diameter that is a text of its own belongs to the number behind it, also a little away from it (#126).
const signs = (r, next) => /(?:^|[ (X×])Ø$/i.test(tidy(r.text)) && /^[\d.,]/.test(tidy(next.text));

// The pieces on one line in one direction become one run.
function join(runs, near) {
  const out = [];
  for (const r of runs) {
    const last = out.at(-1);
    const gap = last ? r.x0 - last.x1 : Infinity;
    const em = Math.max(r.size, last?.size ?? 0);
    if (!last || Math.abs(r.y - last.y) > 0.12 * em || Math.min(r.size, last.size) < 0.7 * em || gap < -0.4 * em || gap > 2.2 * em || staysApart(last, r) || parted(near, last, last.x1, r.x0)) {
      out.push(r);
      continue;
    }
    const sign = gap > 0.15 * em ? signIn(near, last, last.x1 - 0.12 * em, r.x0 + 0.12 * em) : "";
    if (sign || gap < 0.6 * em || signs(last, r)) append(last, sign, r, gap);
    else out.push(r);
  }
  return out;
}

// The same text twice on one place is a bold letter of some programs: it is taken once.
export function once(texts) {
  const seen = new Near();
  return texts.filter(({ text, at }) => {
    const spot = [...at, ...at];
    if (seen.in(spot.map((v, i) => v + (i < 2 ? -0.6 : 0.6))).includes(text)) return false;
    seen.add(text, spot);
    return true;
  });
}

// n9 can be a fit beside its size. With no number near it (`lone`), readRun takes it for a Ø9 whose sign is the letter n in the
// file (#126).
function loneLetters(runs) {
  const beside = (r, o) => o !== r && /\d/.test(o.text) && o.along[0] * r.along[0] + o.along[1] * r.along[1] > 0.999
    && Math.max(o.x0 - r.x1, r.x0 - o.x1) < 2 * r.size && Math.abs(o.y - r.y) < 2.5 * r.size;
  for (const r of runs) if (/^\(?n\d/.test(r.text) && !runs.some((o) => beside(r, o))) r.lone = true;
}

// All runs of the page with their frames. A run: {text, x0, x1, y, low, high, size, along, limits, pair, frame...};
// `from`: which of the texts are in it, so that at the end each one can be accounted for (read.js).
export function runsOf(texts, near) {
  const ways = new Map();
  for (const [i, item] of texts.entries()) {
    const way = Math.round((Math.atan2(item.along[1], item.along[0]) * 180) / Math.PI);
    if (!ways.has(way)) ways.set(way, []);
    ways.get(way).push(...cells(near, run(item, i)));
  }
  const all = [];
  setAside([...ways.values()].flat(), near);
  circles([...ways.values()].flat(), near);
  for (const way of ways.values()) {
    const group = slanted(way, near);
    // Lines of text from top to bottom, each from its first letter on.
    group.sort((a, b) => b.y - a.y);
    let line = [];
    const lines = [line];
    for (const r of group) {
      if (line.length && line[0].y - r.y > 0.12 * r.size) lines.push(line = []);
      line.push(r);
    }
    for (const l of lines) all.push(...join(l.sort((a, b) => a.x0 - b.x0), near));
  }
  // A sign that is drawn before the first letter. One that is not known is no reason to be sure (`odd`).
  const first = (r) => {
    // What stands in the cell before this one is the symbol of a frame, no sign of this number (#111).
    const sign = (away = 0, x0 = r.x0) => {
      const from = x0 - (1.7 + away) * r.size;
      return signIn(near, r, Math.max(from, ...posts(near, r, from, x0)), x0 + 0.1 * r.size);
    };
    const put = (before, away = 0) => {
      r.text = `${before}${r.text}`;
      r.x0 -= (1.2 + away) * r.size;
      r.signs += 1;
    };
    // A Ø can also stand a little away (#126), but not with another text between: then it is the sign of that one.
    const alone = (away) => !all.some((o) => o !== r && o.along[0] * r.along[0] + o.along[1] * r.along[1] > 0.999 && Math.abs(o.y - r.y) < r.size && o.x1 > r.x0 - (1.7 + away) * r.size && o.x0 < r.x0);
    const number = /^[\d.,(]/.test(tidy(r.text)); // also ½ (#197)
    const before = number ? sign() : "";
    const far = before === "Ø" ? 0 : number && ["", "?"].includes(before) ? AWAY.find((away) => alone(away) && sign(away) === "Ø") : undefined;
    // Where that Ø begins, to a tenth of a letter: what stands before it is looked for from there on.
    let edge;
    if (far !== undefined) {
      const at = (k) => r.x0 - (1.7 + far - 0.1 * k) * r.size;
      let k = 0;
      while (k < 17 && signIn(near, r, at(k + 1), r.x0 + 0.1 * r.size) === "Ø") k += 1;
      edge = at(k) - 0.1 * r.size;
      put("Ø", far);
    } else if (["□", "↧", "⌵", "⌴", "±"].includes(before)) put(before);
    r.odd = far === undefined && before === "?";
    // Before a Ø there can be one more: a counterbore, a countersink.
    const more = /^Ø/.test(r.text) ? sign(0, edge) : "";
    if (["⌵", "⌴"].includes(more)) put(more);
  };
  for (const r of all) {
    first(r);
    if (/\d$/.test(r.text) && signIn(near, r, r.x1 - 0.15 * r.size, r.x1 + 0.5 * r.size) === "°") {
      r.text += "°";
      r.x1 += 0.35 * r.size;
    }
    // pdf.js can give a size for reference as one text with a blank where the sign is drawn: (70 ).
    if (/^\(.*\d \)$/.test(r.text) && signIn(near, r, r.x1 - 0.95 * r.size, r.x1 - 0.2 * r.size) === "°") r.text = r.text.replace(/ \)$/, "°)");
    Object.assign(r, { low: r.y - 0.1 * r.size, high: r.y + 0.8 * r.size });
  }
  const out = stack(cut(all), near);
  zeros(out);
  loneLetters(out);
  // One sign before two limits stands at the middle of both.
  for (const r of out) if (r.pair && !/^Ø/.test(r.text)) first(r);
  for (const r of out) {
    r.frame = frame(near, r);
    ring(r, near);
  }
  return out;
}

// The sign that is drawn in a cell of a frame, for the words of a tolerance.
export const signOf = (near, r, u0, u1) => signIn(near, r, u0 + 0.5, u1 - 0.5);
