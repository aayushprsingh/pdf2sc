// What a person has to know about a size that comes from a scan (#6): each one needs a look, a digit that can be another
// one is shown both ways, and what the line measures is held against the number. Nothing here changes a number but
// one: the line decides between 1 3/8 and 13/8 (scan-fraction.js). The rest adds doubts and other readings. Original code.

import { angle, circle, distance } from "./geometry.js";
import { ALONE, UNFIT } from "./read.js";
import { parseValue } from "./values.js";
import { decided, otherSide } from "./scan-fraction.js";
import { UNKNOWN } from "./scan-letters.js";

export const MOST_SURE = 0.75; // below the 80 percent of "Confirm all that fit" (judge.js), on purpose
const SHARE = 0.015; // of a length: how much paper and scanner stretch
// Digits that look alike on a bad print. Only used to find what would fit the line.
const ALIKE = { 0: "689", 1: "74", 2: "7", 3: "589", 4: "19", 5: "3689", 6: "0589", 7: "12", 8: "03569", 9: "03458" };

// The number in a text of a size: Ø12.5 -> its digits with the place of each, and what stands around it.
function numberIn(text) {
  const m = text?.match(/\d[\d.,/ ]*|[.,]\d+/);
  return m && { before: text.slice(0, m.index), number: m[0].trimEnd(), after: text.slice(m.index + m[0].trimEnd().length) };
}

// The title block of a scan (read-title.js): nothing is filled in by itself, all of it is offered.
export function titleAsked(title) {
  const clean = (t) => t.replaceAll(UNKNOWN, "?");
  return Object.fromEntries(Object.entries(title).map(([field, { text, others, says }]) => [field, { text: null, others: [...new Set([...(text === null ? [] : [text]), ...others].map(clean))], says: says && clean(says) }]));
}

const swap = (s, at, by) => s.slice(0, at) + by + s.slice(at + 1);
const digitsOf = (s) => [...s].flatMap((c, i) => (/\d/.test(c) ? [i] : []));

// What the points of a size measure, in the unit of the drawing; null when nothing can be said.
function measured({ kind, points }, perPoint) {
  if (!points.length || kind === "note") return null;
  if (kind === "angle") return angle(...points);
  if (!perPoint) return null;
  if (kind === "length") return distance(...points) * perPoint;
  const c = circle(...points);
  return c && c.radius * perPoint * (kind === "diameter" ? 2 : 1);
}

// Numbers that are one digit or a point away from this one.
export function alike(number) {
  const out = [];
  if (!/[./, ]/.test(number)) for (let i = 0; i < number.length; i += 1) out.push(`${number.slice(0, i)}.${number.slice(i)}`);
  if (/[.,]/.test(number)) out.push(number.replace(/[.,]/, ""));
  for (const i of digitsOf(number)) for (const d of ALIKE[number[i]]) out.push(swap(number, i, d));
  return out;
}

// Those of them that would be as long as the line.
function wouldFit({ before, number, after }, kind, unit, fits) {
  return alike(number).filter((n) => {
    const { value } = parseValue(`${before}${n}${after}`, kind, unit ?? "inch");
    return value && fits(value);
  });
}

const plain = (v) => String(Number(v.toPrecision(4)));

// Does the line alone say this number? Then neither the next one nor the one before it, by the last digit that is written, would
// fit too: of 40 and 41 a line can tell, of 12.6 and 12.7 not, nor of 100 and 101.
function byLine({ value, fits }, number, near) {
  if (!fits || !/^(?:\d+(?:[.,]\d+)?|[.,]\d+)$/.test(number ?? "")) return false;
  const step = 10 ** -(number.split(/[.,]/)[1]?.length ?? 0);
  return [value - step, value + step].every((v) => !near(v));
}

// Completes one size. `settled`: its line alone says this number. `from`: the rows of letters that it was read from; `slip`: how exact a point is, on this page.
export function lookAt(size, from, { perPoint, slip, unit }) {
  const s = { ...size, hints: [...size.hints], others: [...size.others], look: true, scan: true };
  let doubt = false;
  const say = (hint, by = 0.7) => {
    doubt = true;
    s.hints.push(hint);
    s.sure *= by;
  };
  if (s.kind === "note") {
    if (from.some((r) => r.doubts.length || r.notes.length || r.text.includes(UNKNOWN))) say("Letters of this note are not clear.");
    return { ...s, sure: Math.min(MOST_SURE, s.sure), doubt };
  }
  const m = measured(s, perPoint);
  const near = (v) => (s.kind === "angle" ? Math.min(Math.abs(m - v), Math.abs(360 - m - v)) < 1.5 : Math.abs(m - v) <= Math.max(SHARE * v, slip * perPoint * (s.kind === "diameter" ? 2 : 1)));
  const { mixed } = from.find((r) => r.mixed && numberIn(s.text)?.number === r.mixed[0]) ?? {};
  const valueOf = (n) => parseValue(n, s.kind, unit ?? "inch").value;
  const { number, clear } = mixed ? decided(mixed, valueOf, m) : {};
  if (mixed) [s.text, s.value] = [s.text.replace(mixed[0], number), valueOf(number)];
  if (m !== null && s.value) {
    const fits = near(s.value);
    if (fits && s.fits === false) {
      s.hints = s.hints.filter((h) => h !== UNFIT);
      s.sure /= 0.4;
    } else if (!fits && s.fits !== false) s.sure *= 0.4;
    s.fits = fits;
  }
  const parts = numberIn(s.text);
  // The digits of the row, and where those of this number stand among them.
  const rows = from.map((r) => ({ r, digits: [...r.text].filter((c) => /\d/.test(c)).join("") }));
  const told = [];
  const more = [];
  if (parts) {
    const at = digitsOf(parts.number);
    const mine = at.map((i) => parts.number[i]).join("");
    for (const { r, digits } of rows) {
      const first = digits.indexOf(mine);
      for (const d of r.doubts) {
        const k = first < 0 ? -1 : d.digit - first;
        const inside = k >= 0 && k < at.length;
        if (d.touching) told.push("Letters touch each other here");
        else if (d.was) told.push(`A digit here looks like the letter ${d.was}`);
        else if (d.others.length) told.push(`A ${digits[d.digit]} here can also be ${d.others.join(" or ")}`);
        else told.push(`A ${digits[d.digit]} here is not clear`);
        if (inside) for (const o of d.others) more.push(swap(parts.number, at[k], o));
      }
      told.push(...r.notes.map((n) => n.replace(/\.$/, "")));
    }
  }
  if (from.some((r) => r.text.includes(UNKNOWN))) told.push("A letter or sign here cannot be read");
  if (mixed && !clear) told.push(`These digits can say ${mixed.join(" or ")}`);
  if (mixed) more.unshift(...mixed);
  const turned = parts && from.length === 1 ? otherSide(from[0], s.kind, unit) : null;
  if (turned) more.unshift(turned);
  if (told.length) say(`${[...new Set(told)].join(". ")}.`);
  if (m !== null && s.value && s.fits === false && parts) {
    const fit = [...new Set([...(turned && near(valueOf(turned)) ? [turned] : []), ...wouldFit(parts, s.kind, unit, near)])];
    more.unshift(...fit);
    say(`Its line measures ${plain(m)}.${fit.length ? ` ${fit.slice(0, 3).join(" or ")} would fit.` : ""}`, 1);
  } else if (m === null && s.points.length && s.kind !== "angle") say("The scale is not known, so nothing checks this number.", 0.8);
  if (parts) s.others.unshift(...[...new Set(more)].filter((n) => n !== parts.number).map((n) => `${parts.before}${n}${parts.after}`));
  s.others = [...new Set(s.others)].slice(0, 5);
  if (s.hints.includes(ALONE) || s.value === null) doubt = true;
  return { ...s, sure: Math.round(Math.min(MOST_SURE, s.sure) * 100) / 100, doubt: doubt || size.look, settled: m !== null && byLine(s, parts?.number, near) };
}
