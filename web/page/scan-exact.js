// Measures the lines, circles and arrow tips of a clean picture to a part of a pixel (#163). A program paints a pixel at the
// edge of a line as grey as much of it is covered; so the sum of the darkness across a line is its width, and its middle
// is the middle of that darkness. The width of an arrow grows evenly from nothing at its tip. School geometry. Original code.

import { distance } from "./geometry.js";
import { circleThrough, lineThrough } from "./scan-lines.js";

const PALE = 8; // of 255: less dark is paper

const median = (list) => (list.length ? [...list].sort((a, b) => a - b)[list.length >> 1] : 0);

// How dark the picture is at a place between its pixels, 0 to 255.
export function darkAt({ w, h, g }, x, y) {
  const [i, j] = [Math.floor(x), Math.floor(y)];
  if (i < 0 || j < 0 || i >= w - 1 || j >= h - 1) return 0;
  const [s, t, k] = [x - i, y - j, j * w + i];
  return 255 - ((g[k] * (1 - s) + g[k + 1] * s) * (1 - t) + (g[k + w] * (1 - s) + g[k + w + 1] * s) * t);
}

// The ink across a line at one place: {wide, off: how far its middle lies beside the place}, null: none, or more than `most`.
function across(pic, [x, y], way, most) {
  const at = (s) => darkAt(pic, x - way[1] * s, y + way[0] * s);
  const start = [0, 0.5, -0.5, 1, -1, 1.5, -1.5].find((s) => at(s) > PALE);
  if (start === undefined) return null;
  let [sum, first] = [0, 0];
  for (const by of [0.5, -0.5]) for (let s = by > 0 ? start : start - 0.5; ; s += by) {
    const v = at(s);
    if (v <= PALE) break;
    if (Math.abs(s) > most) return null;
    [sum, first] = [sum + v, first + v * s];
  }
  return { wide: sum / 510, off: first / sum };
}

const wayOf = ({ a, b }) => {
  const long = distance(a, b);
  return { long, way: [(b[0] - a[0]) / long, (b[1] - a[1]) / long] };
};

// The profile of a line, one entry for each pixel from `over` before its start to `over` behind its end.
function profileOf(pic, line, over, most) {
  const { long, way } = wayOf(line);
  const on = (s) => [line.a[0] + way[0] * s, line.a[1] + way[1] * s];
  return { long, way, on, list: Array.from({ length: Math.round(long + 2 * over) + 1 }, (_, i) => across(pic, on(i - over), way, most)) };
}

// The line at its exact place, with its `width`; a level or an upright one stays exactly so.
export function exactLine(pic, line, cap) {
  const { long, way, on, list } = profileOf(pic, line, 0, 0.6 * cap);
  const all = list.map((p, i) => ({ ...p, i })).filter((p) => p.wide);
  const width = median(all.map((p) => p.wide));
  const good = all.filter((p) => Math.abs(p.wide - width) < 0.25 * width + 0.2);
  if (!good.length) return { ...line, width: 0 };
  const straight = way.findIndex((v) => v === 0);
  if (straight >= 0 || good.length < 6) {
    const off = median(good.map((p) => p.off));
    const move = ([x, y]) => [x - way[1] * off, y + way[0] * off];
    return { ...line, a: move(line.a), b: move(line.b), width };
  }
  const sum = good.map(({ i, off }) => { const [x, y] = on(i); return [x - way[1] * off, y + way[0] * off]; })
    .reduce((s, [x, y]) => [s[0] + 1, s[1] + x, s[2] + y, s[3] + x * x, s[4] + x * y, s[5] + y * y], [0, 0, 0, 0, 0, 0]);
  const { at, way: to } = lineThrough(sum);
  const drop = (p) => { const s = (p[0] - at[0]) * to[0] + (p[1] - at[1]) * to[1]; return [at[0] + to[0] * s, at[1] + to[1] * s]; };
  return long ? { ...line, a: drop(line.a), b: drop(line.b), width } : { ...line, width };
}

// The same for a circle or an arc.
export function exactRound(pic, round, cap) {
  const n = Math.max(24, Math.round(round.radius * round.sweep));
  let c = { centre: round.centre, radius: round.radius };
  let width = 0;
  for (let again = 0; again < 2; again += 1) {
    const found = [];
    for (let i = 0; i < n; i += 1) {
      const a = round.from + (round.sweep * (i + 0.5)) / n;
      const out = [Math.cos(a), Math.sin(a)];
      // Across the circle is along its radius: the way of the line there is upright to it.
      const p = across(pic, [c.centre[0] + out[0] * c.radius, c.centre[1] + out[1] * c.radius], [out[1], -out[0]], 0.4 * cap);
      if (p) found.push({ ...p, a, at: [0, 1].map((k) => c.centre[k] + out[k] * (c.radius + p.off)) });
    }
    width = median(found.map((p) => p.wide));
    const good = found.filter((p) => Math.abs(p.wide - width) < 0.2 * width + 0.15);
    const next = good.length > 0.3 * n && good.length > 8 ? circleThrough(good.map((p) => p.at)) : null;
    if (!next || Math.abs(next.radius - round.radius) > 2 + 0.02 * round.radius || distance(next.centre, round.centre) > 2 + 0.02 * round.radius) return { ...round, width };
    c = next;
  }
  return { ...round, ...c, width };
}

// A circle that was found in pieces, because lines or a letter cross it: when there is ink all the way round, it is whole.
// An arc goes on as far as there is ink on its circle; where a leader ends at it, the rest was taken for short lines.
export function closed(pic, rounds) {
  const out = [];
  for (const c of [...rounds].sort((a, b) => b.sweep - a.sweep)) {
    const n = Math.round(2 * Math.PI * c.radius);
    const dark = (i) => [-1, 0, 1].some((by) => darkAt(pic, c.centre[0] + (c.radius + by) * Math.cos((2 * Math.PI * i) / n), c.centre[1] + (c.radius + by) * Math.sin((2 * Math.PI * i) / n)) > 90);
    const whole = c.sweep < 6.2 && c.sweep > 1.5 && Array.from({ length: n }, (_, i) => dark(i)).filter(Boolean).length > 0.97 * n;
    if (!whole) {
      const on = (t) => darkAt(pic, c.centre[0] + c.radius * Math.cos(t), c.centre[1] + c.radius * Math.sin(t)) > 90;
      let [from, to] = [c.from, c.from + c.sweep];
      while (c.sweep > 1 && to - from < 6 && on(to + 1 / c.radius)) to += 1 / c.radius;
      while (c.sweep > 1 && to - from < 6 && on(from - 1 / c.radius)) from -= 1 / c.radius;
      const more = to - from > c.sweep + 0.3 ? { ...c, from, sweep: to - from, dash: false } : c;
      const has = (o) => distance(o.centre, c.centre) < 3 && Math.abs(o.radius - c.radius) < 3 && [from, to].every((t) => [-1, 0, 1].some((n) => t + 2 * n * Math.PI > o.from - 0.05 && t + 2 * n * Math.PI < o.from + o.sweep + 0.05));
      if (!out.some((o) => o.grown && has(o))) out.push(more === c ? c : { ...more, grown: true });
    }
    else if (!out.some((o) => o.sweep > 6.2 && distance(o.centre, c.centre) < 3 && Math.abs(o.radius - c.radius) < 3)) out.push({ ...c, from: 0, sweep: 2 * Math.PI, full: true, dash: false });
  }
  return out;
}

// An arc that is bent by less than a pixel over its length is a line, beside which another one ends: {flat, rounds}.
export function unbent(rounds, cap) {
  const flat = [];
  const rest = rounds.filter(({ centre, radius, from, sweep }) => {
    const deep = radius * (1 - Math.cos(Math.min(Math.PI, sweep) / 2));
    const [a, b] = [from, from + sweep].map((t) => [centre[0] + radius * Math.cos(t), centre[1] + radius * Math.sin(t)]);
    if (deep > 0.1 * cap || deep > 0.04 * distance(a, b) || distance(a, b) < cap) return true;
    for (const i of [0, 1]) if (Math.abs(a[i] - b[i]) < 0.1 * cap) a[i] = b[i] = centre[i] + Math.sign(a[i] - centre[i]) * (radius - deep / 2);
    flat.push({ a, b });
    return false;
  });
  return { flat, rounds: rest };
}

// The filled arrows of these lines, as scan-arrows.js gives them, each with its tip where the width would be nothing.
export function tipsOn(pic, lines, rounds, cap) {
  const out = [];
  const over = Math.round(0.4 * cap);
  for (const line of lines) {
    if (distance(line.a, line.b) < 0.5 * cap) continue;
    const { way, on, list } = profileOf(pic, line, over, 0.8 * cap);
    const wide = list.map((p) => p?.wide ?? 0);
    // Of a line that is hardly more than its arrow, most is not plain.
    const plain = Math.min(line.width || Infinity, wide.filter(Boolean).sort((a, b) => a - b)[Math.floor(0.2 * wide.filter(Boolean).length)] ?? 0);
    for (const [step, from] of [[1, 0], [-1, wide.length - 1]]) {
      // Along `step` the arrow grows: up to its back, where it ends at once.
      for (let i = from; i >= 0 && i < wide.length; i += step) {
        const top = wide[i];
        const next = Math.min(...[2, 3, 4].map((k) => wide[i + k * step] ?? 0));
        if (top < plain + 0.14 * cap || top > 1.3 * cap || next > plain + 0.35 * (top - plain) || top < (wide[i + step] ?? 0) || top < (wide[i - step] ?? 0)) continue;
        const points = [];
        for (let k = i - step; wide[k] && wide[k] <= top + 0.3 && points.length < 5 * cap; k -= step) {
          if (wide[k] < plain + 0.35 * (top - plain)) break; // near the tip a line that it touches, or a letter, adds to it
          points.push([k, wide[k]]);
        }
        const fit = ramp(points);
        const long = fit ? (i - fit.zero) * step : 0;
        if (!fit || fit.off > 0.12 * top + 0.25 || long < 1.5 * top || long > 6 * top || long < 0.3 * cap) continue;
        const tip = on(fit.zero - over);
        out.push({ s: fit.zero - over, tip, way: way.map((v) => (v ? -v * step : 0)), long, wide: top, stop: false, fit: 1, open: false });
      }
    }
  }
  halves(pic, lines, out, cap);
  const all = [];
  for (const a of out) if (!all.some((o) => distance(o.tip, a.tip) < 0.4 * cap && o.way[0] * a.way[0] + o.way[1] * a.way[1] > 0.9)) all.push(a);
  for (const a of all) touch(a, lines, rounds, cap);
  return all.filter((a) => atEnd(a, lines, cap));
}

// Where a letter touches an arrow, its width says nothing, but the half on the other side of its line still does. The arrows
// of a sheet are of one size: a half of that size, with its tip at a line that crosses, is such an arrow. The stroke of a
// bracket is no such line, it is too short; of two places the one that fits better is the tip.
function halves(pic, lines, out, cap) {
  if (out.length < 4) return;
  const [size, top] = [median(out.map((a) => a.long)), median(out.map((a) => a.wide))];
  const found = [];
  for (const line of lines) for (const other of lines) {
    const [{ long, way }, { long: far, way: to }] = [wayOf(line), wayOf(other)];
    if (long < size || far < 1.5 * cap || Math.abs(way[0] * to[0] + way[1] * to[1]) > 0.05) continue;
    const d = [other.a[0] - line.a[0], other.a[1] - line.a[1]];
    const [s, on] = [d[0] * way[0] + d[1] * way[1], -(d[0] * to[0] + d[1] * to[1])];
    if (on < -0.3 * cap || on > far + 0.3 * cap) continue;
    for (const step of [1, -1]) {
      if (Math.abs(s - (step > 0 ? 0 : long)) > 0.8 * size) continue;
      const tip = [line.a[0] + way[0] * s, line.a[1] + way[1] * s];
      const same = (o) => o.way[0] * way[0] * step + o.way[1] * way[1] * step < -0.9;
      if (out.some((o) => same(o) && distance(o.tip, tip) < 0.4 * cap)) continue;
      // How far the ink goes to one side of the line, so many pixels behind the tip.
      const half = (back, side) => {
        const [x, y] = [tip[0] + way[0] * step * back, tip[1] + way[1] * step * back];
        let v = 0;
        while (v < cap && darkAt(pic, x - way[1] * side * v, y + way[0] * side * v) > 127) v += 0.25;
        return v;
      };
      const off = Math.min(...[1, -1].map((side) => (half(1.2 * size, side) < line.width / 2 + 0.15 * top ? Math.max(...[0.4, 0.55, 0.7, 0.85].map((k) => Math.abs(half(k * size, side) - (k * top) / 2))) : Infinity)));
      if (off < 0.08 * top + 0.4) found.push({ off, s, tip, way: way.map((v) => (v ? -v * step : 0)), long: size, wide: top, stop: false, fit: 1, open: false });
    }
  }
  for (const { off, ...a } of found.sort((p, q) => p.off - q.off)) {
    const there = out.filter((o) => o.way[0] * a.way[0] + o.way[1] * a.way[1] > 0.9 && distance(o.tip, a.tip) < size);
    if (there.some((o) => found.some((f) => f.tip === o.tip))) continue;
    for (const o of there) out.splice(out.indexOf(o), 1);
    out.push(a);
  }
}

// An arrow stands at the end of its line, or touches another one. What looks like one elsewhere is a place where lines cross.
const atEnd = ({ tip, stop }, lines, cap) => stop || lines.some((l) => Math.min(distance(l.a, tip), distance(l.b, tip)) < 0.5 * cap);

// What looks like an arrow but has no even ramp: only one that points at a line or stands on a round is one.
export const points = (a, { lines, rounds }, cap) => atEnd(a, lines, cap) && (a.stop || rounds.some(({ centre, radius }) => Math.abs(distance(centre, a.tip) - radius) < 0.3 * cap));

// A straight line through widths: where it is nothing, and how far the worst one lies beside it.
function ramp(points) {
  const n = points.length;
  if (n < 4) return null;
  const [mx, my] = [0, 1].map((k) => points.reduce((s, p) => s + p[k], 0) / n);
  const slope = points.reduce((s, [x, y]) => s + (x - mx) * (y - my), 0) / points.reduce((s, [x]) => s + (x - mx) ** 2, 0);
  if (!slope) return null;
  return { zero: mx - my / slope, off: Math.max(...points.map(([x, y]) => Math.abs(my + slope * (x - mx) - y))) };
}

// The tip stands at the middle of the line, or on the circle, that it touches; the line of the arrow ends there too.
function touch(a, lines, rounds, cap) {
  let best = null;
  for (const l of lines) {
    const { long, way } = wayOf(l);
    const turn = way[0] * a.way[1] - way[1] * a.way[0];
    if (Math.abs(turn) < 0.3) continue;
    const d = [a.tip[0] - l.a[0], a.tip[1] - l.a[1]];
    const s = (way[1] * d[0] - way[0] * d[1]) / turn; // from the tip along the arrow to the line
    const on = (d[0] + a.way[0] * s) * way[0] + (d[1] + a.way[1] * s) * way[1];
    if (s > -0.6 * cap && s < 0.3 * cap && on > -0.3 * cap && on < long + 0.3 * cap && (best === null || Math.abs(s) < Math.abs(best))) best = s;
  }
  if (best === null) for (const { centre, radius } of rounds) {
    const d = [a.tip[0] - centre[0], a.tip[1] - centre[1]];
    const off = Math.hypot(...d) - radius;
    const along = (d[0] * a.way[0] + d[1] * a.way[1]) / Math.hypot(...d);
    if (Math.abs(off) < 0.3 * cap && Math.abs(along) > 0.5 && (best === null || Math.abs(off) < Math.abs(best))) best = -off / along;
  }
  else a.stop = true;
  if (best !== null) a.tip = a.tip.map((v, i) => v + a.way[i] * best);
  for (const line of lines) for (const [end, other] of [["a", "b"], ["b", "a"]]) {
    const { way, long } = wayOf(line);
    if (Math.abs(way[0] * a.way[0] + way[1] * a.way[1]) > 0.995 && distance(line[end], a.tip) < 0.8 * cap && distance(line[other], a.tip) > long - 0.8 * cap && Math.abs((a.tip[0] - line[other][0]) * way[1] - (a.tip[1] - line[other][1]) * way[0]) < 0.15 * cap) line[end] = [...a.tip];
  }
}
