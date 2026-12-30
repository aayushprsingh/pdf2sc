// A visible text never goes with a hidden one that stands at the same place (#6): two layers, one on and one off, as
// for millimeters and inches, and invisible text. What the reader finds must be the same as in a PDF without the
// hidden texts; where it cannot tell the two apart it must say so, and the size is not offered with the others.
// Usage: node web/tests/layers.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { pages } from "./files.mjs";
import { K, PAGE, read } from "./sheet.mjs";
import { inSight } from "./old-reader/in-sight.js";
import { oldReader } from "./pdf.mjs";

const readOld = await oldReader(process.argv[2]);

const f = (v) => v.toFixed(3);
const safe = (t) => t.replace(/[\\()]/g, "\\$&");
const text = (t, x, y, size = 10) => `BT /F1 ${size} Tf 1 0 0 1 ${f(x)} ${f(y)} Tm (${safe(t)}) Tj ET\n`;
const HIDE = {
  "a layer that is off": (body) => `/OC /Off BDC\n${body}EMC\n`,
  "invisible text": (body) => `q 3 Tr\n${body}Q\n`,
};
const shown = (body) => `/OC /On BDC\n${body}EMC\n`;

// Lines of 120, 70 and 60 and a hole of Ø20 at 1:1 in mm, without their numbers.
function lines() {
  const arrow = (x, y, u, v) => `${f(x)} ${f(y)} m ${f(x - 9 * u - 1.5 * v)} ${f(y - 9 * v + 1.5 * u)} l ${f(x - 9 * u + 1.5 * v)} ${f(y - 9 * v - 1.5 * u)} l h f\n`;
  const line = (a, b, c, d) => `${f(a)} ${f(b)} m ${f(c)} ${f(d)} l S\n`;
  const across = (x, y, long) => line(x, y, x + long, y) + arrow(x, y, -1, 0) + arrow(x + long, y, 1, 0);
  const [cx, cy, r] = [400, 395, 10 * K];
  const k = 0.55228 * r;
  const curve = (...p) => `${p.map(f).join(" ")} c\n`;
  const upright = line(60, 115, 60, 115 + 70 * K) + arrow(60, 115, 0, -1) + arrow(60, 115 + 70 * K, 0, 1);
  const hole = `${f(cx + r)} ${f(cy)} m\n${curve(cx + r, cy + k, cx + k, cy + r, cx, cy + r)}${curve(cx - k, cy + r, cx - r, cy + k, cx - r, cy)}${curve(cx - r, cy - k, cx - k, cy - r, cx, cy - r)}${curve(cx + k, cy - r, cx + r, cy - k, cx + r, cy)}S\n`;
  return `0.5 w\n${across(100, 95, 120 * K)}${across(100, 295, 60 * K)}${upright}${hole}${arrow(cx + r, cy, -1, 0)}${line(cx + r, cy, 500, cy)}`;
}
const REST = `${text("120", 260, 98)}${text("DIMENSIONS IN MM", 500, 35)}BT /F1 10 Tf 0 1 -1 0 57 205 Tm (70) Tj ET\n`;
const NUMBERS = { 60: [170, 298], Ø20: [503, 391.5] };
const numbers = (...not) => Object.entries(NUMBERS).filter(([t]) => !not.includes(t)).map(([t, [x, y]]) => text(t, x, y)).join("");

async function look(body, form = "") {
  const file = pages(1, Buffer.from(lines() + REST + body, "latin1"), {
    box: `0 0 ${PAGE.width} ${PAGE.height}`,
    catalog: "/OCProperties << /OCGs [5 0 R 6 0 R] /D << /ON [5 0 R] /OFF [6 0 R] >> >>",
    resources: "/Font << /F1 4 0 R /F2 8 0 R >> /Properties << /On 5 0 R /Off 6 0 R >> /XObject << /Cut 7 0 R >>",
    more: ["<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>", "<< /Type /OCG /Name (mm) >>", "<< /Type /OCG /Name (inch) >>",
      `<< /Type /XObject /Subtype /Form /BBox [0 0 100 100] /Resources << /Font << /F1 4 0 R >> >> /Length ${form.length} >>\nstream\n${form}\nendstream`,
      `<< /Type /Font /Subtype /TrueType /BaseFont /Arial /Encoding /WinAnsiEncoding /FirstChar 48 /LastChar 57 /Widths [${"0 ".repeat(10)}] >>`],
  });
  const { found: got } = await readOld(file);
  const { result, work, offered, hints } = read(got);
  return { result, work, offered: offered.map((d) => d.text), hints, texts: got.texts };
}
// All that a person gets to see, but for the sentence about invisible texts.
const others = (told) => told.filter((t) => !/invisible, very small/.test(t));
const all = ({ result, offered, texts }) => ({ ...result, tell: others(result.tell), lost: others(result.lost), offered, texts });

let failed = 0;
let count = 0;
async function check(name, body) {
  count += 1;
  try {
    await body();
  } catch (e) {
    failed += 1;
    console.error(`${name}: ${e.message.split("\n").slice(0, 14).join("\n   ")}`);
  }
}

// [what, its visible text, the hidden one, the place, what stands there already, what must be read]
const [beside60, beside20] = [[189, 298], [530, 391.5]];
const exact = ({ work, offered }) => work.dimensions.some((d) => d.value === 60 && d.tolerance?.upper === 0.1) && !offered.includes("60");
const CASES = [
  ["a number", "60", "2.362", NUMBERS[60], numbers("60"), ({ offered }) => offered.includes("60")],
  ["a tolerance", "±0.1", "±.004", beside60, numbers(), exact],
  ["a tolerance, twice the same", "±0.1", "±0.1", beside60, numbers(), exact],
  ["a tolerance that begins alike", "±0.1", "±0.12", beside60, numbers(), exact],
  ["a fit", "H7", "H8", beside20, numbers(), ({ work, offered }) => work.dimensions.some((d) => d.value === 20 && /H7/.test(d.words)) && !offered.includes("Ø20")],
  ["a note", "HEAT TREAT TO 50 HRC", "AUF 50 HRC VERGÜTEN", [500, 500], numbers(), ({ result }) => result.others.some((o) => o.text === "HEAT TREAT TO 50 HRC")],
];
for (const [what, visible, hidden, [x, y], there, right] of CASES) {
  const alone = await look(there + shown(text(visible, x, y)));
  await check(`${what}, nothing hidden`, () => assert.ok(right(alone), JSON.stringify(alone.result.sizes.map((s) => s.text))));
  for (const [how, hide] of Object.entries(HIDE)) for (const last of [true, false]) for (const off of [0, 0.3, 0.8, -0.4]) {
    const [on, not] = [shown(text(visible, x, y)), hide(text(hidden, x + off, y))];
    const name = `${what}, ${how}, ${last ? "last" : "first"}, ${off} points beside it`;
    await check(name, async () => assert.deepEqual(all(await look(there + (last ? on + not : not + on))), all(alone)));
  }
}

const mm = numbers() + text("±0.1", ...beside60) + text("H7", ...beside20);
const inch = text("2.362", ...NUMBERS[60]) + text("Ø.787", ...NUMBERS.Ø20) + text("±.004", ...beside60) + text("H8", ...beside20) + text("4.724", 260, 98) + text("DIMENSIONS IN INCH", 500, 35);
for (const [how, hide] of Object.entries(HIDE)) {
  await check(`a whole drawing twice, ${how}`, async () => {
    const alone = all(await look(shown(mm)));
    assert.deepEqual(all(await look(shown(mm) + hide(inch))), alone);
    assert.deepEqual(all(await look(hide(inch) + shown(mm))), alone);
  });
  await check(`all pieces of a hidden text stay hidden, ${how}`, async () => {
    const pieces = "BT /F1 10 Tf 1 0 0 1 172 330 Tm (OLD) Tj /F1 8 Tf 17 -32 Td (\\2610.5) Tj /F1 9 Tf (X) Tj ET\n";
    assert.deepEqual(all(await look(numbers() + hide(pieces))), all(await look(numbers())));
  });
}

// Where the page cannot tell, or only a part of a text is hidden: it is said, and the size needs a look.
function doubtful({ work, offered, hints, result }, value, says) {
  const d = work.dimensions.find((x) => x.value === value);
  assert.ok(d, `${value} is in the list`);
  assert.ok(!offered.includes(d.text), "not offered with the others");
  assert.ok(hints.get(d.id).some((t) => says.test(t)), hints.get(d.id).join(" | "));
  assert.ok(result.tell.some((t) => /cannot tell for sure/.test(t)), result.tell.join(" | "));
}
for (const [how, hide] of Object.entries(HIDE)) {
  // pdf.js leaves out what stands outside of the page: of two equal texts one is not there, and it can be either.
  const either = async (there, t, at, test) => {
    const [on, not] = [shown(text(t, ...at)), hide(text(t, -300, 200))];
    test(await look(there + not + on));
    test(await look(there + on + not));
  };
  await check(`60 may be a hidden one, ${how}`, () => either(numbers("60"), "60", NUMBERS[60], (got) => doubtful(got, 60, /hides a text here/)));
  await check(`Ø20 may be a hidden one, ${how}`, () => either(numbers("Ø20"), "Ø20", NUMBERS.Ø20, (got) => doubtful(got, 20, /hides a text here/)));
  await check(`±0.1 may be a hidden one, ${how}`, () => either(numbers(), "±0.1", beside60, (got) => doubtful(got, 60, /±0\.1/)));
  await check(`H7 may be a hidden one, ${how}`, () => either(numbers(), "H7", beside20, (got) => doubtful(got, 20, /H7/)));
  await check(`a note may be a hidden one, ${how}`, () => either(numbers(), "GRIND", [500, 500], ({ result }) => {
    assert.ok(result.others.some((o) => o.text === "GRIND"), "it is in the list");
    assert.ok(result.tell.some((t) => /cannot tell for sure.*GRIND/.test(t)), result.tell.join(" | "));
  }));
}
await check("a hidden text right behind a visible one", async () => {
  const got = await look(`${numbers("60")}BT /F1 10 Tf 1 0 0 1 170 298 Tm (60) Tj 3 Tr ( \\261.004) Tj ET 0 Tr\n${shown(text("±0.1", ...beside60))}`);
  doubtful(got, 60, /±0\.1/);
  assert.ok(!got.texts.some((t) => /004/.test(t.text)), "the hidden part is not read");
});

// A text outside of its clip path (#17), in pieces: nobody sees it. `cut`: what is drawn only inside of this box.
const cut = (box, body) => `q ${box} re W n\n${body}Q\n`;
const pieces = "BT /F1 10 Tf 1 0 0 1 172 330 Tm (OLD) Tj /F1 8 Tf 17 -32 Td (\\2610.5) Tj /F1 9 Tf (X) Tj ET\n";
const seen = ({ result, offered, texts }) => ({ sizes: result.sizes, others: result.others, offered, texts });
await check("a text outside of its clip path is not read, in none of its pieces", async () => {
  const [plain, got] = [await look(numbers()), await look(numbers() + cut("600 400 50 50", pieces))];
  assert.deepEqual(seen(got), seen(plain));
  assert.ok(got.result.tell.some((t) => /cut away.*not read \(3\)/.test(t)), got.result.tell.join(" | "));
});
await check("nor one outside of two clip paths together, or of the box of a form", async () => {
  const plain = seen(await look(numbers()));
  assert.deepEqual(seen(await look(numbers() + cut("100 250 150 150", cut("600 200 90 200", pieces)))), plain);
  assert.deepEqual(seen(await look(`${numbers()}/Cut Do\n`, pieces)), plain);
  assert.deepEqual(seen(await look(`${cut("600 400 50 50", pieces)}${numbers()}`)), plain, "a clip ends with its Q");
});
await check("a text inside of its clip path is read as without one", async () => {
  const there = numbers() + text("\xb10.1", ...beside60);
  const plain = seen(await look(there));
  assert.ok(plain.sizes.some((s) => s.value === 60 && s.tolerance?.upper === 0.1));
  for (const box of ["0 0 842 595", "188 297 30 10"]) assert.deepEqual(seen(await look(numbers() + cut(box, text("\xb10.1", ...beside60)))), plain, box);
});
await check("a text that is cut in the middle is asked about", async () => {
  doubtful(await look(numbers() + cut("180 290 18 20", text("\xb10.1", ...beside60))), 60, /0\.1/);
});
// The letters of a text in clip paths of their own (#27): all of it is seen, so it is read as without them. The widths
// are those of Helvetica, in 1/1000 of its height.
const WIDTHS = { " ": 278, ".": 278, "\xb1": 584, A: 667, B: 667, C: 722, D: 722, E: 667, F: 611, G: 778, H: 722, I: 278, L: 556, M: 833, N: 722, O: 778, P: 667, R: 722, S: 667, T: 611 };
const wide = (t) => [...t].reduce((n, c) => n + (WIDTHS[c] ?? 556) / 100, 0);
const single = (t, x, y) => [...t].map((c, i) => cut(`${f(x + wide(t.slice(0, i)))} ${y - 2.5} ${f(wide(c))} 10`, text(c, x + wide(t.slice(0, i)), y))).join("");
// The same to a hundredth of a point: without clip paths the letters are drawn in one piece.
const about = (got) => ({ ...got, texts: got.texts.map((t) => ({ ...t, at: t.at.map((v) => Number(v.toFixed(2))), width: Number(t.width.toFixed(2)) })) });
for (const [t, x, y] of [["60 AFTER PLATING AND GRINDING BOTH SIDES", ...NUMBERS[60]], ["ALL DIMENSIONS OF THIS PART ARE IN INCH", 480, 500], ["60", ...NUMBERS[60]], ["60 \xb10.1", ...NUMBERS[60]]]) {
  await check(`each letter in a clip path: ${t}`, async () => assert.deepEqual(about(seen(await look(numbers("60") + single(t, x, y)))), about(seen(await look(numbers("60") + text(t, x, y))))));
}
const after = NUMBERS[60][0] + wide("60 ");
const two = (a, b) => look(numbers("60") + cut(a, text("60 ", ...NUMBERS[60])) + cut(b, text("\xb1.1", after, 298)));
await check("two pieces in two clip paths that show both in full", async () => {
  const [plain, got] = [await look(numbers("60") + text("60 \xb1.1", ...NUMBERS[60])), await two("0 0 842 595", "100 250 200 100")];
  assert.deepEqual(about(seen(got)), about(seen(plain)));
  assert.ok(!got.result.tell.some((t) => /hidden texts/.test(t)), got.result.tell.join(" | "));
});
// But each piece is seen only through its own clip path, also when the one of the other piece shows its place.
for (const [a, b] of [["0 0 842 595", "600 400 50 50"], ["0 0 842 595", "100 250 85 100"], ["180 250 100 100", "0 0 842 595"], ["180 250 100 100", "100 250 80 100"]]) {
  await check(`one of two pieces is cut away: ${a}, ${b}`, async () => {
    const got = await two(a, b);
    assert.ok(!got.offered.some((t) => t.startsWith("60")), "not offered with the others");
    assert.ok(!got.work.dimensions.some((d) => d.value === 60) || got.result.tell.some((t) => /cannot tell for sure|cut away/.test(t)), got.result.tell.join(" | "));
  });
}
// Each piece is measured where the file draws it, whatever way it says the place: turned, scaled, spaced, moved, raised.
await check("pieces that are turned, scaled, spaced, moved and raised", async () => {
  const WAYS = {
    turned: (c, s) => [`0 1 -1 0 500 ${f(300 + s)} Tm`, `490 ${f(299.5 + s)} 14 7`],
    "with a scale in the matrix": (c, s) => [`/F1 1 Tf 10 0 0 10 ${f(500 + s)} 300 Tm`, `${f(499.5 + s)} 297 7 12`],
    "spaced and narrow": (c, s) => [`1 Tc 80 Tz 1 0 0 1 ${f(500 + 0.8 * s)} 300 Tm`, `${f(499.5 + 0.8 * s)} 297 7 12`],
    "moved by lines and raised": (c, s) => [`14 TL 3 Ts ${f(500 + s)} 330 Td 0 -10 TD T* T*`, `${f(499.5 + s)} 300 7 12`],
  };
  for (const [way, how] of Object.entries(WAYS)) {
    const letters = (clip) => [..."GRIND ALL"].map((c, i, all) => {
      const [move, box] = how(c, wide(all.slice(0, i).join("")) + (way.startsWith("spaced") ? i : 0));
      return `q ${clip ? `${box} re W n ` : ""}BT /F1 10 Tf ${move} (${c}) Tj ET Q\n`;
    }).join("");
    const [plain, got] = [(await look(numbers() + letters(false))).texts, (await look(numbers() + letters(true))).texts];
    assert.deepEqual(got.map((t) => [t.text, t.unsure]), plain.map((t) => [t.text, false]), way);
    assert.ok(got.some((t) => t.text.includes("GRIND")), `${way}: ${got.map((t) => t.text)}`);
  }
});
await check("a text in a font without widths stays, also inside of a clip path", async () => {
  const bare = (t, x, y) => text(t, x, y).replace("/F1", "/F2");
  const plain = await look(numbers("60") + bare("60", ...NUMBERS[60]));
  assert.ok(plain.texts.some((t) => t.width === 0), "it has no widths");
  for (const box of ["0 0 842 595", "160 290 40 20"]) assert.deepEqual(seen(await look(numbers("60") + cut(box, bare("60", ...NUMBERS[60])))).texts, plain.texts, box);
  assert.deepEqual((await look(cut("0 0 842 595", numbers("60") + bare("60", ...NUMBERS[60])))).texts.length, plain.texts.length);
});
await check("a script from right to left makes no other text doubtful", () => {
  const drawn = [{ text: "60", hidden: false }, { text: "\u05d0\u05d1\u05d2 5", hidden: false }, { text: "\u00b1.004", hidden: true }, { text: "\u00b10.1", hidden: false }];
  const got = inSight(["60", "5 \u05d2\u05d1\u05d0", "\u00b1.004", "\u00b10.1"], drawn);
  assert.deepEqual(got.map((g) => g && [g.text, g.unsure]), [["60", false], ["5 \u05d2\u05d1\u05d0", false], null, ["\u00b10.1", false]]);
  const hidden = inSight(["60", "\u05d2\u05d1\u05d0"], [{ text: "60", hidden: false }, { text: "\u05d0\u05d1\u05d2", hidden: true }]);
  assert.deepEqual(hidden[1], null);
});

// The matching by itself, on made-up pages, half of them with texts outside of the page, which pdf.js leaves out: no
// visible text is taken for a hidden one without a word, and no hidden one for a visible one.
await check("made-up pages", () => {
  let state = 20_261_227;
  const random = (n) => {
    state = (Math.imul(state, 1_103_515_245) + 12_345) & 0x7fffffff;
    return Math.floor((state / 0x80000000) * n);
  };
  let [sure, of] = [0, 0];
  for (let page = 0; page < 3000; page += 1) {
    const made = () => Array.from({ length: 1 + random(5) }, () => "0123456789.±HR "[random(15)]).join("");
    const drawn = Array.from({ length: 2 + random(30) }, () => ({ text: made(), hidden: random(3) === 0, out: page % 2 === 1 && random(8) === 0 }));
    const there = drawn.filter((d) => !d.out && d.text.trim());
    const got = inSight(there.map((d) => d.text), drawn);
    for (const [i, d] of there.entries()) {
      of += 1;
      if (got[i]?.unsure) continue;
      sure += 1;
      assert.equal(got[i] === null, d.hidden, `${JSON.stringify(d.text)} on page ${page}`);
      if (got[i]) assert.equal(got[i].text, d.text);
    }
    if (page % 2 === 0) assert.ok(got.every((g) => !g?.unsure), "all is known when nothing is left out");
  }
  assert.ok(sure > 0.6 * of && sure < of, `${sure} of ${of} are sure`);
});
await check("a part of a text, and another order", () => {
  const [mixed] = inSight(["60 ±.004"], [{ text: "60", hidden: false }, { text: "±.004", hidden: true }]);
  assert.deepEqual(mixed, { text: "60", from: 0, to: 0.25, unsure: true, clips: null });
  assert.equal(inSight(["ab"], [{ text: "ba", hidden: false }, { text: "x", hidden: true }])[0].unsure, true);
});

if (failed) {
  console.error(`${failed} of ${count} failed`);
  process.exit(1);
}
console.log(`no visible text goes with a hidden one: ${count} checks ok`);
