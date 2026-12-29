// What the page says and shows about a scan that it has read (#6): the piece of the picture beside each number, that each
// one needs a look, what the page cannot do, which way is up when the sheet does not prove it, and the scale as a
// question. It confirms nothing. Original code.

import * as engine from "./engine.js";
import { tidyTurn, turnedSize, viewMatrix } from "./geometry.js";
import { boxOf } from "./read-near.js";
import { otherScale } from "./scan-kept.js";
import { WORDS } from "./unit.js";
import { $, app, say } from "./work.js";

// How many quarters the sheet is turned for the reader (scan.js), from the turn of the page on the screen.
export const quarterOf = (turn) => ((Math.round(-turn / 90) % 4) + 4) % 4;

// Reads once, with a button that stops it.
let stopped = false;
async function readOnce(quarter) {
  stopped = false;
  $("reading-now").hidden = false;
  try {
    return await engine.readScan(quarter);
  } catch (e) {
    return { state: stopped ? "stopped" : "failed", why: stopped ? "" : e.message, sizes: [], others: [], tell: [] };
  } finally {
    $("reading-now").hidden = true;
  }
}

// Something else is opened now: no question and no button of the scan before it stays.
export function leaveScan() {
  $("reading-now").hidden = true;
  if ($("way").open) $("way").close("");
}

// Shows the sheet as it would be read, and lets the person turn it: the turn, or null for marking by hand.
async function askWay({ width, height }, guess) {
  let turn = guess;
  let last = 0;
  const show = async () => {
    last += 1;
    const mine = last;
    const [w, h] = turnedSize(width, height, turn);
    const zoom = Math.min(720 / w, 480 / h);
    const size = [Math.max(1, Math.round(w * zoom)), Math.max(1, Math.round(h * zoom))];
    const bitmap = await engine.openDetail(viewMatrix(turn, zoom, [width / 2, height / 2], [size[0] / 2, size[1] / 2]), ...size).catch(() => null);
    if (bitmap && mine === last) {
      [$("way-picture").width, $("way-picture").height] = size;
      $("way-picture").getContext("2d").drawImage(bitmap, 0, 0);
      $("way-picture").dataset.turn = turn;
    }
    bitmap?.close();
  };
  await show();
  const box = $("way");
  box.returnValue = "";
  box.showModal();
  for (const [id, by] of [["way-left", -90], ["way-right", 90]]) $(id).onclick = () => {
    turn = tidyTurn(turn + by);
    show();
  };
  return new Promise((done) => {
    $("way-yes").onclick = () => box.close("yes");
    $("way-no").onclick = () => box.close("");
    box.onclose = () => done(box.returnValue === "yes" ? turn : null);
  });
}

// Is more than half of the box `a` in the box `b`? A picture is read a little beside the text that the file has there.
function isIn(a, b) {
  const [w, h] = [0, 1].map((i) => Math.min(a[i + 2], b[i + 2]) - Math.max(a[i], b[i]));
  return w > 0 && h > 0 && w * h > 0.5 * (a[2] - a[0]) * (a[3] - a[1]);
}

// The words of the file are exact, so they win over what the picture was read as; the picture says at which line they stand.
// `texts`: {why, text, box, size}, with `size` where the file reads a size there. Returns the sizes of the list; what they hold of
// `texts` goes into `taken`. One that stands at no line, where the list of the texts says it already, is left out.
function inWords(sizes, texts, taken) {
  const all = sizes.map((s) => ({ s, there: texts.filter((t) => isIn(boxOf(s.box), boxOf(t.box))) }));
  const heard = (s, there, own) => (there.some((t) => t.text === s.text) ? [] : [`In the picture this was read as ${s.text ?? "no number"}. The text of the file here is: ${(own ?? there[0]).text}.`]);
  const first = all.map(({ s, there }) => {
    if (!there.length) return s;
    // A bare number of the file can have got its Ø from the circle at its line.
    const same = s.points.length ? there.filter(({ size }) => size && (size.kind === s.kind || (size.kind === "length" && size.value === s.value))).filter((t) => !taken.has(t)) : [];
    const own = same.find((t) => t.text === s.text) ?? (same.length === 1 ? same[0] : null);
    if (!own) return null;
    taken.add(own);
    const { about, text, value, tolerance, count, others, reference, words } = own.size;
    const hints = [...s.hints, ...heard(s, there, own)];
    if (own.size.kind !== s.kind) return { ...s, tolerance, count, reference, words, hints };
    return { ...s, about, text, value, tolerance, count, others, reference, words, hints, fits: value === s.value ? s.fits : null };
  });
  // Only now it is known which sizes of the file are left. Where the picture was read as another kind, as Ø32 can be read as 232,
  // its line was found for that kind: the size of the file stands in the list, joined to no line.
  return all.flatMap(({ s, there }, i) => {
    if (first[i]) return first[i];
    if (!s.points.length) return [];
    const left = there.filter((t) => t.size && !taken.has(t));
    for (const t of left) taken.add(t);
    if (left.length) return left.map((t) => ({ ...t.size, crop: s.crop, hints: [...t.size.hints, ...heard(s, there, t)] }));
    return s.kind === "note" ? [] : { ...s, hints: [...s.hints, ...heard(s, there)] };
  });
}

// Reads the page as a picture when it holds no text of its own. It never stops the person: without it all works by hand.
// `page`: its size; `turn`: how the person has turned it, null when nobody has. No size is shown before it is known
// which way is up. `going`: false when something else was opened meanwhile.
export async function orScan(result, page, turn = null, going = () => true) {
  if (!["scan", "picture", "no text"].includes(result.state) && !result.picture) return result;
  if (!going()) return result;
  say("This is a scan or a picture. The page reads it now, on your computer. That can take a minute.");
  let read = await readOnce(turn === null ? null : quarterOf(turn));
  if (read.state === "way" && going()) {
    const answer = await askWay(page, read.turn);
    if (answer !== null && going()) read = await readOnce(quarterOf(answer));
  }
  const tell = [...new Set([...(result.tell ?? []), ...read.tell])];
  // What the file says as text is not lost: also its numbers stand in the list. In the picture they were read a second time.
  const all = [...result.others, ...result.sizes.map((size) => ({ why: "note", text: size.text, box: size.box, size }))];
  // A comment is no text of the drawing, and its box can lie around a whole view.
  const own = all.filter((t) => !["line", "comment"].includes(t.why) && t.box?.length);
  const taken = new Set();
  const sizes = inWords(read.sizes, own, taken);
  const isNew = ({ why, box }) => why === "line" || !box?.length || !own.some((o) => isIn(boxOf(box), boxOf(o.box)));
  read = { ...read, sizes, others: read.others.filter(isNew) };
  const texts = all.filter((t) => !taken.has(t)).map(({ size, ...t }) => t);
  if (read.state === "read" && read.sizes.length) return { ...read, tell, others: [...texts, ...read.others] };
  return { ...result, state: "read", sizes: [], others: [...texts, ...read.others], tell, unit: null, turn: read.state === "way" ? 0 : read.turn ?? 0, scale: { state: "none" }, scan: true, none: read.state, why: read.why, flat: read.flat ?? null };
}

export function startScan() {
  $("stop-reading").onclick = () => {
    stopped = true;
    engine.stop("You stopped the reading.");
  };
}

const NONE = {
  "no letters": "The page found no letters in it that it can read.",
  read: "The page found no size in it.",
  "too much": "The page found far more in it than a drawing of one part, so it was not read.",
  "mostly ink": "More of it is ink than paper, so the page could not tell the lines from the paper and did not read it.",
  way: "The page does not know which way is up, so it has read nothing. Turn it upright below, then the page reads it.",
  stopped: "You stopped the reading.",
  again: "You have turned it, so the page reads it again in a moment.",
};
// Such as "13 of 14 lengths (all but Ø.406)": who reads that some do not fit wants to know which ones (#154).
export function lengthsThat({ fit, of, not = [] }) {
  const some = not.slice(0, 4).join(", ");
  return `${fit} of ${of} ${of === 1 ? "length" : "lengths"}${some && ` (all but ${some}${not.length > 4 ? ` and ${not.length - 4} more` : ""})`}`;
}

const LIMIT = "What the page cannot do on a scan: read handwriting, letters under about 2 mm at 300 dpi, surface signs, tolerance frames that stand askew or on their side, or straighten a photo that was not taken from straight above. In a small screenshot more numbers are missing or wrong. A letter that touches a line is often lost. So look over the whole drawing for sizes that are not in the list.";

// The words over step 1 and its answers, as in proposals.js: [text, [[which, words]]].
export function askScan({ result }, begin, paper) {
  if (!result.sizes.length) return [`This is a scan or a picture. ${NONE[result.none] ?? "The page could not read it."}${result.why ? ` ${result.why}` : ""} Mark the sizes by hand, as below.`, []];
  const { said, state, perPoint } = result.scale;
  const lengths = lengthsThat(result.scale);
  const { unit } = app.work.drawing; // a press sets the scale in this one; why it is this one stands below (unit.js)
  const start = `${begin} A scan can be misread: compare each number with its piece of the picture.`;
  const lines = ["lines", `Set the scale from the lengths, in ${WORDS[unit]}`];
  if (otherScale(app.work.drawing, result)) return [`${start} The scale that is set is not the one that ${lengths} of this scan say${paper}. It stays as it is until you change it. Which one is right?`, [lines]];
  if (app.work.drawing.scale) return [`${start} The scale is set${result.scale.proven ? `: ${lengths} agree with each other` : ""}.`, []];
  const title = said ? `The title block seems to say ${said.text}. ` : "";
  const words = ["words", `Use ${said?.text}, in ${WORDS[unit]}`];
  if (perPoint && state !== "words") {
    const known = state === "differ" ? [words] : [];
    return [`${start} ${title}${lengths} agree with each other${state === "differ" ? `, but not with that${paper}` : paper}. Is that right?`, [lines, ...known]];
  }
  if (state === "words") return [`${start} ${title}No line could check it. Use it?`, [words]];
  return [`${start} ${title}${title ? "That alone sets no scale here" : "No scale was found"}: mark a known length below.`, []];
}

export const limits = (result) => (result.scan && result.sizes.length ? [LIMIT] : []);

// The piece of the scan where a size was read, or null. `large`: in the form.
export function pieceOf(id, large = false) {
  const piece = app.reading?.pieces.get(id);
  return piece ? canvasOf(piece, large) : null;
}

export function canvasOf(piece, large = false) {
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [piece.w, piece.h];
  canvas.className = large ? "piece near" : "piece";
  canvas.setAttribute("role", "img");
  canvas.setAttribute("aria-label", "The piece of the scan where this was read");
  const image = new ImageData(piece.w, piece.h);
  piece.g.forEach((v, i) => image.data.set([v, v, v, 255], 4 * i));
  canvas.getContext("2d").putImageData(image, 0, 0);
  return canvas;
}

export const doubtOf = (d) => `Read from a scan: ${d.text ?? "nothing that is a number"}. Compare each digit, the decimal point and what stands beside it with the picture.`;
