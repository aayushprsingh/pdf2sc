// Nothing that stands beside a number is lost (#6): tolerances that stand apart, fits, limits, words, counts. Each
// case is a small made-up page with one length of 60 or one hole of Ø20 and other texts near it. What the reader
// cannot put into the size must be said, and such a size is never offered with "Confirm all that fit".
// Usage: node web/tests/kept.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { app, dimension, H, K, L, mayConfirm, propose, put, read, sheet } from "./sheet.mjs";

let failed = 0;
function check(name, body) {
  try {
    body();
  } catch (e) {
    failed += 1;
    console.error(`${name}: ${e.message.split("\n").slice(0, 12).join("\n   ")}`);
  }
}

// [number, texts near it, what is expected]. `says`: what the hints or the name must hold. `together`: may be
// confirmed with the others.
const both = (t) => t && [t.upper, t.lower];
const CASES = [
  ["60", [], L, { value: 60, together: true }],
  ["Ø20", [], H, { value: 20, together: true }],
  // A tolerance that stands apart (review, 1).
  ["60", [["±0.1", 18, 0]], L, { value: 60, tolerance: [0.1, -0.1], says: /±0\.1/ }],
  ["60", [["±0.1", 0, 12, 7]], L, { value: 60, tolerance: [0.1, -0.1], says: /±0\.1/ }],
  ["60", [["+0.2", 21, -5, 8], ["-0.1", 21, 4, 8]], L, { value: 60, tolerance: [0.2, -0.1], says: /\+0\.2 -0\.1/ }],
  ["60", [["0", 24, -5, 8], ["-0.1", 24, 4, 8]], L, { value: 60, tolerance: [0, -0.1], says: /0 -0\.1/ }],
  ["60", [["+0.2/-0.1", 20, 0]], L, { value: 60, tolerance: [0.2, -0.1], says: /\+0\.2\/-0\.1/ }],
  ["Ø20", [["±0.05", 30, 0]], H, { value: 20, tolerance: [0.05, -0.05], says: /±0\.05/ }],
  ["60 ±0.1", [["±0.2", 60, 0]], L, { value: 60, tolerance: [0.1, -0.1], says: /±0\.2/ }],
  ["60", [["+0.2", 20, 0]], L, { value: 60, tolerance: [0.2, 0], says: /\+0\.2/ }],
  // A fit, a word, a count that stands apart.
  ["Ø20", [["H7", 27, 0]], H, { value: 20, says: /H7/ }],
  ["60", [["TYP", 20, 0]], L, { value: 60, says: /TYP/ }],
  ["60", [["MAX", 0, 11]], L, { value: 60, says: /MAX/ }],
  ["Ø20", [["4X", -22, 0]], { ...H, hole: true }, { value: 20, count: 4, says: /4X/ }],
  ["Ø20", [["4 PLACES", 0, 12]], H, { value: 20, count: 4, says: /4 PLACES/ }],
  ["Ø20", [["AFTER PLATING", 0, 11]], H, { value: 20, says: /AFTER PLATING/ }],
  ["60", [["REF", 18, 0]], L, { value: 60, says: /REF/ }],
  // What stands in the same text (review, 2, 4, 5).
  ["Ø20 H7", [], H, { value: 20, says: /H7/ }],
  ["Ø20 h7", [], H, { value: 20, says: /h7/, never: /H7/ }],
  ["Ø20 g6", [], H, { value: 20, says: /g6/, never: /G6/ }],
  ["60 MAX", [], L, { value: 60, says: /MAX/ }],
  ["60 MIN", [], L, { value: 60, says: /MIN/ }],
  ["60 TYP", [], L, { value: 60, says: /TYP/ }],
  ["60 BSC", [], L, { value: 60, says: /BSC/ }],
  ["Ø20 THRU", [], H, { value: 20, says: /THRU/, together: true }],
  ["Ø20 B.C.", [], H, { value: 20, says: /B\.C\./ }],
  ["Ø20 EQ SP", [], H, { value: 20, says: /EQ SP/ }],
  ["2X Ø20 4 PLACES", [], H, { value: 20, says: /4/ }],
  // Two numbers and an x (review, 6).
  ["10 x 60", [], L, { value: 60, count: 10, says: /10 by 60/, other: "10" }],
  // This sheet has only one such circle, so the count is a doubt (#58; with four of them: count.mjs).
  ["4x Ø20", [], H, { value: 20, count: 4, says: /says 4, but the page finds 1 circle of this size/ }],
  // Without spaces the X belongs to the count, and R and Ø are no rest of a word.
  ["4X R10", [], H, { value: 10, count: 4, together: true }],
  ["4XR10", [], H, { value: 10, count: 4, never: /XR/i, together: true }],
  ["4XØ20", [], H, { value: 20, count: 4, never: /XØ/i }],
  // Units and signs that would change the meaning.
  ["60 ±0.1 mm", [], L, { value: 60, tolerance: [0.1, -0.1], together: true }],
  ["60 [9.99]", [], L, { value: 60, says: /9\.99/ }],
  ["60 [2.362]", [], L, { value: 60, says: /2\.362/, together: true }],
  ["□60", [], L, { value: 60, says: /square/ }],
  ["60*", [], L, { value: 60, says: /\*/ }],
  ["A-60", [], L, { value: null, says: /A-60/ }],
  ["60", [["M6", 18, 0]], L, { value: 60, more: 1, together: true }],
  ["R10", [], H, { value: 10, together: true }],
  ["Ø20 MM STOCK", [], H, { value: 20, says: /STOCK/ }],
  ["60 +0.1", [], L, { value: 60, tolerance: [0.1, 0], says: /\+0\.1/ }],
  // Two words or more in one text beside the size (review of 538da831, 1): no pattern has to know them.
  ...["±0.1 TYP", "±0.1 MAX", "±0.1 (2X)", "+0.1/-0.2 TYP", "TOL 0.1", "2 PL", "SEE NOTE 3"].map((t) => ["60", [[t, 19, 0]], L, { value: 60, holds: t }]),
  ...["H7/g6", "H7 (+0.021 0)", "+0.021/0 TYP", "4X THRU", "ON 60 B.C.", "4 HOLES EQ SP"].flatMap((t) => [["Ø20", [[t, 27, 0]], H, { value: 20, holds: t }], ["Ø20", [[t, 0, 12]], H, { value: 20, holds: t }]]),
  // Only the 0 of two limits has no sign (4), and no number is cut for it.
  ["Ø20 +0.021 0", [], H, { value: 20, tolerance: [0.021, 0], together: true }],
  ["Ø20 +0.021/0", [], H, { value: 20, tolerance: [0.021, 0], together: true }],
  ["Ø20 0/-0.013", [], H, { value: 20, tolerance: [0, -0.013], together: true }],
  ["60 0 -0.1", [], L, { value: 60, tolerance: [0, -0.1], together: true }],
  ["60 -0.1", [], L, { value: 60, tolerance: [0, -0.1], says: /-0\.1/ }],
  // A number that can say something about the size beside it.
  ["Ø20", [["3", 2, -13]], H, { value: 20, more: 1, holds: "3" }],
  ["Ø20 R", [], H, { value: 20, says: /radius/ }],
  ["1,250 ±0.1", [], L, { value: null, says: /±0\.1/ }],
];
for (const [number, near, how, want] of CASES) {
  check([number, ...near.map(([t]) => t)].join(" & "), () => {
    const { result, work, offered } = read(sheet(number, near, how));
    const at = how.hole ? [503, 200] : [170, 297];
    const own = work.dimensions.filter((d, i) => Math.hypot(result.sizes[i].at[0] - at[0], result.sizes[i].at[1] - at[1]) < 60);
    assert.equal(own.length, 1 + (want.more ?? 0), `one size, not ${own.map((d) => d.text).join(", ") || "none"}`);
    const d = own.find((x) => x.value === want.value) ?? own[0];
    const words = [d.words ?? "", ...(app.reading.hints.get(d.id) ?? [])].join(" | ");
    assert.equal(d.value, want.value, "value");
    assert.deepEqual(both(d.tolerance), want.tolerance ?? null, "tolerance");
    assert.equal(d.count, want.count ?? (/^2X/.test(number) ? 2 : 1), "count");
    if (want.says) assert.match(words, want.says);
    if (want.holds) assert.ok(words.includes(want.holds), `${want.holds} is not told: ${words}`);
    if (want.never) assert.doesNotMatch(words, want.never);
    if (want.other) assert.ok(d.other_readings.includes(want.other), `other readings: ${d.other_readings}`);
    assert.equal(offered.includes(d), Boolean(want.together), `offered with the others: ${offered.includes(d)}`);
  });
}

check("a tolerance between two sizes belongs to neither by itself", () => {
  const page = sheet("60", [["±0.1", 18, 0]], { more: [put("33", 170 + 48, 297)] });
  const { work, offered, result } = read(page);
  assert.ok(work.dimensions.filter((d) => d.value === 60 || d.value === 33).every((d) => d.tolerance === null && /±0\.1/.test(app.reading.hints.get(d.id).join())), "both say it");
  assert.ok(!offered.some((d) => d.value === 60));
  assert.ok(result.others.some((o) => o.text === "±0.1"));
});
check("a tolerance far from any size has a place of its own in the list", () => {
  const { result, offered } = read(sheet("60", [], { more: [put("±0.4", 650, 100)] }));
  assert.deepEqual(result.others.filter((o) => o.why === "tolerance").map((o) => o.text), ["±0.4"]);
  assert.equal(offered.length, 3);
});
check("the limits of a depth do not become those of the hole", () => {
  const { work } = read(sheet("Ø20 ↧ 30", [["+0.5", 44, -5, 8], ["-0.1", 44, 4, 8]], H));
  const [hole, depth] = [work.dimensions.find((d) => d.kind === "diameter"), work.dimensions.find((d) => d.about === "depth")];
  assert.equal(hole.tolerance, null);
  assert.match(depth.text, /30.*\+0\.5 -0\.1/);
});
check("a word at the edge of the sheet still belongs to the size beside it", () => {
  const page = sheet("60");
  dimension(page, [100, 12], [100 + 90 * K, 12]);
  page.texts.push(put("90", 200, 9), put("TYP", 220, 9));
  const { work, offered } = read(page);
  const d = work.dimensions.find((x) => x.value === 90);
  assert.match([d.words, ...app.reading.hints.get(d.id)].join(), /TYP/);
  assert.ok(!offered.includes(d));
});
check("two limits behind a number are not written into it", () => {
  const { work } = read(sheet("60", [["60.10", 13, -5, 10], ["59.90", 13, 6, 10]], L));
  assert.ok(!work.dimensions.some((d) => d.value > 6000), work.dimensions.map((d) => d.text).join());
});
check("a size at a line in a corner of the sheet is not hidden with its edge", () => {
  const page = sheet("60");
  dimension(page, [100, 12], [100 + 90 * K, 12]);
  page.texts.push(put("90", 200, 9));
  const { work } = read(page);
  assert.ok(work.dimensions.some((d) => d.value === 90), "90 is in the list");
});
check("a hole whose sign stands among other words is in the list, also without a line", () => {
  const { work } = read(sheet("60", [], { more: [put("BORE Ø33 (PART B)", 600, 100)] }));
  assert.ok(work.dimensions.some((d) => d.value === 33 && !d.points.length));
});
check("a dimension line without a number that can be read is told", () => {
  const { result } = read(sheet("W60"));
  assert.equal(result.others.filter((o) => o.why === "line").length, 1);
  assert.ok(result.tell.some((t) => /1 line with two arrows has no number/.test(t)));
  assert.equal(read(sheet("60")).result.others.filter((o) => o.why === "line").length, 0);
});
check("general tolerances are told", () => {
  const { result } = read(sheet("60", [], { more: [put("GENERAL TOLERANCES ±0.3", 500, 540)] }));
  assert.ok(result.tell.some((t) => /GENERAL TOLERANCES ±0\.3/.test(t)), JSON.stringify(result.tell));
});
check("what lies in a picture or in a comment is told", () => {
  const page = { ...sheet("60"), pictures: 0.2, comments: [{ text: "make it 61", box: [[1, 1], [9, 1], [9, 9], [1, 9]] }] };
  const { result } = read(page);
  assert.ok(result.tell.some((t) => /picture/.test(t)) && result.others.some((o) => o.why === "comment" && o.text === "make it 61"));
});
check("a circle where a length stands is not renamed in silence", () => {
  const { work, offered } = read(sheet("20", [], H));
  const d = work.dimensions.find((x) => x.value === 20);
  assert.ok(d && !offered.includes(d), "the sign is a guess");
});

check("a tolerance for one size is not told as one for many", () => {
  const { result } = read(sheet("60", [["±0.1 TYP", 19, 0]]));
  assert.ok(!result.tell.some((t) => /for many sizes/.test(t)), JSON.stringify(result.tell));
});
check("a text in another direction is told", () => {
  const page = sheet("60", [], { more: [{ ...put("GRIND", 188, 305), along: [0, -1] }] });
  const { work, hints, offered } = read(page);
  const d = work.dimensions.find((x) => x.value === 60);
  assert.ok(hints.get(d.id).some((t) => /GRIND/.test(t)) && !offered.includes(d));
});
// A saved work whose open proposal is not what the drawing says (review of 538da831, 3).
for (const [name, change, says] of [
  ["value", (d) => { [d.text, d.value] = ["60.4", 60.4]; }, /60\.4 .*reads 60 ±0\.1/],
  ["tolerance", (d) => { d.tolerance = null; }, /says 60 here.*reads 60 ±0\.1/],
  ["count", (d) => { d.count = 3; }, /says 3 x 60 ±0\.1 here/],
  ["name", (d) => { d.name = "thickness"; }, /\(thickness\) here/],
  ["nothing", () => {}, null],
]) check(`a saved proposal that differs in ${name}`, () => {
  const { work, result } = read(sheet("60 ±0.1"));
  const d = work.dimensions.find((x) => x.value === 60);
  change(d);
  propose(work, result, false);
  assert.equal(mayConfirm(d, work.drawing), !says, "offered with the others");
  if (says) assert.match(app.reading.hints.get(d.id)[0], says);
  d.confirmed = true;
  propose(work, result, false);
  assert.ok(!app.reading.hints.get(d.id).some((t) => /Your saved work says/.test(t)), "what the person has confirmed wins");
});

if (failed) {
  console.error(`${failed} of ${CASES.length} cases and 18 others failed`);
  process.exit(1);
}
console.log("nothing beside a number is lost: ok");
