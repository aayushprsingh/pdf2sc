// Doubts that the sheet itself takes away (#48): arrows of two sizes on one line that make no place between them, centring
// marks, dimension lines that touch like the rules of a table, and holes named one below the other with a leader each. Beside
// each stands a case that has to go on asking. The made-up pages are drawn here, in points, y down. Original code.
// Usage: node web/tests/no-place.mjs <built page>

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { readPage } = await import(pathToFileURL(resolve(process.argv[2], "read.js")).href);
const EM = 10;
const [W, H] = [800, 600];
const wide = (t) => 0.52 * EM * t.length;
const text = (t, x, y) => ({ text: t, at: [x, y], along: [1, 0], width: wide(t), height: EM });
const both = (...parts) => ({ pictures: 0, unseen: 0, comments: [], ...Object.fromEntries(["lines", "arcs", "fills", "texts"].map((k) => [k, parts.flatMap((p) => p[k] ?? [])])) });
const head = ([x, y], [u, v]) => [[x, y], [x - 8 * u - 1.4 * v, y - 8 * v + 1.4 * u], [x - 8 * u + 1.4 * v, y - 8 * v - 1.4 * u]];
const turned = (c) => {
  const t = ([x, y]) => [y, W - x];
  return { ...c, lines: c.lines.map((l) => l.map(t)), fills: c.fills.map((f) => f.map(t)), arcs: c.arcs.map((a) => ({ ...a, centre: t(a.centre), ends: a.ends.map(t), from: a.from - Math.PI / 2 })), texts: c.texts.map((o) => ({ ...o, at: t(o.at), along: [0, -1] })) };
};
const read = (c, turn) => readPage(turn ? turned(c) : c, turn ? { width: H, height: W } : { width: W, height: H });
const asks = (s) => s.look || s.fits !== true || s.sure < 0.8 || !s.points.length;
const said = (got) => got.sizes.map((s) => `${s.text} ${asks(s) ? "asks" : "fits"}`).sort();
// All faults are told, not only the first one.
const faults = [];
const same = (got, wanted, what) => {
  if (JSON.stringify(got) !== JSON.stringify(wanted)) faults.push(`${what}: ${JSON.stringify(got)}, not ${JSON.stringify(wanted)}`);
};
const right = (what, content, wanted) => {
  for (const turn of [false, true]) same(said(read(content, turn)), [...wanted].sort(), `${what}${turn ? ", turned" : ""}`);
};

// A level dimension with its number in a gap; `ext`: how far up its extension lines go. Two points are 1 mm.
const level = (t, x0, x1, y, ext = 30) => {
  const [m, w] = [(x0 + x1) / 2, wide(t) / 2 + 3];
  return { lines: [[[x0, y - ext], [x0, y + 5]], [[x1, y - ext], [x1, y + 5]], [[x0, y], [m - w, y]], [[m + w, y], [x1, y]]], fills: [head([x0, y], [-1, 0]), head([x1, y], [1, 0])], texts: [text(t, m - wide(t) / 2, y + 3.5)] };
};
const more = both(level("100", 100, 300, 450), level("150", 100, 400, 500));

// Two views side by side, each with a size at the same height: between them is no place.
right("two views on one line", both(more, level("40", 100, 180, 200), level("35", 520, 590, 200)), ["100 fits", "150 fits", "40 fits", "35 fits"]);
// A number that fits its own line stays without a question also when a narrow place stands before that line.
right("a narrow place, a size, and a second view", both(more, level("40", 100, 180, 200), level("35", 520, 590, 200), { lines: [[[590, 170], [590, 205]], [[610, 170], [610, 205]], [[610, 200], [636, 200]]], fills: [head([610, 200], [-1, 0])], texts: [text("10", 639, 203.5)] }), ["100 fits", "150 fits", "40 fits", "35 fits", "10 fits"]);
// A number that does not fit still asks, and one that does stand between the views and fits that length is taken.
right("a wrong number", both(more, level("42", 100, 180, 200), level("35", 520, 590, 200)), ["100 fits", "150 fits", "42 asks", "35 fits"]);
right("a number between them that does not fit", both(more, level("40", 100, 180, 200), level("35", 520, 590, 200), { texts: [text("7", 340, 197)] }), ["100 fits", "150 fits", "40 fits", "35 fits", "7 asks"]);
// A place between two sizes that is narrower than they are can be real: its number may have been put beside it.
right("a narrow place between two wide ones", both(more, level("40", 100, 180, 200), level("35", 200, 270, 200)), ["100 fits", "150 fits", "40 asks", "35 asks"]);

// Two narrow places of one length on one line, with their numbers behind their arrows (#78). With one number, it stands as well over
// the place that it does not belong to, and fits that too. Where each of two such places has its number, nothing asks.
const narrow = (t, x0, x1, y) => ({ lines: [[[x0, y - 30], [x0, y + 5]], [[x1, y - 30], [x1, y + 5]], [[x0 - 24, y], [x1 + 24, y]]], fills: [head([x0, y], [1, 0]), head([x1, y], [-1, 0])], texts: t ? [text(t, x1 + 27, y + 3.5)] : [] });
right("one number for two equal places", both(more, narrow("10", 100, 120, 200), narrow("", 150, 170, 200)), ["100 fits", "150 fits", "10 asks"]);
right("two equal places far apart", both(more, narrow("10", 100, 120, 200), narrow("", 300, 320, 200)), ["100 fits", "150 fits", "10 fits"]);
right("a chain of equal places", both(more, ...[100, 180, 260].map((x) => level("40", x, x + 80, 200))), ["100 fits", "150 fits", "40 fits", "40 fits", "40 fits"]);

// Centring marks: arrows at the middles of the sheet's frame, from outside. They are no size as long as the sheet.
const frame = { lines: [[[20, 20], [780, 20]], [[780, 20], [780, 580]], [[780, 580], [20, 580]], [[20, 580], [20, 20]]] };
const marks = (y) => ({ lines: [[[0, y], [20, y]], [[780, y], [800, y]], [[400, 0], [400, 20]], [[400, 580], [400, 600]]], fills: [head([20, y], [1, 0]), head([780, y], [-1, 0]), head([400, 20], [0, 1]), head([400, 580], [0, -1])] });
const middle = both(more, level("40", 100, 180, 303));
right("centring marks", both(middle, frame, marks(300)), ["100 fits", "150 fits", "40 fits"]);
same(read(both(middle, frame, marks(300)), false).others.filter((o) => o.why === "line").length, 0, "centring marks are no lines without a number");
// Arrows that are not at the middle of the frame, or have no frame, are no such marks.
same(read(both(more, frame, marks(200)), false).others.filter((o) => o.why === "line").length, 1, "arrows at the frame, but not at its middle");
same(read(both(more, marks(300)), false).others.filter((o) => o.why === "line").length, 0, "nothing is touched without a frame");

// Four rows from one edge, whose extension lines touch the outline and cross the shorter rows: they look like a table.
const steps = both({ lines: [[[100, 60], [500, 60]], [[100, 60], [100, 160]], [[500, 60], [500, 160]], [[100, 160], [500, 160]]] }, ...["50", "100", "150", "175", "200"].map((t, i) => level(t, 100, 100 + 2 * Number(t), 200 + 24 * i, 40 + 24 * i)), level("20", 540, 580, 200));
right("rows that touch each other", steps, ["50 fits", "100 fits", "150 fits", "175 fits", "200 fits", "20 fits"]);
right("rows that touch, one of them wrong", both(steps, level("120", 100, 320, 330, 170)), ["50 fits", "100 fits", "150 fits", "175 fits", "200 fits", "20 fits", "120 asks"]);
// A real table right below stays one: its cells have rules, and no arrows.
const cells = (x, y) => ({ lines: [0, 1, 2, 3, 4].map((i) => [[x, y + 18 * i], [x + 180, y + 18 * i]]).concat([0, 1, 2, 3].map((i) => [[x + 60 * i, y], [x + 60 * i, y + 72]])), texts: Array.from({ length: 12 }, (_, i) => text(String(11 + i), x + 20 + 60 * (i % 3), y + 13 + 18 * Math.floor(i / 3))) });
for (const [what, c] of [["a table alone", both(more, cells(500, 100))], ["a table that touches the rows", both(steps, cells(500, 215))]]) {
  const got = read(c, false);
  same(got.others.filter((o) => o.why === "table").length, 12, what);
  same(got.sizes.filter((s) => Number(s.text) > 10 && Number(s.text) < 23 && s.text !== "20").length, 0, `${what}: no size of it`);
}

// The first row too short for its arrows: they stand outside, and the number between them.
const short = { lines: [[[100, 160], [100, 205]], [[140, 160], [140, 205]], [[76, 200], [100, 200]], [[140, 200], [164, 200]]], fills: [head([100, 200], [1, 0]), head([140, 200], [-1, 0])], texts: [text("20", 114.8, 203.5)] };
right("a narrow row among rows that touch", both({ lines: steps.lines.slice(0, 4) }, short, ...["100", "150", "175", "200"].map((t, i) => level(t, 100, 100 + 2 * Number(t), 224 + 24 * i, 64 + 24 * i)), more), ["20 fits", "100 fits", "100 fits", "150 fits", "150 fits", "175 fits", "200 fits"]);

// Holes in a row, named one below the other, each with its own leader.
const DEG = Math.PI / 180;
const hole = (x, y, r) => ({ arcs: [{ centre: [x, y], radius: r, from: 0, sweep: 2 * Math.PI, ends: [[x + r, y], [x + r, y]], dash: false }] });
const named = (t, x, y, r, row, gap = 3) => {
  const u = [Math.cos(-60 * DEG), Math.sin(-60 * DEG)]; // from the middle, up and to the right
  const dx = 12;
  const tip = [x + r * u[0], y + r * u[1]];
  const knee = [x + ((y - row) / -u[1]) * u[0], row];
  return both(hole(x, y, r), { lines: [[tip, knee], [knee, [knee[0] + dx, row]]], fills: [head(tip, [-u[0], -u[1]])], texts: [text(t, knee[0] + dx + gap, row + 3.5)] });
};
// `gap`: from the end of the leader to the text; in some files it ends inside of the sign.
const four = (gap, ...names) => both(more, ...names.map((t, i) => named(t, 120 + 20 * i, 300, 3 + i, 160 + 16 * i, gap)));
for (const gap of [3, -1]) right("holes named one below the other", four(gap, "Ø3 THRU", "Ø4 THRU", "Ø5 THRU", "Ø6 THRU"), ["100 fits", "150 fits", "Ø3 fits", "Ø4 fits", "Ø5 fits", "Ø6 fits"]);
right("two of their numbers exchanged", four(3, "Ø3 THRU", "Ø5 THRU", "Ø4 THRU", "Ø6 THRU"), ["100 fits", "150 fits", "Ø3 asks", "Ø4 asks", "Ø5 asks", "Ø6 asks"]);
// Two rows with one leader stay one callout: the second belongs to the same hole, and does not fit it.
{
  const c = both(more, named("Ø6 THRU", 120, 300, 6, 160), { texts: [text("Ø12", 216, 178)] });
  same(said(read(c, false)), ["100 fits", "150 fits", "Ø12 asks", "Ø6 asks"].sort(), "two rows with one leader");
}
assert.deepEqual(faults, []);
console.log("Places that are none, rows that are no table, holes one below the other: all as they should be.");
