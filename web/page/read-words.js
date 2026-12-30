// What a text of a CAD drawing says (#6): a size with its sign, count and tolerance, a thread, a depth, or no
// size at all. A pattern takes the whole text or nothing: what is left over goes into `words`, as it stands on the
// drawing, and `look` says that a person has to look at this size by itself. The numbers go through the same
// rules as those that a person types (values.js). Original code.

import { ONE, oneSide } from "./read-one-side.js";
import { inUnit, rounded, second, SQUARE } from "./read-twice.js";
import { parseTolerance, parseValue } from "./values.js";

const NUMBER = String.raw`(?:\d+[ -]\d+ ?[/\u2044] ?\d+|\d+ ?[/\u2044] ?\d+|\d+[.,]\d+(?:[.,]\d+)?|\d+\.?|[.,]\d+)`;
const SIGN = String.raw`(?:Ø|SØ|SR|R|DIA\.?|□)`;
// Of two limits only a 0 needs no sign: +0.021 0. It is a number of its own: 60 +0.1 is not 6 with 0 +0.1.
const ZERO = String.raw`(?<![\d.,])0(?:[.,]0*)?(?![\d.,])`;
const TOLERANCE = String.raw`(?:± ?${NUMBER}|[+-] ?${NUMBER} ?/? ?[+-] ?${NUMBER}|[+-] ?${NUMBER}(?: ?/ ?| )${ZERO}|${ZERO}(?: ?/ ?| )[+-] ?${NUMBER})`;
const UNIT = String.raw`(?:MM|INCH|IN\.?|")`;
const BEHIND = String.raw`DIA\.?|RAD\.?|R|THRU(?: ALL)?|TYP\.?|REF\.?|MAX\.?|MIN\.?|BSC\.?|BASIC|HOLES?|PLACES?|PLCS?\.?|EQ\.? ?SP\.?|EQUALLY SPACED|[A-HJ-NP-Z]{1,2}\d{1,2}|B\.?C\.?`;
const SIZE = new RegExp(String.raw`^(?:(?<count>\d{1,3}) ?(?:[X×](?= ?[Ø.\dRS□(])|(?:HOLES?|PLACES?|PLCS?\.?)(?= )) ?)?(?<sign>${SIGN})? ?(?<number>${NUMBER})(?<degree> ?(?:°|DEG\.?)(?: ?\d+ ?')?(?: ?\d+ ?")?)?(?<unit> ?${UNIT})? ?(?:(?<tolerance>${TOLERANCE})|(?<one>${ONE}))?(?<tail> ?(?:°|${UNIT}))?(?<bevel> ?[X×] ?${NUMBER} ?°)?(?<behind>(?: ?,? ?(?:${BEHIND})(?![A-Z]))*)(?: ?\(?(?<![\d.,])(?<times>\d{1,3}) ?(?:X|PLACES?|PLCS?\.?|HOLES?)\)?)?$`, "d");
const THREAD = /^(?:\d{1,3} ?[X×] ?)?(?:M\d+(?:[.,]\d+)?(?: ?[X×] ?\d+(?:[.,]\d+)?)?(?: ?-? ?\d[A-Za-z]{1,2})?|(?:#?\d+|\d+\/\d+|\d+[ -]\d+\/\d+|\d*\.\d+) ?- ?\d+(?:\.\d+)? ?-? ?(?:UN[A-Z]*|N[CFS]|NPT[A-Z]*|ACME)\b.*|\d+\/\d+ ?(?:NPT[A-Z]*|BSP[A-Z]*)\b.*|G ?\d+\/\d+|TR ?\d+ ?[X×] ?\d+)(?: ?(?:TAP|THRU|LH|RH|TYP|REF).*)?$/i;
// A thread without the letters of its standard: 3/8-16, #10-32, or a size with its pitch before the word THREAD or TAP.
// Without a pitch 1.25 THREAD LENGTH is a length and 5/16 TAP DRILL a hole; only 1/2 PIPE THREAD is a thread.
const FRACTION = String.raw`(?:\d+[ -])?\d+[/\u2044]\d+`;
const PITCH = String.raw`(?:#\d{1,2}|(?:\d+[ -])?\d+[/\u2044](?:2|4|8|16|32|64)|\d*\.\d+|\d{1,2}) ?- ?\d{1,2}(?:\.5)?`;
const BARE = /^(?:#\d{1,2}|(?:\d+[ -])?\d+[/\u2044](?:2|4|8|16|32|64)) ?- ?\d{1,2}(?: ?-? ?[123][AB])?$/;
const TAPPED = String.raw`(?:THREAD(?:S|ED)?|THDS?|THRDS?|TAP(?:PED)?)\b`;
// The numbered sizes with their threads for an inch, coarse, fine and extra fine: 6-32 needs no letters UNC, which are
// "optionally followed". Source: en.wikipedia.org/wiki/Unified_Thread_Standard, "Designation", read 2026-12-26.
const NUMBERED = String.raw`(?:0-80|1-(?:64|72)|2-(?:56|64)|3-(?:48|56)|4-(?:40|48)|5-(?:40|44)|6-(?:32|40)|8-(?:32|36)|10-(?:24|32)|12-(?:24|28|32))(?: ?-? ?[123][AB])?`;
// British Association threads go from 0BA to 22BA: en.wikipedia.org/wiki/British_Association_screw_threads, read 2026-12-26.
const ASSOCIATION = String.raw`(?:1?\d|2[0-2]) ?B\.?A(?:\.|\b)`;
const SHORT = new RegExp(String.raw`^(?:${NUMBERED}|${ASSOCIATION})(?: (?:TAP|THRU|THROUGH|LH|RH|TYP|REF)\b.*)?$`);
// What stands before a thread: TAP 1/4-20, DRILL AND TAP M6, TAPPED THRU 8-32.
const LEAD = /^(?:DRILL(?:ED)? ?(?:AND|&|,|\+) ?)?(?:TAP(?:PED)?|THREAD(?:ED)?|THDS?|THRDS?)\b[ .:,-]*(?:THRU(?: ALL)?\b[ ,]*)?/;
// A hole that a screw goes through: the thread is the one of the screw.
const CLEARANCE = /^(?:(?<n>\d{1,3})(?: ?[X×]| (?:PLACES?|PLCS?)\.?| (?=CLEARANCE HOLES)),? ?)?CLEARANCE(?: HOLES?)?(?: FOR)? (?<a>.+)$|^(?<b>.+?) CLEARANCE(?: HOLES?)?(?:[ ,]+(?<behind>THRU(?: ALL)?|\(?\d{1,3} ?(?:[X×]|PLACES?\b|PLCS?\b\.?|HOLES?\b)\)?|\(\d{1,3}\)))?$/;
// The number at one of these words is the diameter of a hole: "drill 6 holes of 6.8mm diameter" is how
// en.wikipedia.org/wiki/Engineering_drawing_abbreviations_and_symbols says 6-⌀6.8. Not of a tool, a bar or a depth.
const CUT = String.raw`(?:DRILL(?:ED)?|REAM(?:ED)?|BORED?)\b(?!-)`;
const CUTS = String.raw`${CUT}(?: ?(?:AND|&|\+) ?${CUT})*`;
const HOLE = new RegExp(String.raw`(?<![A-Z-])(?<!\bTAP )${CUTS}(?! ?(?:RODS?|BUSH|JIG|POINT|TIP|BITS?|SIZE|DEPTH|DEEP|LENGTH|STOP))`, "g");
export const CUTTING = new RegExp(String.raw`^(?:${CUTS}|(?:DRILL(?:ED)? ?(?:AND|&|\+) ?)?(?:TAP(?:PED)?|THREAD(?:ED)?))[:,]?$`, "i");
// Behind a thread each of these is a size of its own, but not in DRILL AND TAP.
const TOOL = new RegExp(String.raw`\b(?:${CUT}(?! ?(?:AND|&|\+|,)? ?TAP)|(?:COUNTER|C')(?:BORED?|SINK|SUNK)\b|CSK\b)`);
const MEASURE = /\b(?:LENGTH|LG|LONG|DEPTH|DRILL)\b/;
const WORDED = new RegExp(String.raw`^(?:(?:${PITCH}(?: ?-? ?[123][AB])?|M\d+(?:[.,]\d+)?(?: ?[X×] ?\d+(?:[.,]\d+)?)?)"? ?(?:PIPE )?|(?:${FRACTION}|\d*\.\d+)"? ?PIPE (?!.*${MEASURE.source}))${TAPPED}.{0,40}$`);
const TIMES_BEFORE = /^(\d{1,3}) ?(?:[X×] ?|(?:HOLES?|PLACES?|PLCS?\.?)[ ,:-]{1,3})(?=[#MGT\d.])/;
const COUNTS = /(?: |\(|-)(\d{1,3}) ?(?:[X×](?! ?[\d.])|(?:PLACES?|PLCS?|HOLES?)\b\.?)\)?/g;
// A dash stands before a count, M6-5X, and also before a pitch: M8-1.25 is M8 x 1.25, and no pitch of a metric thread is
// more than a quarter of its diameter: en.wikipedia.org/wiki/ISO_metric_screw_thread, "Designation" and "Preferred
// sizes", read 2026-12-27. So behind a thread without its pitch, G 1/2-14 HOLES, the number can be either.
const PITCHED = new RegExp(String.raw`\d"? ?[-X×] ?\d+(?![\d/\u2044])|^${ASSOCIATION}`);
function mayBePitch(core, [found, n]) {
  if (!(found.startsWith("-") || core.endsWith("-")) || PITCHED.test(core)) return false;
  const metric = core.match(/^M(\d+(?:[.,]\d+)?)/);
  return !metric || (!/[X×]/.test(found) && 4 * Number(n) <= Number(metric[1].replace(",", ".")));
}
const SPELLED = /\b(?:TWO|THREE|FOUR|FIVE|SIX|SEVEN|EIGHT|NINE|TEN|ELEVEN|TWELVE)\b/;
const DEPTH = new RegExp(String.raw` ?(?:↧ ?(?<a>${NUMBER})|[X×]? ?(?<b>${NUMBER}) ?(?:DEEP|DP\.?|DEPTH))(?<more> (?:MIN|MAX)\.?)?$`);
const CHAMFER = new RegExp(String.raw`^(?:\d{1,3} ?[X×] ?)?(?:${NUMBER} ?[X×] ?${NUMBER} ?°|\d*[./,]\d+ ?[X×] ?${NUMBER})(?: .*)?$|CHAM`, "i");
// A size among other words: DRILL .213, .256 TO PIN, .7500 (.745).
const AMONG = new RegExp(String.raw`^(?<before>[A-Z][A-Z .]{1,24} )?(?<size>(?:\d{1,3} ?[X×] ?)?${SIGN}? ?${NUMBER}(?: ?${TOLERANCE})?(?: ?(?:°|"|(?:MM|INCH|IN)(?![A-Z]))(?!\d))?)(?<words>[ ,;(+/±*-].{0,50})?$`, "d");
// What can stand beside a size as a text of its own: a tolerance, a count, a word such as TYP or a fit.
const APART = new RegExp(String.raw`^\(?(${TOLERANCE}|[+-] ?(?=[\d ]*[.,/])${NUMBER}|\+ ?\d+)( ?(?:°|${UNIT}))?\)?$`);
const MANY = /^\(?\d{1,3} ?(?:HOLES?|PLACES?|PLCS?)(?![A-Z])\D*$/; // How many, and no size: 4 HOLES EQ SP.
const TIMES = /^\(?(\d{1,3}) ?(?:[X×]|PLACES?|PLCS?\.?|HOLES?)\)?$/;
// R10 alone is a radius and M6 a thread, no fit.
const WORD = new RegExp(String.raw`^(?!S?R ?\d|M\d)\(?(?:(?:${BEHIND})(?![A-Z])[ ,]*)+\)?$`);

const FRACTIONS = { "¼": "1/4", "½": "1/2", "¾": "3/4", "⅛": "1/8", "⅜": "3/8", "⅝": "5/8", "⅞": "7/8" }; // One letter for a fraction of an inch: 1½ is 1 1/2.
export const tidy = (s) => s.replace(/\s+/g, " ").replace(/(?<=\d) ?(?=[¼½¾⅛-⅞])/g, " ").replace(/[¼½¾⅛-⅞]/g, (c) => FRACTIONS[c]).replace(/[\u2018\u2019\u2032]/g, "'").replace(/[\u201c\u201d\u2033]|''/g, '"').replace(/[\u2300\u2205\u00f8\u03a6\u03c6\u0278]/g, "Ø").replace(/[\u2010-\u2013\u2212]/g, "-").replace(/\u00ba/g, "°").replace(/\+ ?\/ ?- ?/g, "±")
  .replace(/%%c/gi, "Ø").replace(/%%d/gi, "°").replace(/%%p/gi, "±").trim();
// Letter by letter, so that each one keeps its place.
const upperOf = (s) => [...s].map((c) => (c.toUpperCase().length === c.length ? c.toUpperCase() : c)).join("");

// A letter that no person can read here: a sign of a font without a name, or a hole in the text.
export const strange = (s) => /[\ue000-\uf8ff\ufffd\u0000-\u0008\u000e-\u001f]/.test(s);

export const readable = (s) => [...s].map((c) => (strange(c) ? "?" : c)).join("");

// Words that change nothing about the size itself.
export const HARMLESS = /^(?:THRU(?: ALL)?|counterbore|countersink)$/i;
export const together = (...words) => words.filter(Boolean).join(", ") || null;

const note = (about, text, hints = []) => [{ kind: "note", about, text, value: null, tolerance: null, count: 1, others: [], hints, sure: 0.95, words: null, look: false }];
const NOTHING = { kind: "length", about: null, text: null, value: null, tolerance: null, count: 1, others: [], sure: 0.1, words: null, look: true, signed: false };
// A text with a number that no pattern knows. It is shown when it stands at a line (read.js), without a value.
const unread = (text) => (text.length > 40 ? null : [{ ...NOTHING, hints: [`Not read: ${text}`], words: text, loose: true }]);

// {tolerance}, {count} or {word} for a text that says something about the size beside it; else null.
export function markOf(text) {
  const upper = upperOf(tidy(text));
  const found = upper.match(APART);
  if (found) return { tolerance: `${found[1].replace(/^([+-]) /, "$1")}${found[2] ?? ""}` };
  const times = upper.match(TIMES);
  if (times && Number(times[1]) > 0) return { count: Number(times[1]) };
  return WORD.test(upper) ? { word: tidy(text) } : null;
}

function tolerance(r, m) {
  if (r.limits) {
    const [a, b] = r.limits.map((s) => s.replace(/ /g, ""));
    return `${a} ${b}`;
  }
  return m.groups.tolerance?.replace(/^([+-]) ?/, "$1").replace(/ ?\/ ?(?=[+-])/, " ").replace(/([\d.,]) ?([+-]) ?/, "$1 $2") ?? "";
}

// 1,250 can be two numbers: both are shown, and the person says which.
const comma = (s) => (/^\d{1,3},\d{3}$/.test(s) && !/^0,/.test(s) ? [s.replace(",", "."), s.replace(",", "")] : []);

// Words behind a number that change what it means: [pattern, how much less sure, what the person is told].
const MEANS = [
  [/(?:^|[ ,\d])[A-HJ-NP-Z]{1,2}\d{1,2}/, 0.9, (rest) => `A fit stands beside it: ${rest}. Its limits are not read.`],
  [/TYP/, 0.95, () => "Typical (TYP): it counts for more places than this one. How many is not said."],
  [/MAX/, 0.9, () => "Only a limit (MAX): at most this size."],
  [/MIN/, 0.9, () => "Only a limit (MIN): at least this size."],
  [/BSC|BASIC/, 0.95, () => "Basic size: the exact one, its tolerance stands elsewhere."],
  [/EQ/, 0.95, () => "Equally spaced: where the others stand is not read."],
  [/B\.?C\b/, 0.9, () => "Of a bolt circle (B.C.): the circle through the middles of holes, not a hole."],
];

function size(r, whole, unit) {
  const inner = whole.replace(/^\((.*)\)$/, "$1");
  const upper = upperOf(inner);
  const m = upper.match(SIZE);
  if (!m) return null;
  const { count, sign = "", behind = "", times, tail = "" } = m.groups;
  const own = m.groups.unit ?? tail.replace(/ ?°/, "");
  const degree = m.groups.degree ?? (/°/.test(tail) ? "°" : undefined);
  const number = m.groups.number.replace(/ ?[/\u2044] ?/, "/").replace(/-(?=\d+\/)/, " ");
  const hints = [];
  const words = [];
  let [sure, look] = [0.98, false];
  const doubt = (by, hint) => {
    sure *= by;
    look = true;
    hints.push(hint);
  };
  const angle = Boolean(degree);
  const kind = angle ? "angle" : /Ø|DIA/.test(sign + behind) ? "diameter" : /R$/.test(sign) || /\bR(?:AD\.?)?(?![A-Z])/.test(behind.replace(/REF/, "")) ? "radius" : "length";
  const plain = angle ? `${number}${degree.replace(/ /g, "").replace(/DEG\.?/, "°")}` : `${{ diameter: "Ø", radius: "R" }[kind] ?? ""}${number}${own.replace(/^ ?(?=")/, "")}`.replace(/(\d)(MM|IN)/, "$1 $2").toLowerCase().replace("ø", "Ø").replace("r", "R");
  const others = comma(number);
  if (/Ø|DIA/.test(sign + behind) && /R/.test(sign + behind.replace(/REF|THRU|[A-Z]\d+/g, ""))) {
    doubt(0.5, "The signs of a diameter and of a radius stand at the same number.");
    words.push(inner);
  }
  const { value = null, error } = parseValue(plain, kind, unit ?? (/mm/i.test(own) ? "mm" : "inch"));
  if (error) doubt(0.3, error);
  // Limits of its own come first. What cannot be one limit alone is no part of the size: 1.01-1.03.
  const side = m.groups.one && !r.limits && !r.pair ? oneSide(number, value, m.groups.one, !angle && (unit ?? (own && !/mm/i.test(own) ? "inch" : null)) === "inch") : null;
  const more = m.groups.tolerance ?? m.groups.one;
  let limits = side?.text ?? tolerance(r, m);
  if ((m.groups.one && !side && !r.limits && !r.pair) || (m.groups.bevel && !limits)) return null;
  if (side?.sure) hints.push(side.hint);
  else if (side) doubt(0.9, `${side.hint} Look whether that is meant.`);
  let parsed = limits ? parseTolerance(limits) : { tolerance: null };
  if (m.groups.unit && tail && !angle && /MM/.test(own) !== /MM/.test(tail)) {
    parsed = { error: "another unit" };
    limits += tail;
  }
  if (more && (r.limits || r.pair)) {
    doubt(0.5, `More than one tolerance stands here. This one is not taken: ${more.trim()}.`);
    words.push(more.trim());
  }
  if (m.groups.bevel) {
    const bevel = inner.slice(...m.indices.groups.bevel).trim();
    doubt(0.9, `A chamfer (${bevel}): this is its size, and its angle is not read.`);
    words.push(bevel);
  }
  if (r.pair && value) {
    // Two limits: the upper one is the size, the lower one its tolerance.
    const [a, b] = r.pair.map((s) => Number(s.replace(",", ".")));
    const digits = Math.max(...r.pair.map((s) => s.split(/[.,]/)[1]?.length ?? 0));
    if (a >= b) parsed = parseTolerance(`0 -${(a - b).toFixed(digits)}`);
    else parsed = parseTolerance(`+${(b - a).toFixed(digits)} 0`);
    limits = `${r.pair[0]} / ${r.pair[1]}`;
    doubt(0.95, `Two limits stand here, ${r.pair[0]} and ${r.pair[1]}. The part is built with ${r.pair[0]}, the other one is its tolerance.`);
  }
  if (parsed.error || (limits && value === null)) {
    doubt(0.4, `The tolerance ${limits} is not read.`);
    words.push(limits);
  }
  // What stands behind the number, in the letters of the drawing: h7 is another fit than H7.
  const said = m.indices.groups.behind ? inner.slice(...m.indices.groups.behind) : "";
  const counted = count || times ? /\b(?:TYP(?:ICAL)?|HOLES?|PLACES?|PLCS?)\b\.?/gi : /^$/;
  const rest = said.replace(/\b(?:DIA|RAD|R|REF)\b\.?/gi, "").replace(counted, "").replace(/^[ ,]+|[ ,]+$/g, "").replace(/ {2,}/g, " ");
  if ((count || times) && /\bTYP(?:ICAL)?\b/i.test(said)) hints.push("TYP: it counts for all places of its number of times.");
  if (rest) words.push(rest);
  for (const [test, by, hint] of MEANS) if (rest && test.test(upperOf(rest))) doubt(by, hint(rest));
  if (/^□/.test(sign)) {
    doubt(0.9, "A square: this size counts both ways.");
    words.push("square");
  }
  if (/^S/.test(sign)) {
    doubt(0.95, "Of a ball (S).");
    words.push("ball");
  }
  const n = Number(count ?? times ?? 1);
  if (behind.match(/HOLES?|PLACES?|PLCS?/) && !count && !times) doubt(0.8, "How many times is not read.");
  if (n < 1 || (count && times)) {
    doubt(0.7, `How many times is not clear: ${together(count, times)}.`);
    words.push(`${together(count, times)} times?`);
  }
  // 10 x 60: ten times 60, or a slot of 10 by 60. A sign makes it clear, or the sheet (read-times.js); else read.js asks.
  const either = count && /^\d+ ?[X×]/.test(upper) && kind === "length" && !/^□/.test(sign) && !m.groups.bevel
    ? { n: Number(count), apart: !/^\d+[X×] /.test(upper), hint: `It is read as ${n} times ${number}, but it can also be ${n} by ${number}, as of a slot.` } : null;
  return [{
    kind, about: null, text: plain, value, tolerance: value === null ? null : parsed.tolerance ?? null, count: n >= 1 ? n : 1, counted: Boolean(count || times), others, hints, sure, words: together(...words), look, either,
    unit: own ? (/mm/i.test(own) ? "mm" : "inch") : null, // what stands at the number itself
    oneSide: side && m.groups.one, // read-beside.js
    reference: inner !== whole || /REF/.test(behind), signed: Boolean(sign) || angle || kind !== "length",
  }];
}

// Some CAD fonts have the sign Ø at the place of the letter n, and then the file says n3.10 (#126).
const LETTER = /^(\(?(?:\d{1,3} ?[Xx×] ?)?)n ?(?=[.,]?\d)/;
// The limits of a fit n, also in brackets: both are more than 0, since its lower one is 5 D^0.34 or more. Source: ISO
// 286-1:1988, formulae for the fundamental deviations. So n20 ±0.1 and n20 +0.1 0 are no fits (#197).
const FIT_LIMITS = new RegExp(String.raw` ?[(\[]? ?\+(?!.*(?:[-±]|${ZERO})).*$`);

// The readings of a run: one, or a hole and its depth; null when it is no size. `unit` can be null.
export function readRun(r, unit) {
  const said = tidy([r.text, r.after].filter(Boolean).join(" "));
  const both = r.limits || r.pair ? said : inUnit(said, unit);
  if (!r.limits && !r.pair && !r.lone && markOf(both)) return null;
  const own = tidy(r.text);
  // n6 near another number is a fit, also with its limits (loneLetters).
  const fit = !r.lone && /^\(?n/.test(own) && markOf(tidy([own, ...(r.limits ?? [])].join(" ")).replace(FIT_LIMITS, ""));
  if (!fit && LETTER.test(own)) {
    const read = readRun({ ...r, text: own.replace(LETTER, "$1Ø") }, unit);
    if (read?.[0].kind === "diameter") {
      read[0].letter = true; // read.js: its circle can tell
      read[0].hints.push(`The file has the letter n before this number: ${own}. Some fonts have the sign Ø there, so it is read as a diameter.`);
    }
    return read;
  }
  const inside = both.match(SQUARE);
  const without = (s) => (inside ? inside.reduce((t, x) => t.replace(x, ""), s) : s.replace(/^\[ ?([^[\]]*?) ?\]$/, "$1"));
  const text = without(both);
  if (!/\d/.test(text) || text.length > 80) return null;
  if (strange(text)) return /^[^A-Za-z]{2,20}$/.test(text) ? [{ ...NOTHING, hints: [`A letter of this text cannot be read: ${readable(text)}`] }] : null;
  const read = (!inside && rounded(text, (first) => size(r, first, unit), unit)) || parts(r, text, unit, without(tidy(r.text)));
  if (inside) return second(read, inside, unit);
  if (text !== both && read && read[0].kind !== "note") {
    read[0].hints.push("It stands in square brackets: often the size in another unit.");
    read[0].look = true;
  }
  return read;
}

// `head`: the part of the text that stands before the limits of the run, when it has some.
function parts(r, text, unit, head) {
  const upper = upperOf(text);
  const beside = (r.limits ?? r.pair ?? []).join(" ");
  const { n, a, b, behind } = (!beside && upper.match(CLEARANCE)?.groups) || {};
  const screw = (a ?? b) ? threads([n && `${n}X`, a ?? b, behind].filter(Boolean).join(" ")) : null;
  if (screw) return [{ ...note("other", text, ["A hole for this screw to go through, by its words: its size is not said.", ...screw.hints.filter((h) => h !== screw.range)])[0], count: screw.count, sure: 0.8, look: true }];
  const thread = beside ? null : threads(upper);
  if (thread) return [{ ...note("thread", text, thread.hints)[0], count: thread.count, range: Boolean(thread.range), ...(thread.hints.length && { sure: 0.8, look: true }) }];
  if (CHAMFER.test(upper)) {
    const which = /^\d{1,3} ?[X×] ?[\d.,]+ ?°$/.test(upper) ? "It can be a chamfer, or an angle that is there several times." : /°|CHAM/.test(upper) ? null : "It can be a chamfer, or two sizes.";
    return note("other", together(text, beside), which ? [which] : []);
  }
  if (/^(?:\d{1,3} ?[X×] ?)?[⌴⌵]/.test(upper)) {
    const known = text.startsWith(head);
    const read = readRun({ ...r, text: (known ? head : text).replace(/[⌴⌵] ?/, ""), after: known ? text.slice(head.length) : undefined }, unit);
    const what = /⌴/.test(upper) ? "counterbore" : "countersink";
    if (read && read[0].kind !== "note") {
      read[0].hints.push(`Of a ${what}.`);
      read[0].words = together(what, read[0].words);
    }
    return read;
  }
  const depth = upper.match(DEPTH);
  if (depth) {
    // Limits belong to the number that they stand at: to the depth when its number stands before them, else to the hole (#47).
    const its = !beside || !text.startsWith(head) || depth.index + depth[0].search(/[\d.,]/) < head.length;
    const unsure = beside && !text.startsWith(head);
    const [deep] = note("depth", together(text.slice(depth.index).trim(), its && beside));
    const ask = (read) => (unsure ? { ...read, look: true, hints: [...read.hints, `The page does not know whether ${beside} belongs to the hole or to its depth.`] } : read);
    if (depth.index === 0) return [ask(deep)];
    const [bare, before] = [its ? { ...r, limits: undefined, pair: undefined } : r, text.slice(0, depth.index).replace(/ ?[Xx×]$/, "")];
    const hole = cut(bare, before, unit) ?? size(bare, before, unit);
    return hole ? [...hole, deep].map(ask) : unread(together(text, beside));
  }
  if (MANY.test(upper)) return unread(together(text, beside));
  return cut(r, text, unit) ?? size(r, text, unit) ?? among(r, text, unit) ?? unread(together(text, beside));
}

// A size with one word such as DRILL or REAM in it, and nothing else that is not known: the diameter of a hole. It is the
// word that says so and no sign, so a person looks.
function cut(r, text, unit) {
  const upper = upperOf(text);
  const [word, more] = upper.matchAll(HOLE);
  if (!word || more) return null;
  const [left, right] = [text.slice(0, word.index).trim(), text.slice(word.index + word[0].length).replace(/^[ :,]+/, "")];
  // 2 DRILL 3/8 is not 2 3/8 (#45).
  if (/[/\u2044]$/.test(left) || (/\d[ -]*$/.test(left) && /^(?:\d+ ?)?[/\u2044]/.test(right))) return null;
  const rest = `${left} ${right}`.replace(/\s+/g, " ").replace(/^[ :,-]+|[ :,-]+$/g, "");
  const [main] = (!MANY.test(upperOf(rest)) && size(r, rest, unit)) || [];
  if (!main || main.value === null || !["length", "diameter"].includes(main.kind)) return null;
  const said = text.slice(word.index, word.index + word[0].length);
  main.hints.push(`It is read as a diameter, because of the word beside it: ${said}.`);
  if (main.kind === "length" && /^\d+$/.test(main.text) && unit !== "mm") {
    main.sure *= 0.7;
    main.hints.push("A whole number at this word can also be the number of a drill, or how many holes there are.");
  }
  return [{ ...main, kind: "diameter", text: main.text.replace(/^Ø?/, "Ø"), sure: main.sure * 0.9, look: true, signed: true, words: together(said, main.words) }];
}

// What names the thread itself, with its class. A number that is left over behind it can be a count: x5, (5), 5 REQD.
const NAMED = new RegExp(String.raw`^(?:M\d+(?:[.,]\d+)?(?: ?[X×] ?\d+(?:[.,]\d+)?)?(?: ?-? ?\d[A-Z]{1,2}(?: ?\d[A-Z]{1,2})?)?|${ASSOCIATION}|G ?\d+\/\d+|TR ?\d+ ?[X×] ?\d+|(?:#?\d+|${FRACTION}|\d*\.\d+) ?- ?\d+(?:\.\d+)?|${FRACTION})`);
const CLASS = /\b[1-6][ABGH]{1,2}\b/g;
const LEFT = /(?<![\d.,/\u2044-])\d{1,3}(?![\d/\u2044]|[.,]\d| ?(?:"|MM\b|DEEP|DP\b|DEPTH|LG\b|LONG|°))/g;
// 20 - 25 THREADED can be a range, 10-32 THREAD a thread: only # or a fraction makes that clear.
const RANGE = /^(\d+(?:\.\d+)?|\.\d+)( ?)- ?(\d+(?:\.\d+)?)(?= ?-? ?(?:THREAD|THD|THRD|TAP))/;

const USUAL = new RegExp(`^${NUMBERED}`);
const ALONE = new RegExp(String.raw`^(\d+)()-(\d+)(?<=^${NUMBERED})`);

// A thread with its count, from 4X or 4 HOLES before it or 4X, 4 PLACES behind it: {count, hints, range: the one of the
// hints that it can also be a range, or null}; null when the text is no thread. What is not clear about the count is said,
// as for a size.
function threads(upper) {
  const before = upper.match(TIMES_BEFORE);
  const first = before ? upper.slice(before[0].length) : upper;
  const twice = before && first.match(TIMES_BEFORE); // 2X 4X M6
  const counted = twice ? first.slice(twice[0].length) : first;
  const lead = counted.match(LEAD)?.[0] ?? "";
  const given = counted.slice(lead.length);
  // 10 - 32 TAP: a usual pair is a thread also with spaces around its line (#27).
  const close = given.replace(/^(\d{1,2}) ?- ?(?=\d{2}(?!\d|[.,/]))/, "$1-");
  const rest = USUAL.test(close) && (lead || RANGE.test(given)) ? close : given;
  // Behind the word TAP a pair such as 6-32 can only be a thread, alone it can be a range.
  const range = rest.match(RANGE) ?? (lead ? null : rest.match(ALONE));
  if (range?.[2]) return null;
  const behind = [...rest.matchAll(COUNTS)];
  const core = behind.length ? rest.slice(0, behind[0].index).replace(/[ ,]+$/, "") : rest;
  if (![core, rest, upper, rest.replace(/[ ,]*(?:\(\d{1,3}\)|\d{1,3} REQ(?:UIRE)?D\.?)$/, "")].some((s) => THREAD.test(s) || BARE.test(s) || SHORT.test(s) || WORDED.test(s))) return null;
  const hints = [];
  const all = [before, twice, ...behind].filter(Boolean).map((m) => m[1]);
  // 2X .50 can be two times, or a depth behind it.
  const vague = rest.replace(/^TR ?\d+ ?[X×]/, "").match(/ \d{1,3} ?[X×] ?[\d.]+/);
  if (vague) all.push(vague[0].trim());
  const measured = ((WORDED.test(core) || SHORT.test(core)) && MEASURE.test(core)) || TOOL.test(core);
  const left = vague || measured ? [] : rest.replace(COUNTS, " ").replace(NAMED, "").replace(CLASS, "").match(LEFT) ?? [];
  all.push(...left, ...(rest.match(SPELLED) ?? []));
  const pitch = behind.length > 0 && mayBePitch(core, behind[0]);
  const clear = all.length === 1 && !left.length && Number(all[0]) > 0 && !pitch;
  if (all.length && !clear) hints.push(`How many times is not clear: ${together(...all)}.${pitch ? ` ${behind[0][1]} can also be the pitch of this thread.` : ""}`);
  const last = behind.at(-1);
  const words = last ? rest.slice(last.index + last[0].length).replace(/^[ ,;.-]+|[ ,;]+$/g, "") : "";
  if (words && !HARMLESS.test(words)) hints.push(`Other words stand behind its count: ${words}`);
  const said = !all.length && rest.match(/\b(?:TYP|HOLES|PLACES|PLCS)\b/);
  if (said) hints.push(`How many times is not said: ${said[0]}.`);
  const doubt = range && `It is read as a thread, but it can also be a range from ${range[1]} to ${range[3]}.`;
  if (doubt) hints.push(doubt);
  if (measured) hints.push("A length, a depth or a drill stands behind this thread. It is not read as a size.");
  return { count: clear ? Number(all[0]) : 1, hints, range: doubt };
}

// The number counts only when it stands at a line of the drawing (read.js); else the text is a note.
function among(r, text, unit) {
  const m = upperOf(text).match(AMONG);
  if (!m || (!m.groups.before && !m.groups.words)) return null;
  const at = m.indices.groups;
  const read = size(r, text.slice(...at.size), unit);
  if (!read) return null;
  const words = [at.before, at.words].filter(Boolean).map((a) => text.slice(...a).trim()).join(" ... ");
  return [{ ...read[0], sure: read[0].sure * 0.75, hints: [...read[0].hints, `Other words stand beside it: ${words}`], loose: true, look: true, words: together(read[0].words, words) }];
}
