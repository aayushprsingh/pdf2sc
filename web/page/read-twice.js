// One size that is written in two units: .313[7.95] or 2.00 (50.8). Original code.

const OWN = String.raw`(?:mm|inch|in\.?|")?`;
export const SQUARE = new RegExp(String.raw`(?<=\d ?${OWN}) ?\[ ?[\d.,]+ ?${OWN} ?\]`, "gi");
// Round brackets say many things: they hold a second unit only when it is the same size, 2.00 (50.8). A whole number
// without a unit can be a count, 51 (2): then the person has to look.
const ROUND = new RegExp(String.raw`(?<=\d ?${OWN}) ?\( ?([\d.,]+) ?${OWN} ?\)$`, "i");
export const mayCount = (text) => /^ ?\( ?\d+ ?\)$/.test(text);

// The first number with its unit, and the one in brackets. Not with a tolerance: nobody knows which unit that has.
const TWICE = /(?<![\d.,/\u2044'±+-] ?)(\d+[.,]\d+|[.,]\d+|\d+) ?(mm|inch|in\.?|") ?([[(]) ?(\d+[.,]\d+|[.,]\d+|\d+) ?(mm|inch|in\.?|")? ?([\])])(?!.*[±+]|.*- ?[\d.,])/gi;
const unitOf = (s) => (/mm/i.test(s) ? "mm" : "inch");

// The unit at a number wins over the one of the sheet (#125): of 0.63in [15.9mm] on a sheet in millimeters 15.9 is the size,
// and the other one is told beside it.
export const inUnit = (text, unit) => (unit ? text.replace(TWICE, (all, first, own, open, other, its, close) => {
  const swap = unitOf(own) !== unit && (its ? unitOf(its) === unit : !mayCount(`${open}${other}${close}`));
  return swap ? `${other} ${unit === "mm" ? "mm" : "in"} ${open}${first}${own}${close}` : all;
}) : text);

// The last place of a number, by which it is rounded: 0.01 for 0.63. A fraction is exact.
const last = (s) => (/[/\u2044]/.test(s) ? 0 : 10 ** -(s.match(/[.,](\d+)/)?.[1].length ?? 0));

// The same size in a second unit, in square brackets. Is it the same, but for the last places of both? Then the two numbers
// say the unit of the first one, also when it is not written.
export function second(read, inside, unit) {
  const [main] = read ?? [];
  if (!main || main.kind === "note" || main.text === null) return read;
  const told = inside.map((s) => s.trim()).join(" ");
  const n = Number(told.replace(/[^\d.,]/g, "").replace(",", "."));
  const same = (mm, inch, a, b) => Math.abs(mm - 25.4 * inch) <= Math.min(0.01 * mm, 0.6 * (last(a) + 25.4 * last(b)));
  const isInch = same(n, main.value, told, main.text);
  if (inside.length === 1 && main.value && (isInch || same(main.value, n, main.text, told))) {
    main.unit ??= isInch ? "inch" : "mm";
    main.hints.push(`Beside it stands the same size in another unit: ${told}.`);
    if (unit && main.unit !== unit) {
      const [own, set] = unit === "mm" ? ["inches", "millimeters"] : ["millimeters", "inches"];
      main.hints.push(`So the first number is in ${own}, but the drawing is set to ${set}.`);
      Object.assign(main, { sure: main.sure * 0.6, look: true });
    }
  } else {
    main.hints.push(`Beside it stands ${told}, which is not the same size in another unit.`);
    Object.assign(main, { sure: main.sure * 0.6, look: true, words: [main.words, told].filter(Boolean).join(", ") });
  }
  return read;
}

export function rounded(both, size, unit) {
  const found = both.match(ROUND);
  const read = found && !mayCount(found[0]) && size(both.slice(0, found.index));
  const by = read && read[0].value && Number(found[1].replace(",", ".")) / read[0].value;
  return by && [25.4, 1 / 25.4].some((n) => Math.abs(by / n - 1) <= 0.01) ? second(read, [found[0]], unit) : null;
}
