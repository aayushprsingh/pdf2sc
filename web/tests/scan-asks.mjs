// What the page asks about a scan (#5, #6): which way is up when nothing proves it, before a size is shown; it reads again
// when the person turns the sheet, and what was confirmed stays; the reading can be stopped; the button names the unit
// that it sets; a scale that was read is said and not kept in silence; what the reader had to tell stays.
// Usage: node web/tests/scan-asks.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { fits, sleep, test } from "./hands.mjs";
import { paintIn, pngOf, sheetOf } from "./scan-hands.mjs";
import { quartered } from "./scan-worse.mjs";

const scan = async (h, name, what, quarters = 0, dpi = 150) => h.file(name, pngOf(quartered(await paintIn(h, sheetOf(what), "pdf", dpi), quarters)));
const ready = (h) => h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`, 130_000);
const asks = (h) => h.until(`${h.id("way")}?.open`, 130_000);
const step = (h, n) => h.run(`document.querySelector('[data-step="${n}"]').click()`);
const turn = (h) => h.run(`Number(${h.id("turn")}.value)`);
const seen = (h) => h.run(`${h.id("work")}.hidden ? [] : [...document.querySelectorAll("#list .row .v")].map((e) => e.textContent.trim())`);
const numbers = async (h) => (await seen(h)).map((t) => Number.parseFloat(t)).sort((a, b) => a - b);
const saved = async (h, name = h.as()) => {
  await step(h, 3);
  await sleep(100);
  await h.click("save-sizes");
  await sleep(100);
  if (await h.run(`${h.id("ask")}.open`)) await h.click("ask-yes");
  return JSON.parse(await h.downloaded(name));
};
const SAME = { level: [888, 808, 906, 88], upright: [689, 609], scale: 0.15 }; // says the same on its head
const PLATE = { level: [120, 75, 43], upright: [60, 34], words: [[600, 40, 12, "MATERIAL STEEL"]] };

await test("a sheet that does not say which way is up", {}, async (h) => {
  await h.choose(await scan(h, "same.png", SAME, 2));
  await asks(h);
  assert.match(await h.text("way-title"), /Is this the right way up\?/);
  assert.deepEqual(await seen(h), [], "no size before the answer");
  const ink = () => h.run(`(() => { const c = ${h.id("way-picture")}; const { data } = c.getContext("2d").getImageData(0, 0, c.width, c.height); return { w: c.width, h: c.height, turn: Number(c.dataset.turn), dark: data.filter((v, i) => i % 4 === 0 && v < 128).length }; })()`);
  const first = await ink();
  assert.ok(first.w > 300 && first.dark > 200, `the picture of the sheet: ${JSON.stringify(first)}`);
  await h.picture("1-which-way");
  await fits(h, "the question");
  // The person turns the picture until it is right.
  for (let i = 0; i < 4 && Math.abs((await ink()).turn) !== 180; i += 1) {
    const { turn: before } = await ink();
    await h.click("way-right");
    await h.until(`Number(${h.id("way-picture")}.dataset.turn) !== ${before}`);
  }
  await h.click("way-yes");
  await ready(h);
  assert.equal(Math.abs(await turn(h)), 180, "the sheet stands as the person said");
  await step(h, 2);
  assert.deepEqual(await numbers(h), [88, 609, 689, 808, 888, 906]);
});

await test("which way is up, on a telephone, and by hand", { width: 390, height: 844, scale: 2, mobile: true }, async (h) => {
  await h.choose(await scan(h, "same.png", SAME, 1));
  await asks(h);
  await fits(h, "the question on a telephone");
  await h.picture("telephone");
  await h.click("way-no");
  await ready(h);
  assert.match(await h.text("reading-text"), /does not know which way is up.*Turn it upright below, then the page reads it/);
  await step(h, 2);
  assert.deepEqual(await seen(h), []);
  // Turned by hand, it is read: nobody has to answer twice.
  await step(h, 1);
  await h.click("turn-left");
  await h.says("The page has read the drawing again");
  await step(h, 2);
  assert.deepEqual(await numbers(h), [88, 609, 689, 808, 888, 906]);
});

await test("a scan that is turned by hand is read again", {}, async (h) => {
  await h.choose(await scan(h, "plate.png", PLATE));
  await ready(h);
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  await h.click("use-lines");
  await h.says("The scale is set.");
  await step(h, 2);
  assert.deepEqual(await numbers(h), [34, 43, 60, 75, 120]);
  // One is confirmed; then the sheet is turned onto its head.
  await h.run(`[...document.querySelectorAll("#list .row")].find((r) => /75/.test(r.querySelector(".v").textContent)).click()`);
  await h.run(`${h.id("dimension")}.requestSubmit()`);
  await sleep(100);
  await step(h, 1);
  await h.click("turn-right");
  await h.click("turn-right");
  await step(h, 2);
  assert.deepEqual(await numbers(h), [75], "what was read the other way up is gone at once");
  assert.match(await h.text("left"), /the page reads it again in a moment/, "and nobody is told that all is confirmed");
  await step(h, 3);
  assert.match(await h.text("summary"), /the page reads it again in a moment/, "step 3 says it too (#77)");
  await step(h, 2);
  await h.says("The page has read the drawing again");
  assert.match(await h.text("status"), /1 that you confirmed or marked before stayed/);
  assert.equal((await numbers(h)).filter((v) => v === 75).length, 1, "it is there once");
  assert.notDeepEqual(await numbers(h), [34, 43, 60, 75, 120], "on its head it reads something else");
  await step(h, 1);
  assert.match(await h.text("scale-now"), /The scale is set: the marked length is 120 mm/, "no reading changes a scale that is set");
  // And back.
  await h.click("turn-left");
  await h.click("turn-left");
  await h.until(`/^The page has read/.test(${h.id("status")}.textContent) && !${h.id("view")}.inert && document.querySelectorAll("#list .row").length`, 60_000).catch(() => {});
  await step(h, 2);
  await h.until(`document.querySelectorAll("#list .row").length === 5`, 60_000);
  assert.deepEqual(await numbers(h), [34, 43, 60, 75, 120]);
  const { dimensions } = await saved(h);
  assert.equal(new Set(dimensions.map((d) => d.id)).size, 5, "each has a name of its own");
  assert.equal(dimensions.filter((d) => d.confirmed).length, 1);
});

await test("the reading can be stopped", {}, async (h) => {
  // The worker gets its order late, as if the sheet were full of letters.
  await h.send("Page.addScriptToEvaluateOnNewDocument", { source: `{ const own = Worker; window.Worker = class extends own { postMessage(m, ...rest) { if (m?.call === "scan") setTimeout(() => super.postMessage(m, ...rest), 60_000); else super.postMessage(m, ...rest); } }; }` });
  await h.load();
  await h.choose(await scan(h, "plate.png", PLATE));
  await h.until(`!${h.id("reading-now")}.hidden`, 30_000);
  await h.picture("reading");
  await fits(h, "while it reads");
  await h.click("stop-reading");
  await ready(h);
  assert.equal(await h.run(`${h.id("reading-now")}.hidden`), true);
  assert.match(await h.text("reading-text"), /You stopped the reading\..*Mark the sizes by hand/);
  // All works by hand: the drawing is there, and a size can be marked.
  await step(h, 2);
  await h.run(`document.querySelector('[data-tool="absent"]').click()`);
  await h.type("name", "thickness");
  await h.click("unreadable");
  assert.ok((await h.rows()).some((r) => /thickness/.test(r)));
});

await test("a clean picture that names its unit has its scale set", {}, async (h) => {
  await h.choose(await scan(h, "sure.png", { ...PLATE, words: [[600, 60, 12, "ALL DIMENSIONS IN MM"], [600, 40, 12, "MATERIAL STEEL"]] }));
  await ready(h);
  assert.match(await h.text("reading-text"), /The scale is set: 5 of 5 lengths agree with each other/);
  assert.equal((await saved(h)).drawing.unit, "mm");
});

// Two lengths are too few to prove a scale.
await test("the button names the unit that it sets", {}, async (h) => {
  await h.choose(await scan(h, "metric.png", { level: [120, 75], words: [[600, 60, 12, "ALL DIMENSIONS IN MM"], [600, 40, 12, "MATERIAL STEEL"]] }));
  await ready(h);
  assert.match(await h.text("use-lines"), /in millimeters$/);
  assert.equal(await h.text("unit-why"), "As the page read it from the scan, please check.");
  await h.run(`document.querySelector('[name="unit"][value="inch"]').click()`);
  assert.match(await h.text("use-lines"), /in inches$/, "the person has chosen inches");
  assert.equal(await h.text("unit-why"), "You chose it. The drawing says millimeters, please check.");
  await h.click("use-lines");
  await h.says("The scale is set.");
  const { drawing, dimensions } = await saved(h);
  assert.equal(drawing.unit, "inch");
  assert.ok(dimensions.every((d) => d.unit === "inch"));
});

await test("a number of a scan is offered as one that can be misread", {}, async (h) => {
  await h.choose(await scan(h, "plate.png", PLATE));
  await ready(h);
  await h.click("use-lines");
  await h.says("The scale is set.");
  await step(h, 2);
  // One is deleted, and marked again by hand at the same place.
  const { dimensions } = await saved(h);
  const { points } = dimensions.find((d) => d.value === 120);
  await step(h, 2);
  await h.run(`document.querySelector('[data-tool="length"]').click()`);
  for (const p of points) await h.press(p);
  await h.until(`!${h.id("offer")}.hidden`);
  assert.match(await h.text("offer"), /120/);
  assert.match(await h.text("offer-note"), /read from a scan and can be wrong: compare it with the drawing/);
  await h.click("offer");
  assert.match(await h.text("offer-note"), /read from a scan and can be wrong/, "it stays while the number stands there");
});

await test("a scale that was read is said, not kept in silence", {}, async (h) => {
  await h.choose(await scan(h, "scale.png", { level: [120], words: [[600, 40, 12, "MATERIAL STEEL"], [600, 60, 12, "SCALE 1:2"]] }));
  await ready(h);
  assert.match(await h.text("reading-text"), /The title block seems to say (?:SCALE )?1:2/);
  const { drawing } = await saved(h);
  assert.equal(drawing.title_block.scale, null, "nobody has confirmed it");
  assert.equal(drawing.scale, null);
});

await test("what the reader has to tell stays when it finds no size", {}, async (h) => {
  // A page of numbers without one dimension line.
  const words = Array.from({ length: 60 }, (_, i) => [60 + 120 * (i % 6), 520 - 40 * Math.floor(i / 6), 12, String(137 + 41 * i)]);
  await h.choose(await scan(h, "table.png", { words: [...words, [60, 40, 12, "MATERIAL STEEL"]] }));
  await ready(h);
  assert.match(await h.text("reading-text"), /found no size in it/);
  assert.match(await h.text("reading-more"), /numbers stand at no dimension line/);
});
