// The lines of a clean picture for the builder (#163), as linework.js gives those of a PDF: apart by their width, and by
// whether they are whole, dashed, or a chain of long and short dashes. A picture says none of it, so it is measured:
// pieces behind each other are one dashed line, and widths that lie together are one kind. The builder expects the exact
// places of a program, so ends that meet within a pixel are put on each other. Original code.

import { apply, circle, distance } from "./geometry.js";
import { UNKNOWN } from "./scan-letters.js";
import { darkAt, exactLine } from "./scan-exact.js";

const MOST_LINES = 8000; // lines and arcs in one file (docs/format.md)
const SAME = 0.7; // pixels of the picture: lines that lie so near to each other are at one place
const CORNER = 2; // pixels of the picture: an end so near to another line ends there
const INKED = 60; // of 255: so dark is a line

const median = (list) => [...list].sort((a, b) => a - b)[list.length >> 1];
const round = (n) => Math.round(n * 1000) / 1000 || 0;

// Which way a line runs: 0 level, 1 upright, 2 any other.
const layOf = ([a, b]) => (Math.abs(a[1] - b[1]) < 1e-6 ? 0 : Math.abs(a[0] - b[0]) < 1e-6 ? 1 : 2);

// The ink along a level or an upright line at `at`, from one place to another: a list of true and false, two for each pixel.
const inkAlong = (dark, lay, at, from, to) => Array.from({ length: Math.max(0, Math.round((to - from) * 2)) + 1 }, (_, i) => dark(lay === 0 ? [from + i / 2, at] : [at, from + i / 2]) > INKED);

// How long the runs of `what` in such a list are, in pixels.
function runs(list, what) {
  const out = [];
  list.forEach((v, i) => { if (v === what) { if (i && list[i - 1] === what) out[out.length - 1] += 0.5; else out.push(0.5); } });
  return out;
}

// Pieces at one place behind each other become one line: when there is ink all the way between them, and thin ones also with
// the gaps of a dashed line, which goes on as far as there are dashes. `most`: the widest gap; `text`: is a letter at a place?
function chained(lines, thin, most, dark, text, arrows) {
  const out = lines.filter((l) => l.lay === 2);
  // Is a place on an outline that runs the same way? Extension lines on both sides of an edge are two.
  const onEdge = (lay, at, v) => out.some((o) => o.lay === lay && o.width > thin && Math.abs(o.p[0][1 - lay] - at) < 1.5 && Math.min(o.p[0][lay], o.p[1][lay]) < v && Math.max(o.p[0][lay], o.p[1][lay]) > v);
  const pointed = (lay, at, [a, b]) => arrows.some(({ tip, way }) => Math.abs(way[lay]) > 0.99 && Math.abs(tip[1 - lay] - at) < 1.5 && tip[lay] > a - 1.5 && tip[lay] < b + 1.5);
  for (const lay of [0, 1]) for (const thick of [true, false]) {
    const mine = lines.filter((l) => l.lay === lay && l.width > thin === thick).map((l) => ({ width: l.width, at: l.p[0][1 - lay], ends: [l.p[0][lay], l.p[1][lay]].sort((a, b) => a - b) }));
    mine.sort((a, b) => a.ends[0] - b.ends[0]);
    const rows = [];
    for (const l of mine) {
      const row = rows.find((r) => Math.abs(r.at - l.at) < SAME && goesOn(r, l));
      if (row) Object.assign(row, { ends: [row.ends[0], Math.max(row.ends[1], l.ends[1])], last: l, pieces: [...row.pieces, l] });
      else rows.push({ at: l.at, ends: l.ends, last: l, pieces: [l] });
    }
    function goesOn(r, l) {
      const between = inkAlong(dark, lay, r.at, r.ends[1], l.ends[0]);
      if (l.ends[0] - r.ends[1] < 1 || between.every(Boolean)) return true;
      if (onEdge(lay, r.at, (r.ends[1] + l.ends[0]) / 2)) return false;
      const gaps = runs(between, false);
      // The end of an extension line and the next one can lie in one row too: a dash is short.
      return !thick && [l, r.last].some(isShort) && Math.max(...gaps) < most && (gaps.length === 1 || runs(between, true).length > 0) && !between.some((_, i) => text(lay === 0 ? [r.ends[1] + i / 2, r.at] : [r.at, r.ends[1] + i / 2]));
    }
    for (const r of rows) {
      if (!thick && (r.pieces.length > 1 || isShort(r.pieces[0]))) reach(r, lay, runs(inkAlong(dark, lay, r.at, ...r.ends), false).some((v) => v > 1));
      const whole = thick || pointed(lay, r.at, r.ends);
      for (const ends of whole ? [r.ends] : evenly(r, lay)) {
        const ink = inkAlong(dark, lay, r.at, ...ends);
        const dash = whole || runs(ink, false).every((v) => v < 0.12 * most) ? "none" : kindOf(runs(ink, true));
        out.push({ lay, width: median(r.pieces.map((l) => l.width)), p: ends.map((v) => (lay === 0 ? [v, r.at] : [r.at, v])), dash });
      }
    }
  }
  return out;

  function isShort({ ends: [a, b] }) { return b - a < 4 * most; }

  // The gaps of a dashed line are equal: at a wider one it ends, and the next one begins, as the middle lines of two holes.
  function evenly(r, lay) {
    const ink = inkAlong(dark, lay, r.at, ...r.ends);
    const gaps = runs(ink, false).filter((v) => v > 1);
    if (gaps.length < 2) return [r.ends];
    const out = [];
    let [start, last] = [0, 0];
    for (let i = 0; i <= ink.length; i += 1) {
      if (i < ink.length && !ink[i]) continue;
      if (i === ink.length || (i - last) / 2 > 1.7 * median(gaps) + 1) {
        out.push([r.ends[0] + start / 2, i === ink.length ? r.ends[1] : r.ends[0] + last / 2]);
        start = i;
      }
      last = i;
    }
    return out.length === 1 ? out : out.filter(([a, b]) => r.pieces.some(({ ends }) => ends[0] < b && ends[1] > a));
  }

  // On to the last dash, but not past an outline. Behind a gap an outline is the end of a dashed line only: an extension line
  // begins with such a gap.
  function reach(r, lay, dashed) {
    const walls = out.filter((o) => o.lay === 1 - lay && o.width > thin && Math.min(o.p[0][1 - lay], o.p[1][1 - lay]) < r.at + 1 && Math.max(o.p[0][1 - lay], o.p[1][1 - lay]) > r.at - 1).map((o) => o.p[0][lay]);
    for (const [k, step] of [[0, -0.5], [1, 0.5]]) {
      let last = r.ends[k];
      for (let v = last; Math.abs(v - last) < most; v += step) {
        const p = lay === 0 ? [v, r.at] : [r.at, v];
        if (text(p) || onEdge(lay, r.at, v)) break;
        const wall = walls.find((w) => Math.abs(w - v) <= 1.6);
        if (wall !== undefined) {
          if (dashed || Math.abs(last - v) <= 1) last = wall;
          break;
        }
        if (dark(p) > INKED) [last, dashed] = [v, dashed || Math.abs(v - last) > 1];
      }
      r.ends[k] = last;
    }
  }
}

// Long and very short dashes in turn are a chain. Where another line crosses, two dashes can look like one long one.
function kindOf(long) {
  const top = [...long].sort((a, b) => a - b)[Math.floor(0.8 * (long.length - 1))];
  const inner = long.slice(1, -1); // the first and the last one can be cut off
  return inner.length && inner.filter((v) => v < 0.35 * top).length >= 0.25 * inner.length ? "chain" : "dash";
}

// The outlines are wider than the thin lines: the place that parts the widths best into two groups, or nothing does.
function stepIn(lines) {
  const all = lines.map((l) => ({ v: Math.log(l.width), w: distance(...l.p) })).sort((a, b) => a.v - b.v);
  const mean = (list) => { const w = list.reduce((s, x) => s + x.w, 0); return { w, v: list.reduce((s, x) => s + x.v * x.w, 0) / w }; };
  let best = { by: 0, at: Infinity };
  for (let i = 1; i < all.length; i += 1) {
    const [a, b] = [mean(all.slice(0, i)), mean(all.slice(i))];
    const by = a.w * b.w * (b.v - a.v) ** 2;
    if (by > best.by && b.v - a.v > Math.log(1.25)) best = { by, at: Math.exp((all[i].v + all[i - 1].v) / 2) };
  }
  return best.at;
}

// The boxes of the texts that were read, from the start of a row to its end, with what was lost between two parts of it.
function textsOf(rows, cap) {
  const good = ({ two, text }) => two || (text.length > 7 && text.split(UNKNOWN).length - 1 < 0.15 * text.length);
  const boxes = rows.filter(good).map(({ word, two, down }) => {
    const b = { up: word.up, x0: word.x0, y0: word.y0, x1: word.x1, y1: word.y1 };
    // The first number was not read, so it is no part of the row: it stands before it.
    const start = word.up ? (down ? "y0" : "y1") : down ? "x1" : "x0";
    if (two?.state === "main") b[start] += (start.endsWith("0") ? -3 : 3) * cap;
    return b;
  });
  for (const b of boxes) for (const { word: w } of rows) {
    const [u, v] = b.up ? ["y", "x"] : ["x", "y"];
    if (w.up !== b.up || Math.min(b[`${v}1`], w[`${v}1`]) - Math.max(b[`${v}0`], w[`${v}0`]) < 0.5 * cap || Math.max(b[`${u}0`], w[`${u}0`]) - Math.min(b[`${u}1`], w[`${u}1`]) > 4 * cap) continue;
    for (const c of ["x", "y"]) [b[`${c}0`], b[`${c}1`]] = [Math.min(b[`${c}0`], w[`${c}0`]), Math.max(b[`${c}1`], w[`${c}1`])];
  }
  return boxes;
}
const inBox = (b, [x, y], by) => x > b.x0 - by && x < b.x1 + by && y > b.y0 - by && y < b.y1 + by;

// Places along one way that are one: gives each its common place, weighed by how much line stands there.
function common(places) {
  const all = [...places].sort((a, b) => a.v - b.v);
  const groups = [];
  for (const p of all) {
    const g = groups.at(-1);
    if (g && p.v - g.first < SAME) {
      g.sum += p.v * p.w;
      g.w += p.w;
      g.list.push(p);
    } else groups.push({ first: p.v, sum: p.v * p.w, w: p.w, list: [p] });
  }
  for (const g of groups) g.v = g.sum / g.w;
  return { of: (v, far = SAME) => {
    const near = groups.filter((g) => Math.abs(g.v - v) < far).sort((a, b) => Math.abs(a.v - v) - Math.abs(b.v - v))[0];
    return near ? near.v : v;
  } };
}

// Where two lines cross, a small piece beside one of them is only a rest of it.
const isSplinter = (l, all, high) => distance(...l.p) < 0.6 * high && all.some((o) => o !== l && o.lay < 2 && distance(...o.p) > 2 * distance(...l.p) && l.p.every((p) => Math.abs(p[1 - o.lay] - o.p[0][1 - o.lay]) < 1.6 && p[o.lay] > Math.min(o.p[0][o.lay], o.p[1][o.lay]) - 1.6 && p[o.lay] < Math.max(o.p[0][o.lay], o.p[1][o.lay]) + 1.6));

// An extension line and the outline that it points at can be taken as one line, over the gap between them: they part there.
function parts(pic, line, cap) {
  const i = [0, 1].find((n) => line.a[1 - n] === line.b[1 - n]);
  if (i === undefined) return [line];
  const [from, to] = [line.a[i], line.b[i]].sort((a, b) => a - b);
  const at = (v) => (i === 0 ? [v, line.a[1]] : [line.a[0], v]);
  const ink = inkAlong((p) => darkAt(pic, ...p), i, line.a[1 - i], from, to);
  const out = [];
  let start = 0;
  for (let n = 0; n <= ink.length; n += 1) {
    if (n < ink.length && (ink[n] || ink[n + 1] || ink[n - 1])) continue;
    if (n - start > 0.3 * cap) out.push(exactLine(pic, { a: at(from + start / 2), b: at(from + (n - 1) / 2) }, cap));
    start = n + 1;
  }
  const good = out.filter((l) => l.width > 0);
  return good.length ? good : [line];
}

// Two extension lines on each other can be as dark as an outline. But an outline ends at another one, and they end nowhere.
function endsNowhere(l, outlines, circles, near) {
  const along = (o, p) => {
    const [a, b] = o.p;
    const t = Math.max(0, Math.min(1, ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / distance(a, b) ** 2));
    return distance(p, [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
  };
  return l.p.some((p) => !outlines.some((o) => o !== l && along(o, p) < near) && !circles.some((c) => Math.abs(distance(p, c.centre) - c.radius) < near));
}

// What scan.js found, in its pixels; `m` and `zoom` lead to the page. Returns {lines, at}: the list of docs/format.md, and `at`:
// where the marks of a size lie on it; null: there is nothing, or too much.
export function workOf({ pic, free, lines, rounds, rows, arrows, m, zoom, cap }) {
  const page = (p) => apply(m, p).map((v) => v / zoom);
  const flat = m[0] * m[3] - m[1] * m[2];
  const back = ([x, y]) => {
    const [u, v] = [x * zoom - m[4], y * zoom - m[5]];
    return [(m[3] * u - m[2] * v) / flat, (m[0] * v - m[1] * u) / flat];
  };
  const k = distance(page([0, 0]), page([1000, 0])) / 1000;
  const high = cap * k;
  const boxes = textsOf(rows, cap);
  // What lies in a text as a whole is a letter that was not taken as one.
  const letter = (...ends) => boxes.some((b) => distance(...ends) < 1.6 * cap && ends.every((p) => inBox(b, p, 0.25 * cap)));
  let all = lines.filter((l) => l.width > 0 && !letter(l.a, l.b)).flatMap((l) => parts(free, l, cap)).map((l) => ({ p: [page(l.a), page(l.b)], width: l.width * k })).filter(({ p }) => distance(...p) > 0.5);
  if (!all.length) return null;
  for (const l of all) l.lay = layOf(l.p);
  const long = all.filter((l) => distance(...l.p) > 1.5 * high);
  const step = stepIn(long.length > 3 ? long : all);
  all = chained(all, step, 0.75 * high, (p) => darkAt(pic, ...back(p)), (p) => boxes.some((b) => inBox(b, back(p), 0.2 * cap)), arrows.map(({ tip, way }) => ({ tip: page(tip), way: way.map((_, i) => (m[i] * way[0] + m[i + 2] * way[1]) / Math.hypot(m[0], m[1])) })));
  all = all.filter((l) => !isSplinter(l, all, high));
  const thick = (l) => l.width > step;
  const near = Math.max(CORNER, 0.3 * high);

  // Beside a whole circle a piece of an arc is a rest of it.
  const rest = (c) => c.sweep < 6.2 && rounds.some((o) => o.sweep > 6.2 && [0, 0.5, 1].every((t) => Math.abs(distance([c.centre[0] + c.radius * Math.cos(c.from + t * c.sweep), c.centre[1] + c.radius * Math.sin(c.from + t * c.sweep)], o.centre) - o.radius) < 0.25 * cap));

  // Level and upright lines and circles that lie at one place get exactly one, and the marks of the sizes go to them.
  const circles = rounds.filter((c) => c.width > 0 && !rest(c) && !letter([c.centre[0] - c.radius, c.centre[1] - c.radius], [c.centre[0] + c.radius, c.centre[1] + c.radius]) && c.radius * k > 0.12 * high).map((c) => ({ ...c, centre: page(c.centre), radius: c.radius * k, width: c.width * k }));
  const outlines = all.filter(thick);
  const thin = median(all.filter((l) => !thick(l)).map((l) => l.width));
  for (const l of outlines.filter((o) => endsNowhere(o, outlines, circles.filter(thick), near))) l.width = thin ?? l.width;
  const grid = [0, 1].map((i) => common([
    ...all.filter((l) => l.lay === 1 - i).map((l) => ({ v: l.p[0][i], w: distance(...l.p) * (thick(l) ? 5 : 1) })),
    ...circles.map((c) => ({ v: c.centre[i], w: 5 * c.radius })),
  ]));
  const on = (p) => p.map((v, i) => grid[i].of(v));
  for (const c of circles) c.centre = on(c.centre);
  for (const l of all) if (l.lay < 2) for (const p of l.p) p[1 - l.lay] = grid[1 - l.lay].of(p[1 - l.lay]);
  for (const l of all) if (l.lay < 2) for (const p of l.p) meet(l, p, all, circles, near);
  for (const l of all.filter((x) => x.lay === 2)) for (const p of l.p) {
    const end = all.filter((o) => o !== l && Math.abs(o.width - l.width) < 0.35 * l.width).flatMap((o) => o.p).filter((q) => distance(p, q) < CORNER).sort((a, b) => distance(a, p) - distance(b, p))[0];
    if (end) [p[0], p[1]] = end;
  }
  for (const c of circles) if (c.sweep < 6.2) bend(c, all);
  // A slanted piece over a corner where two lines meet already is ink of that corner. At a bevel they end apart.
  const corners = all.filter((l) => l.lay === 0).flatMap((l) => l.p).filter((p) => all.some((o) => o.lay === 1 && o.p.some((q) => distance(p, q) < 0.1)));
  all = all.filter((l) => l.lay < 2 || !corners.some((q) => l.p.every((p) => distance(p, q) < 2 * CORNER)));
  all = all.filter((l) => !isSplinter(l, all, high) && !(circles.some((c) => distance(...l.p) < c.radius && [...l.p, l.p[0].map((v, i) => (v + l.p[1][i]) / 2)].every((p) => Math.abs(distance(p, c.centre) - c.radius) < CORNER))));
  // Where a leader crosses dashed lines side by side, a rest between two of them is no line.
  const ends = (l) => l.p.every((p) => all.some((o) => o.lay === 1 - l.lay && !thick(o) && distance(...o.p) > distance(...l.p) && Math.abs(o.p[0][l.lay] - p[l.lay]) < 1));
  all = all.filter((l) => l.dash !== "dash" || thick(l) || distance(...l.p) > 1.5 * high || !ends(l));
  // Of a short middle line that a leader cuts, only one gap can be left: but it runs through the middle of its circle.
  for (const l of all) if (l.dash === "dash" && circles.some((c) => c.sweep > 6.2 && Math.abs(c.centre[1 - l.lay] - l.p[0][1 - l.lay]) < 0.05 && l.p.some((p) => Math.abs(p[l.lay] - c.centre[l.lay]) < c.radius) && distance(...l.p) < 4 * c.radius)) l.dash = "chain";

  const kinds = new Map();
  const put = (width, dash, name, what) => {
    const key = `${width} ${dash}`;
    if (!kinds.has(key)) kinds.set(key, { width, dash, lines: [], arcs: [] });
    kinds.get(key)[name].push(what);
  };
  const usual = [false, true].map((t) => {
    const mine = all.filter((l) => thick(l) === t);
    return mine.length ? Math.round(100 * median(mine.map((l) => l.width))) / 100 : 0;
  });
  const widthOf = (x) => usual[Number(thick(x))] || Math.round(100 * x.width) / 100;
  for (const l of all) if (distance(...l.p) > 0.05) put(widthOf(l), l.dash ?? "none", "lines", l.p.flat().map(round));
  for (const c of circles) put(widthOf(c), c.dash && !thick(c) ? "dash" : "none", "arcs", [...c.centre, c.radius, c.from, c.sweep].map(round));
  if (all.length + circles.length > MOST_LINES) return null;
  // The marks of a length lie at places of the lines, those of a round on its circle.
  const at = ({ kind, points }) => {
    if (kind === "length") return points.map((p) => p.map((v, i) => grid[i].of(v, 1.6)));
    if (points.length !== 3 || kind === "angle") return points;
    const on = (p, o) => Math.abs(distance(p, o.centre) - o.radius) < 1.6;
    const own = circle(...points);
    // Its first mark is where the arrow points: a circle there of that size is the one that is meant.
    const c = circles.find((o) => points.every((p) => on(p, o))) ?? circles.find((o) => on(points[0], o) && own && Math.abs(own.radius - o.radius) < 0.03 * o.radius + 1);
    return c ? points.map((p) => p.map((v, i) => c.centre[i] + ((v - c.centre[i]) * c.radius) / distance(p, c.centre))) : points;
  };
  return { lines: [...kinds.values()].sort((a, b) => b.width - a.width), at };
}

// So far from its end an arc still lies on the line that it joins, within a pixel.
const blind = ({ radius }) => Math.max(3 * CORNER, Math.sqrt(4 * radius));

// The end of a level or an upright line goes to the line across that it ends at, or to the round that it runs into.
function meet(l, p, all, circles, near) {
  const i = l.lay;
  const mine = (o) => Math.abs(o.width - l.width) < 0.35 * Math.max(l.width, o.width);
  const across = all.filter((o) => o.lay === 1 - i && Math.min(o.p[0][1 - i], o.p[1][1 - i]) < p[1 - i] + (mine(o) ? near : CORNER) && Math.max(o.p[0][1 - i], o.p[1][1 - i]) > p[1 - i] - (mine(o) ? near : CORNER))
    .map((o) => ({ v: o.p[0][i], own: mine(o) })).filter(({ v, own }) => Math.abs(v - p[i]) < (own ? near : CORNER)).sort((a, b) => Number(b.own) - Number(a.own) || Math.abs(a.v - p[i]) - Math.abs(b.v - p[i]))[0];
  if (across) {
    p[i] = across.v;
    return;
  }
  // A side that goes on as an arc ends at the height of its middle.
  const round = circles.find((c) => c.sweep < 6.2 && mine(c) && Math.abs(Math.abs(p[1 - i] - c.centre[1 - i]) - c.radius) < CORNER && Math.abs(p[i] - c.centre[i]) < blind(c));
  if (round) p[i] = round.centre[i];
}

// The ends of an arc go to the ends of the lines that it joins.
function bend(c, all) {
  const at = (a) => [c.centre[0] + c.radius * Math.cos(a), c.centre[1] + c.radius * Math.sin(a)];
  const near = (a, b) => a + 2 * Math.PI * Math.round((b - a) / (2 * Math.PI));
  const ends = [c.from, c.from + c.sweep].map((a) => {
    const p = at(a);
    const q = all.filter((l) => Math.abs(l.width - c.width) < 0.35 * c.width).flatMap((l) => l.p).filter((o) => distance(o, p) < 2 * CORNER + blind(c) && Math.abs(distance(o, c.centre) - c.radius) < CORNER).sort((x, y) => distance(x, p) - distance(y, p))[0];
    return q ? near(Math.atan2(q[1] - c.centre[1], q[0] - c.centre[0]), a) : a;
  });
  [c.from, c.sweep] = [ends[0], ends[1] - ends[0]];
}
