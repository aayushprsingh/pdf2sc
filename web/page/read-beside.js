// What stands beside a size as a text of its own (#6). The rule: EVERY text near a size that the page did not take
// in full makes that size doubtful, and is shown beside it, whatever its words are. Only what is then done with
// the text depends on its words. The same holds for what stands in the text of the size itself, and for what goes on
// behind a depth or a word of the same callout (#47). The distances were chosen on our own drawings. Original code.

import { frames } from "./read-frames.js";
import { boxOf, Near } from "./read-near.js";
import { oneSide } from "./read-one-side.js";
import { corners, middle } from "./read-texts.js";
import { markOf, readable, tidy, together } from "./read-words.js";
import { parseTolerance } from "./values.js";

const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
const SHOWN = 120; // letters of a text in a hint; the whole text stands in the list
const NAME = 60; // letters that go into the name of a size, which holds 80 (docs/format.md)

// The free space between two boxes in the direction of the letters: [along, across].
const space = (a, b) => [Math.max(0, a.x0 - b.x1, b.x0 - a.x1), Math.max(0, a.low - b.high, b.low - a.high)];

const round = (r) => ({ r, at: middle(r), reach: Math.hypot(r.x1 - r.x0, r.high - r.low) / 2 });

// How far a text stands from a size, whatever its direction; 1 is the edge of "near": 3 letters beside it, or `high` above
// or below it.
function apart(o, s, high = 1.5) {
  const em = Math.max(o.r.size, s.r.size);
  if (Math.hypot(o.at[0] - s.at[0], o.at[1] - s.at[1]) > o.reach + s.reach + 3 * em) return Infinity;
  const on = corners(o.r).map(s.r.local);
  const [xs, ys] = [on.map((p) => p[0]), on.map((p) => p[1])];
  const [along, across] = space({ x0: Math.min(...xs), x1: Math.max(...xs), low: Math.min(...ys), high: Math.max(...ys) }, s.r);
  return along / (3 * em) + across / (high * em);
}

// For a hole with its depth, both: it is not known which of them a text beside it means.
export function heed({ main, reads = [main] }, hint, by = 0.9) {
  for (const m of new Set([main, ...reads])) {
    m.sure *= by;
    m.look = true;
    m.hints.push(hint);
  }
}

// So many texts are named at one size; then only how many more there are. Each of them stands in the list all the same.
const MOST = 6;
const ROW = 1.8; // letters between two texts that go on in one row
const AWAY = ["title", "table", "zone", "scale"]; // texts that belong to no callout

const TAKEN = "stands a little away from the number, and is taken as its";

function join(item, text, mark, unit) {
  const { main } = item;
  // Behind a hole and its depth, a tolerance can be the one of the depth.
  if (mark?.tolerance && !main.tolerance && main.value !== null && item.reads.length === 1) {
    const { tolerance } = parseTolerance(mark.tolerance, main.kind === "angle" ? "degree" : unit);
    if (tolerance) {
      main.tolerance = tolerance;
      return heed(item, `${text} ${TAKEN} tolerance.`);
    }
    // One limit alone: 1.21 and -.02 below it. It asks for a look in any case.
    const side = main.halves ? null : oneSide(main.text.replace(/^[ØR]|°$/g, ""), main.value, mark.tolerance, false);
    const both = side && parseTolerance(side.text).tolerance;
    if (both) {
      Object.assign(main, { tolerance: both, oneSide: text });
      return heed(item, `${text} ${TAKEN} tolerance. ${side.hint}`);
    }
  }
  if (mark?.count && main.count === 1) {
    Object.assign(main, { count: mark.count, counted: true }); // also 1: it is for this one alone (#201)
    return heed(item, `${text} ${TAKEN} number of times.`);
  }
  main.words = together(main.words, text);
  if (/\bREF\b/i.test(mark?.word ?? "")) main.reference = true;
  return heed(item, `Beside it stands ${text}. The page does not know what that means for this size.`);
}

// A second tolerance near a size that has only one limit: which of them belong together is not known, and none is taken.
function apartFrom(item, text) {
  const { main } = item;
  if (!main.oneSide) return;
  main.words = together(main.words, main.oneSide);
  heed(item, `${text} stands near it too, so ${main.oneSide} is not its only limit. The page takes neither.`);
  Object.assign(main, { tolerance: null, oneSide: null, halves: true });
}

// All that a run holds, also what stands above, below or behind it.
export const textOf = (r) => [r.text, ...(r.limits ?? []), ...(r.pair?.slice(1) ?? []), r.after].filter(Boolean).join(" ");

// The numbers, words and signs of a text; not its spaces, brackets, points and the signs of a tolerance, X, Ø, □ and
// a counterbore, which are said by its kind or in words. In 4XØ8 and 4XR2 the X belongs to the number before it.
const pieces = (text) => (tidy(readable(text)).toUpperCase().match(/\d*[.,]?\d+|(?<=\d)X(?=S?[RØ][.,]?\d)|\p{L}+|[^\s\p{L}\d.,;:()[\]+±\-/\u2044×]/gu) ?? []).filter((t) => !/^[XØ⌴⌵□]$/.test(t)).map((t) => (/\d/.test(t) ? String(Number(t.replace(",", "."))) : t));
// What its kind, its count and its unit say without the words: Ø for DIA, 4 x for 4 HOLES.
const SAID = /^(?:DIA|RAD|S?R|SØ?|REF|DEG|MM|IN|INCH|"|°|HOLES?|PLACES?|PLCS?)$/;

// The words and numbers in the text of a size that none of its rows says: they were read and left out. First the texts of
// the page that went into it and are not in its text; `own`: is this text of the page in no other run?
function unsaid({ r, reads }, texts, own) {
  // `whole`: before it was cut (read-level.js). A sign for degrees can be drawn in the middle of a text: (70 ).
  let whole = [textOf(r), r.whole].filter(Boolean).join("|").replace(/[\s°]/g, "");
  const gone = r.from.filter(own).map((i) => texts[i].text).sort((a, b) => b.length - a.length).filter((t) => {
    const bare = t.replace(/[\s°]/g, "");
    const there = whole.includes(bare);
    whole = whole.replace(bare, () => " ");
    return !there;
  });
  const said = reads.flatMap((m) => pieces([m.text, m.count, m.words, ...m.hints, m.tolerance?.upper, m.tolerance?.lower].filter((x) => x !== null && x !== undefined).join(" ")));
  return [...gone.map(readable), ...pieces(textOf(r)).filter((t) => {
    const i = said.indexOf(t);
    if (i >= 0) said.splice(i, 1);
    return i < 0 && !SAID.test(t);
  })];
}

// What belongs to the callout of a size without being near its number: what stands near a depth, a thread or an uncertain
// number that is itself near the size, and what goes on in the row of the callout or right below it. Map(text or note ->
// sizes). Only a callout that has more than its number goes on.
function further(sizes, texts, stray) {
  const places = new Near();
  const notes = sizes.filter(({ item }) => item.main.kind === "note" || stray.includes(item));
  for (const n of [...texts.filter(({ why }) => !AWAY.includes(why)), ...notes]) places.add(n, boxOf(corners(n.r)));
  const out = new Map();
  for (const s of sizes) {
    if (s.item.main.kind === "note") continue;
    const all = { ...s.r }; // the callout as far as it is known: its box grows
    const around = () => places.in(boxOf(corners(all, 3 * s.r.size))).filter((n) => n.r !== s.r);
    const seen = new Set(around().filter((n) => apart(n, s) <= 1));
    const direct = new Set(seen);
    for (const o of seen) {
      // Too many to follow, on no page a slow one: then the size asks.
      if (seen.size > 2 * MOST) {
        heed(s.item, "So many texts stand around it that the page cannot tell which of them belong to it.");
        break;
      }
      const along = (r) => dot(r.along, s.r.along) > 0.999;
      if (along(o.r)) Object.assign(all, { x0: Math.min(all.x0, o.r.x0), x1: Math.max(all.x1, o.r.x1), low: Math.min(all.low, o.r.low), high: Math.max(all.high, o.r.high) });
      const goesOn = ({ r }) => {
        const [beside, below] = space(all, r);
        return along(r) && (below === 0 ? beside < ROW * s.r.size : beside === 0 && r.high < all.high && below < 1.5 * s.r.size);
      };
      for (const n of around()) if (!seen.has(n) && ((o.item && apart(n, o) <= 1) || goesOn(n))) seen.add(n);
    }
    for (const n of seen) if (!direct.has(n) || n.item) out.set(n.r, [...(out.get(n.r) ?? []), { ...s, direct: direct.has(n) }]);
  }
  return out;
}

const shown = (text) => (text.length > SHOWN ? `${readable(text.slice(0, SHOWN))}...` : readable(text));

// `items`: the sizes, once each has its line; `stray`: those of them that belong to no line, or are a number among
// words. `others`: the texts that are no size; the reason of one that a size has taken becomes "joined", and that
// of a tolerance without a size "tolerance". `texts`: those of the page, to which the runs point. `own`: the texts that the
// sheet itself shows to be no part of any size (read-own.js); they stand in the list, and no size asks because of them.
export function beside(items, stray, others, near, unit, { comments = [], texts: raw, own = new Set() }) {
  const more = new Map(); // item -> how many texts are near it
  const named = (item, hint, by, who = item) => {
    more.set(item, (more.get(item) ?? 0) + 1);
    if (more.get(item) <= MOST) heed(who, hint, by);
  };
  const sizes = items.map((item) => ({ item, ...round(item.r) }));
  const texts = [...others].filter(([r, why]) => !["second", "frame"].includes(why) && !own.has(r)).map(([r, why]) => ({ why, ...round(r) }));
  const runs = new Map(); // text of the page -> in how many runs it is
  for (const r of [...items.map((item) => item.r), ...others.keys()]) for (const i of r.from) runs.set(i, (runs.get(i) ?? 0) + 1);
  for (const item of items) {
    const left = unsaid(item, raw, (i) => runs.get(i) === 1);
    if (!left.length) continue;
    heed(item, `In its text also stands ${left.join(" ")}, and the page has not read that.`);
    if (item.main.kind !== "note") item.main.words = together(item.main.words, left.join(" "));
  }
  const on = further(sizes, texts, stray);
  // A thread or another note of the callout that is there more often than the size says; 3X 45° can be one too.
  for (const { item: { main }, r } of sizes) {
    const times = main.kind !== "note" ? 1 : main.count > 1 ? main.count : Number(main.text.match(/^(\d{1,3}) ?[X×] ?[\d.,]+ ?°/i)?.[1] ?? 1);
    if (times > 1) for (const { item } of on.get(r) ?? []) if (item.main.count !== times) named(item, `${shown(main.text)} stands near it. Is this size there ${times} times too?`);
  }
  for (const o of [...texts, ...stray.map((item) => ({ own: item, ...round(item.r) }))]) {
    const text = textOf(o.r);
    const mark = o.own || o.r.lone ? null : markOf(text);
    const free = o.why === "note";
    const close = sizes.filter((s) => s.item !== o.own).map((s) => ({ ...s, away: apart(o, s) })).filter(({ away }) => away <= 1).sort((a, b) => a.away - b.away);
    const [first, next] = close;
    const clear = first && (!next || next.away - first.away >= 0.25);
    // A text at the edge, in a table and so on goes to a size only when its meaning is known and it is very near.
    const may = free || (mark && first?.away <= 0.5);
    if (mark?.tolerance) for (const { item } of close) apartFrom(item, shown(text));
    let taker = null;
    if (may && clear && first.item.main.kind !== "note" && dot(o.r.along, first.r.along) > 0.999 && together(first.item.main.words, text).length <= NAME) {
      taker = first.item;
      join(taker, text, mark, unit);
      others.set(o.r, "joined");
    }
    for (const { item } of [...close, ...(on.get(o.r) ?? []).filter((s) => !s.direct)]) {
      if (item === taker) continue;
      if (o.own) named(item, `${shown(text)} stands near it, and is in the list by itself, but not certain. Does it belong to this one?`, undefined, { main: item.main });
      else if (taker) named(item, `${shown(text)} stands near it too. The page has put it to a size that is nearer.`);
      else if (may && !clear) {
        named(item, `${shown(text)} stands beside it, and as near to another size: the page does not know to which one it belongs.`, 0.8);
        if (item.main.kind !== "note" && text.length <= NAME) item.main.words = together(item.main.words, `${text}?`);
      } else named(item, `Near it stands ${shown(text)}. The page does not know whether that belongs to it.`);
    }
    if (mark?.tolerance && free && !taker) others.set(o.r, "tolerance");
  }
  // A tolerance frame hangs below its size, or stands behind it, up to as far away as any other text, in any direction.
  for (const { r, text } of frames([...others.keys()], others, near)) {
    const box = { ...r, ...r.frame };
    const frame = round(box);
    const close = sizes.map(({ item, ...s }) => ({ item, away: apart(frame, s, 1.6) })).filter(({ away }) => away <= 1).sort((a, b) => a.away - b.away);
    for (const [i, { item }] of close.entries()) {
      const words = text.replace(" (tolerance, not read)", "");
      named(item, `A tolerance frame stands at it, and is not read: ${words}.`, 0.95);
      if (!i && item.main.kind !== "note") item.main.words = together(item.main.words, words);
    }
  }
  // A comment, a stamp or a form field that lies on a size or near it: it can be a correction of this very size.
  for (const { text, box } of comments) for (const { item, r } of sizes) {
    const on = box.map(r.local);
    const [xs, ys] = [on.map((p) => p[0]), on.map((p) => p[1])];
    const [along, across] = space({ x0: Math.min(...xs), x1: Math.max(...xs), low: Math.min(...ys), high: Math.max(...ys) }, r);
    if (along / (3 * r.size) + across / (1.5 * r.size) <= 1) named(item, `A comment, a stamp or a form field of the file lies ${along || across ? "near" : "on"} it: ${shown(text)}. It can change this size.`);
  }
  for (const [item, n] of more) if (n > MOST) heed(item, `And ${n - MOST} more texts stand near it. They are in the list of the texts that are no sizes, or are sizes of their own.`, 1);
}

// General tolerances: texts with a ± that stand at no size and have no number of their own before it. They hold for many sizes, and are written into none.
export const general = (others) => [...others].filter(([r, why]) => !["frame", "joined", "tolerance", "second"].includes(why) && /±|\+ ?\/ ?-/.test(r.text) && !/\d ?["”°]? ?(?:±|\+ ?\/ ?-)/.test(r.text)).map(([r]) => r.text);
