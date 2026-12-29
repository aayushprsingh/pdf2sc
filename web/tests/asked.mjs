// The questions that make a part when the sizes alone do not (#201), as a person new to CAD meets them, at 1440 and at 390: one flat
// plate, all missing sizes in one list, one line that does not fit. The sheets are those of the importer's test (plugin/importer/ci/
// asked.py). Usage: node web/tests/asked.mjs <built page> <folder> [chrome] [test]. Original code, no packages.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { fits, sleep, test } from "./hands.mjs";
import { person, PHONE, root, settled, visible, WIDE } from "./part.mjs";

async function opened(h, name, finger = false) {
  const done = spawnSync("python3", ["-I", root("plugin/importer/ci/asked.py"), h.out], { encoding: "utf8" });
  assert.equal(done.status, 0, done.stderr);
  await h.choose(join(h.out, `${name}.pdf`));
  const p = person(h, finger);
  const press = async (text) => {
    const n = await h.run(`[...document.querySelectorAll("#make-choices button")].findIndex((b) => b.textContent.includes(${JSON.stringify(text)}))`);
    assert.ok(n >= 0, text);
    await p.press(`#make-choices button:nth-child(${n + 1})`);
  };
  return { p, press, now: await settled(h) };
}
// How many lines are lit up: two points for each.
const lit = (h) => h.run(`(async () => (await import(document.querySelector('script[type="module"]').src.replace("app.js", "work.js"))).app.stage.points.length / 2)()`);
const look = async (h, name) => {
  await fits(h, name);
  await h.picture(name);
};

async function plate(h, finger) {
  const { p, press, now } = await opened(h, "plate", finger);
  assert.match(now, /^Is this one flat plate, cut right through\? How thick is it\? It is made from the marked view/);
  assert.equal(await lit(h), 4, "the outline");
  assert.equal(await h.run(`${h.id("make-value")}.value`), "10", "what its edge says");
  assert.equal(await visible(h, "make-back"), false, "there is no answer yet");
  await look(h, "1-question");
  await p.press("#make-take");
  assert.equal(await settled(h, now), "can");
  assert.equal(await h.text("make-said"), "The part: 100 x 60 x 10 mm");
  assert.match(await h.text("make-unused-list"), /Not in the part: what the other views show, because it was made as one flat plate/);
  await look(h, "2-part");
  // Back: the answer still stands there, and another one counts.
  await p.press("#make-back");
  await h.until(`${h.id("make-question")}.checkVisibility() && !${h.id("make-ask")}.hidden`);
  assert.equal(await h.run(`${h.id("make-value")}.value`), "10");
  await h.type("make-value", "12");
  await p.press("#make-take");
  await h.until(`${h.id("make-said")}.textContent === "The part: 100 x 60 x 12 mm"`);
  await p.press("#make-back");
  await h.until(`${h.id("make-value")}.value === "12"`);
  await press("No, or I do not know");
  await h.until(`!${h.id("make-question")}.checkVisibility() || !${h.id("make-question")}.textContent.startsWith("Is this one flat plate")`);
  assert.notEqual(await settled(h), "can", "no plate is made after a no");
  // Back to it: the number is offered again, and the words of the "No" are not in the field.
  await p.press("#make-back");
  await h.until(`${h.id("make-question")}.textContent.startsWith("Is this one flat plate") && !${h.id("make-ask")}.hidden`);
  assert.equal(await h.run(`${h.id("make-value")}.value`), "10");
  assert.equal(await h.run(`document.querySelector("#make-choices .main").textContent`), "No, or I do not know");
}
await test("one flat plate at 1440", WIDE, (h) => plate(h, false));
await test("one flat plate at 390", PHONE, (h) => plate(h, true));

// The size at the edge of the plate is corrected in the steps below while the question is open.
async function corrected(h, finger) {
  const { p } = await opened(h, "plate", finger);
  const change = async (from, to) => {
    await h.run(`[...document.querySelectorAll("#list .row")].find((r) => r.querySelector(".v").textContent === "${from} mm").click()`);
    await h.type("value", to);
    await h.click("add");
    await h.until(`[...document.querySelectorAll("#list .row .v")].some((v) => v.textContent === "${to} mm")`);
    await sleep(600); // the page looks at the drawing again
    assert.match(await settled(h), /^Is this one flat plate/);
  };
  const field = () => h.run(`${h.id("make-value")}.value`);
  await h.click("to-2");
  await change("10", "12");
  assert.equal(await field(), "12", "the number of the page goes with the correction");
  await look(h, "corrected");
  // The same after "Back", when the answer was the number of the page.
  await p.press("#make-take");
  await h.until(`${h.id("make-said")}.textContent === "The part: 100 x 60 x 12 mm"`);
  await p.press("#make-back");
  await h.until(`${h.id("make-value")}.checkVisibility() && ${h.id("make-value")}.value === "12"`);
  await change("12", "11");
  assert.equal(await field(), "11");
  await h.type("make-value", "15");
  await change("11", "13");
  assert.equal(await field(), "15", "what the person has typed stays");
}
await test("a correction while the plate is asked about at 1440", WIDE, (h) => corrected(h, false));
await test("a correction while the plate is asked about at 390", PHONE, (h) => corrected(h, true));

await test("a key that is held down says no yes", WIDE, async (h) => {
  const { p, now } = await opened(h, "plate");
  await p.press("#make-take");
  assert.equal(await settled(h, now), "can");
  await h.run(`${h.id("make-back")}.focus()`);
  const enter = (type, more = {}) => h.send("Input.dispatchKeyEvent", { type, key: "Enter", code: "Enter", windowsVirtualKeyCode: 13, ...more });
  await enter("keyDown", { text: "\r" });
  await h.until(`${h.id("make-ask")}.checkVisibility() && ${h.id("make-value")}.value === "10"`);
  assert.equal(await h.run("document.activeElement.id"), "make-question");
  for (let i = 0; i < 5; i += 1) await enter("keyDown", { text: "\r", autoRepeat: true });
  await enter("keyUp");
  await sleep(600);
  assert.match(await settled(h), /^Is this one flat plate/, "nobody has said yes");
});

async function many(h, finger) {
  const { p, press, now } = await opened(h, "many", finger);
  const n = Number(now.match(/^The page found no numbers for (\d+) sizes, and the lines of the drawing show them\. Take them all\?/)?.[1]);
  assert.ok(n > 40, now);
  assert.equal(await h.run(`document.querySelectorAll("#make-items li").length`), n, "all of them are in the list");
  assert.equal(await lit(h), n);
  await look(h, "1-list");
  await press("No, I give them myself");
  const one = await settled(h, now);
  assert.match(one, /^How far is the marked place from/, "one after the other, as before");
  await p.press("#make-back");
  await settled(h, one);
  assert.equal(await h.run(`document.querySelector("#make-choices .main").textContent`), "No, I give them myself", "the answer is kept");
  // Two presses before the page has answered are one yes.
  await h.run(`{ const b = [...document.querySelectorAll("#make-choices button")].find((x) => x.textContent.startsWith("Yes")); b.click(); b.click(); }`);
  assert.equal(await settled(h, now), "can");
  assert.equal(await h.text("make-said"), "The part: 100 x 60 x 10 mm");
  assert.equal(Number((await h.text("make-look-text")).match(/^(\d+) sizes are not sure/)?.[1]), n, "each one is marked");
  // The mark names what was measured, as the importer does: on the page, in the saved design and at the size itself.
  const measured = /[Nn]o size was read for this length, [^.]+\. The lines measure [\d.]+ ± [\d.]+ mm, and [\d.]+ mm was taken\./;
  assert.match(await h.text("make-sizes"), measured);
  await look(h, "2-part");
  await p.press("#make-save");
  const design = (await h.downloaded("many.sc")).toString("utf8");
  const marked = [...design.matchAll(/"comment":"(\?\? check this: [^"]*)"/g)].map((m) => m[1]);
  assert.equal(marked.filter((c) => measured.test(c)).length, n, "each one in the saved design");
  await p.press("#make-sizes button");
  await h.until(`${h.id("doubt")}.checkVisibility()`);
  assert.match(await h.text("doubt-text"), measured);
  assert.doesNotMatch(await h.text("doubt-text"), /%/);
  await look(h, "3-size");
}
await test("a list of missing sizes at 1440", WIDE, (h) => many(h, false));
await test("a list of missing sizes at 390", PHONE, (h) => many(h, true));

async function line(h, finger) {
  const { p, press, now } = await opened(h, "line", finger);
  assert.equal(now, "One line does not fit the others. View 1 (from above) has a line that no other view shows. It is 20 mm long, and 10 mm from the left end of the view. Build the part all the same?");
  assert.equal(await lit(h), 1, "the line");
  await look(h, "1-question");
  await press("No");
  assert.match(await settled(h, now), /^No part can be made from this drawing yet/);
  await p.press("#make-back");
  await h.until(`${h.id("make-question")}.checkVisibility()`);
  await press("Yes, and mark it");
  assert.equal(await settled(h, now), "can");
  assert.equal(await h.text("make-said"), "The part: 80 x 40 x 20 mm");
  assert.match(await h.text("make-sizes"), /One line does not fit the others/);
  await look(h, "2-part");
}
await test("a line that does not fit at 1440", WIDE, (h) => line(h, false));
await test("a line that does not fit at 390", PHONE, (h) => line(h, true));

await test("not more than three questions in a row", WIDE, async (h) => {
  const p = person(h, false);
  // Nothing is measured on this sheet, so each place is a question.
  assert.equal(spawnSync("python3", ["-I", root("web/tests/no_scale.py"), h.out]).status, 0);
  await h.choose(join(h.out, "no-scale-plate.pdf"));
  let now = await settled(h);
  await h.type("make-value", "10");
  await h.key("Enter");
  await p.press("#make-take");
  now = await settled(h, now);
  await p.press("#make-choices button:last-child"); // not in the middle
  now = await settled(h, now);
  await h.type("make-value", "65");
  await p.press("#make-take");
  now = await settled(h, now);
  assert.equal(now, "Something is still missing for the part. Go on with the questions? Your answers stay.");
  await look(h, "pause");
  await p.press("#make-choices button");
  assert.match(await settled(h, now), /^How far is the marked place/);
});
