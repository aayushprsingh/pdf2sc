// What belongs to the sheet and not to the part (#6): the frame with its zone letters, the title block, tables,
// tolerance frames, notes, scales, marks of the surface. Their numbers are no sizes; each is kept with the
// reason, so that the person can see it. Original code.

import { distance } from "./geometry.js";
import { balloonsOf } from "./read-balloons.js";
import { isTolerance } from "./read-frames.js";
import { boxOf } from "./read-near.js";
import { inParts } from "./read-parts.js";
import { atSurface, inHexagon, stackedScale } from "./read-signs.js";
import { corners, middle } from "./read-texts.js";
import { scaleOf } from "./read-unit.js";

const TITLE = /\b(?:TITLE|DWG|DRAWING (?:NO|NUMBER)|SCALE|SHEET|REV(?:ISION)?|MATERIAL|DRAWN|CHECKED|APPROVED|DATE|FINISH|SIZE|TOLERANCES?|UNLESS OTHERWISE|PART (?:NO|NUMBER|NAME)|NAME|WEIGHT|PROJECTION|DESIGNED|DIMENSIONS (?:ARE )?IN|QTY|COMPANY|SCHOOL|WERKSTOFF|BENENNUNG|BEZEICHNUNG|MA(?:SS|ß)STAB|BLATT|ZEICHNUNGSN\w+)\b/i;

// The way in which most letters run, as degrees clockwise on the page.
export function wayOf(texts) {
  const by = new Map();
  let all = 0;
  for (const { text, along } of texts) {
    const way = Math.round((Math.atan2(along[1], along[0]) * 1800) / Math.PI) / 10;
    const key = Math.round(way);
    const entry = by.get(key) ?? { n: 0, sum: 0 };
    entry.n += text.trim().length;
    entry.sum += way * text.trim().length;
    all += text.trim().length;
    by.set(key, entry);
  }
  const best = [...by.values()].sort((a, b) => b.n - a.n)[0];
  return best && best.n > 0.5 * all ? best.sum / best.n : 0;
}

// Groups of level and upright lines that touch each other, without the long lines of the sheet's own frame.
function grids(lines, size) {
  const straight = lines.filter(([a, b]) => (Math.abs(a[0] - b[0]) < 0.4 || Math.abs(a[1] - b[1]) < 0.4) && distance(a, b) > 6 && distance(a, b) < 0.62 * Math.max(...size)).slice(0, 8000);
  const parent = straight.map((_, i) => i);
  const root = (i) => {
    let k = i;
    while (parent[k] !== k) k = parent[k] = parent[parent[k]];
    return k;
  };
  const boxes = straight.map(([a, b]) => boxOf([a, b]));
  const order = boxes.map((_, i) => i).sort((i, k) => boxes[i][0] - boxes[k][0]);
  let open = [];
  for (const i of order) {
    const o = boxes[i];
    open = open.filter((k) => boxes[k][2] >= o[0] - 0.6);
    for (const k of open) {
      const c = boxes[k];
      const crossing = (o[2] - o[0] > o[3] - o[1]) !== (c[2] - c[0] > c[3] - c[1]);
      if (crossing && c[1] <= o[3] + 0.6 && c[3] >= o[1] - 0.6) parent[root(i)] = root(k);
    }
    open.push(i);
  }
  const groups = new Map();
  straight.forEach((_, i) => {
    const r = root(i);
    if (!groups.has(r)) groups.set(r, []);
    groups.get(r).push(boxes[i]);
  });
  return [...groups.values()].map((list) => ({
    flats: list.filter((b) => b[3] - b[1] < 0.5),
    box: [Math.min(...list.map((b) => b[0])), Math.min(...list.map((b) => b[1])), Math.max(...list.map((b) => b[2])), Math.max(...list.map((b) => b[3]))],
    rows: new Set(list.filter((b) => b[3] - b[1] < 0.5).map((b) => Math.round(b[1] / 2))).size,
    posts: new Set(list.filter((b) => b[2] - b[0] < 0.5).map((b) => Math.round(b[0] / 2))).size,
  }));
}

const inBox = ([x, y], [a, b, c, d], more = 1) => x > a - more && x < c + more && y > b - more && y < d + more;

// The tables among the groups that look like one. A group with circled numbers and the arrows of a dimension in it is a view:
// there the circles and their leaders are left out (`bare`, `words`), and it is a table only where it still looks like one. A
// table has no arrows, and its circled numbers count like its other texts.
function noViews(looks, { bare, words, circled, tips }, size) {
  const inside = (b, list) => list.filter((at) => inBox(at, b)).length;
  const views = looks.filter((b) => inside(b, circled) > 0 && inside(b, tips) >= 2);
  const within = ([a, b, c, d]) => views.some((v) => inBox([a, b], v) && inBox([c, d], v));
  const still = views.length ? grids(bare, size).filter((g) => g.rows >= 4 && g.posts >= 3 && inside(g.box, words) >= 6 && within(g.box)) : [];
  return [...looks.filter((b) => !views.includes(b)), ...still.map((g) => g.box)];
}

// {title: [boxes], tables: [boxes], rim: box or null}, in the upright coordinates of `up`. `tips`: of the arrows of the page.
function parts(runs, lines, page, up, balloons, tips) {
  const all = boxOf([[0, 0], [page.width, 0], [page.width, page.height], [0, page.height]].map(up));
  const size = [all[2] - all[0], all[3] - all[1]];
  const words = runs.map((r) => ({ r, at: up(middle(r)), title: TITLE.test(r.text) }));
  const [title, looks, flats] = [[], [], []];
  // The pieces of the sheet's frame touch the title block, and would make one group of both.
  const edge = [0.06 * size[0], 0.06 * size[1]];
  const rimmed = ([a, b]) => (Math.abs(a[0] - b[0]) < 0.4 && (a[0] < all[0] + edge[0] || a[0] > all[2] - edge[0])) || (Math.abs(a[1] - b[1]) < 0.4 && (a[1] < all[1] + edge[1] || a[1] > all[3] - edge[1]));
  for (const g of grids(lines.map(([a, b]) => [up(a), up(b)]).filter((l) => !rimmed(l)), size)) {
    const [w, h] = [g.box[2] - g.box[0], g.box[3] - g.box[1]];
    if (w * h > 0.45 * size[0] * size[1]) continue;
    const inside = words.filter(({ at }) => inBox(at, g.box));
    if (inside.filter((x) => x.title).length >= 2) {
      title.push(g.box);
      flats.push(...g.flats);
    }
    else if (g.rows >= 4 && g.posts >= 3 && inside.length >= 6) looks.push(g.box);
  }
  const of = (circled) => words.filter(({ r }) => balloons.runs.has(r) === circled).map(({ at }) => at);
  const bare = lines.filter((l) => !balloons.lines.has(l)).map(([a, b]) => [up(a), up(b)]).filter((l) => !rimmed(l));
  const tables = noViews(looks, { bare, words: of(false), circled: of(true), tips: tips.map(up) }, size);
  // A title block can be made of pieces that do not touch: what lies between them, beside the rim, is in it too.
  const rim = rimOf(lines, up, all, size);
  // What lies between a title block and the sheet's frame belongs to it.
  for (const b of title) for (const i of [0, 1, 2, 3]) if (rim && Math.abs(b[i] - rim[i]) < 0.07 * size[i % 2]) b[i] = i < 2 ? Math.min(b[i], rim[i]) : Math.max(b[i], rim[i]);
  const low = title.filter((b) => b[3] > all[1] + 0.72 * size[1]);
  if (low.length > 1) title.push([Math.min(...low.map((b) => b[0])), Math.min(...low.map((b) => b[1])), Math.max(...low.map((b) => b[2])), Math.max(...low.map((b) => b[3]))]);
  if (!title.length) {
    // No lines around it: the words themselves, when enough of them stand together in a lower corner.
    const near = words.filter((x) => x.title && x.at[1] > all[1] + 0.7 * size[1]);
    if (near.length >= 3) title.push(boxOf(near.flatMap(({ r }) => corners(r).map(up))).map((v, i) => v + (i < 2 ? -6 : 6)));
  }
  // A block with steps: what has no line of the block above it stands in the free corner beside it.
  const inTitle = (at) => title.some((b) => inBox(at, b)) && (!flats.length || flats.some((f) => f[0] - 1 < at[0] && f[2] + 1 > at[0] && f[1] < at[1] + 1));
  return { inTitle, tables, rim, all, size };
}

// The sheet's frame: the longest lines, near the edge.
function rimOf(lines, up, all, size) {
  const long = lines.map(([a, b]) => [up(a), up(b)]).filter(([a, b]) => distance(a, b) > 0.8 * (Math.abs(a[0] - b[0]) > Math.abs(a[1] - b[1]) ? size[0] : size[1]) && (Math.abs(a[0] - b[0]) < 1 || Math.abs(a[1] - b[1]) < 1));
  const [level, upright] = [long.filter(([a, b]) => Math.abs(a[1] - b[1]) < 1).map(([a]) => a[1]), long.filter(([a, b]) => Math.abs(a[0] - b[0]) < 1).map(([a]) => a[0])];
  const inner = (list, from, to, sign) => {
    const near = list.filter((v) => sign * (v - from) < 0.12 * Math.abs(to - from));
    return near.length ? (sign > 0 ? Math.max(...near) : Math.min(...near)) : from;
  };
  return long.length < 3 ? null : [inner(upright, all[0], all[2], 1), inner(level, all[1], all[3], 1), inner(upright, all[2], all[0], -1), inner(level, all[3], all[1], -1)];
}

const NOTE = /^(?:NOTES?:?|\d{1,2}[.)] )/i;

// Gives each run that is no size its reason: "frame", "title", "table", "zone", "scale", "letter", "flag", "finish",
// "note". Returns {others: Map(run -> reason), views: scales of single views, scale: of the sheet, balloons: the numbers in
// circles}. `tips`: of the arrows of the page.
export function sheetOf({ runs, near, lines, page, way, tips }) {
  const turn = (-way * Math.PI) / 180;
  const up = ([x, y]) => [x * Math.cos(turn) - y * Math.sin(turn), x * Math.sin(turn) + y * Math.cos(turn)];
  const balloons = balloonsOf(runs, near);
  const { inTitle: titled, tables, rim, all, size } = parts(runs, lines, page, up, balloons, tips);
  const others = new Map();
  const found = [];
  const scales = new Set(stackedScale(near, runs));
  const listed = inParts(runs);
  for (const r of runs) {
    const at = up(middle(r));
    const em = r.size;
    const scale = scaleOf(r.text);
    const inTitle = titled(at);
    if (scale && (inTitle || /SCALE|SIZE/i.test(r.text))) found.push({ ...scale, at: middle(r), title: inTitle, label: /SCALE|SIZE/i.test(r.text) });
    const edge = rim ? !inBox(at, rim, -0.2) : Math.min(at[0] - all[0], at[1] - all[1], all[2] - at[0], all[3] - at[1]) < 0.035 * Math.min(...size);
    if (inTitle) others.set(r, "title");
    // Callouts with leaders can look like a table together: a row that is clearly a tolerance frame stays one (#111).
    else if (tables.some((b) => inBox(at, b))) others.set(r, isTolerance(near, r, runs) ? "frame" : "table");
    else if (listed.has(r)) others.set(r, "table");
    else if (edge) others.set(r, "zone");
    else if (r.frame?.cells > 1) others.set(r, "frame");
    else if (scales.has(r) || (scale && /SCALE|SIZE/i.test(r.text))) others.set(r, "scale");
    else if (/^\(?-?[A-Z]{1,2}-?\)?$/.test(r.text)) others.set(r, "letter");
    else if (/^\d{1,3}$/.test(r.text) && round(near, r)) others.set(r, "letter");
    else if (/^\d{1,3}$/.test(r.text) && inHexagon(near, r)) others.set(r, "flag");
    else if (/^[\d.]{1,4}$/.test(r.text) && (check(near, r) || atSurface(near, r))) others.set(r, "finish");
    else if (NOTE.test(r.text) && /[A-Z]{3}/i.test(r.text) && !/HOLES|PLACES|PLCS/i.test(r.text)) others.set(r, "note");
    else if (em < 1) others.set(r, "note");
  }
  // A pair with a slash that is the number of the sheet, 1/2 in the cell SHEET, is no scale.
  const block = found.filter((s) => s.title && (s.label || !s.slash || !sheetNumber(up(s.at), { runs, near, up, turn, far: size[0] + size[1] })));
  const named = found.filter((s) => s.label);
  const one = (list) => (list.length && list.every((s) => Math.abs(s.of / s.to - list[0].of / list[0].to) < 1e-9) ? list[0] : null);
  const scale = one(block.filter((s) => s.label)) ?? one(block) ?? (block.length ? null : one(named));
  // Scales in the title block that do not agree: none of them is taken, and the page says so.
  const label = block.filter((s) => s.label);
  const unsure = scale ? [] : [...new Set((label.length ? label : block.length ? block : named).map((s) => s.text))];
  return { others, tables, balloons: balloons.runs, rim, up, scale, unsure, views: named.filter((s) => !s.title && s !== scale) };
}

// Does this place stand in the sheet's own cell? Lines go around that cell on all four sides, and it holds the word
// SHEET or PAGE, no other word of a title block and no second number. In every other case the pair stays a scale, so
// that the page asks: where the words stand and how far away says nothing.
function sheetNumber(at, { runs, near, up, turn, far }) {
  const [cos, sin] = [Math.cos(turn), Math.sin(turn)];
  const back = ([x, y]) => [x * cos + y * sin, y * cos - x * sin];
  const cell = [-Infinity, -Infinity, Infinity, Infinity];
  for (const i of [0, 1]) {
    const ray = [-far, far].map((d) => back(i ? [at[0], at[1] + d] : [at[0] + d, at[1]]));
    for (const { line } of near.in(boxOf(ray))) {
      if (!line) continue;
      const b = boxOf([up(line[0]), up(line[1])]);
      if (b[i + 2] - b[i] > 0.4 || b[1 - i] > at[1 - i] || b[3 - i] < at[1 - i]) continue;
      if (b[i] < at[i]) cell[i] = Math.max(cell[i], b[i]);
      else cell[i + 2] = Math.min(cell[i + 2], b[i]);
    }
  }
  if (!cell.every(Number.isFinite)) return false;
  const inside = runs.filter((r) => inBox(up(middle(r)), cell, 0)).map((r) => r.text);
  const words = inside.filter((t) => !/^\(?\d/.test(t));
  return inside.length - words.length === 1 && words.some((t) => /\b(?:SHEET|PAGE)\b/i.test(t)) && !words.some((t) => /\d/.test(t) || TITLE.test(t.replace(/\bSHEET\b/gi, "")));
}

// A number alone in a circle is the number of a part or of a step.
const round = (near, r) => {
  const [x, y] = middle(r);
  return near.in([x - 1, y - 1, x + 1, y + 1]).some(({ arc }) => arc && arc.sweep > 6 && arc.radius < 2 * r.size && arc.radius > 0.6 * r.size && distance(arc.centre, [x, y]) < 0.4 * r.size);
};

// The sign of a surface: two slanted lines that meet at a point, beside the number.
const check = (near, r) => {
  const box = boxOf([r.corner(r.x0 - 1.5 * r.size, r.y - 1.6 * r.size), r.corner(r.x1 + 1.5 * r.size, r.y + 2.2 * r.size)]);
  const slant = near.in(box).filter((s) => s.line).map(({ line }) => [r.local(line[0]), r.local(line[1])].sort((a, b) => a[1] - b[1])).filter(([a, b]) => {
    const t = Math.abs((b[1] - a[1]) / (b[0] - a[0] || 1e-9));
    return t > 1.3 && t < 2.4 && b[1] - a[1] > 0.5 * r.size && b[1] - a[1] < 4 * r.size;
  });
  return slant.some(([a, b]) => slant.some(([c, d]) => (distance(a, c) < 0.6 || distance(b, d) < 0.6) && (b[0] - a[0]) * (d[0] - c[0]) < 0));
};
