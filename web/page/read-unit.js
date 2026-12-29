// Which unit a drawing names (#30): in words, as DIMENSIONS IN INCHES, or at the sizes themselves, as 2" or 50.8 mm, or
// by two units at one size, 25.4 [1.00]. What does not agree is no answer, and the page says so (unit.js). Common
// practice of dimensioning; docs/reading.md has the rules. Original code.

import { tidy } from "./read-words.js";

const says = (all, words) => new RegExp(String.raw`(?:DIM(?:ENSION)?S?\.?|UNITS?|LINEAR|SIZES)[^\n]{0,40}\b(?:${words})\b|^\(?(?:${words})\)?$|\b(?:ALL|IN) (?:${words})\b`, "m").test(all);

// IN is a word of many notes too: it is a unit behind a name and a sign, UNITS: IN, or behind another IN, but not in 2 IN IN
// DEPTH.
const IN = /(?:DIM(?:ENSION)?S?\.?|UNITS?|LINEAR|SIZES) ?[:=(] ?IN\.?\)?$|(?<!\d ?)\bIN IN\b/m;
// The second unit of a sheet that has both does not name it: INCHES [MM], or what is said of the sizes in brackets.
const NAME = String.raw`(?:MM|MILLIMET(?:ER|RE)S?|INCH(?:ES)?|IN\.?)`;
const FIRST = String.raw`(?:MM|MILLIMET(?:ER|RE)S?|INCH(?:ES)?|(?<=(?:DIM(?:ENSION)?S?\.?|UNITS?|LINEAR|SIZES) ?[:=(] ?|\bIN )IN\.?)`;
const SECOND = new RegExp(String.raw`(\b${FIRST}\)?(?: AND| OR)? ?)[\[(]${NAME}[\])]`, "g");
const IN_BRACKETS = /\bIN (?:BRACKETS|PARENTHES[EI]S)\b|\bBRACKETED\b|\[ ?\]|\( ?\)/;
// Where another saying begins, also behind a dash or in brackets of its own.
const PART = /[,;]|\. | [-\u2014] |\b(?:AND|WITH|UNLESS|EXCEPT)\b|\((?=[A-Z]+ )|(?<= [A-Z]{1,20})\)/;
const first = (text) => (IN_BRACKETS.test(text) ? text.split(PART).filter((part) => !IN_BRACKETS.test(part)).join(" ") : text).replace(SECOND, "$1").trim();

// The units that the words of a drawing name: none, one, or both.
export function unitsOf(texts) {
  const all = texts.map((t) => first(t.toUpperCase())).join("\n");
  const [mm, inch] = [says(all, "MM|MILLIMET(?:ER|RE)S?") || /\bMILLIMET(?:ER|RE)S\b/.test(all), says(all, "INCH(?:ES)?") || /\bINCHES\b/.test(all) || IN.test(all)];
  return [mm && "mm", inch && "inch"].filter(Boolean);
}

const FEET = /^[\d./ ]*\d ?'$/;
const FEET_INCHES = /^\d+ ?' ?-? ?\d[\d ./\u2044-]*"$/;

// A unit that the page does not have, in words or at a size: "centimeters", "meters", "feet"; or null.
export function foreignOf(texts, items) {
  const all = texts.join("\n").toUpperCase();
  const at = items.map(({ r }) => tidy(r.text).toUpperCase());
  if (says(all, "CM|CENTIMET(?:ER|RE)S?") || at.some((t) => /^(?:Ø|R)? ?[\d.,]*\d ?CM$/.test(t))) return "centimeters";
  if (says(all, "METERS|METRES")) return "meters";
  return says(all, "FEET|FT") || at.some((t) => FEET.test(t) || /^[\d.,/ -]*\d ?(?:FEET|FT\.?)$/.test(t)) ? "feet" : null;
}

// Words that say that the number before them measures the part, and words of a thread or a pipe, which has inches on a
// drawing in millimeters too.
const MEASURES = /\d ?(?:MM|INCH|IN\.?|")?(?: ?[X×,].*)? (?:LONG|LG|WIDE|HIGH|THICK|THK|DEEP|DP|DEPTH)\b/;
const BOUGHT = /\b(?:UN[A-Z]*|N[CFS]|NPT[A-Z]*|BSP[A-Z]*|PIPE|TUBE|THREADS?|THDS?|TAP(?:PED)?|BOLTS?|SCREWS?)\b/;

// How many sizes say which unit: {mm, inch, none}. A thread, an angle and a number among other words (1/2" PIPE) do not
// count, on neither side.
export function marksOf(items) {
  const marks = { mm: 0, inch: 0, none: 0 };
  for (const { r, main } of items) {
    const text = tidy(r.text).toUpperCase();
    const free = !main.loose || (MEASURES.test(text) && !BOUGHT.test(text));
    if (FEET_INCHES.test(text)) marks.inch += 1;
    else if (["length", "diameter", "radius"].includes(main.kind) && free) marks[main.unit ?? "none"] += 1;
  }
  return marks;
}

// Of the sizes that stand there in both units, one above the other, the one whose two numbers differ most: {mm, inch, apart}, `apart`
// in mm; null when there is none. No unit is taken from it: the person is asked, and sees what the choice changes (#201).
export function apartOf(items) {
  const sizes = (unit) => items.filter(({ reads, main }) => reads.length === 1 && main.unit === unit && main.value && ["length", "diameter", "radius"].includes(main.kind));
  const pairs = sizes("mm").flatMap((mm) => sizes("inch").map((inch) => {
    const [a, b] = [mm.r, inch.r];
    const digits = inch.main.text.split(/[.,]/)[1]?.match(/^\d*/)[0].length ?? 0;
    const near = Math.abs(a.y - b.y) <= 2 * a.size && a.along[0] * b.along[0] + a.along[1] * b.along[1] > 0.999 && Math.min(a.x1, b.x1) > Math.max(a.x0, b.x0);
    const apart = Math.abs(mm.main.value - 25.4 * inch.main.value);
    const same = apart <= (digits ? 25.4 * 0.6 * 10 ** -digits : 0.01 * mm.main.value);
    return near && same ? { mm: a.text, inch: b.text, apart } : null;
  }));
  return pairs.filter(Boolean).reduce((most, p) => (most && most.apart >= p.apart ? most : p), null);
}

// Words and sizes together: {unit, units, by}. The sizes name a unit when more than half of them say it, and at least four
// times as many as say the other one. `unit`: the one that the drawing names, or null; `units`: all that it names; `by`:
// "words" or "sizes", what the unit is taken from.
export function named(words, marks) {
  const [most, other] = marks.mm > marks.inch ? ["mm", "inch"] : ["inch", "mm"];
  const sizes = marks[most] > marks.none + marks[other] && marks[most] >= 4 * marks[other] ? most : null;
  const unit = words.length === 1 ? (sizes && sizes !== words[0] ? null : words[0]) : sizes;
  if (unit) return { unit, units: [unit], by: words.length === 1 ? "words" : "sizes" };
  return { unit, units: words.length || (marks.mm && marks.inch) ? ["mm", "inch"] : [] };
}

// A month and its year, and nothing else: 12/2026 says when a sheet was drawn (#115). Behind the word SCALE it is a scale.
export const isMonth = (text) => /^(?:0?[1-9]|1[0-2]) ?\/ ?(?:19|20)\d\d$/.test(text.trim());

// A scale in words: {of, to, text}: `of` on the paper for `to` of the part. null: none, or not to scale.
export function scaleOf(text) {
  if (isMonth(text)) return null;
  if (/\b(?:FULL SIZE|FULL SCALE)\b/i.test(text)) return { of: 1, to: 1, text: text.trim() };
  if (/\bHALF (?:SIZE|SCALE)\b/i.test(text)) return { of: 1, to: 2, text: text.trim() };
  const m = text.match(/^(?:.*\bSCALE\b ?[:=]? ?|\(?)(\d+(?:\.\d+)?) ?[:/] ?(\d+(?:\.\d+)?)\)?(?=$|[ ,;])/i);
  if (!m || !(Number(m[1]) > 0) || !(Number(m[2]) > 0)) return null;
  // 1/2 can be a scale, and also the first of two sheets (read-sheet.js).
  return { of: Number(m[1]), to: Number(m[2]), text: `${m[1]}:${m[2]}`, slash: /^\(?\d+(?:\.\d+)? ?\//.test(text) };
}
