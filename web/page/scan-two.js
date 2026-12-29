// A size in two units on a clean picture, 40 [1.575in] (#163): the two numbers are held against each other. When one
// cannot be read, the other one gives it; when they differ, both are shown. That they agree takes no doubt away: a rough second
// number agrees with a misread first one too. Only the length of the line can settle a size (`settled` in scan-doubt.js). 1 inch is 25.4 mm (international yard and pound agreement, 1959). Original code.

import { frameOf, UNKNOWN } from "./scan-letters.js";

const NUMBER = /^(?:\d+(?:[.,]\d+)?|[.,]\d+)$/;
// 40±0.1 and 8H7: a number, also with a digit that was not read, and a tolerance or a fit behind it. A dash alone is a piece of a line.
const MORE = new RegExp(String.raw`^(?:[\d${UNKNOWN}]+(?:[.,][\d${UNKNOWN}]+)?|[.,][\d${UNKNOWN}]+)(?:[±+A-Za-z]|[^\d.,${UNKNOWN}].*\d)`);
const BEFORE = String.raw`(?:\d+ ?[xX] ?)?(?:[ØR]|SR)? ?`;
const digits = (t) => t.replace(/[Oo]/g, "0").replace(/[Iil|!]/g, "1");
const decimals = (t) => t.split(/[.,]/)[1]?.length ?? 0;
const number = (t) => Number(t.replace(",", "."));

// The shortest number that rounds to what the other unit says: 0.787 in is 20 mm, not 19.99 mm.
export function shortest(value, slip) {
  for (let n = 0; n < 5; n += 1) {
    const text = value.toFixed(n);
    if (Math.abs(Number(text) - value) <= slip && Number(text) > 0) return text;
  }
  return null;
}

// Does `inch` with so many digits behind its point say the same as `mm`?
// A number with so few digits that it is off by a hundredth has lost its last one: it proves nothing (read-twice.js).
const close = (mm, inch) => Math.abs(mm - 25.4 * inch) <= 0.01 * mm;
const same = (mm, inch, places) => Math.abs(mm / 25.4 - inch) <= 0.55 * 10 ** -places;

const HEAD = new RegExp(String.raw`^(${BEFORE})(\S*)$`);
// The i of "in" is a thin stroke, and reads as 1, as |, or as both: so the end of the second number can be read in two ways.
const TAILS = [1, 2, 0].map((n) => new RegExp(String.raw`^\s*([\dOoIl|!i.,${UNKNOWN}]+?)\s*([1Iil|!'${UNKNOWN}]{${n}}n|mm|MM|IN|")?\s?[\])|1Il]?$`));
// A line on the n of "in" takes it away and leaves a gap: only two numbers that agree prove such an end.
const LOST = new RegExp(String.raw`^\s*([\dOoIl|!i.,]+?)\s*[1Iil|!'${UNKNOWN}]{1,2}\s[\])]$`);

// {before, main, other, unit, state} of a row that says a size twice, or null when it does not. state: "agree", "main"
// (the first number was not read and comes from the second), "other" (the second was not read), "differ".
export function twoIn(text) {
  // Of the brackets one can be lost, and the first number as a whole.
  const bracket = text.search(/[[(]/);
  const open = bracket < 0 ? text.search(/ (?=\S*[.,]\S* ?[\])]$)/) : bracket;
  const [, before, first] = open < 0 ? [] : text.slice(0, open).trim().match(HEAD) ?? [];
  // A first number with a unit of its own is a matter of read-twice.js, and one with a tolerance or a fit stays as it is.
  if (first === undefined || /\d ?(?:mm|in\.?|")$/i.test(first) || MORE.test(digits(first))) return null;
  const all = TAILS.map((tail) => text.slice(open + 1).match(tail)).filter(Boolean).map(([, second, sign]) => weighed(before.trim(), digits(first), digits(second), sign)).filter(Boolean);
  const lost = text.slice(open + 1).match(LOST);
  const torn = lost && weighed(before.trim(), digits(first), digits(lost[1]));
  return [...all, torn].find((two) => two?.state === "agree") ?? all[0] ?? null;
}

function weighed(before, main, other, sign) {
  const [a, b] = [main, other].map((t) => (NUMBER.test(t) && number(t) > 0 ? number(t) : null));
  // The brackets say which unit they hold; without a sign the two numbers say it.
  const unit = sign ? (/mm/i.test(sign) ? "inch" : "mm") : a && b ? (a > b ? "mm" : "inch") : null;
  if (!unit || (a === null && b === null)) return null;
  const agree = a && b && (unit === "mm" ? same(a, b, decimals(other)) : same(b, a, decimals(main)));
  return { before, main, other, unit, state: agree ? (isClose(a, b, unit) ? "agree" : "other") : a === null ? "main" : b === null ? "other" : "differ" };
}
const isClose = (a, b, unit) => (unit === "mm" ? close(a, b) : close(b, a));

// What the second number says in the unit of the first one, as a text; null when it cannot be said.
function fromOther({ other, unit }) {
  const slip = 0.55 * 10 ** -decimals(other);
  return unit === "mm" ? shortest(number(other) * 25.4, slip * 25.4) : (number(other) / 25.4).toFixed(3);
}

const SECOND = new RegExp(String.raw`^[[(]?[\dOoIl|!i°?${UNKNOWN}]*[.,][\dOoIl|!i°${UNKNOWN}]+(?:n|mm|MM|IN)?[\])|1]?$`);
const FIRST = new RegExp(String.raw`^${BEFORE}[\d.,OoIl|${UNKNOWN}]+$`);

const OPEN = /\d ?\[[\d.,]*$/;
const CLOSE = /^[\d.,]*[1Iil|]{0,2}n?[\])]$/;

// The two numbers of a size with a lost bracket between them, or a line of the drawing, are two rows: they become one again.
export function together(rows, cap) {
  const gone = new Set();
  for (const a of rows) for (const b of rows) {
    if (a === b || gone.has(a) || gone.has(b) || a.word.up !== b.word.up || Boolean(a.down) !== Boolean(b.down)) continue;
    // A line through the middle of the brackets takes a digit with it.
    const torn = OPEN.test(a.text) && CLOSE.test(b.text);
    if (!torn && !(FIRST.test(a.text) && SECOND.test(b.text) && /[[(\])n]/.test(b.text))) continue;
    const [p, q] = [a, b].map((r) => a.frame.of(r.word));
    const gap = q.u0 - p.u1;
    const share = Math.min(p.v1, q.v1) - Math.max(p.v0, q.v0);
    if (gap < -0.2 * cap || gap > 1.7 * cap || share < 0.6 * Math.min(p.v1 - p.v0, q.v1 - q.v0)) continue;
    gone.add(b);
    const at = a.frame.at(0, a.line.base);
    const word = { ...a.word, items: [...a.word.items, ...b.word.items], x0: Math.min(a.word.x0, b.word.x0), y0: Math.min(a.word.y0, b.word.y0), x1: Math.max(a.word.x1, b.word.x1), y1: Math.max(a.word.y1, b.word.y1) };
    const frame = frameOf(word, a.down);
    const { v0: base } = frame.of({ x0: at[0], x1: at[0], y0: at[1], y1: at[1] });
    Object.assign(a, { text: `${a.text}${torn ? UNKNOWN : /^[[(]/.test(b.text) ? " " : " ["}${b.text}`, doubts: [...a.doubts, ...b.doubts], notes: [...a.notes, ...b.notes], word, frame, line: { base, top: base - a.line.base + a.line.top } });
  }
  return rows.filter((r) => !gone.has(r));
}

const countOf = (text) => text.replace(/\D/g, "").length;

// Puts the rows right that say a size twice. Changes `text`, `doubts` and `notes` of a row, and tells in `two` what was found.
export function inTwoUnits(rows) {
  for (const r of rows) {
    const two = twoIn(r.text);
    if (!two) continue;
    const { before, main, other, unit, state } = two;
    const sign = unit === "mm" ? "in" : "mm";
    const said = state === "main" || state === "differ" ? fromOther(two) : null;
    if (state === "main" && !said) continue;
    const front = before ? before.replace(/^(\d+) ?[xX] ?/, "$1X ") : "";
    r.two = { state, unit, said };
    r.was = r.text;
    if (state === "other") { // its own digits have their own doubts
      r.text = `${front}${main}`;
      r.doubts = r.doubts.filter(({ digit }) => digit < countOf(r.text));
      r.notes = [...r.notes, "The same size in another unit beside it cannot be read"];
      continue;
    }
    // Two sizes that differ: the first one stands, the other one is offered beside it, and the person looks.
    r.text = `${front}${state === "main" ? said : main}${state === "differ" ? "" : ` [${other}${sign}]`}`;
    // What was not clear in the first number, and in how many times it counts, stays so. The digits of the second one are no size.
    r.doubts = r.doubts.filter(({ digit }) => digit < countOf(state === "main" ? front : `${front}${main}`));
    if (state !== "agree") r.notes = [...r.notes, state === "main" ? `The first number cannot be read. ${said} comes from the ${other} ${sign === "in" ? "inches" : "millimeters"} beside it`
      : `The two units do not say the same: ${other} ${sign === "in" ? "inches are" : "millimeters are"} ${said ?? "another size"}, not ${main}`];
  }
  return rows;
}
