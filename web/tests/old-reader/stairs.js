// Slanted lines and rounds that a file draws as a staircase (#89): its places lie on a coarse grid, as of 1/600 inch, and the
// path goes from one to the next, level, upright or across, or in short strokes that are some steps of the grid long. Here such
// a path becomes the straight lines and the rounds that it shows, each as long as all its places lie on it, to about one step of
// the grid. The circle through many points is Kasa's (read-arcs.js). Original code.

import { distance } from "../../page/geometry.js";
import { fit } from "../../page/read-arcs.js";

const STEP = 0.35; // points: a step across a grid of 1/300 inch
const LEAST = 12; // so many steps are a staircase
const LONG = 8; // points: a longer stroke is a side
const FINE = 0.08; // points: places on a finer grid are as good as exact
const SLIP = 0.01; // points: the file rounds its numbers too
const EXACT = 0.01; // points, for level, upright and across
const SMALL = 1.5; // points: a smaller round is not told from a corner
const FEW = 5; // strokes: a circle goes through any three places, so fewer are not told from corners
const CORNER = 0.6; // radians: strokes that turn by more, one with another, meet at corners, as in content.js

const isStep = ([x, y], [u, v]) => {
  const [a, b] = [Math.abs(u - x), Math.abs(v - y)];
  return Math.max(a, b) <= STEP && (Math.min(a, b) < EXACT || Math.abs(a - b) < EXACT);
};

const partsOf = (points) => points.slice(1).flatMap((p, i) => [Math.abs(p[0] - points[i][0]), Math.abs(p[1] - points[i][1])]);

// The grid that the places of short strokes lie on: along x and y each stroke is a whole number of its steps. 0: there is none.
function gridOf(points) {
  const parts = partsOf(points).filter((v) => v > SLIP).sort((a, b) => a - b);
  const least = parts[0] ?? 0;
  for (let k = 1; least / k >= FINE; k += 1) {
    let grid = least / k;
    if (grid > STEP) continue;
    // From the shortest to the longest: each one says more exactly how wide a step is.
    if (parts.every((v) => {
      const n = Math.round(v / grid);
      const fits = Math.abs(v - n * grid) <= SLIP;
      grid = v / n;
      return fits;
    })) return grid;
  }
  return 0;
}

// Where so many steps follow each other that are all like this, as [first, last].
function rows(points, bent, like) {
  const out = [];
  let from = 0;
  for (let i = 0; i < points.length; i += 1) {
    if (i < points.length - 1 && !bent[i] && like(points[i], points[i + 1])) continue;
    if (i - from >= LEAST) out.push([from, i]);
    from = i + 1;
  }
  return out;
}

// The rough parts of a run of points, as [first, last, how wide a step of the grid is]: short strokes on a grid that show a
// round, and staircases. `bent[i]`: the step from i to i + 1 is a part of a curve.
export function stairsIn(points, bent) {
  return rows(points, bent, (p, q) => distance(p, q) <= LONG).flatMap(([from, to]) => {
    const some = points.slice(from, to + 1);
    const stairs = rows(some, bent.slice(from, to), isStep).map(([a, b]) => [from + a, from + b, partsOf(points.slice(from + a, from + b + 1)).reduce((most, v) => Math.max(most, v), 0)]);
    if (stairs.length) return stairs;
    const grid = gridOf(some);
    const out = { lines: [], arcs: [] };
    if (grid) smooth(some, grid, out);
    return out.arcs.length ? [[from, to, grid]] : [];
  });
}

// Do these places lie on the straight line from the first to the last one?
function isLine(points, off) {
  const [a, z] = [points[0], points.at(-1)];
  const long = distance(a, z);
  return points.every((p) => (long ? Math.abs((z[0] - a[0]) * (p[1] - a[1]) - (z[1] - a[1]) * (p[0] - a[0])) / long : distance(p, a)) <= off
    && distance(p, a) <= long + off && distance(p, z) <= long + off);
}

// The round through these places as an arc like those of content.js, or null. It never goes back by more than a step.
function roundOf(points, off) {
  const c = fit(points);
  if (!c || !(c.radius >= SMALL && c.radius < 5000) || c.off > off) return null;
  // A stroke that leaves its round by more than that is seen to be straight: the side of a polygon.
  if (points.some((p, i) => i && distance(points[i - 1], p) ** 2 > 8 * c.radius * off)) return null;
  const at = (p) => Math.atan2(p[1] - c.centre[1], p[0] - c.centre[0]);
  let [turn, low, high, back] = [0, 0, 0, [0, 0]];
  for (let i = 1; i < points.length; i += 1) {
    const step = at(points[i]) - at(points[i - 1]);
    turn += Math.atan2(Math.sin(step), Math.cos(step));
    [low, high] = [Math.min(low, turn), Math.max(high, turn)];
    back = [Math.max(back[0], high - turn), Math.max(back[1], turn - low)];
  }
  if (back[turn > 0 ? 0 : 1] * c.radius > 2 * off) return null;
  const [first, last] = turn > 0 ? [points[0], points.at(-1)] : [points.at(-1), points[0]];
  return { centre: c.centre, radius: c.radius, off: c.off, from: at(first), sweep: Math.min(2 * Math.PI, Math.abs(turn)), ends: [first, last] };
}

// Is this a round of enough strokes, or only a circle through a few corners?
function isRound(arc, points) {
  const strokes = points.filter((p, i) => i && distance(points[i - 1], p) > SLIP).length;
  return strokes >= FEW && arc.sweep <= CORNER * strokes;
}

// The most places from the first one on for which this holds, at least two: always twice as many, then the halves between.
function longest(points, holds) {
  let [good, bad] = [2, Infinity];
  while (good < points.length && bad === Infinity) {
    const next = Math.min(points.length, good * 2);
    if (holds(points.slice(0, next))) good = next;
    else bad = next;
  }
  while (bad - good > 1 && bad < Infinity) {
    const next = (good + bad) >> 1;
    if (holds(points.slice(0, next))) good = next;
    else bad = next;
  }
  return good;
}

// A line runs a little into the round that it touches, and a round into its line: for a few steps the places lie on both. The joint
// is taken in the middle of these. `next`: does a place lie on what follows?
function joint(points, from, at, next) {
  let first = at;
  while (first > from + 1 && next(points[first - 1])) first -= 1;
  return (first + at) >> 1;
}

// The lines and rounds of one rough part, into {lines, arcs}. `grid`: how wide a step is.
export function smooth(points, grid, out) {
  const off = 1.1 * grid + 0.02;
  const pieces = []; // {from, to, arc}
  for (let from = 0; from < points.length - 1;) {
    const rest = points.slice(from);
    const line = longest(rest, (some) => isLine(some, off));
    const most = longest(rest, (some) => isLine(some, off) || roundOf(some, off) !== null);
    // A line and the first steps of the round behind it also lie on a very large circle: then it is the line.
    const round = line < 0.7 * most ? roundOf(rest.slice(0, most), off) : null;
    const arc = round && isRound(round, rest.slice(0, most)) ? round : null;
    const to = from + (arc ? most : line) - 1;
    pieces.push({ from, to, arc });
    from = to;
  }
  for (const [i, b] of pieces.slice(1).entries()) {
    const a = pieces[i];
    if (Boolean(a.arc) === Boolean(b.arc)) continue;
    const [p, q] = [points[b.from], points[b.to]];
    const long = distance(p, q);
    const next = b.arc ? (o) => Math.abs(distance(o, b.arc.centre) - b.arc.radius) <= off
      : (o) => long > 0 && Math.abs((q[0] - p[0]) * (o[1] - p[1]) - (q[1] - p[1]) * (o[0] - p[0])) / long <= off;
    a.to = b.from = joint(points, a.from, a.to, next);
  }
  for (const { from, to, arc } of pieces) {
    const own = arc && (roundOf(points.slice(from, to + 1), off) ?? arc);
    if (own) out.arcs.push(own);
    else if (distance(points[from], points[to]) > 0.01) out.lines.push([points[from], points[to]]);
  }
}
