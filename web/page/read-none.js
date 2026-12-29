// What only looks like a place for a number, or like a table (#48). Two arrows that point at each other can be the ends of two
// sizes in two views, or the centring marks of the sheet. Dimension lines that touch each other look like the rules of a table.
// It goes by the lines and the arrows alone. School geometry, and how sheets are commonly drawn. Original code.

import { middle } from "./read-texts.js";

const SLIP = 1.5; // points
const MIDDLE = 0.03; // of the frame: how far a centring mark is from its middle

// Arrows at the middles of two opposite sides of the sheet's frame, from outside.
function centring({ p, q }, rim, up) {
  if (!rim) return false;
  const [a, b] = [up(p), up(q)];
  return [0, 1].some((i) => {
    const [low, high] = a[i] < b[i] ? [a, b] : [b, a];
    const k = 1 - i;
    const middle = (rim[k] + rim[k + 2]) / 2;
    return Math.abs(low[i] - rim[i]) < SLIP && Math.abs(high[i] - rim[i + 2]) < SLIP && [a, b].every((c) => Math.abs(c[k] - middle) < MIDDLE * (rim[k + 2] - rim[k]));
  });
}

// Marks the pairs of arrows that are no place (`none`). Between two sizes: each arrow has its partner on its own side, and both
// of these places are shorter. They had room for their arrows inside, so a longer one would have it too. A place between two
// sizes that is not longer may be one, but it is not told as a line without a number, also when one of the two (`open`) has none.
export function noPlaces(pairs, open, { rim, up }) {
  const inner = new Map([...pairs.filter((d) => d.inside), ...open].flatMap((d) => d.of.map((a) => [a, d])));
  for (const d of pairs) {
    if (d.inside) continue;
    const beside = d.of.map((a) => inner.get(a));
    if (beside.every(Boolean)) Object.assign(d, { none: beside.every((o) => o.long < d.long), alone: false });
    else if (centring(d, rim, up)) Object.assign(d, { none: true, alone: false });
  }
  return pairs;
}

// A number in the gap of a line with an arrow at both ends stands in no cell of a table: a rule has no arrows.
export function noCells(pairs, others) {
  for (const { inside, gap, texts } of pairs) if (inside && gap) for (const r of texts) if (others.get(r) === "table") others.delete(r);
}

// The numbers of a "table" that is a crowded view with its dimension lines: many arrows stand in it, and a table has none. Only
// what says by itself that it is a size, by its sign or its tolerance, is taken out, and it asks for a look (#141).
const ARROWS = 6;
const inBox = ([x, y], [a, b, c, d]) => x > a - 1 && x < c + 1 && y > b - 1 && y < d + 1;
const crowded = ({ tables, up }, arrows) => tables.filter((box) => arrows.filter(({ tip }) => inBox(up(tip), box)).length >= ARROWS);
const DATE = /^\d{1,2} ?[-/.] ?\d{1,2} ?[-/.] ?\d{2,4}$/; // 3-11-49 of the changes is no 3 with two limits
export function inViews({ others, tables, up }, arrows, readOf) {
  const views = crowded({ tables, up }, arrows);
  if (!views.length) return [];
  return [...others].filter(([r, why]) => why === "table" && views.some((box) => inBox(up(r.corner((r.x0 + r.x1) / 2, r.y)), box))).flatMap(([r]) => {
    const reads = readOf(r);
    const [main] = reads ?? [];
    if (!main || DATE.test(r.text.trim()) || main.kind === "note" || main.loose || main.value === null || !(main.signed || main.tolerance)) return [];
    main.look = true;
    main.hints.push("It stands among many lines that touch each other, as in a table, and the page finds no line for it.");
    return [{ r, reads, main }];
  });
}

// A number in a circle inside such a view stays one (#64).
export function keepBalloons(sheet, arrows) {
  const views = crowded(sheet, arrows);
  for (const r of sheet.balloons) if (sheet.others.get(r) === "table" && views.some((box) => inBox(sheet.up(middle(r)), box))) sheet.others.set(r, "letter");
}

// The same for a number over a whole line, or at a narrow place, once the scale is known and the number fits: is there no other
// line that it stands nearly as near to?
export const onlyLine = (item, { place, score }, list) => !list.some((c) => c.item === item && c.place.pair !== place.pair && !c.place.pair?.none && c.score < score + 0.25);
