// Finds arrows and dimension lines among the lines of a CAD page (#5), and what each one measures: two ends, a
// circle, or two sides of an angle. School geometry; the forms of dimension lines are common practice.
// Nothing here looks at the numbers. Original code.

import { distance, toSegment } from "./geometry.js";
import { boxOf, Near } from "./read-near.js";

const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
const cross = (a, b) => a[0] * b[1] - a[1] * b[0];
const minus = (a, b) => [a[0] - b[0], a[1] - b[1]];
const unit = (a) => {
  const l = Math.hypot(...a) || 1;
  return [a[0] / l, a[1] / l];
};
const mid = (a, b) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
const around = (p, r) => [p[0] - r, p[1] - r, p[0] + r, p[1] + r];
const MOST_ARROWS = 3000;

// An arrow is {tip, way, long}: `way` points out of the arrow over its tip. A dot or a slash has no way.
// A head that is short and wide looks like any small triangle: it counts only with a line that runs into the middle of its
// back, and with something to touch at its tip (#40).
function filledArrows(fills, near) {
  const out = [];
  for (const f of fills) {
    if (f.length !== 3 && f.length !== 4) continue;
    let best = null;
    for (let i = 0; i < f.length; i += 1) {
      const rest = f.filter((_, k) => k !== i);
      const [a, b] = [rest[0], rest.at(-1)];
      const foot = mid(a, b);
      const [long, wide] = [distance(f[i], foot), distance(a, b)];
      // Of four corners the last one is the notch at the back of the arrow, on its middle line.
      if (f.length === 4 && toSegment(rest[1], f[i], foot) > 0.12 * long) continue;
      if (Math.abs(distance(f[i], a) - distance(f[i], b)) > 0.12 * long) continue;
      if (long < 1.5 || long > 40 || long > 12 * wide || long < 0.4 * wide || (best && long <= best.long)) continue;
      const head = { tip: f[i], way: unit(minus(f[i], foot)), long };
      if (long >= 1.3 * wide) best = head;
      else {
        const own = lineOf(head, near) ? null : roundOf(head, near);
        if (own !== undefined && touched(near, { ...head, long: distance(f[i], a) }, own)) best = head;
      }
    }
    if (best) out.push(along(best, near));
  }
  return out;
}

// The line that runs into the back of a head, or through all of it, as its way over the tip; null without one.
function lineOf({ tip, way, long }, near) {
  const back = [tip[0] - way[0] * long, tip[1] - way[1] * long];
  const crooked = 0.02 + 0.15 / long; // two corners, each up to 0.07 points off
  let best = null;
  for (const { line } of near.in(boxOf([tip, back]).map((v, i) => v + (i < 2 ? -0.5 : 0.5)))) {
    if (!line) continue;
    const l = distance(line[0], line[1]);
    const u = unit(minus(line[1], line[0]));
    if (l < 1.3 * long || (best && l <= best.l) || Math.abs(cross(way, u)) > crooked || Math.abs(cross(u, minus(tip, line[0]))) > 0.2) continue;
    const s = line.slice(0, 2).map((p) => dot(way, minus(p, tip)));
    if (Math.min(...s) < -1.3 * long && Math.max(...s) > -long - 1) best = { l, way: dot(u, way) > 0 ? u : [-u[0], -u[1]] };
  }
  return best?.way ?? null;
}

// The round line of an angle that goes through the tip and the back of a head; undefined without one.
const roundOf = ({ tip, way, long }, near) => near.in(around(tip, 0.5)).map(({ arc }) => arc).find((arc) => arc && arc.radius >= 4 && arc.sweep * arc.radius > 1.3 * long && arc.sweep < 6.2
  && [0, long].every((s) => Math.abs(distance([tip[0] - way[0] * s, tip[1] - way[1] * s], arc.centre) - arc.radius) < 0.5));

// The way of a head after its line: that is much longer, so a corner that the file has rounded turns it less (#41). A head
// without such a line keeps its own way.
const along = (arrow, near) => ({ ...arrow, way: lineOf(arrow, near) ?? arrow.way });

// The length of two short lines from `tip`, one on each side of the way that comes in there; 0 without them.
function legs(ends, tip, way, long, line, slip) {
  const all = ends.in(around(tip, 0.4)).filter((l) => l !== line).map((l) => (distance(l[0], tip) < distance(l[1], tip) ? l[1] : l[0])).map((p) => ({ l: distance(p, tip), side: cross(way, unit(minus(tip, p))), on: dot(way, unit(minus(tip, p))) })).filter(({ l, on, side }) => l > 1.2 && l < 25 && l < 0.9 * long + 3 && on > 0.75 && Math.abs(side) > 0.08);
  const left = all.find((g) => g.side > 0);
  return left && all.some((g) => g.side < 0 && Math.abs(g.l - left.l) < 0.15 * left.l && Math.abs(g.side + left.side) < slip) ? left.l : 0;
}

// The ends of arcs that can be the round line of an angle. An arrow there is straight, so its way is the one a
// little before the end.
function* tipsOf(arcs) {
  for (const { centre, radius, sweep, ends } of arcs) {
    if (sweep > 6.2 || radius < 4 || sweep * radius < 5) continue;
    for (const [i, tip] of ends.entries()) {
      const back = Math.min(sweep / 2, 4 / radius);
      const a = Math.atan2(tip[1] - centre[1], tip[0] - centre[0]) + (i === 0 ? back : -back);
      yield { tip, way: i === 0 ? [Math.sin(a), -Math.cos(a)] : [-Math.sin(a), Math.cos(a)], sweep: sweep * radius };
    }
  }
}

// An open arrow: two short lines of the same length from the end of a longer line or of an arc.
function openArrows({ lines, arcs }, ends, known) {
  const out = [];
  for (const { tip, way, sweep } of tipsOf(arcs)) {
    const long = known.in(around(tip, 0.8)).length ? 0 : legs(ends, tip, way, sweep, null, 0.25);
    if (long) out.push({ tip, way, long });
  }
  for (const line of lines) {
    const long = distance(line[0], line[1]);
    if (long < 5) continue;
    for (const [tip, other] of [[line[0], line[1]], [line[1], line[0]]]) {
      if (known.in(around(tip, 0.8)).length) continue;
      const way = unit(minus(tip, other));
      const size = legs(ends, tip, way, long, line, 0.1);
      if (size) out.push({ tip, way, long: size });
    }
  }
  return out;
}

// Slashes: a short line at 45 degrees over the end of a longer one or of an arc.
function slashes({ lines, arcs }, ends) {
  const out = [];
  const round = new Near();
  for (const t of tipsOf(arcs)) round.add(t, around(t.tip, 0));
  for (const s of lines) {
    const long = distance(s[0], s[1]);
    if (long < 2.5 || long > 16) continue;
    const centre = mid(s[0], s[1]);
    const way = unit(minus(s[1], s[0]));
    for (const t of round.in(around(centre, 0.5))) if (t.sweep > long && Math.abs(Math.abs(dot(t.way, way)) - Math.SQRT1_2) < 0.25) out.push({ tip: centre, way: t.way, long, slash: true });
    for (const l of ends.in(around(centre, 0.5))) {
      if (l === s || distance(l[0], l[1]) < 1.2 * long) continue;
      const [tip, other] = distance(l[0], centre) < distance(l[1], centre) ? l : [l[1], l[0]];
      const on = unit(minus(tip, other));
      if (distance(tip, centre) < 0.5 && Math.abs(Math.abs(dot(on, way)) - Math.SQRT1_2) < 0.08) out.push({ tip: centre, way: on, long, slash: true });
    }
  }
  return out;
}

export function arrowsOf({ lines, arcs, fills }, near) {
  const ends = new Near();
  for (const l of lines) for (const p of [l[0], l[1]]) ends.add(l, around(p, 0));
  const known = new Near();
  const all = [];
  const keep = (list) => {
    for (const a of list) {
      if (all.length >= MOST_ARROWS || known.in(around(a.tip, 0.4)).some((b) => dot(a.way, b.way) > 0.98)) continue;
      all.push(a);
      known.add(a, around(a.tip, 0));
    }
  };
  keep(filledArrows(fills, near));
  keep(openArrows({ lines, arcs }, ends, known));
  keep(slashes({ lines, arcs }, ends));
  return { arrows: all, ends };
}

// The parts of the straight line through p along `way` that are drawn, as [from, to] measured from p.
function drawn(near, p, way, from, to) {
  const at = (s) => [p[0] + way[0] * s, p[1] + way[1] * s];
  const out = [];
  for (const { line } of near.in(boxOf([at(from), at(to)]).map((v, i) => v + (i < 2 ? -0.5 : 0.5)))) {
    if (!line) continue;
    const [a, b] = [minus(line[0], p), minus(line[1], p)];
    if (Math.abs(cross(way, a)) > 0.5 || Math.abs(cross(way, b)) > 0.5) continue;
    const s = [dot(way, a), dot(way, b)].sort((x, y) => x - y);
    if (s[1] - s[0] > 0.3) out.push(s);
  }
  out.sort((a, b) => a[0] - b[0]);
  const merged = [];
  for (const s of out) {
    const last = merged.at(-1);
    if (last && s[0] < last[1] + 0.8) last[1] = Math.max(last[1], s[1]);
    else merged.push([...s]);
  }
  return merged;
}

// Pairs of arrows on one line. Inside: the line runs between them, whole or with one gap for the number.
// Outside: the arrows point at each other from both sides of a narrow place. `open`: the line has a gap, but no text
// that the page could read stands in it. These are no places for a number; read.js tells of them.
export function pairsOf({ arrows }, near, textsAt) {
  const tips = new Near();
  for (const a of arrows) tips.add(a, around(a.tip, 0));
  const pairs = [];
  const open = [];
  const used = new Set();
  const partners = (a, side, most) => {
    const end = [a.tip[0] + a.way[0] * side * most, a.tip[1] + a.way[1] * side * most];
    return tips.in(boxOf([a.tip, end]).map((v, i) => v + (i < 2 ? -1 : 1))).map((b) => ({ b, s: dot(minus(b.tip, a.tip), a.way) * side, off: Math.abs(cross(a.way, minus(b.tip, a.tip))) }))
      .filter(({ b, s, off }) => b !== a && s > 0.8 && off < 0.7 && dot(a.way, b.way) < -0.995).sort((x, y) => x.s - y.s);
  };
  // How far a line runs on from `at`, and whether the next arrow of a chain stops it (`shut`): what stands beyond
  // another place is not beside this one. The line can also end at the back of that arrow.
  const reach = (at, way, far) => {
    const end = [at[0] + way[0] * (far + 42), at[1] + way[1] * (far + 42)];
    const stops = tips.in(boxOf([at, end]).map((v, i) => v + (i < 2 ? -1 : 1))).filter((b) => Math.abs(dot(b.way, way)) > 0.995 && Math.abs(cross(way, minus(b.tip, at))) < 0.7)
      .map((b) => ({ s: dot(minus(b.tip, at), way), long: b.long })).filter(({ s, long }) => s > 0.8 && s < far + long + 1.6).map(({ s }) => s);
    return stops.length ? { far: Math.min(far, ...stops), shut: true } : { far, shut: false };
  };
  for (const a of arrows) {
    if (used.has(a)) continue;
    const back = [-a.way[0], -a.way[1]];
    for (const { b, s } of partners(a, -1, 3000).slice(0, 12)) {
      if (used.has(b)) continue;
      const parts = drawn(near, a.tip, back, 0, s).map(([x, y]) => [Math.max(0, x), Math.min(s, y)]).filter(([x, y]) => y > x);
      const gaps = [];
      let at = 0;
      for (const [x, y] of [...parts, [s, s]]) {
        if (x - at > Math.max(a.long, b.long) + 1) gaps.push([at, x]);
        at = Math.max(at, y);
      }
      if (!parts.length || gaps.length > 1) continue;
      const gap = gaps[0] ?? null;
      const hole = gap && [a.tip[0] + (back[0] * (gap[0] + gap[1])) / 2, a.tip[1] + (back[1] * (gap[0] + gap[1])) / 2];
      const texts = gap ? textsAt(hole) : [];
      if (gap && !texts.length) {
        const ends = gap.map((v) => [a.tip[0] + back[0] * v, a.tip[1] + back[1] * v]);
        if (!open.some((o) => o.of.includes(a) || o.of.includes(b))) open.push({ p: a.tip, q: b.tip, way: back, long: s, open: ends, of: [a, b] });
        continue;
      }
      // The line can go on beyond its arrows, to a number that stands outside. In a place that is shorter than its
      // arrows, as a small hole, their other ends stick out, and the line goes on from there.
      const [low, high] = [Math.min(0, s - b.long + 0.8), Math.max(s, a.long - 0.8)];
      const over = drawn(near, a.tip, back, -200, s + 200).filter(([x, y]) => x < high + (high > s ? 1.6 : 0) && y > low - (low < 0 ? 1.6 : 0)).reduce(([x, y], [u, v]) => [Math.min(x, u), Math.max(y, v)], [0, s]);
      used.add(a).add(b);
      const [before, after] = [reach(a.tip, a.way, Math.max(0, -over[0])), reach(b.tip, back, Math.max(0, over[1] - s))];
      pairs.push({ p: a.tip, q: b.tip, way: back, long: s, inside: true, gap: hole, texts, from: -before.far, to: s + after.far, shut: [before.shut, after.shut], of: [a, b] });
      break;
    }
  }
  // No other arrow stands inside of a narrow place: beyond one, a different size begins.
  const free = (a, s) => !tips.in(boxOf([a.tip, [a.tip[0] + a.way[0] * s, a.tip[1] + a.way[1] * s]]).map((v, i) => v + (i < 2 ? -1 : 1)))
    .some((b) => Math.abs(cross(a.way, minus(b.tip, a.tip))) < 0.7 && dot(minus(b.tip, a.tip), a.way) > 0.8 && dot(minus(b.tip, a.tip), a.way) < s - 0.8);
  // Each arrow has its own piece of line behind it, and something to touch at its tip.
  const tail = (x) => drawn(near, x.tip, [-x.way[0], -x.way[1]], -1, 400).filter(([u, v]) => u < x.long + 1.5 && v > x.long + 1).map(([, v]) => v)[0];
  const outside = (a, { b, s }) => {
    const [ta, tb] = [tail(a), tail(b)];
    if (!ta || !tb || ![a, b].every((x) => touched(near, x))) return null;
    const [low, high] = [reach(a.tip, [-a.way[0], -a.way[1]], ta), reach(b.tip, a.way, tb)];
    return { p: a.tip, q: b.tip, way: a.way, long: s, inside: false, gap: null, from: -low.far, to: s + high.far, shut: [low.shut, high.shut], of: [a, b], alone: free(a, s) && [a, b].some((x) => !used.has(x)) };
  };
  // Two narrow places side by side: a number between the inner arrows can belong to them, or to one of the narrow
  // places. Both ways are kept (`not`), and the scale decides. In a chain whose line is not broken, two sizes side by
  // side share an arrow (`beside`).
  const either = new Map();
  const same = (p, q, all) => pairs.some((d) => (all || d.inside) && ((distance(d.p, p) < 1 && distance(d.q, q) < 1) || (distance(d.p, q) < 1 && distance(d.q, p) < 1)));
  for (const d of [...pairs]) {
    const on = d.gap || d.from < -1 || d.to > d.long + 1;
    for (const a of d.of) {
      const next = !a.slash && partners(a, 1, 1500).find(({ b }) => !b.slash);
      if (!next || !free(a, next.s) || same(a.tip, next.b.tip, !d.gap)) continue;
      // Arrows that both have a line of their own stand between two separate sizes, unless that line goes on. A number
      // that stands right there can still be the one of the place between them; without one it is no missing size.
      if (!on && used.has(next.b)) {
        const between = !either.has(a) && !either.has(next.b) && outside(a, next);
        if (between) pairs.push({ ...between, from: 0, to: next.s, shut: [true, true], alone: false, beside: pairs.filter((o) => o.of?.some((x) => x === a || x === next.b)) });
        continue;
      }
      let other = either.get(a);
      if (!other && !either.has(next.b)) other = outside(a, next);
      if (!other) continue;
      if (!either.has(a)) pairs.push(other);
      either.set(a, other).set(next.b, other);
      const way = d.gap ? "not" : "beside";
      (other[way] ??= []).push(d);
      (d[way] ??= []).push(other);
    }
  }
  for (const a of arrows) {
    if (used.has(a) || either.has(a) || a.slash) continue;
    // The other arrow can also be the end of the next dimension in a chain.
    const all = partners(a, 1, 1500).filter(({ b }) => !b.slash);
    const found = all.find(({ b }) => !used.has(b)) ?? all[0];
    const pair = found && outside(a, found);
    if (!pair) continue;
    used.add(a).add(found.b);
    pairs.push(pair);
  }
  return { pairs, open, left: arrows.filter((a) => !used.has(a) && !either.has(a)) };
}

// Is there a line or a curve at the tip that is not the arrow's own? `own`: the round line that it stands on.
function touched(near, { tip, way, long }, own = null) {
  return near.in(around(tip, 1.2)).some(({ line, arc }) => {
    if (arc && arc === own) return false;
    if (arc) return Math.abs(distance(tip, arc.centre) - arc.radius) < 1.2;
    const l = distance(line[0], line[1]);
    return l > 0.3 * long && Math.abs(cross(way, unit(minus(line[1], line[0])))) > 0.3 && toSegment(tip, line[0], line[1]) < 1.2 && !(distance(line[0], tip) < 0.3 && l < 1.3 * long) && !(distance(line[1], tip) < 0.3 && l < 1.3 * long);
  });
}

// The lines from an arrow to its words: the one behind it, and the one that goes on over its tip, as from the middle
// of a round over the arrow to the number.
export const leadersOf = (arrow, ends, near) => [leaderOf(arrow, ends, near), leaderOf({ ...arrow, way: [-arrow.way[0], -arrow.way[1]], long: 0 }, ends, near, true)].filter(Boolean);

// A list of points from the tip to the free end, at most five pieces.
function leaderOf(arrow, ends, near, over = false) {
  const path = [arrow.tip];
  const back = [-arrow.way[0], -arrow.way[1]];
  const far = drawn(near, arrow.tip, back, -0.5, 1500).find(([u, v]) => u < arrow.long + 1.5 && v > arrow.long + 0.5);
  const gone = new Set();
  if (far) path.push([arrow.tip[0] + back[0] * far[1], arrow.tip[1] + back[1] * far[1]]);
  else if (over) return null;
  else {
    // An arrow that does not lie exactly on its line.
    const own = ends.in(around(arrow.tip, 1)).map((l) => [l, distance(l[0], arrow.tip) < distance(l[1], arrow.tip) ? l[1] : l[0]]).find(([, p]) => distance(p, arrow.tip) > 1.3 * arrow.long && dot(back, unit(minus(p, arrow.tip))) > 0.94);
    if (!own) return null;
    gone.add(own[0]);
    path.push(own[1]);
  }
  for (let i = 0; i < 3; i += 1) {
    const [last, before] = [path.at(-1), path.at(-2)];
    const way = unit(minus(last, before));
    const next = ends.in(around(last, 0.6)).filter((l) => !gone.has(l)).map((l) => {
      gone.add(l);
      return distance(l[0], last) < distance(l[1], last) ? l[1] : l[0];
    }).filter((p) => distance(p, last) > 1 && dot(way, unit(minus(p, last))) > -0.8 && Math.abs(cross(way, unit(minus(p, last)))) > 0.02);
    if (next.length !== 1) break;
    path.push(next[0]);
  }
  return path;
}

// Arcs with the same middle and radius are one circle, whole or in parts.
export function circlesOf(arcs) {
  const near = new Near();
  const out = [];
  for (const a of arcs) {
    const o = near.in(around(a.centre, 0.4)).find((c) => Math.abs(c.radius - a.radius) < 0.3 && c.dash === a.dash);
    if (o) {
      o.sweep = Math.min(2 * Math.PI, o.sweep + a.sweep);
      o.off = Math.max(o.off ?? 0, a.off ?? 0);
      o.arcs.push(a);
      continue;
    }
    const c = { centre: a.centre, radius: a.radius, sweep: a.sweep, dash: a.dash, off: a.off, arcs: [a] };
    out.push(c);
    near.add(c, around(c.centre, 0));
  }
  return out;
}

// The circle that an arrow points at, straight to or from its middle.
export function circleAt({ tip, way }, circles) {
  let best = null;
  for (const c of circles) {
    const off = Math.abs(distance(tip, c.centre) - c.radius);
    if (off > Math.max(0.8, 0.02 * c.radius) || c.radius < 0.8) continue;
    const slip = Math.abs(cross(way, unit(minus(tip, c.centre))));
    if (slip < 0.12 && !onArc(tip, c)) continue;
    if (slip < 0.12 && (!best || off + 5 * slip < best.score)) best = { circle: c, score: off + 5 * slip };
  }
  return best?.circle ?? null;
}

// An arc may be continued by a thin line for its arrow, so a tip up to a third beyond its ends counts.
const onArc = (tip, c) => c.sweep > 4 || c.arcs.some((a) => {
  const at = Math.atan2(tip[1] - c.centre[1], tip[0] - c.centre[0]);
  const along = (((at - a.from) % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI);
  return along < a.sweep * 1.34 || along > 2 * Math.PI - a.sweep * 0.34;
});

// Arcs with an arrow at an end, by their middle: the dimension lines of angles. {centre, radius, tips}.
export function fansOf(circles, arrows) {
  const out = [];
  for (const c of circles) {
    if (c.sweep > 6.2 || c.radius < 4) continue;
    const tips = arrows.filter(({ tip, way }) => Math.abs(distance(tip, c.centre) - c.radius) < 0.8 && Math.abs(dot(way, unit(minus(tip, c.centre)))) < 0.35 && c.arcs.some((a) => a.ends.some((e) => distance(e, tip) < 12)));
    if (tips.length >= 2) out.push({ centre: c.centre, radius: c.radius, off: c.off, arcs: c.arcs, tips: tips.map((a) => a.tip) });
  }
  return out;
}

// Three points on a circle that are on the page, for a mark: the first one near `at`.
export function onCircle({ centre, radius, arcs = [], sweep = 7 }, at, page) {
  const point = (a) => [centre[0] + radius * Math.cos(a), centre[1] + radius * Math.sin(a)];
  if (sweep < 6 && arcs.length) {
    // Of two that are as long, but for the rounding in the file, the first one.
    const longest = arcs.reduce((a, b) => (b.sweep > a.sweep + 1e-3 ? b : a));
    return [0, 0.5, 1].map((t) => point(longest.from + t * longest.sweep));
  }
  const first = Math.atan2(at[1] - centre[1], at[0] - centre[0]);
  const fine = Array.from({ length: 36 }, (_, i) => point(first + (i * Math.PI) / 18)).filter(([x, y]) => x >= 0 && y >= 0 && x <= page.width && y <= page.height);
  return fine.length < 3 ? null : [0, Math.floor(fine.length / 3), Math.floor((2 * fine.length) / 3)].map((i) => fine[i]);
}
