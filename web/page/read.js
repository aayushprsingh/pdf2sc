// Reads the sizes of a page that comes from a CAD program (#5, #6): its texts and lines are in the file, so
// nothing is recognized and nothing is learned. Each size is joined to its dimension line or to its circle, or
// it says that it is not joined. All of it is a proposal: only a person confirms (AGENTS.md). Original code.

import { angle, distance, onto } from "./geometry.js";
import { roundLines, slipOf } from "./read-arcs.js";
import { arrowsOf, circleAt, circlesOf, fansOf, leadersOf, onCircle, pairsOf } from "./read-lines.js";
import { beside, general, heed, textOf } from "./read-beside.js";
import { bareLines, freeOf } from "./read-bare.js";
import { inViews, keepBalloons, noCells, noPlaces, onlyLine } from "./read-none.js";
import { generalOf, toCompare } from "./read-general.js";
import { assign, candidates, lengthOf, secondUnit } from "./read-join.js";
import { bracketed } from "./read-brackets.js";
import { inLists } from "./read-notes.js";
import { callouts } from "./read-callouts.js";
import { countCircles } from "./read-count.js";
import { depthsAtLines } from "./read-depth.js";
import { isDrawn, isPicture } from "./read-drawn.js";
import { ofSheet } from "./read-own.js";
import { frames } from "./read-frames.js";
import { sheetOf, wayOf } from "./read-sheet.js";
import { inOrder, onPage, shapesNear } from "./read-near.js";
import { corners, middle, once, runsOf } from "./read-texts.js";
import { isCount, pointed } from "./read-times.js";
import { titleOf } from "./read-title.js";
import { apartOf, foreignOf, marksOf, named, unitsOf } from "./read-unit.js";
import { mayCount } from "./read-twice.js";
import { twins } from "./read-twin.js";
import { readRun, strange, tidy } from "./read-words.js";

const READER = "pdf2sc text reader 1";
const TIGHT = 0.006; // of a length: a CAD program draws exactly
const SLIP = 0.6; // points
// These two are shown by the page itself, beside what it measures (judge.js).
export const ALONE = "Not joined to a line of the drawing.";
export const UNFIT = "The number does not fit the length of its line.";

const round = (p) => p.map((v) => Math.round(v * 100) / 100);

// The largest group of lengths that say the same scale: {perPoint, fit, of}. perPoint: true length of a point.
function lengthsSay(done) {
  const all = [...done].filter(([i, { place }]) => !place.fan && i.main.value && !i.main.reference).map(([i, { place }]) => ({ text: i.main.text, ratio: i.main.value / lengthOf(i.main.kind, place), long: lengthOf(i.main.kind, place) }));
  let best = null;
  for (const { ratio } of all) {
    const same = all.filter((x) => Math.abs(x.ratio / ratio - 1) < 0.01 + SLIP / x.long);
    const long = same.reduce((n, x) => n + x.long, 0);
    if (!best || same.length > best.fit || (same.length === best.fit && long > best.long)) best = { perPoint: same.reduce((n, x) => n + x.ratio * x.long, 0) / long, fit: same.length, long, same };
  }
  if (!best || best.fit < 2 || best.fit < 0.5 * all.length) return null;
  const same = new Set(best.same);
  return { perPoint: best.perPoint, fit: best.fit, of: all.length, not: all.filter((x) => !same.has(x)).map((x) => x.text) };
}

// Title block and lengths together: "agree", "unit" (both agree when the unit is this one), "differ",
// "lines", "words" (only one of the two says something) or "none".
export function weigh(said, unit, lines) {
  const by = (u) => ((u === "inch" ? 1 : 25.4) / 72) * (said ? said.to / said.of : 1);
  const same = (u) => Math.abs(lines.perPoint / by(u) - 1) < 0.02;
  if (!said && !lines) return { state: "none", unit };
  if (!said) return { state: "lines", unit, perPoint: lines.perPoint };
  if (!lines) return { state: "words", unit, perWords: unit && by(unit) };
  if (unit) return { state: same(unit) ? "agree" : "differ", unit, perPoint: lines.perPoint, perWords: by(unit) };
  const fits = ["mm", "inch"].filter(same);
  return fits.length ? { state: "unit", unit: fits[0], perPoint: lines.perPoint, perWords: by(fits[0]) } : { state: "differ", unit: null, perPoint: lines.perPoint, perWords: null };
}

const off = (value, length, perPoint) => Math.abs(length * perPoint - value) > Math.max(TIGHT * value, SLIP * perPoint);

// A number that is no certain size: among words, without a line, at a circle without its sign, or not as long as its
// line. It can say something about the size beside it.
const doubted = (main, place, perPoint) => main.kind !== "note" && (main.loose || !place || !main.value || (main.kind === "length" && Boolean(place.circle))
  || Boolean(perPoint && !place.fan && off(main.value, lengthOf(main.kind, place), perPoint)));

// The points of a mark (docs/format.md) for a size at its place; [] when it has none on this page.
function pointsOf(kind, place, page) {
  const on = ([x, y]) => x >= 0 && y >= 0 && x <= page.width && y <= page.height;
  if (place.fan) {
    const { centre, tips } = place.fan;
    const [a, b] = place.tips ?? tips;
    return [centre, a, b].every(on) ? [centre, a, b] : [];
  }
  if (kind === "length") return place.pair && on(place.pair.p) && on(place.pair.q) ? [place.pair.p, place.pair.q] : [];
  if (place.circle) return onCircle(place.circle, place.tip ?? place.pair.p, page) ?? [];
  const { p, q } = place.pair;
  // A shaft from its side: the circle that has the dimension line as its diameter.
  return onCircle({ centre: [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2], radius: distance(p, q) / 2 }, p, page) ?? [];
}

// The two tips of a fan that make this angle, or its first two.
function sides(fan, value) {
  let best = { away: Infinity, tips: fan.tips.slice(0, 2) };
  for (const [i, a] of fan.tips.entries()) for (const b of fan.tips.slice(i + 1)) {
    const m = angle(fan.centre, a, b);
    const away = Math.min(Math.abs(m - value), Math.abs(360 - m - value));
    if (away < best.away) best = { away, tips: [a, b] };
  }
  return best;
}

// Finishes a size: its points, how sure it is, and what a person should know about it.
function finish(item, got, { perPoint, views, circles, page, near, points: written, pairs }) {
  const { r, main } = item;
  let { sure, look = false } = main;
  let kind = main.kind;
  let text = main.text;
  const hints = [...main.hints];
  const others = [...main.others];
  let points = [];
  let fits = null;
  const doubt = (by, hint) => {
    sure *= by;
    look = true;
    hints.push(hint);
  };
  // Before the place is changed below: 2x 60 is a count only where the sheet shows it.
  const clear = got && got.next === null && !got.moved && !got.pushed;
  if (main.either && !(clear && isCount({ main, place: got.place, fits: (v) => !off(v, lengthOf(kind, got.place), perPoint), perPoint, near, points: written, pairs, far: Math.max(page.width, page.height) }))) {
    doubt(0.75, main.either.hint);
    others.push(String(main.either.n));
  }
  if (got) {
    const { place } = got;
    if (got.next !== null && got.next - got.score < 0.25) doubt(0.8, "Another dimension line is as near to this number.");
    else if (got.moved) doubt(0.8, "The number fits this line, but it also stands at another one, which it does not fit. Look which one it belongs to.");
    else if (got.pushed) doubt(0.8, "Another number stands at this line too, and has no line now. Look which one of them belongs to it.");
    else if (got.twin) doubt(0.8, "On the same line stands another place that is just as long, and it has no number. Look which one this number belongs to.");
    if (kind === "length" && place.circle) {
      const bare = text;
      kind = "diameter";
      // A text that was not read has no number that a sign could stand before (#206).
      if (bare !== null) {
        text = `Ø${bare}`;
        if (!place.pair) others.push(`R${bare}`);
        doubt(place.pair ? 0.9 : 0.5, "The line leads to a circle, but no Ø or R stands before the number.");
      }
    }
    if (place.fan && main.value) {
      const best = sides(place.fan, main.value);
      place.tips = best.tips;
      fits = best.away < slipOf(place.fan);
    } else if (perPoint && main.value) {
      fits = !off(main.value, lengthOf(kind, place), perPoint);
      if (!fits && place.circle) {
        const same = circles.find((c) => distance(c.centre, place.circle.centre) < 0.5 && !off(main.value, lengthOf(kind, { circle: c }), perPoint));
        if (same) {
          Object.assign(place, { circle: same, tip: undefined, pair: place.pair ?? { p: place.tip } });
          fits = true;
          doubt(0.95, "Two circles lie one inside the other here, and the arrow ends at the other one. Look which of the two has this size.");
        }
      }
      const view = !fits && views.find((v) => !off(main.value, lengthOf(kind, place), (perPoint * item.sheet.of * v.to) / (item.sheet.to * v.of)));
      if (view) hints.push(`It fits the scale ${view.text}, which stands beside one view.`);
    }
    points = pointsOf(kind, place, page).map(round);
    if (points.length && points.some((p, i) => points.slice(0, i).some((q) => distance(p, q) < 0.05))) points = [];
  }
  if (main.letter && !(got?.place.circle && fits)) doubt(0.8, "No circle shows that the letter n is the sign Ø here. Look whether that is meant.");
  if (!points.length) doubt(0.5, ALONE);
  else if (fits === false) doubt(0.4, UNFIT);
  if (r.odd && !r.frame) doubt(0.7, "Something is drawn before this number that the page cannot read.");
  if (r.vague) doubt(0.8, `Close to it stand${r.vague.length > 1 ? "" : "s"} ${r.vague.slice(0, 6).join(" and ")}${r.vague.length > 6 ? ` and ${r.vague.length - 6} more` : ""}. The page does not know for sure which of these numbers are the two limits of one size.`);
  if (r.frame?.cells === 1) hints.push("Basic size (in a box): the exact one, its tolerance stands in a frame.");
  if (main.reference) hints.push("In brackets or marked REF: only for reference.");
  return { kind, about: null, text, value: main.value, tolerance: main.tolerance, count: main.count, counted: Boolean(main.counted), others, hints, points, fits, sure: Math.round(sure * 100) / 100, reference: Boolean(main.reference), basic: r.frame?.cells === 1, words: main.words ?? null, look: look || Boolean(main.reference) };
}

const WHERE = { title: "in the title block", table: "in a table", zone: "at the edge of the sheet", letter: "alone in a circle", flag: "in a hexagon", finish: "at a surface sign" };

// A number of the title block or the edge that stands exactly at a free dimension line is a size after all. A line
// between two sizes counts only when the number fits its length.
function atLines(others, unit, drawn, done, perPoint) {
  const hidden = [...others].filter(([, why]) => WHERE[why]).map(([r, why]) => ({ r, why, reads: bracketed(r, readRun(r, unit)) }))
    .filter(({ reads }) => reads && reads[0].kind !== "note" && !reads[0].loose).map((i) => ({ ...i, main: i.reads[0] }));
  const { list } = candidates(hidden, hidden.map((i) => i.r), drawn);
  const free = new Set(freeOf(drawn.pairs, done));
  const fits = ({ main }, pair) => perPoint && main.value && Math.abs(pair.long * perPoint - main.value) < Math.max(0.02 * main.value, 1.5 * perPoint);
  const found = assign(list.filter(({ item, place, score }) => score < 0.6 && (!place.pair || free.has(place.pair) || fits(item, place.pair))), null, done);
  for (const [item, got] of found) {
    const { main, why } = item;
    // The roughness at a leader to a round is no diameter: it stays a surface sign.
    if (why === "finish" && got.place.circle && !main.signed) {
      found.delete(item);
      continue;
    }
    // Lines that touch each other look like a table. An arrow at both ends and the right length say that this is none.
    if (why === "table" && perPoint && got.place.pair && !off(main.value, got.place.pair.long, perPoint) && onlyLine(item, got, list)) continue;
    main.sure *= 0.8;
    main.look = true;
    main.hints.push(`It stands ${WHERE[why]}, where a number is seldom a size of the part.`);
  }
  return found;
}

// A line through a fraction makes all that its text says doubtful, a thread too.
function crossed(kept) {
  for (const item of kept) if (item.r.crossed) heed(item, "A line of the drawing runs through the bar of this fraction. Look whether it is a fraction.", 0.8);
}

// A text that may be a hidden one makes the size that it is in doubtful, also as its second unit.
function mayHide(kept, second, texts) {
  for (const item of kept) {
    const runs = [item.r, ...[...second].filter(([, main]) => main === item).map(([r]) => r)];
    const which = [...new Set(runs.flatMap((r) => r.from))].filter((i) => texts[i].unsure).map((i) => texts[i].text);
    if (which.length) heed(item, `The file hides a text here. The page cannot tell for sure whether the drawing shows this one: ${which.join(" ")}.`, 0.7);
  }
}

const most = (list) => `${list.slice(0, 4).join("; ")}${list.length > 4 ? `; and ${list.length - 4} more` : ""}`;
// What a person should know about the page and does not see in the list: about the tolerances for many sizes,
function toldOfAll(others, common) {
  const out = [];
  const isRead = common.state === "read";
  const all = general(others).filter((t) => !isRead || !common.text.includes(tidy(t)));
  if (isRead) out.push(`The general tolerance of the drawing is read: ${common.text}. It holds for the sizes that have none of their own: step 2 says it at each.`);
  if (all.length) out.push(`These tolerances stand on the sheet for many sizes, and are written into none of them: ${most(all)}.`);
  return out;
}

// and what the page did not read, or is not sure about.
function told(content, table = 0, unsure = [], bare = 0, alone = 0, picture = false) {
  const out = [];
  if (bare) out.push(`${bare} ${bare === 1 ? "line with two arrows has" : "lines with two arrows have"} no number that the page could read. Below the list in step 2 you can see where.`);
  if (unsure.length > 1) out.push(`The sheet names more than one scale: ${most(unsure)}.`);
  if (alone) out.push(`The page found no dimension line on this sheet, so none of its ${alone} numbers is joined to one. If the drawing has such lines, their arrows have a form that the page does not know, and you mark the sizes by hand.`);
  if (table) out.push(`${table} numbers stand at no dimension line, so they look like a table or a text. They are below the list in step 2.`);
  if (content.texts.length && content.pictures > 0.1 && !picture) out.push(`A picture covers ${Math.round(100 * Math.min(1, content.pictures))} % of this page. What stands in it is not read.`);
  if (content.comments?.length) out.push(`This file has comments, stamps or form fields (${content.comments.length}). They are not read as sizes, and stand below the list in step 2.`);
  const both = content.texts.filter((t) => t.unsure).map((t) => t.text.slice(0, 60));
  if (both.length) out.push(`This file also has hidden texts, and the page cannot tell for sure whether the drawing shows these: ${most(both)}. Compare them with the drawing.`);
  if (content.unseen) out.push(`Texts of this file that are invisible, very small, very large, cut away or far outside of the page are not read (${content.unseen}). Compare the drawing with the list.`);
  return out;
}

// The check over the whole page: each of its texts is in a size, is told beside one, or stands in the list of those
// that were not taken. `seen`: the runs that a person gets to see. A text in none of them is put into the list.
function missed(texts, seen) {
  const all = new Set(seen.flatMap((r) => r.from));
  return texts.filter((_, i) => !all.has(i)).map(({ text, at: [x, y], height }) => ({ why: "note", text, box: [[x, y], [x + height, y], [x + height, y - height], [x, y - height]].map(round) }));
}

const commentsOf = ({ comments = [] }) => comments.map(({ text, box }) => ({ why: "comment", text, box: box.map(round) }));

// `content`: what content.js gives. Returns {state, turn, unit, units, by, marks, both, foreign, scale, general, covered, drawn, picture, title, sizes, others, lost, plan}; read-general.js, read-title.js, read-unit.js and docs/reading.md say what each means.
export function readPage(given, page) {
  const content = inOrder(onPage(given, page));
  const none = (state) => ({ state, turn: 0, unit: null, scale: { state: "none" }, sizes: [], others: commentsOf(content), tell: told(content) });
  if (content.tooMuch) return none("too much");
  if (!content.texts.length) return none(content.pictures > 0.3 || !content.lines.length ? "scan" : "no text");
  const near = shapesNear(content);
  const texts = once(content.texts);
  const runs = runsOf(texts, near);
  const way = wayOf(content.texts);
  const found = arrowsOf(content, near);
  const sheet = sheetOf({ runs, near, lines: content.lines, page, way, tips: found.arrows.map((a) => a.tip) });
  const { others } = sheet;
  const textsAt = (p) => runs.filter((r) => {
    const [x, y] = r.local(p);
    return x > r.x0 - r.size && x < r.x1 + r.size && y > r.low - 0.6 * r.size && y < r.high + 0.6 * r.size;
  });
  if ([...others.values()].includes("table")) {
    keepBalloons(sheet, found.arrows);
    noCells(pairsOf(found, near, textsAt).pairs, others);
  }
  const sayings = runs.map((r) => r.text).filter((t) => !/^\[/.test(t)).map(tidy);
  const take = (list, u) => {
    const all = list.filter((r) => !others.has(r)).map((r) => ({ r, reads: bracketed(r, readRun(r, u)), sheet: sheet.scale ?? { of: 1, to: 1 } }));
    const read = all.filter((i) => i.reads && !i.r.nil).map((i) => ({ ...i, main: i.reads[0] }));
    const two = secondUnit(read, u, near);
    return { items: read.filter((i) => !two.has(i.r)), second: two, none: all.filter((i) => !i.reads || i.r.nil).map((i) => i.r) };
  };
  // The sizes say their unit too. They are asked on a copy: the pieces of a callout are put together for good only when
  // the unit is known, because a size of the other one has no value.
  const inWords = unitsOf(sayings);
  const before = inWords.length === 1 ? inWords[0] : null;
  const copy = runs.filter((r) => !others.has(r)).map((r) => ({ ...r }));
  callouts(copy, others, near, before);
  const asked = take(copy, before).items;
  const marks = marksOf(asked);
  const { unit, units, by } = named(inWords, marks);
  const both = unit ? null : apartOf(asked);
  const foreign = units.length ? null : foreignOf(sayings, asked);
  callouts(runs, others, near, unit);
  const { items, second, none: unread } = take(runs, unit);
  for (const r of unread) others.set(r, strange(r.text) ? "strange" : "note");
  for (const r of second.keys()) others.set(r, mayCount(r.text) ? "joined" : "second");
  const circles = circlesOf(content.arcs);
  const { pairs, open, left } = pairsOf(found, near, textsAt);
  noPlaces(pairs, open, sheet);
  for (const d of pairs) {
    const centre = [(d.p[0] + d.q[0]) / 2, (d.p[1] + d.q[1]) / 2];
    d.circle = circles.find((c) => c.sweep > 1 && Math.abs(c.radius - d.long / 2) < 0.4 && distance(c.centre, centre) < 0.4);
  }
  const leaders = left.flatMap((arrow) => {
    const circle = circleAt(arrow, circles);
    return circle ? leadersOf(arrow, found.ends, near).map((path) => ({ arrow, path, circle })) : [];
  });
  const { chains, single } = roundLines(content.arcs);
  const drawn = { pairs, leaders, ends: found.ends, arrows: found.arrows, fans: fansOf([...chains, ...circlesOf(single)], found.arrows) };
  // The numbers of a list of notes, and those in it, are no sizes; what has a line of its own stays one.
  for (const item of inLists(items, runs, near, drawn)) {
    items.splice(items.indexOf(item), 1);
    others.set(item.r, "note");
  }
  const { list, head } = candidates(items, [...items.map((i) => i.r), ...[...others].filter(([, why]) => why === "note").map(([r]) => r)], drawn);
  let done = assign(list, null);
  let lines = lengthsSay(done);
  if (lines) {
    done = assign(list, lines.perPoint);
    lines = lengthsSay(done) ?? lines;
  }
  const late = [...atLines(others, unit, drawn, done, lines?.perPoint)].map(([item, got]) => [{ ...item, sheet: sheet.scale ?? { of: 1, to: 1 } }, got]);
  for (const [item, got] of late) {
    items.push(item);
    done.set(item, got);
    others.delete(item.r);
  }
  for (const item of inViews(sheet, found.arrows, (r) => bracketed(r, readRun(r, unit)))) {
    items.push({ ...item, sheet: sheet.scale ?? { of: 1, to: 1 } });
    others.delete(item.r);
  }
  depthsAtLines(items, unit, drawn, done, freeOf(pairs, done), lines?.perPoint ?? null);
  const scale = { ...weigh(sheet.scale, unit, lines), said: sheet.scale && { of: sheet.scale.of, to: sheet.scale.to, text: sheet.scale.text }, fit: lines?.fit ?? 0, of: lines?.of ?? 0, not: lines?.not ?? [] };
  const perPoint = lines?.perPoint ?? null;
  if (perPoint) twins(pairs, done, ({ main }, pair) => Boolean(main.value) && !off(main.value, pair.long, perPoint));

  // A size below another one in the same callout belongs to the same circle.
  const placeOf = (item) => {
    const top = head(item);
    if (done.get(item) || top === item || !["diameter", "radius"].includes(item.main.kind) || !done.get(top)?.place.circle) return done.get(item) ?? null;
    return { place: { ...done.get(top).place, leader: null }, score: 0, next: null };
  };
  const alone = (item) => !done.get(item) && item.main.kind !== "note";
  // A page full of numbers without one dimension line is a table or a text.
  const words = !done.size && items.filter(alone).length > 25 ? items.filter(alone).length : 0;
  const kept = items.filter((item) => {
    // On a page with dimension lines a hole or a radius among other words is a size also without one: BORE Ø20 (PART B).
    const hole = done.size > 0 && ["diameter", "radius"].includes(item.main.kind) && item.r.text.length <= 40;
    if (!alone(item) || (!words && (!item.main.loose || hole))) return true;
    others.set(item.r, words ? "table" : "note");
    return false;
  });
  // Only now, with each size at its line, it is known which texts are left: none of them near a size is passed over.
  const belongs = ofSheet(runs, others, near);
  beside(kept, kept.filter((item) => doubted(item.main, placeOf(item)?.place, perPoint)), others, near, unit, { comments: content.comments, texts, own: belongs.own });
  crossed(kept);
  mayHide(kept, second, texts);
  const allPointed = pointed(kept.map((item) => item.main));
  const sizes = [];
  for (const item of kept) {
    const box = (item.own ?? corners(item.r)).map(round);
    const at = round(middle(item.r));
    const got = placeOf(item);
    for (const [i, read] of item.reads.entries()) {
      const { kind, about, text, value, count, sure, hints } = read;
      const size = kind === "note" ? { kind, about, text, value, tolerance: null, count, others: [], hints, points: [onto(at, page)], fits: null, sure, reference: false, words: null, look: read.look } : finish(item, i === 0 ? got : null, { perPoint, views: sheet.views, circles, page, near, points: allPointed, pairs });
      const on = size.points.every(([x, y]) => x >= 0 && y >= 0 && x <= page.width && y <= page.height);
      sizes.push({ ...size, points: on ? size.points : [], box, at });
    }
  }
  countCircles(sizes, circles, given.near);
  const boxes = frames(runs, others, near);
  const bare = bareLines({ pairs, open, ends: found.ends, near, runs }, done);
  const list2 = [...others].filter(([, why]) => !["frame", "joined"].includes(why)).map(([r, why]) => ({ why, text: textOf(r), box: corners(r).map(round) }));
  for (const f of boxes) list2.push({ why: "frame", text: f.text, box: f.corners.map(round) });
  // A text of a frame that is in none of its cells stands in the list by itself.
  const listed = [...others].filter(([r, why]) => why !== "frame" || boxes.some((f) => f.text.includes(r.text))).map(([r]) => r);
  list2.push(...missed(texts, [...kept.map(({ r }) => r), ...listed]));
  // What does not fit or has no line stands first, then what needs a look; each as on the page, from top to bottom.
  const worry = (s) => (s.kind === "note" ? 3 : !s.points.length || s.fits === false || s.value === null ? 0 : s.look ? 1 : 2);
  sizes.sort((a, b) => worry(a) - worry(b) || a.at[1] - b.at[1] || a.at[0] - b.at[0]);
  // Not one line, although there are numbers for some: the person is told why nothing is joined (#40).
  const said = generalOf(runs, others, units, sizes);
  const common = given.scan ? toCompare(said) : said;
  const places = pairs.length + open.length + leaders.length;
  const picture = !given.scan && isPicture(content, sizes, places, near);
  const strokes = !given.scan && isDrawn(content, sizes);
  const lost = places ? 0 : Math.max(words, kept.filter(alone).length);
  const notRead = told(content, words, sheet.unsure, bare.length, lost >= 3 ? lost : 0, picture);
  return { state: "read", reader: READER, turn: -way, unit, units, by, marks, both, foreign, scale, general: common, covered: content.pictures > 0.1, drawn: strokes, picture: picture || strokes, title: titleOf({ runs, others, lines: content.lines, way }), sizes, others: [...bare, ...list2, ...commentsOf(content)], joined: [...others].filter(([, why]) => why === "joined").map(([r]) => corners(r).map(round)), lost: notRead, plan: belongs.plan, tell: [...toldOfAll(others, common), ...notRead, ...belongs.tell] };
}
