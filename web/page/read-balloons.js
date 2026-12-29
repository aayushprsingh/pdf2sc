// Numbers in circles (balloons) and their leader lines: in a view they are no rules of a table (#64). The same rule stands in
// reader/src/sizes/balloons.rs. Common practice. Original code.

import { distance, toSegment } from "./geometry.js";
import { ringOf } from "./read-box.js";
import { middle } from "./read-texts.js";

const around = ([x, y], r) => [x - r, y - r, x + r, y + r];
const linesIn = (near, box) => near.in(box).flatMap(({ line }) => (line ? [line] : []));

// The small circle around a number, drawn whole or as many strokes: {c, r, own: its strokes}, or null.
function circleOf(near, r) {
  const [at, em] = [middle(r), r.size];
  const fits = (c, radius) => radius > 0.6 * em && radius < 2 * em && distance(c, at) < 0.4 * em;
  const arc = near.in(around(at, 1)).map((s) => s.arc).filter((a) => a && a.sweep > 6 && fits(a.centre, a.radius)).sort((a, b) => a.radius - b.radius)[0];
  if (arc) return { c: arc.centre, r: arc.radius, own: [] };
  const ring = ringOf(linesIn(near, around(at, 2.5 * em)), 3 * em);
  return ring && fits(ring.c, ring.r) ? ring : null;
}

// Is p-q a short level or upright piece that leads straight out of the circle, as the text runs?
function isShelf(run, { c, r }, p, q) {
  const [[u0, v0], [u1, v1], [uc, vc]] = [p, q, c].map((x) => run.local(x));
  const flat = Math.abs(v0 - v1) < 0.5 && Math.abs(v0 - vc) < 0.45 * r;
  const upright = Math.abs(u0 - u1) < 0.5 && Math.abs(u0 - uc) < 0.45 * r;
  const outward = distance(p, c) < 0.25 * r || (q[0] - p[0]) * (p[0] - c[0]) + (q[1] - p[1]) * (p[1] - c[1]) > 0;
  return (flat || upright) && outward && distance(p, q) <= 6 * r;
}

// The one line that goes on from the bend q, or null: at an arrow, a crossing or a fork there is none.
function nextLeg(near, line, q) {
  if (near.arrows.in(around(q, 1.5)).length) return null;
  const joined = [];
  for (const l of linesIn(near, around(q, 0.8))) {
    if (l === line) continue;
    if (distance(q, l[0]) < 0.6 || distance(q, l[1]) < 0.6) joined.push(l);
    else if (toSegment(q, l[0], l[1]) < 0.6) return null;
  }
  return joined.length === 1 ? joined[0] : null;
}

// {runs: Set of the numbers in circles, lines: Set of the lines that make up such circles or lead from them}.
export function balloonsOf(runs, near) {
  const [balloons, lines] = [new Set(), new Set()];
  for (const run of runs) {
    const circle = !run.frame && /^\d{1,3}$/.test(run.text) && Number(run.text) >= 1 ? circleOf(near, run) : null;
    if (!circle) continue;
    balloons.add(run);
    for (const l of circle.own) lines.add(l);
    const { c, r } = circle;
    const inOrOn = (p) => Math.abs(distance(p, c) - r) <= 0.25 * r + 0.8 || distance(p, c) < 0.25 * r;
    const inside = (p) => distance(p, c) <= 1.25 * r + 0.8;
    for (const l of linesIn(near, around(c, r + 1.5))) {
      const out = [[l[0], l[1]], [l[1], l[0]]].find(([p, q]) => inOrOn(p) && distance(q, c) > r + 0.8);
      if (inside(l[0]) && inside(l[1])) lines.add(l);
      else if (out) {
        lines.add(l);
        const leg = isShelf(run, circle, ...out) ? nextLeg(near, l, out[1]) : null;
        if (leg) lines.add(leg);
      }
    }
  }
  return { runs: balloons, lines };
}
