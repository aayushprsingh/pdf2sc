// What a person sees of the readings before they confirm them (#6): words beside a number, tolerances, what was not
// taken, and that nothing saved goes away without a question; also on a phone, with large letters, in the dark and
// with keys only. The drawings: tests/drawings. Usage: node web/tests/looks.mjs <built page> <folder> [chrome]
// Original code, no packages.

import assert from "node:assert/strict";
import { pages } from "./files.mjs";
import { fits, sleep, test } from "./hands.mjs";

const drawing = (name) => new URL(`../../tests/drawings/${name}.pdf`, import.meta.url).pathname;
const PHONE = { width: 390, height: 844, scale: 3, mobile: true };
const open = async (h, ...files) => {
  await h.choose(...files);
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
};
const step = (h, n) => h.run(`document.querySelector('[data-step="${n}"]').click()`);
const asked = (h) => h.run(`${h.id("ask")}.open`);
const leaves = (h) => h.run(`dispatchEvent(new Event("beforeunload", { cancelable: true }))`); // true: no warning
const row = (h, words) => h.run(`[...document.querySelectorAll("#list .row")].find((b) => b.innerText.replace(/\\s+/g, " ").includes(${JSON.stringify(words)})).click()`);
const add = (h) => h.run(`${h.id("dimension")}.requestSubmit()`);

await test("words and tolerances are shown before they are confirmed", {}, async (h) => {
  await open(h, drawing("14-words"));
  await step(h, 2);
  const rows = await h.rows();
  for (const [size, words] of [["Ø20 mm", /h7/], ["Ø16 mm", /g6/], ["60 mm", /MAX.*at most/], ["40 mm", /MIN.*at least/], ["100 mm", /BSC/], ["Ø40 mm", /B\.C\..*bolt circle/], ["Ø60 mm", /TYP/], ["4 x Ø6 mm", /THRU/]]) {
    const r = rows.find((x) => x.replace(/^\d+ /, "").startsWith(size));
    assert.match(r ?? `${size} is missing: ${rows.join("\n")}`, words);
  }
  assert.ok(!rows.some((r) => /H7|G6/.test(r)), "the letters are those of the drawing");
  await h.picture("words");
  // Only the one whose word changes nothing may be confirmed with the others, and the question says the word.
  assert.equal(await h.text("confirm-all"), "Confirm the one that fits");
  await h.click("confirm-all");
  assert.match(await h.text("ask-text"), /4 x Ø6 \(THRU\)/);
  await h.click("ask-no");
  // The word stays with the size when it is confirmed, and is in the file.
  await row(h, "Ø20 mm");
  assert.match(await h.text("doubt-text"), /A fit stands beside it: h7/);
  assert.equal(await h.run(`${h.id("words")}.value`), "h7");
  await add(h);
  await h.click("to-3");
  const file = await h.save();
  assert.deepEqual(file.dimensions.filter((d) => d.confirmed).map((d) => [d.text, d.name, d.words]), [["Ø20", null, "h7"]]);

  await h.click("another");
  await open(h, drawing("13-apart"));
  await step(h, 2);
  const apart = await h.rows();
  for (const words of [/130 mm ±0\.1.*stands a little away/, /60 mm ±0\.2.*stands a little away/, /80 mm \+0\.2 -0\.1.*stands a little away/, /4 x Ø9 mm.*4X stands a little away/, /Ø32 mm.*H7/, /70 mm.*TYP/]) assert.ok(apart.some((r) => words.test(r)), `${words}: ${apart.join("\n")}`);
  assert.equal(await h.run(`${h.id("confirm-all")}.hidden`), true, "each of them needs a look of its own");
  await h.picture("apart");

  await h.click("another");
  await open(h, drawing("01-plate"));
  await step(h, 2);
  await h.click("confirm-all");
  assert.match(await h.text("ask-text"), /100 ±0\.1/, "the question lists the tolerance");
  assert.doesNotMatch(await h.text("ask-text"), /Ø32/);
  await h.picture("question");
  await h.click("ask-no");
});

await test("a saved work keeps its scale and its proposals", {}, async (h) => {
  await open(h, drawing("01-plate"));
  assert.match(await h.text("reading-text"), /None is confirmed/);
  // How many texts are in no size stands in sight in each step, and the list has as many.
  const [, left] = (await h.text("reading-more")).match(/(\d+) texts of the drawing were not taken as sizes: .*title block \d+/) ?? [];
  assert.ok(Number(left) > 0, await h.text("reading-more"));
  await h.picture("left-out-1");
  await step(h, 2);
  assert.equal(await h.run(`${h.id("others")}.open`), false);
  assert.match(await h.text("left-out"), new RegExp(`^${left} texts of the drawing were not taken as sizes`));
  assert.equal(await h.run(`document.querySelectorAll("#others-list button").length`), Number(left));
  await h.picture("left-out-2");
  await row(h, "130 mm");
  await add(h);
  await h.click("cancel");
  await h.click("to-3");
  const saved = await h.save();
  assert.ok(saved.drawing.scale);
  // Right after it was saved nothing is changed, and still the readings do not go without a question.
  await step(h, 1);
  assert.match(await h.text("reading-text"), /1 of the 7 in your list is confirmed/);
  await h.click("by-hand");
  assert.equal(await asked(h), true, "it asks");
  assert.match(await h.text("ask-text"), /6 proposals .*so does the scale/);
  await h.click("ask-no");
  assert.equal(await leaves(h), true);

  // The same with the work out of its file, and a scale of the person's own.
  await h.click("another");
  saved.drawing.scale.distance *= 2;
  saved.drawing.scale.text = String(saved.drawing.scale.distance);
  const file = await h.file("work.json", Buffer.from(JSON.stringify(saved)));
  await open(h, drawing("01-plate"), file);
  await step(h, 1);
  assert.match(await h.text("reading-text"), /1 of the 7 in your list is confirmed.*The scale that is set is not the one/);
  assert.doesNotMatch(await h.text("reading-text"), /None is confirmed/);
  await h.picture("saved");
  await h.click("by-hand");
  assert.equal(await asked(h), true, "it asks");
  await h.click("ask-yes");
  await sleep(200);
  assert.match(await h.text("scale-now"), /The scale is set/);
  assert.equal(await leaves(h), false, "closing the tab warns");
  await h.click("to-3");
  const after = await h.save();
  assert.deepEqual([after.drawing.scale, after.dimensions.length, after.drawing.title_block.scale], [saved.drawing.scale, 1, saved.drawing.title_block.scale]);

  // Put away in a file and read again: what is not in the work is told.
  await h.click("another");
  await open(h, drawing("01-plate"), await h.file("after.json", Buffer.from(JSON.stringify(after))));
  await step(h, 1);
  assert.match(await h.text("reading-text"), /The one in your list is confirmed\./);
  assert.match(await h.text("reading-more"), /6 sizes and notes of this drawing are not in your saved work/);
  await step(h, 2);
  assert.match(await h.text("others-list"), /Read here, but not in your list.*Ø32 H7/);
});

// A length of 200 points, a comment on it, a tolerance far from any size and a line whose number is a word.
const LINE = (y) => `100 ${y} m 300 ${y} l S 300 ${y} m 291 ${y + 1.5} l 291 ${y - 1.5} l f 100 ${y} m 109 ${y + 1.5} l 109 ${y - 1.5} l f`;
const COMMENTED = `BT /F1 10 Tf 195 203 Td (200) Tj ET BT /F1 10 Tf 450 300 Td (\\2610.4) Tj ET 1 w ${LINE(200)} ${LINE(100)}`;
const FONT = {
  resources: "/Font << /F1 4 0 R >>", page: "/Annots [5 0 R]",
  more: ["<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>", "<< /Type /Annot /Subtype /Text /Rect [310 190 330 210] /Contents (make it 210) >>"],
};
await test("what is not read is told", {}, async (h) => {
  await open(h, await h.file("commented.pdf", pages(2, COMMENTED, FONT)));
  const more = await h.text("reading-more");
  for (const words of [/1 dimension line has no number/, /Comments, stamps and form fields are not read as sizes \(1\)/, /2 pages\. Only page 1 was read/]) assert.match(more, words);
  await step(h, 2);
  assert.equal(await h.run(`${h.id("others")}.open`), true, "the list is not closed");
  assert.equal(await h.text("others-title"), "Not taken as sizes: 2 texts, and 1 other place to look at");
  assert.match(await h.text("left-out"), /^2 texts of the drawing were not taken/);
  const others = await h.text("others-list");
  for (const words of [/belong to no size yet.*±0\.4/, /without a number.*200 points/, /form fields.*make it 210/]) assert.match(others, words);
  await h.picture("told");
  await h.click("to-3");
  assert.match(await h.text("summary"), /2 texts of the drawing are not taken as sizes and will not be in the file/);
});

// A length with "10 x 60" and one with a text of two words beside it.
const SLOT = `BT /F1 10 Tf 185 203 Td (10 x 60) Tj ET BT /F1 10 Tf 185 103 Td (200) Tj ET BT /F1 10 Tf 212 103 Td (\\2610.1 TYP) Tj ET 1 w ${LINE(200)} ${LINE(100)}`;
await test("a slot is no count and two words are told", {}, async (h) => {
  await open(h, await h.file("slot.pdf", pages(1, SLOT, { ...FONT, page: "" })));
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  await step(h, 2);
  assert.ok((await h.rows()).some((r) => /^\d+ 200 mm.*±0\.1 TYP/.test(r)), (await h.rows()).join("\n"));
  assert.equal(await h.run(`${h.id("confirm-all")}.hidden`), true);
  await h.picture("two-words");
  await row(h, "10 x 60 mm");
  await h.run(`[...document.querySelectorAll("#doubt-buttons button")].find((b) => b.textContent === "10").click()`);
  assert.deepEqual(await h.run(`[${h.id("value")}.value, ${h.id("count")}.value, ${h.id("more")}.open]`), ["10", "1", true]);
  await h.picture("slot");
  await add(h);
  assert.ok((await h.rows()).some((r) => /^\d+ 10 mm/.test(r)), (await h.rows()).join("\n"));
});

await test("the picture is the one of the drawing that is open", {}, async (h) => {
  // Two drawings of the same size: a black square in the first, only a line in the second.
  await open(h, await h.file("first.pdf", pages(1, "200 100 200 200 re f")));
  await sleep(900); // until the drawing is sharp
  assert.deepEqual(await h.color([300, 200]), [0, 0, 0]);
  await h.click("another");
  await open(h, await h.file("second.pdf", pages(1, "50 50 m 550 50 l S")));
  assert.deepEqual(await h.color([300, 200]), [255, 255, 255], "at once");
  await sleep(900);
  assert.deepEqual(await h.color([300, 200]), [255, 255, 255], "and when it is sharp");
});

// The groups, the hints, the doubt, the other readings and the texts that are no sizes, as large as a finger.
async function look(h, name) {
  await open(h, drawing("12-crowded"));
  await fits(h, `${name}, step 1`);
  await h.picture(`${name}-1-read`);
  await step(h, 2);
  await fits(h, `${name}, proposals`);
  await h.run(`document.querySelector("#list .row").scrollIntoView({ block: "center" })`);
  await h.picture(`${name}-2-proposals`);
  await h.click("confirm-all");
  await fits(h, `${name}, question`);
  const box = await h.run(`(() => { const b = ${h.id("ask")}.getBoundingClientRect(); return [b.top, innerHeight - b.bottom, ${h.id("ask")}.scrollHeight > ${h.id("ask")}.clientHeight ? getComputedStyle(${h.id("ask")}).overflowY : "auto"]; })()`);
  assert.ok(box[0] >= 0 && box[1] >= 0 && box[2] === "auto", `${name}: the question is on the screen: ${box}`);
  await h.picture(`${name}-3-question`);
  await h.click("ask-no");
  await row(h, "Ø6.6 mm");
  await fits(h, `${name}, doubt`);
  await h.run(`${h.id("doubt")}.scrollIntoView({ block: "center" })`);
  await h.picture(`${name}-4-doubt`);
  await h.click("cancel");
  await h.run(`${h.id("others")}.open = true`);
  await h.run(`document.querySelector("#others-list button").click()`);
  await fits(h, `${name}, no sizes`);
  await h.run(`${h.id("others")}.scrollIntoView({ block: "center" })`);
  await h.picture(`${name}-5-others`);
}
await test("readings on a phone", PHONE, (h) => look(h, "phone"));
await test("readings in the dark with large letters", PHONE, async (h) => {
  await h.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: "dark" }] });
  await h.run(`document.documentElement.style.fontSize = "200%"`);
  await sleep(200);
  await look(h, "large");
  // One long word without a space in the name of a size.
  await h.click("cancel");
  await row(h, "Ø6.6 mm");
  await h.type("name", "LOCATINGHOLEFORTHEALIGNMENTPIN");
  await add(h);
  assert.match(await h.text("list"), /LOCATINGHOLEFORTHEALIGNMENTPIN/);
  await fits(h, "large, a long name");
});

await test("readings with keys only", {}, async (h) => {
  const { key, tabTo } = h;
  const focus = (id) => tabTo(`e.id === "${id}"`);
  await open(h, drawing("11-no-scale"));
  await tabTo(`e.name === "unit"`);
  await key(" ");
  await h.says("The drawing is in millimeters.");
  await key("ArrowDown");
  await h.says("The drawing is in inches.");
  await key("ArrowUp");
  await h.says("The drawing is in millimeters.");
  await focus("to-2");
  await key("Enter");
  await focus("confirm-all");
  await key("Enter");
  assert.equal(await h.run("document.activeElement.id"), "ask-no", "Enter alone confirms nothing");
  await key("Tab");
  await key("Enter");
  await h.says("4 sizes confirmed.");
  // The one that is left is open. The focus is on its row, so that a second Enter does not confirm it unseen.
  assert.equal(await h.run(`document.activeElement.matches(".row") && /200 mm/.test(document.activeElement.innerText)`), true);
  assert.match(await h.text("doubt-text"), /does not fit the length of its line/);
  await h.picture("keys-doubt");
  await focus("add");
  await key("Enter");
  await h.says("Confirmed 1");
  await tabTo(`e.id === "others-title"`);
  await key("Enter");
  await tabTo(`Boolean(e.closest("#others-list"))`);
  await key("Enter");
  await h.says("This text is marked on the drawing.");
  await h.picture("keys-others");
});
