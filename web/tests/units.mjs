// The unit is chosen already, says why, and one press changes it (#30): a drawing that names its unit, one that names
// none, one that names two, a scan, saved works of an older version. Usage: node web/tests/units.mjs <built page>
// <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { rm } from "node:fs/promises";
import { join } from "node:path";
import { pages, scan } from "./files.mjs";
import { fits, test } from "./hands.mjs";

const drawing = (name) => new URL(`../../tests/drawings/${name}.pdf`, import.meta.url).pathname;
const open = async (h, ...files) => {
  await h.choose(...files);
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
};
const another = async (h) => {
  await h.click("another");
  if (await h.run(`${h.id("ask")}.open`)) await h.click("ask-yes");
  await h.says("Drop your next drawing");
};
const step = (h, n) => h.run(`document.querySelector('[data-step="${n}"]').click()`);
const press = (h, unit) => h.run(`document.querySelector('[name="unit"][value="${unit}"]').click()`);
// The work of a picture without the picture in it.
const sizes = async (h) => {
  await rm(join(h.out, h.as()), { force: true });
  await h.click("save-sizes");
  return JSON.parse(await h.downloaded(h.as()));
};
const asked = (h) => h.run(`${h.id("ask")}.open`);
// [the unit that is chosen, why, the largest size]
const shown = async (h) => [await h.run(`document.querySelector('[name="unit"]:checked')?.value ?? null`), await h.text("unit-why"), await h.text("unit-size")];
const work = async (h, change) => h.file("work.json", Buffer.from(JSON.stringify(change)));

// A length of 200 points with its number, and these words in a corner.
const LINE = "BT /F1 10 Tf 185 203 Td (200) Tj ET 1 w 100 200 m 300 200 l S 300 200 m 291 201.5 l 291 198.5 l f 100 200 m 109 201.5 l 109 198.5 l f";
const FONT = { resources: "/Font << /F1 4 0 R >>", more: ["<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"] };
// Dimension lines below each other: [number, length in points].
const lengths = (...list) => list.map(([text, long], i) => {
  const [y, x] = [340 - 60 * i, 100 + long];
  return `BT /F1 10 Tf ${95 + long / 2} ${y + 3} Td (${text}) Tj ET 1 w 100 ${y} m ${x} ${y} l S ${x} ${y} m ${x - 9} ${y + 1.5} l ${x - 9} ${y - 1.5} l f 100 ${y} m 109 ${y + 1.5} l 109 ${y - 1.5} l f`;
}).join(" ");
const turnPage = async (h) => {
  await h.run(`{ const e = ${h.id("page")}; e.value = "2"; e.dispatchEvent(new Event("change")); }`);
  await h.until(`${h.id("ask")}.open || ${h.id("page")}.value === "2"`);
  if (await asked(h)) await h.click("ask-yes");
  await h.until(`${h.id("page")}.value === "2" && !${h.id("view")}.inert`);
};
const byHand = async (h) => {
  await h.click("by-hand");
  await h.until(`${h.id("ask")}.open`);
  await h.click("ask-yes");
  await h.says("Look at the unit and the scale."); // the scale stays, so nothing says to set it
};
const page = (words) => pages(1, `${LINE} BT /F1 8 Tf 350 40 Td (${words}) Tj ET`, FONT);

await test("the drawing names its unit", {}, async (h) => {
  // Another unit from last time does not count against the drawing.
  await h.run(`localStorage.setItem("pdf2sc.unit", "mm")`);
  await open(h, drawing("02-bracket"));
  const [unit, why, size] = await shown(h);
  assert.deepEqual([unit, why], ["inch", "From the drawing."]);
  assert.match(size, /^Largest size: [\d.]+ in (wide|long|across) \([\d.]+ mm\)$/);
  const [, inch, mm] = size.match(/: ([\d.]+) in .*\(([\d.]+) mm/);
  assert.ok(Math.abs(inch * 25.4 - mm) < 0.01, size);
  await h.picture("named");
  await step(h, 3);
  assert.equal(await h.text("unit-saved"), `The drawing is in inches, from the drawing. ${size}.`);
  const before = await h.save();
  assert.equal(before.drawing.unit_from, "drawing");

  // One press changes it: no question, and no number is another one.
  await step(h, 1);
  await press(h, "mm");
  assert.equal(await asked(h), false);
  await h.says("The drawing is in millimeters. Your numbers are the same as before.");
  const now = await shown(h);
  assert.deepEqual(now.slice(0, 2), ["mm", "You chose it. The drawing says inches, please check."]);
  assert.match(now[2], new RegExp(`: ${inch} mm `));
  await h.picture("changed");
  await step(h, 3);
  const after = await h.save();
  assert.deepEqual([after.drawing.unit, after.drawing.unit_from], ["mm", "person"]);
  const numbers = (f) => [f.drawing.scale.text, f.drawing.scale.distance, ...f.dimensions.map((d) => [d.text, d.value, d.tolerance])];
  assert.deepEqual(numbers(after), numbers(before));
  assert.ok(after.dimensions.every((d) => d.unit === null || d.unit === "degree" || d.unit === "mm"));
  // And back.
  await step(h, 1);
  await press(h, "inch");
  assert.deepEqual(await shown(h), ["inch", "You chose it.", size]);
});

await test("the drawing names no unit", {}, async (h) => {
  await open(h, drawing("11-no-scale"));
  const [unit, why, size] = await shown(h);
  assert.deepEqual([unit, why], ["mm", "Not on the drawing, please check."]);
  assert.equal(size, "Largest size: 200 mm wide (7.87 in)", "also when it is in doubt: it stands on the drawing");
  assert.match(await h.text("reading-text"), /4 of 5 lengths \(all but [^)]+\) agree with each other: the scale is set to fit them\. If that is wrong/);
  assert.match(await h.text("scale-now"), /The scale is set/);
  await h.picture("not-named");
  // It is in sight without scrolling: the unit, why, and the size.
  assert.ok(await h.run(`${h.id("unit-size")}.getBoundingClientRect().bottom < innerHeight`));
  // Nothing stops the person on the way to the file, and it says that nobody chose the unit.
  await h.click("to-2");
  await h.click("to-3");
  assert.match(await h.text("unit-saved"), /^The drawing is in millimeters, filled in: please check\. Largest size/);
  await h.picture("before-saving");
  assert.equal((await h.save()).drawing.unit_from, "default");

  // A press on the unit that is there already is a choice too.
  await step(h, 1);
  await press(h, "mm");
  assert.deepEqual((await shown(h)).slice(0, 2), ["mm", "You chose it."]);
  await press(h, "inch");
  await step(h, 3);
  assert.equal((await h.save()).drawing.unit_from, "person");

  // The next drawing begins with it, also after the page is loaded again; and nothing else is kept.
  await h.load();
  await open(h, drawing("11-no-scale"));
  assert.deepEqual((await shown(h)).slice(0, 2), ["inch", "As last time. Not on the drawing, please check."]);
  await step(h, 3);
  assert.equal((await h.save()).drawing.unit_from, "last_time");
  assert.deepEqual(await h.run("Object.entries(localStorage)"), [["pdf2sc.unit", "inch"]]);
  assert.equal(await h.run("document.cookie"), "");
  await h.run(`localStorage.setItem("pdf2sc.unit", "toString")`);
  await another(h);
  await open(h, drawing("11-no-scale"));
  assert.equal((await shown(h))[0], "mm", "what is no unit is not taken");
});

await test("the drawing names two units", {}, async (h) => {
  await open(h, await h.file("two.pdf", page("DIMENSIONS IN MM   TOLERANCES IN INCHES")));
  assert.deepEqual(await shown(h), ["mm", "The drawing names both units, please check.", "Largest size: 200 mm wide (7.87 in)"]);
  await h.picture("two");
  await press(h, "inch");
  assert.deepEqual(await shown(h), ["inch", "You chose it.", "Largest size: 200 in wide (5080 mm)"]);
  await another(h);
  await open(h, await h.file("two.pdf", page("DIMENSIONS IN MM   TOLERANCES IN INCHES")));
  assert.equal((await shown(h))[1], "As last time. The drawing names both units, please check.");
});

await test("the title block gives the scale", {}, async (h) => {
  // One length of 200 points: 2.7778 inch or 70.56 mm on the paper. No second one can check it.
  await open(h, await h.file("words.pdf", page("SCALE 1:2")));
  assert.match(await h.text("reading-text"), /The scale is set as the title block says: 1:2\. No line could check it\./);
  const whole = async () => (await h.text("scale-now")).match(/whole page is then (\d+) x \d+ (mm|inch)/).slice(1);
  assert.deepEqual(await whole(), ["423", "mm"], "600 points at 1:2");
  // This scale is no number of the drawing: with another unit the page is as large as before.
  await press(h, "inch");
  assert.deepEqual(await whole(), ["17", "inch"]);
  assert.equal((await shown(h))[2], "Largest size: 200 in wide (5080 mm)");
  await press(h, "mm");
  assert.deepEqual(await whole(), ["423", "mm"]);
});

await test("a scan and saved works of an older version", {}, async (h) => {
  const picture = await h.file("scan.png", scan(0).bytes);
  await open(h, picture);
  assert.deepEqual(await shown(h), ["mm", "The page cannot read it here, please check.", ""]);
  // As soon as one size is known, it stands there.
  await h.click("set-scale");
  await h.press([400, 700]);
  await h.press([1200, 700]);
  await h.type("distance", "50");
  await h.run(`${h.id("scale-form")}.requestSubmit()`);
  await h.says("The scale is set.");
  assert.equal((await shown(h))[2], "Largest size: 50 mm wide (1.97 in)");
  await h.picture("one-size");
  await step(h, 3);
  const saved = await sizes(h);
  await another(h);

  // From before #30: a unit, and nobody knows who chose it. Opening it changes nothing.
  const older = structuredClone(saved);
  delete older.drawing.unit_from;
  older.drawing.unit = "inch";
  await open(h, picture, await work(h, older));
  await step(h, 1);
  assert.deepEqual(await shown(h), ["inch", "From your saved work.", "Largest size: 50 in wide (1270 mm)"]);
  await h.picture("older");
  await step(h, 3);
  assert.equal(await h.text("unit-saved"), "The drawing is in inches. Largest size: 50 in wide (1270 mm).");
  assert.equal(await h.run(`dispatchEvent(new Event("beforeunload", { cancelable: true }))`), true, "nothing has changed");
  assert.ok(!("unit_from" in (await sizes(h)).drawing), "nobody has said it");
  await step(h, 1);
  await press(h, "inch");
  await step(h, 3);
  assert.equal((await sizes(h)).drawing.unit_from, "person");
  await another(h);

  // One that was saved before the unit was said: it gets one, and is no dead end.
  Object.assign(older.drawing, { unit: null, scale: null });
  await open(h, picture, await work(h, older));
  await step(h, 1);
  assert.deepEqual((await shown(h)).slice(0, 2), ["inch", "As last time. The page cannot read it here, please check."]);
  await step(h, 3);
  assert.equal((await sizes(h)).drawing.unit_from, "last_time");
});

await test("the unit on another page and without a memory", {}, async (h) => {
  const two = await h.file("pages.pdf", pages(2, LINE, FONT));
  await h.send("Page.addScriptToEvaluateOnNewDocument", { source: `Object.defineProperty(window, "localStorage", { get() { throw new DOMException("no", "SecurityError"); } });` });
  await h.load();
  await open(h, two);
  await press(h, "inch");
  assert.equal((await shown(h))[1], "You chose it.", "it works where the browser keeps nothing");
  await turnPage(h);
  assert.deepEqual((await shown(h)).slice(0, 2), ["inch", "You chose it."]);
});

await test("the unit stands at the sizes", {}, async (h) => {
  await open(h, await h.file("inch.pdf", pages(1, lengths(['2"', 144], ['3"', 216], ['4"', 288]), FONT)));
  assert.deepEqual(await shown(h), ["inch", "From the drawing.", "Largest size: 4 in wide (101.6 mm)"]);
  assert.match(await h.text("scale-now"), /^The scale is set/);
  await h.picture("at-the-sizes");
  await press(h, "mm");
  assert.equal((await shown(h))[1], "You chose it. The drawing says inches, please check.");
  await step(h, 3);
  assert.match(await h.text("unit-saved"), /^The drawing is in millimeters, chosen by you\. The drawing says inches, please check\. Largest size/);
  // And the other way round, with inches from last time.
  await h.run(`localStorage.setItem("pdf2sc.unit", "inch")`);
  await another(h);
  await open(h, await h.file("mm.pdf", pages(1, lengths(["50.8 mm", 144], ["76.2 mm", 216]), FONT)));
  assert.deepEqual(await shown(h), ["mm", "From the drawing.", "Largest size: 76.2 mm wide (3 in)"]);
});

await test("the drawing is in centimeters", {}, async (h) => {
  const warning = "The drawing says centimeters, which this page does not have. Please check.";
  await open(h, await h.file("cm.pdf", pages(1, lengths(["20 cm", 200], ["12 cm", 120]), FONT)));
  assert.deepEqual((await shown(h)).slice(0, 2), ["mm", warning]);
  await step(h, 3);
  assert.ok((await h.text("unit-saved")).startsWith(`The drawing is in millimeters, filled in: please check. ${warning}`), await h.text("unit-saved"));
  for (const [unit, word] of [["mm", "millimeters"], ["inch", "inches"]]) {
    await step(h, 1);
    await press(h, unit);
    assert.deepEqual((await shown(h)).slice(0, 2), [unit, `You chose it. ${warning}`]);
    assert.ok(await h.run(`${h.id("unit-why")}.classList.contains("look")`));
    await step(h, 3);
    assert.ok((await h.text("unit-saved")).startsWith(`The drawing is in ${word}, chosen by you. ${warning}`), await h.text("unit-saved"));
    assert.ok(await h.run(`${h.id("unit-saved")}.classList.contains("look")`));
  }
  await h.picture("centimeters");
});

await test("a count in round brackets", {}, async (h) => {
  const words = " BT /F1 8 Tf 350 40 Td (DIMENSIONS IN MM) Tj ET";
  await open(h, await h.file("counts.pdf", pages(1, lengths(["100", 200], ["DIA 51 \\(2\\)", 102], ["76 \\(3\\)", 152], ["127 \\(5\\)", 254]) + words, FONT)));
  await step(h, 3);
  const { dimensions } = await h.save();
  assert.deepEqual(dimensions.map((d) => [d.value, d.words]).sort((a, b) => a[0] - b[0]), [[51, "DIA ... (2)"], [76, "(3)"], [100, null], [127, "(5)"]]);
});

await test("the unit that alone fits the scale is left", {}, async (h) => {
  const words = " BT /F1 8 Tf 350 40 Td (SCALE 1:1) Tj ET";
  await open(h, await h.file("fits.pdf", pages(1, lengths(["2.00", 144], ["3.00", 216], ["4.00", 288]) + words, FONT)));
  assert.deepEqual((await shown(h)).slice(0, 2), ["inch", "From the drawing: only with it the lengths fit the scale."]);
  await press(h, "mm");
  const warning = "You chose it. The lengths fit the scale only in inches, please check.";
  assert.equal((await shown(h))[1], warning);
  assert.ok(await h.run(`${h.id("unit-why")}.classList.contains("look")`));
  await h.picture("left");
  await step(h, 3);
  assert.match(await h.text("unit-saved"), /chosen by you\. The lengths fit the scale only in inches, please check\. Largest/);
  // Also when the readings are put away.
  await step(h, 1);
  await byHand(h);
  assert.equal((await shown(h))[1], warning);
});

await test("the scale of the title block when the readings are put away", {}, async (h) => {
  const file = await h.file("words.pdf", page("SCALE 1:2"));
  await open(h, file);
  const whole = async () => (await h.text("scale-now")).match(/whole page is then (\d+) x \d+ (mm|inch)/).slice(1);
  await press(h, "inch");
  await byHand(h);
  assert.deepEqual([(await shown(h))[2], await whole()], ["", ["17", "inch"]], "nobody has read or typed a size");
  await press(h, "mm");
  assert.deepEqual([(await shown(h))[2], await whole()], ["", ["423", "mm"]]);
  // The same from the file.
  await step(h, 3);
  const saved = await h.save();
  await another(h);
  await open(h, file, await work(h, saved));
  await step(h, 1);
  await press(h, "inch");
  assert.deepEqual([(await shown(h))[2], await whole()], ["", ["17", "inch"]]);
  // Also when an end of its line was moved, from 480 to 440 points: its number is still nobody's.
  await h.click("change-scale");
  await (await h.dragTo([540, 200], [500, 200]))();
  assert.deepEqual([(await shown(h))[2], await whole()], ["", ["18", "inch"]]);
  await press(h, "mm");
  assert.deepEqual([(await shown(h))[2], await whole()], ["", ["462", "mm"]]);
});

await test("an older work and the next page", {}, async (h) => {
  const two = await h.file("pages.pdf", pages(2, LINE, FONT));
  await open(h, two);
  await step(h, 3);
  const older = await h.save();
  delete older.drawing.unit_from;
  older.drawing.unit = "inch";
  for (const d of older.dimensions) if (d.unit) d.unit = "inch";
  await another(h);
  await open(h, two, await work(h, older));
  await turnPage(h);
  assert.deepEqual(await shown(h), ["inch", "From your saved work.", "Largest size: 200 in wide (5080 mm)"]);
  await step(h, 3);
  const next = await h.save();
  assert.deepEqual([next.drawing.unit, "unit_from" in next.drawing], ["inch", false]);
  await another(h);
  // One without a unit gets one, and the page shows that first.
  Object.assign(older, { dimensions: [] });
  Object.assign(older.drawing, { unit: null, scale: null });
  older.dimensions.push({ ...next.dimensions[0], kind: "note", about: "other", name: null, text: "A", value: null, unit: null, tolerance: null, points: [[10, 10]] });
  await open(h, two, await work(h, older));
  assert.equal(await h.run(`${h.id("step-1")}.hidden`), false);
  assert.deepEqual((await shown(h)).slice(0, 2), ["mm", "Not on the drawing, please check."]);
});

await test("the unit on a phone", { width: 390, height: 844, scale: 3, mobile: true }, async (h) => {
  await open(h, drawing("11-no-scale"));
  await h.run(`document.querySelector("fieldset").scrollIntoView({ block: "center" })`);
  await fits(h, "the unit");
  await h.picture("phone");
  await step(h, 3);
  await fits(h, "saving");
  await h.picture("phone-save");
});
