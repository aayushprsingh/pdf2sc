// The texts and lines of a PDF page, from the public API of pdf.js (#5, #6): each text with its place, each
// line, circle and filled shape, in points of the page as it is shown, y down. What a page hides (a layer that
// is off, the invisible text under a scan) is not taken. Path codes and operators: pdf.js, ISO 32000-1. Original code.

import { apply, bestCircle, circle, distance } from "../../page/geometry.js";
import { inSight, PEN, penAfter, written } from "./in-sight.js";
import { addOpaque, picturesAt } from "./opaque.js";
import { smooth, stairsIn } from "./stairs.js";

// A page with more than this is no drawing of one part, or it is hostile. It is then not read, and says so.
export const MOST = { texts: 6000, letters: 100_000, lines: 60_000, steps: 400_000 };
const MOST_COMMENTS = 200;
const ROUND = 2 * Math.PI;
const times = (m, n) => [
  m[0] * n[0] + m[2] * n[1], m[1] * n[0] + m[3] * n[1], m[0] * n[2] + m[2] * n[3], m[1] * n[2] + m[3] * n[3],
  m[0] * n[4] + m[2] * n[5] + m[4], m[1] * n[4] + m[3] * n[5] + m[5],
];

// The circle's arc through these points in their order: {centre, radius, from, to, points}, or null. `from` to
// `to` runs the way of growing angles.
function arcOf(points) {
  const [a, z] = [points[0], points.at(-1)];
  const closed = distance(a, z) < 0.02 * distance(a, points[points.length >> 1]);
  const third = Math.floor(points.length / 3);
  const c = closed ? circle(a, points[third], points[2 * third]) : circle(a, points[points.length >> 1], z);
  if (!c || c.radius > 5000) return null;
  // A place with one digit after the point is up to 0.07 off, and so is the circle through three of them (#41).
  const off = Math.max(0.05, Math.min(0.15, 0.02 * c.radius), 0.006 * c.radius);
  return arcOn(points, c, off);
}

// The arc from the first to the last of these points, when each is so near to the circle and they go on in one direction.
function arcOn(points, c, off) {
  const [a, z] = [points[0], points.at(-1)];
  const farthest = points.reduce((most, p) => Math.max(most, Math.abs(distance(p, c.centre) - c.radius)), 0);
  if (!(farthest <= off)) return null;
  let sweep = 0;
  for (let i = 1; i < points.length; i += 1) {
    const [u, v] = [points[i - 1], points[i]].map((p) => [p[0] - c.centre[0], p[1] - c.centre[1]]);
    const step = Math.atan2(u[0] * v[1] - u[1] * v[0], u[0] * v[0] + u[1] * v[1]);
    if (sweep && step * sweep < 0) return null;
    sweep += step;
  }
  if (Math.abs(sweep) < 0.05) return null;
  const at = (p) => Math.atan2(p[1] - c.centre[1], p[0] - c.centre[0]);
  const [first, last] = sweep > 0 ? [a, z] : [z, a];
  return { ...c, off: farthest, from: at(first), sweep: Math.min(ROUND, Math.abs(sweep)), ends: [first, last] };
}

// Which steps of a round of short strokes are much longer than the others: a flat, as on a D-shaped shaft (#45). The
// places of a file can be rounded to 0.1, which makes a step up to 0.15 longer.
function flatsOf(points) {
  const long = points.slice(1).map((p, i) => distance(points[i], p));
  const steps = long.filter((l) => l > 0).sort((a, b) => a - b); // a corner that is written twice makes a step of no length
  const most = 1.5 * steps[steps.length >> 1] + 0.2;
  return long.flatMap((l, i) => (l > most ? [i] : []));
}

// A ring of short strokes whose places are on a grid of up to 0.12: one arc, by all of its corners (#201). A closed one, or more than
// half of one, as around a thread: less does not say well enough where its middle is.
function ringOf(points) {
  if (flatsOf(points).length) return null;
  const c = bestCircle(points.slice(1));
  const ring = c && arcOn(points, c, Math.min(0.11, 0.03 * c.radius));
  return ring && ring.sweep > Math.PI ? ring : null;
}

// Lines and arcs of a round with straight sides in one path (#89): each step that is much longer than the others is a line, and
// what lies between two of them is an arc or a row of lines.
function cutAt(flats, points, out) {
  let from = 0;
  for (const i of [...flats, points.length - 1]) {
    const part = points.slice(from, i + 1);
    const arc = part.length >= 5 ? arcOf(part) : null;
    if (arc) out.arcs.push(arc);
    else for (let k = 1; k < part.length; k += 1) if (distance(part[k - 1], part[k]) > 0.01) out.lines.push([part[k - 1], part[k]]);
    if (i < points.length - 1) out.lines.push([points[i], points[i + 1]]);
    from = i + 1;
  }
}

// Splits one run of points into straight lines and arcs. A circle often comes as many short lines.
function split(points, bent, out) {
  // All of it first: with rounded places the short steps of one round do not turn evenly (#41).
  const all = points.length >= 12 && !bent.includes(true) ? arcOf(points) ?? ringOf(points) : null;
  if (all) {
    const flats = flatsOf(points);
    if (!flats.length) {
      out.arcs.push(all);
      return;
    }
    // A closed one is turned so that it ends with a flat: then no piece of the round is cut at the first corner.
    const cut = flats[0] + 1;
    const turned = distance(points[0], points.at(-1)) <= 0.01;
    const ring = turned ? [...points.slice(cut), ...points.slice(1, cut + 1)] : points;
    cutAt(flatsOf(ring), ring, out);
    return;
  }
  // Each part on a coarse grid by itself, and what is drawn before, between and behind them.
  const stairs = stairsIn(points, bent);
  if (stairs.length) {
    let at = 0;
    for (const [from, to, grid] of [...stairs, [points.length - 1, points.length - 1]]) {
      if (from > at) split(points.slice(at, from + 1), bent.slice(at, from), out);
      if (to > from) smooth(points.slice(from, to + 1), grid, out);
      at = to;
    }
    return;
  }
  let i = 0;
  while (i < points.length - 1) {
    let j = i + 1;
    if (bent[i]) while (j < points.length - 1 && bent[j]) j += 1;
    else {
      // Short steps that all turn the same way by about the same angle.
      const turn = (k) => {
        const [a, b, c] = [points[k - 1], points[k], points[k + 1]];
        return Math.atan2((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]), (b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1]));
      };
      let way = 0;
      while (j < points.length - 1 && !bent[j]) {
        const t = turn(j);
        if (Math.abs(t) > 0.6 || Math.abs(t) < 0.002 || (way && (t * way < 0 || Math.abs(t) > 2.5 * Math.abs(way) || Math.abs(t) < 0.4 * Math.abs(way)))) break;
        way = t;
        j += 1;
      }
    }
    const part = points.slice(i, j + 1);
    const arc = part.length >= 5 ? arcOf(part) : null;
    if (arc) out.arcs.push(arc);
    else cutAt(bent[i] || part.length < 5 ? [] : flatsOf(part), part, out);
    i = j;
  }
}

// The runs of a path as points on the page; `bent[i]`: the step from point i to i + 1 is a part of a curve.
function* runs(data, m) {
  let [points, bent] = [[], []];
  const on = (x, y) => apply(m, [x, y]);
  for (let i = 0; i < data.length;) {
    const code = data[i];
    if (code === 0) {
      if (points.length > 1) yield { points, bent, closed: false };
      [points, bent] = [[on(data[i + 1], data[i + 2])], []];
      i += 3;
    } else if (code === 1) {
      points.push(on(data[i + 1], data[i + 2]));
      bent.push(false);
      i += 3;
    } else if (code === 2 || code === 3) {
      const last = points.at(-1) ?? [0, 0];
      const n = code === 2 ? 3 : 2;
      const q = [last, ...Array.from({ length: n }, (_, k) => on(data[i + 1 + 2 * k], data[i + 2 + 2 * k]))];
      for (let s = 1; s <= 8; s += 1) {
        let p = q;
        const t = s / 8;
        while (p.length > 1) p = p.slice(1).map((b, k) => [p[k][0] + (b[0] - p[k][0]) * t, p[k][1] + (b[1] - p[k][1]) * t]);
        points.push(p[0]);
        bent.push(true);
      }
      i += 1 + 2 * n;
    } else {
      if (points.length > 1) {
        // One line that is closed goes back over itself: it is that one line, not two (#301).
        if (distance(points[0], points.at(-1)) > 0.01 && points.length > 2) {
          points.push(points[0]);
          bent.push(false);
        }
        yield { points, bent, closed: true };
        [points, bent] = [[points[0]], []];
      }
      i += 1;
    }
  }
  if (points.length > 1) yield { points, bent, closed: false };
}

function filled(run, out) {
  const corners = run.points.filter((p, i) => i === 0 || distance(p, run.points[i - 1]) > 0.02);
  if (corners.length > 1 && distance(corners[0], corners.at(-1)) <= 0.02) corners.pop();
  // Some programs draw a line as a thin filled box.
  if (corners.length === 4) {
    const sides = corners.map((p, i) => distance(p, corners[(i + 1) % 4]));
    const [s, t] = [Math.max(sides[0], sides[2]), Math.max(sides[1], sides[3])];
    if (Math.min(s, t) < 1.5 && Math.max(s, t) > 6 * Math.min(s, t)) {
      const mid = (a, b) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
      const [a, b, c, d] = corners;
      out.lines.push(s > t ? [mid(a, d), mid(b, c)] : [mid(a, b), mid(c, d)]);
      return;
    }
  }
  if (corners.length > 60) addOpaque(out.opaque, around(corners));
  else if (corners.length >= 3) out.fills.push(corners);
}

// The part of box a that is in box b; a box: [x0, y0, x1, y1].
const inner = (a, b) => (a ? [Math.max(a[0], b[0]), Math.max(a[1], b[1]), Math.min(a[2], b[2]), Math.min(a[3], b[3])] : b);
const around = (points) => [Math.min, Math.min, Math.max, Math.max].map((f, i) => f(...points.map((p) => p[i % 2])));
const boxOn = (m, [a, b, c, d]) => around([[a, b], [c, b], [c, d], [a, d]].map((p) => apply(m, p)));

// A font without widths in the file: then the place of a text is known, but not how long it is.
const unmeasured = ({ width, height }) => Math.abs(width) < 0.01 * height;

// How much of the letters of a text, 0 to 1, lies inside of a clip.
function share(piece, clip) {
  const { text, at: [x, y], along: [u, v], height } = piece;
  const width = unmeasured(piece) ? 0.5 * height * text.length : piece.width;
  const box = around([0, width].flatMap((s) => [0, 0.7 * height].map((t) => [x + u * s + v * t, y + v * s - u * t])));
  const part = inner(box, clip);
  return Math.max(0, part[2] - part[0]) * Math.max(0, part[3] - part[1]) / Math.max(1e-9, (box[2] - box[0]) * (box[3] - box[1]));
}

// How much of each piece of a text is inside of its own clip (#27). A piece is measured where it is drawn, but only when
// the pieces together are as long as the text and lie in it; else the whole text is. What cannot be measured is
// never none, so that it is not left out.
function shares(text, pieces) {
  const [{ at: [x, y], along: [u, v], height }, blind] = [text, unmeasured(text)];
  const width = blind ? 0.5 * height * text.text.length : text.width;
  const inside = ({ at, along, width: w }) => {
    const [dx, dy] = [at[0] + (along[0] * w) / 2 - x, at[1] + (along[1] * w) / 2 - y];
    return Math.abs(dy * u - dx * v) < height && dx * u + dy * v > -height && dx * u + dy * v < width + height;
  };
  const long = pieces.reduce((n, { place }) => n + (place?.width ?? NaN), 0);
  const own = pieces.length > 1 && (blind || (long > 0.5 * width && long < 1.1 * width + height)) && pieces.every(({ place }) => place && inside(place));
  return pieces.map(({ clip, place }) => {
    const s = share(own ? place : text, clip);
    return blind || (pieces.length > 1 && !own && s > 0) ? Math.max(s, 0.05) : s;
  });
}

// Walks through the operators of the page. Returns {lines, arcs, fills, opaque (opaque.js), pictures, unseen, drawn: its texts in their
// order as [{text, hidden, clip, place}]}, or null when it is too much.
function shapes({ fnArray, argsArray }, OPS, viewport, layers) {
  const out = { lines: [], arcs: [], fills: [], opaque: [], pictures: 0, drawn: [], unseen: 0 };
  const FILLS = new Set([OPS.fill, OPS.eoFill, OPS.fillStroke, OPS.eoFillStroke, OPS.closeFillStroke, OPS.closeEOFillStroke]);
  const STROKES = new Set([OPS.stroke, OPS.closeStroke, OPS.fillStroke, OPS.eoFillStroke, OPS.closeFillStroke, OPS.closeEOFillStroke]);
  const CLOSES = new Set([OPS.closeStroke, OPS.closeFillStroke, OPS.closeEOFillStroke]);
  const PICTURES = new Set([OPS.paintImageXObject, OPS.paintInlineImageXObject, OPS.paintImageMaskXObject, OPS.paintImageXObjectRepeat]);
  // `clip`: the box around all clip paths, outside of which nothing is seen; null: there is none.
  let state = { m: viewport.transform, mode: 0, dash: false, clip: null, pen: PEN };
  let cuts = false; // the next path is a clip path
  const stack = [];
  const groups = []; // of marked content: is it hidden?
  let notes = 0; // inside of an annotation
  let steps = 0;
  let letters = 0;
  const stroked = ({ points, bent, dash }) => {
    const part = { lines: [], arcs: [] };
    split(points, bent, part);
    for (const [a, b] of part.lines) out.lines.push([a, b, dash]);
    for (const arc of part.arcs) out.arcs.push({ ...arc, dash });
  };
  // Single straight strokes that go on end to end, one after the other, are one run: a round can be written like that (#89).
  let row = null;
  const flush = () => {
    if (row) stroked(row);
    row = null;
  };
  for (let i = 0; i < fnArray.length; i += 1) {
    const [op, args] = [fnArray[i], argsArray[i]];
    const off = notes > 0 || groups.includes(true);
    state.pen = penAfter(state.pen, op, args, OPS);
    if (!off) for (const m of picturesAt(op, args, OPS)) addOpaque(out.opaque, inner(state.clip, boxOn(times(state.m, m), [0, 0, 1, 1])));
    if (op === OPS.save) stack.push({ ...state });
    else if (op === OPS.beginGroup) {
      stack.push({ ...state });
      const { bbox, matrix } = args[0] ?? {};
      if (bbox) state.clip = inner(state.clip, boxOn(matrix ? times(state.m, matrix) : state.m, bbox));
    } else if (op === OPS.clip || op === OPS.eoClip) cuts = true;
    else if (op === OPS.restore || op === OPS.endGroup) state = stack.pop() ?? state;
    else if (op === OPS.transform) state.m = times(state.m, args);
    else if (op === OPS.paintFormXObjectBegin) {
      stack.push({ ...state });
      if (args[0]) state.m = times(state.m, args[0]);
      if (args[1]) state.clip = inner(state.clip, boxOn(state.m, args[1]));
    } else if (op === OPS.paintFormXObjectEnd) state = stack.pop() ?? state;
    else if (op === OPS.beginAnnotation) notes += 1;
    else if (op === OPS.endAnnotation) notes -= 1;
    else if (op === OPS.beginMarkedContent) groups.push(false);
    else if (op === OPS.beginMarkedContentProps) groups.push(args[0] === "OC" && !layers.isVisible(args[1]));
    else if (op === OPS.endMarkedContent) groups.pop();
    else if (op === OPS.setDash) state.dash = args[0]?.length > 0;
    else if (op === OPS.setGState) {
      for (const [key, value] of args[0]) if (key === "D") state.dash = value?.[0]?.length > 0;
    } else if (op === OPS.setTextRenderingMode) [state.mode] = args;
    else if (op === OPS.showText && !notes) { // pdf.js does not give the texts of annotations
      const invisible = state.mode === 3 || state.mode === 7;
      const text = args[0].map((glyph) => glyph?.unicode ?? "").join("");
      letters += text.length;
      if (letters > 4 * MOST.letters) return null;
      const { m, long, pen } = written(state.pen, args[0]);
      const [a, b, c, d, x, y] = times(state.m, m);
      const wide = Math.hypot(a, b);
      out.drawn.push({ text, hidden: off || invisible, clip: state.clip, place: wide > 0 ? { text, at: [x, y], along: [a / wide, b / wide], width: long * wide, height: Math.hypot(c, d) } : null });
      state.pen = pen;
      if (invisible && !off) out.unseen += 1;
    } else if (PICTURES.has(op) && !off) {
      const [w, h] = [Math.hypot(state.m[0], state.m[1]), Math.hypot(state.m[2], state.m[3])];
      out.pictures = Math.max(out.pictures, (w * h) / (viewport.width * viewport.height));
    } else if (op === OPS.constructPath) {
      if (cuts && args[2]?.length === 4 && [...args[2]].every(Number.isFinite)) state.clip = inner(state.clip, boxOn(state.m, args[2]));
      cuts = false;
      if (off) continue;
      const data = args[1]?.[0];
      const [fill, stroke] = [FILLS.has(args[0]), STROKES.has(args[0])];
      if (!data?.length || (!fill && !stroke)) continue;
      steps += data.length;
      if (steps > 3 * MOST.steps) return null;
      for (const run of runs(data, state.m)) {
        if (stroke) {
          if (CLOSES.has(args[0]) && !run.closed && run.points.length > 2 && distance(run.points[0], run.points.at(-1)) > 0.01) {
            run.points.push(run.points[0]);
            run.bent.push(false);
          }
          const one = run.points.length === 2 && !run.bent[0];
          if (one && row?.dash === state.dash && distance(row.points.at(-1), run.points[0]) < 0.01) {
            row.points.push(run.points[1]);
            row.bent.push(false);
          } else {
            flush();
            if (one) row = { ...run, dash: state.dash };
            else stroked({ ...run, dash: state.dash });
          }
        }
        if (fill) filled(run, out);
      }
      if (out.lines.length + out.arcs.length + out.fills.length + (row?.points.length ?? 0) > MOST.lines) return null;
    }
  }
  flush();
  return out;
}

// What lies on the page and does not belong to it: comments, stamps, form fields. Links have nothing to say.
async function commentsOf(page, viewport) {
  const all = (await page.getAnnotations()).filter((a) => !["Link", "Popup"].includes(a.subtype) && !(a.annotationFlags & 2) && a.rect);
  return all.slice(0, MOST_COMMENTS).map((a) => {
    const says = a.contentsObj?.str?.trim() || (typeof a.fieldValue === "string" && a.fieldValue.trim());
    const [x0, y0, x1, y1] = a.rect;
    return { text: (says || `(${a.subtype})`).slice(0, 200), box: [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map((p) => apply(viewport.transform, p)) };
  }).filter(({ box }) => box.flat().every(Number.isFinite));
}

// {texts: [{text, at, along, width, height, unsure: it may be a hidden one}], lines: [[a, b, dashed]], arcs, fills,
// pictures: the share of the
// page that its largest picture has, comments: [{text, box}], unseen: how many texts nobody sees, tooMuch}. `along` is the way of the letters as a unit vector.
export async function content(page, OPS, layers) {
  const viewport = page.getViewport({ scale: 1 });
  const found = shapes(await page.getOperatorList(), OPS, viewport, layers);
  // With the marks of the layers pdf.js does not put texts of two layers together.
  const layered = found?.drawn.some(({ hidden }) => hidden) ?? false;
  const items = (await page.getTextContent({ disableNormalization: true, includeMarkedContent: layered })).items.filter(({ str }) => typeof str === "string");
  const comments = await commentsOf(page, viewport);
  const letters = items.reduce((n, { str }) => n + str.length, 0);
  if (!found || items.length > MOST.texts || letters > MOST.letters) return { tooMuch: true, texts: [], lines: [], arcs: [], fills: [], pictures: found?.pictures ?? 0, comments };
  const texts = [];
  let odd = 0; // too small or too large to be read, or cut away by a clip path
  const sight = inSight(items.map(({ str }) => str), found.drawn);
  for (const [i, { transform, width }] of items.entries()) {
    const seen = sight[i];
    if (!seen?.text.trim() || !transform) continue;
    const m = times(viewport.transform, transform);
    const size = Math.hypot(m[2], m[3]);
    const long = Math.hypot(m[0], m[1]);
    const along = [m[0] / long, m[1] / long];
    const at = [m[4] + along[0] * width * seen.from, m[5] + along[1] * width * seen.from];
    if (!(size > 0.5 && size < 500 && long > 0) || !at.every(Number.isFinite)) {
      odd += 1;
      continue;
    }
    const text = { text: seen.text, at, along, width: width * (seen.to - seen.from), height: size, unsure: seen.unsure };
    const parts = shares(text, seen.clips ?? []);
    if (parts.length && Math.max(...parts) < 0.05) {
      odd += 1;
      continue;
    }
    if (parts.some((s) => s < 0.6)) text.unsure = true;
    texts.push(text);
  }
  delete found.drawn;
  return { ...found, texts, comments, unseen: found.unseen + odd, tooMuch: false };
}
