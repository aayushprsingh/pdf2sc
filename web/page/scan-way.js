// Which way up a scan stands (#5, #6). Each row of letters is read both ways round, and only whole words of a drawing
// prove it, when most rows and more than half of the digits of its numbers lie as they do. Digits with one way up (3, 4, 7) and numbers that agree with their lines say
// which way round the rows of one direction stand, but not which of the two directions is level: they only choose what
// the question shows first. How sure the text recognition is counts for nothing. Without a proof the person is asked.
// Original code.

import { digitsLike } from "./scan-digits.js";
import { piecesIn, readRow } from "./scan-letters.js";
import { twoIn } from "./scan-two.js";

// Words of title blocks and notes. None of them is a word when it stands on its head.
const WORDS = new Set(`ALLOY ALUMINIUM ALUMINUM ANGLE ANGLES APPROVED ASSEMBLY BASE BEARING BLOCK BOLT BORE BRACKET BRASS BREAK BRONZE
CAST CENTER CENTRE CHAMFER CHECKED CLEARANCE COMPANY CORNERS COUNTERBORE COVER DATE DECIMALS DEEP DEGREES DEPTH DETAIL DIAMETER
DIMENSION DIMENSIONS DRAWING DRAWN DRILL EDGES EQUAL EQUALLY EXCEPT FILLETS FINISH FLANGE FRACTIONS GEAR GENERAL GRIND
HARDEN HEAT HOLE HOLES HOUSING INCH INCHES INSIDE IRON KEYWAY LENGTH LEVER MACHINE MATERIAL METRIC MILD MILLIMETERS MILLIMETRES
NAME NOTE NOTES NUMBER ONLY OTHERWISE OUTSIDE PART PIECE PITCH PLACES PLATE PROJECTION RADIUS REAM REQUIRED REVISION ROUGHNESS ROUNDS
SCALE SECTION SHAFT SHARP SHEET SIDE SIZE SLOT SPACED SPECIFIED SPOTFACE STAINLESS STEEL SUPPORT SURFACE TAPER THICK THREAD THREADS
THROUGH THRU TITLE TOLERANCE TOLERANCES TREATMENT TYPE TYPICAL UNLESS UNSPECIFIED VIEW WEIGHT WIDTH WITH`.split(/\s+/));
const SAMPLE = 14; // rows of each direction that are searched for words
const ALL = 160; // rows that are read when the numbers have to say it
const ENOUGH = { letters: 5, figures: 3 };

const LONG = [...WORDS].filter((w) => w.length > 4).sort((a, b) => b.length - a.length);

// How many letters of this row are in words of the list. A long word counts also when the space beside it was lost.
function lettersIn(text) {
  let n = 0;
  let left = text.toUpperCase();
  for (const w of LONG) while (left.includes(w)) [n, left] = [n + w.length, left.replace(w, " ")];
  return (left.match(/[A-Z]+/g) ?? []).filter((w) => WORDS.has(w)).reduce((sum, w) => sum + w.length, n);
}

// Digits of this row that can stand only this way round, as `ways`: [as it is, on its head]. Letters are no digits: L on its
// head is a 7. So each tall piece of the row has to look like a digit in that way. digits: how many it has, 0 when it is no
// number in either way.
function figuresOf(pic, id, word, cap) {
  const both = [false, true].map((over) => piecesIn(pic, id, word, cap, over).map((p) => [...digitsLike(p).fits].sort((a, b) => b[1] - a[1])[0]));
  if (both[0].length < 2) return { ways: [0, 0], digits: 0 };
  const best = both.map((list) => list.map(([, v]) => v));
  const ways = both.map((list, way) => {
    if (list.some(([, v]) => v < 0.75)) return 0;
    const turned = [...best[1 - way]].reverse();
    return list.filter(([d, v], i) => "347".includes(d) && v > 0.85 && v - turned[i] > 0.12).length;
  });
  return { ways, digits: best.some((list) => list.every((v) => v >= 0.75)) ? both[0].length : 0 };
}

// The two ways round of a group of rows: 0 or 1 when the signs prove one of them, "both" when they contradict each
// other, null when they prove nothing.
function proven([a, b], enough, times) {
  const [good, bad, way] = a >= b ? [a, b, 0] : [b, a, 1];
  if (good >= enough && good >= times * bad) return way;
  return bad >= enough ? "both" : null;
}

// For each quarter that turns the sheet upright, how its rows stand now: [level ones, those on their side]. 0: as they
// are, those on their side read from below; 1: on their head. On an upright sheet numbers on their side are read from below.
const PAIRS = [[0, 0], [0, 1], [1, 1], [1, 0]];

// `got`: the rows of a sheet as it lies; `fitOf(rows)`: {fit, sizes, lined}, how many of its lengths agree with each
// other, how many sizes there are, and how many digits of them stand at a line, level and on their side, when these rows
// are read so. Returns {quarter, proof}: proof is "words", "no size"
// (in no way round there is one, so nothing has to be asked), "units" (only in a clean picture, which has a `line`) or
// null, then the quarter is a guess.
export function wayUp({ pic, id, cap, words, line }, recognize, fitOf) {
  const count = (w) => w.items.filter((p) => p.role !== "small").length;
  const groups = [false, true].map((up) => words.filter((w) => w.up === up && count(w) > 0).sort((a, b) => count(b) - count(a)));
  const weight = groups.map((g) => g.reduce((n, w) => n + count(w), 0));
  const read = new Map();
  const both = (w) => {
    if (!read.has(w)) read.set(w, [false, true].map((over) => {
      const row = readRow(pic, id, w, cap, recognize, over);
      return row?.text ? { ...row, word: w } : null;
    }));
    return read.get(w);
  };
  const sum = (rows, of) => rows.reduce(([a, b], w) => { const [x, y] = of(w); return [a + x, b + y]; }, [0, 0]);

  const said = groups.map((g) => sum(g.filter((w) => count(w) > 3).slice(0, SAMPLE), (w) => both(w).map((r) => (r ? lettersIn(r.text) : 0))));
  const figures = new Map(words.map((w) => [w, figuresOf(pic, id, w, cap)]));
  const drawn = groups.map((g) => sum(g, (w) => figures.get(w).ways));
  // A row with a word in it is no number, whatever its letters look like.
  const worded = (w) => read.has(w) && both(w).some((r) => r && lettersIn(r.text) > 0);
  const digits = groups.map((g) => g.reduce((n, w) => n + (worded(w) ? 0 : figures.get(w).digits), 0));
  const ways = groups.map((_, i) => {
    const [byWords, byFigures] = [proven(said[i], ENOUGH.letters, 4), proven(drawn[i], ENOUGH.figures, 4)];
    if (byWords !== null && byFigures !== null && byWords !== byFigures) return "both";
    return byWords ?? byFigures;
  });
  // How much of the sheet stands as it should in each quarter. A row on its side counts half.
  const level = (quarter) => quarter % 2; // which group is level then
  const good = [0, 1, 2, 3].map((quarter) => [0, 1].reduce((n, i) => {
    const share = weight[i] * (level(quarter) === i ? 1 : 0.5);
    return n + (ways[i] === PAIRS[quarter][i] ? share : typeof ways[i] === "number" ? 0 : share / 2);
  }, 0));
  const order = [0, 1, 2, 3].sort((a, b) => good[b] - good[a] || a - b);
  const signs = { said, drawn, ways, good, digits };
  if (ways.includes("both")) return { quarter: order[0], proof: null, signs };
  // The words have to stand in one direction, and at least as many letters and digits lie that way as the other. A drawing on
  // its side can have a level title: so more than half of the digits of its numbers have to lie that way too.
  const most = said.map((s) => Math.max(...s));
  const i = most[0] >= most[1] ? 0 : 1;
  if (proven(said[i], ENOUGH.letters, 4) !== null && most[i] >= 4 * most[1 - i] && weight[i] >= weight[1 - i] && !(digits[1 - i] && digits[1 - i] >= digits[i])) {
    const quarter = [0, 1, 2, 3].find((q) => level(q) === i && PAIRS[q][i] === ways[i]);
    // The number of a drawing or a date in a cell of its own is no size (#81): when there are numbers in the other direction
    // too, only those that stand at a line count.
    const numbers = digits[1 - i] ? [0, 1].flatMap((k) => groups[k].filter((w) => !worded(w) && figures.get(w).digits).map((w) => both(w)[PAIRS[quarter][k]]).filter(Boolean)) : [];
    const { lined } = fitOf(numbers);
    if (!lined[1 - i] || lined[1 - i] < lined[i]) return { quarter, proof: "words", signs };
  }

  // A clean picture comes from a program and not from a scanner (scan-shade.js). There the sizes are enough when most letters
  // are level and two sizes say the same in two units only so, and nothing speaks against it (docs/decisions/163-pictures.md).
  if (line && words.length <= ALL && weight[0] >= weight[1]) {
    const agree = groups[0].filter((w) => twoIn(both(w)[0]?.text ?? "")?.state === "agree").length;
    const against = groups.some((g) => g.some((w) => twoIn(both(w)[1]?.text ?? "")?.state === "agree"));
    if (agree > 1 && !against) return { quarter: 0, proof: "units", signs };
  }

  // The guess: the way in which most numbers agree with their lines.
  if (words.length <= ALL) {
    const tried = PAIRS.map((pair) => fitOf([0, 1].flatMap((i) => groups[i].map((w) => both(w)[pair[i]]).filter(Boolean))));
    const fit = tried.map((t) => t.fit);
    if (tried.every((t) => !t.sizes)) return { quarter: order[0], proof: "no size", signs };
    signs.fit = fit;
    const [best] = [0, 1, 2, 3].sort((a, b) => fit[b] - fit[a] || good[b] - good[a]);
    return { quarter: best, proof: null, signs };
  }
  return { quarter: order[0], proof: null, signs };
}
