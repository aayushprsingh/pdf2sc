// What the page says before the save about the part (#152): for the five drawings of the issue, on a phone, with keys only, and
// when the rules of the plugin did not load. tools/roundtrip/test_said.py gives the saved files to the plugin, which has to say
// the same. Usage: node web/tests/said.mjs <built page> <folder> [chrome] [test]. Original code, no packages.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { fits, test } from "./hands.mjs";

const drawing = (path) => fileURLToPath(new URL(`../../tests/${path}.pdf`, import.meta.url));
// A block whose hidden lines show the floor of a hole, and no word says how deep it is (plugin/importer/ci/only_end.py).
function noDepth(h) {
  const made = spawnSync("python3", ["-I", fileURLToPath(new URL("../../plugin/importer/ci/only_end.py", import.meta.url)), h.out], { encoding: "utf8" });
  assert.equal(made.status, 0, made.stderr);
  return join(h.out, "block-no-depth.pdf");
}
const shown = (h, id) => h.run(`${h.id(id)}.checkVisibility()`);

async function open(h, path) {
  await h.choose(path);
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
}

// Step 3, and what it says about the part.
async function said(h) {
  await h.click("to-3");
  return heard(h);
}
async function heard(h) {
  await h.until(`${h.id("for-part")}.textContent && !${h.id("for-part")}.textContent.startsWith("Looking")`);
  return h.text("for-part");
}

// Every size is looked at and confirmed, one after the other where the page wants that.
async function confirm(h) {
  await h.click("to-2");
  if (await shown(h, "confirm-all")) {
    await h.click("confirm-all");
    await h.until(`${h.id("ask")}.open`);
    await h.click("ask-yes");
    // The page says so when the list is new and the first of the others is open: before that, the loop would see the old list.
    await h.says("sizes confirmed");
  }
  const left = `[...document.querySelectorAll("#list .row")].find((r) => /not confirmed/.test(r.innerText))`;
  for (let i = 0; i < 60 && await h.run(`Boolean(${left})`); i += 1) {
    if (!(await shown(h, "dimension"))) await h.run(`${left}.click()`);
    await h.until(`${h.id("dimension")}.checkVisibility()`);
    assert.equal(await h.text("add"), "Yes, this is right");
    await h.click("add");
    await h.still();
  }
  assert.equal(await h.run(`Boolean(${left})`), false, "all are confirmed");
}

const STILL = /^\d+ dimensions are still open\. /;

// `first`: what stands there while nothing is confirmed; `then`: afterwards.
async function five(h, path, first, then) {
  await open(h, path);
  const before = await said(h);
  assert.match(before, STILL);
  assert.match(before.replace(STILL, ""), first);
  assert.equal(await h.run(`${h.id("for-part")}.className`), "result", "no color while sizes are open");
  await h.picture("1-open");
  await confirm(h);
  const text = await said(h);
  assert.ok(text.startsWith(then), text);
  assert.equal(await shown(h, "for-part-note"), true);
  assert.ok(await h.run(`${h.id("for-part")}.getBoundingClientRect().top < ${h.id("save-work")}.getBoundingClientRect().top`), "before the save");
  await h.picture("2-said");
  await h.save();
  await writeFile(join(h.out, "said.json"), JSON.stringify({ text }));
}

const NOT_YET = "As the drawing stands now, the SolidCraft plugin could not build this part: ";
const CANNOT = "The SolidCraft plugin cannot build this part: ";
const CAN = "The SolidCraft plugin can build this part.";

await test("said of a plate with one view", {}, (h) => five(h, drawing("drawings/01-plate"), new RegExp(`^${NOT_YET}only one view\\. `), `${CANNOT}only one view. How thick is it?`));
await test("said of a bracket that lacks a size", {}, (h) => five(h, drawing("drawings/02-bracket"), new RegExp(`^${NOT_YET}a place without a size `), `${CANNOT}a place without a size (the front view, about 4 in from its upper end). Mark this size.`));
await test("said of a hole without a depth", {}, (h) => five(h, noDepth(h), /^When you have looked at them, the page says here/, `${CANNOT}a circle that is neither THRU nor has a depth (size `));
await test("said of a drawing that lies askew", {}, (h) => five(h, h.askew, new RegExp(`^${NOT_YET}a drawing that does not lie straight `), `${CANNOT}a drawing that does not lie straight (it is turned by -1.2 degrees). `));
await test("said of a shop sheet", {}, (h) => five(h, drawing("drawings/15-shop-sheet"), /^If they are right as they stand, the SolidCraft plugin can build this part\./, CAN));

await test("said on a phone", { width: 390, height: 844, scale: 2, mobile: true }, async (h) => {
  await open(h, noDepth(h));
  await confirm(h);
  assert.ok((await said(h)).startsWith(CANNOT));
  await fits(h, "step 3 with an answer");
  await h.run(`${h.id("for-part")}.scrollIntoView({ block: "center" })`);
  await h.picture("1-phone");
  // A finger on the button leads to the size that the reason names.
  await h.run(`${h.id("to-size")}.scrollIntoView({ block: "center" })`);
  await h.still();
  const at = await h.run(`(({ left, top, width, height }) => [left + width / 2, top + height / 2])(${h.id("to-size")}.getBoundingClientRect())`);
  await h.touch("touchStart", [at]);
  await h.touch("touchEnd", []);
  await h.until(`!${h.id("step-2")}.hidden && ${h.id("dimension")}.checkVisibility()`);
});

await test("said with keys only", {}, async (h) => {
  await open(h, noDepth(h));
  await confirm(h);
  assert.ok((await said(h)).startsWith(CANNOT));
  // The tick for the lines changes the answer at once, and back.
  await h.tabTo(`e.id === "keep-lines"`);
  await h.key(" ");
  await h.until(`${h.id("for-part")}.textContent.includes("no lines of the drawing in the file. Tick ")`);
  assert.match(await h.text("lines-note"), /^The file does not hold the lines of your drawing/);
  await h.key(" ");
  assert.match(await h.text("lines-note"), /^The file holds the lines of your drawing/);
  await h.until(`${h.id("for-part")}.textContent.includes("neither THRU nor has a depth")`);
  await h.run(`${h.id("title-3")}.focus()`);
  await h.tabTo(`e.id === "to-size"`);
  assert.match(await h.text("to-size"), /^Go to size \d+$/);
  await h.key("Enter");
  await h.until(`!${h.id("step-2")}.hidden && ${h.id("dimension")}.checkVisibility()`);
  // What was missing is said there, and the next answer is about something else.
  await h.type("words", "THRU");
  await h.click("add");
  await h.still();
  assert.ok(!(await said(h)).includes("a circle that is neither THRU nor has a depth (size 1: "), await h.text("for-part"));
});

await test("said without the rules", {}, async (h) => {
  await h.send("Network.setBlockedURLs", { urls: ["*rules.bin*"] });
  await h.load();
  await open(h, drawing("drawings/15-shop-sheet"));
  assert.match(await said(h), /^The page cannot say now whether the SolidCraft plugin can build this part: .* You can save all the same\./);
  assert.equal(await shown(h, "for-part-note"), false);
  await h.picture("1-unknown");
  assert.equal((await h.save()).drawing.kind, "pdf", "saving goes on");
  // The browser itself tells of the file that this test took away; nothing else may go wrong.
  for (let i = h.events.length - 1; i >= 0; i -= 1) {
    if (h.events[i].method === "Log.entryAdded" && h.events[i].params.entry.url?.includes("rules.bin")) h.events.splice(i, 1);
  }
});
