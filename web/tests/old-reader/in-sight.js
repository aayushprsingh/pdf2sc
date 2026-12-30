// Which texts of a PDF page does a person see (#6)? pdf.js gives the texts without saying which of them stand on a
// layer that is off or are invisible, and it can put a hidden and a visible one together. But it takes them from the
// page in the order in which they are drawn, so each letter is found again there, whatever lies at the same place.
// A matching of our own: the first and the last place in that order where a letter can belong. Original code.

const BLANK = /^[\s\p{Cf}]$/u; // pdf.js leaves out and adds spaces, and leaves out marks without a shape
const letters = (text) => [...text].filter((c) => !BLANK.test(c));

// For each letter the first place in `all` where it can be, when the ones before it have theirs; null: there is none.
function first(some, all) {
  const out = [];
  let i = 0;
  for (const c of some) {
    while (i < all.length && all[i] !== c) i += 1;
    if (i === all.length) return null;
    out.push(i);
    i += 1;
  }
  return out;
}

// pdf.js turns the letters of a script from right to left around: such a text is not looked for letter by letter, but
// stands between the ones before and behind it.
const TURNED = /[\p{Script=Hebrew}\p{Script=Arabic}\p{Script=Syriac}\p{Script=Thaana}]/u;

// Where the page writes its next text, in the numbers of the PDF: ISO 32000-1, 9.3 and 9.4.
export const PEN = { size: 0, chars: 0, words: 0, wide: 1, down: 0, rise: 0, m: [1, 0, 0, 1, 0, 0], line: [0, 0], x: 0, y: 0 };

// The pen after an operator that is no text itself.
export function penAfter(p, op, args, OPS) {
  const to = (x, y) => ({ ...p, line: [p.line[0] + x, p.line[1] + y], x: p.line[0] + x, y: p.line[1] + y });
  const at = (m) => ({ ...p, m, line: [0, 0], x: 0, y: 0 });
  switch (op) {
    case OPS.beginText: return at(PEN.m);
    case OPS.setTextMatrix: return at([...(args[0]?.length === 6 ? args[0] : args)]);
    case OPS.setFont: return { ...p, size: args[1] };
    case OPS.setCharSpacing: return { ...p, chars: args[0] };
    case OPS.setWordSpacing: return { ...p, words: args[0] };
    case OPS.setHScale: return { ...p, wide: args[0] / 100 };
    case OPS.setTextRise: return { ...p, rise: args[0] };
    case OPS.setLeading: return { ...p, down: -args[0] };
    case OPS.moveText: return to(...args);
    case OPS.setLeadingMoveText: return { ...to(...args), down: args[1] };
    case OPS.nextLine: return to(0, p.down);
    default: return p;
  }
}

// Of a text of these letters: {m: from letters of the height 1 to the page, long: how long it is in such letters, pen}.
export function written(p, glyphs) {
  let long = 0;
  for (const g of glyphs) {
    if (typeof g === "number") long -= g / 1000;
    else if (g) long += (g.width || 0) / 1000 + (p.chars + (g.isSpace ? p.words : 0)) / (p.size || 1);
  }
  const [a, b, c, d, e, f] = p.m;
  const [w, h, y] = [p.size * p.wide, p.size, p.y + p.rise];
  return { m: [a * w, b * w, c * h, d * h, a * p.x + c * y + e, b * p.x + d * y + f], long, pen: { ...p, x: p.x + long * w } };
}

const MOST = 60; // pieces of the page in which one text is looked for

// `texts`: those of pdf.js. `drawn`: [{text, hidden, clip, place}], all that the page draws, in its order; `clip`: the box
// outside of which nothing of it is seen, or null. Returns for each text null when it is hidden, else {text, from, to, unsure,
// clips}: what is to be seen of it, which part of its length that is (0 to 1), whether the page cannot tell for sure, and
// the pieces of `drawn` that can be its own, or null when one has no clip or that is not known.
export function inSight(texts, drawn) {
  const one = drawn.every(({ clip = null }) => String(clip) === String(drawn[0].clip ?? null));
  if (one && !drawn.some(({ hidden }) => hidden)) return texts.map((text) => ({ text, from: 0, to: 1, unsure: false, clips: drawn[0]?.clip ? [{ clip: drawn[0].clip }] : null }));
  const all = [];
  const hidden = [0]; // how many hidden letters stand before each one
  const piece = []; // which piece of the page each letter is in
  for (const [i, d] of drawn.entries()) for (const c of letters(d.text)) {
    all.push(c);
    piece.push(i);
    hidden.push(hidden.at(-1) + (d.hidden ? 1 : 0));
  }
  let some = texts.flatMap(letters);
  let early = first(some, all);
  const loose = !early && texts.some((t) => TURNED.test(t));
  if (loose) {
    some = texts.filter((t) => !TURNED.test(t)).flatMap(letters);
    early = first(some, all);
  }
  const late = early && first(some.toReversed(), all.toReversed()).map((i) => all.length - 1 - i).reverse();
  let k = -1;
  // Letters outside of the page are not in `texts`: then there can be more than one place. When the order is another
  // one, as in a script from right to left, it can be any.
  const at = (turned) => {
    if (!early) return [0, all.length];
    if (turned) return [k < 0 ? 0 : early[k] + 1, k + 1 < some.length ? late[k + 1] : all.length];
    k += 1;
    return [early[k], late[k] + 1];
  };
  const look = ([a, z]) => {
    const n = hidden[z] - hidden[a];
    return n === 0 ? "seen" : n === z - a ? "hidden" : "unsure";
  };
  const clipsOf = (places) => {
    const [a, z] = [piece[Math.min(...places.map((p) => p[0]))], piece[Math.max(...places.map((p) => p[1])) - 1]];
    if (!early || !(z - a < MOST)) return null;
    const clips = drawn.slice(a, z + 1).filter((d) => !d.hidden && letters(d.text).length);
    return clips.some((d) => !d.clip) || !clips.length ? null : clips;
  };
  return texts.map((text) => {
    const signs = [...text];
    const turned = loose && TURNED.test(text);
    const places = signs.map((c) => (BLANK.test(c) ? null : at(turned)));
    const looks = places.map((p) => (p ? look(p) : ""));
    const clips = clipsOf(places.filter(Boolean));
    if (!looks.includes("hidden")) return { text, from: 0, to: 1, unsure: looks.includes("unsure"), clips };
    const kept = looks.map((l) => l === "seen" || l === "unsure");
    if (!kept.includes(true)) return null;
    // Only a part of it is hidden. Where the other part begins and ends is then measured by the number of letters.
    const rest = signs.map((c, i) => (looks[i] === "hidden" ? " " : c)).join("").replace(/\s+/g, " ").trim();
    return { text: rest, from: kept.indexOf(true) / signs.length, to: (kept.lastIndexOf(true) + 1) / signs.length, unsure: true, clips };
  });
}
