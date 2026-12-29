// A new person with the shop sheet (#154): what the page says in plain words, the question with its buttons, and the way on after
// the last size. On a desktop and a phone.
// Usage: node web/tests/last-size.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { test } from "./hands.mjs";

const drawing = (name) => new URL(`../../tests/drawings/${name}.pdf`, import.meta.url).pathname;
const DESK = { width: 1400, height: 900 };
const PHONE = { width: 390, height: 844, scale: 2, mobile: true };
const open = async (h, name) => {
  await h.choose(drawing(name));
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
  await h.run(`document.querySelector('[data-step="2"]').click()`);
};
// Confirms or changes the size in the form, and waits until the page has said so.
const add = async (h) => {
  const before = await h.text("hint");
  await h.run(`${h.id("dimension")}.requestSubmit()`);
  await h.until(`${h.id("hint")}.textContent !== ${JSON.stringify(before)}`);
};
const main = (h, name) => h.run(`${h.id(name)}.classList.contains("main")`);
// Nothing lies over the middle of the button, and it is in the window.
const inSight = (h, name) => h.run(`(() => { const e = ${h.id(name)}, b = e.getBoundingClientRect(); return e.contains(document.elementFromPoint((b.left + b.right) / 2, (b.top + b.bottom) / 2)); })()`);

async function toTheEnd(h) {
  await open(h, "15-shop-sheet");
  assert.equal(await inSight(h, "to-3"), false, "the button is far below the list");
  await h.click("confirm-all");
  // Blue goes on, as everywhere. The focus is on the other one: a key that is held down confirms nothing.
  assert.deepEqual([await main(h, "ask-yes"), await main(h, "ask-no")], [true, false]);
  assert.equal(await h.run("document.activeElement.id"), "ask-no");
  await h.click("ask-yes");
  await h.says("18 sizes confirmed. Now look at the others one by one. Next: 1.");
  assert.equal(await h.text("form-title"), "Is this right? 1. Diameter");
  for (let i = 0; i < 7; i += 1) {
    assert.doesNotMatch(await h.text("hint"), /Choose the next one/);
    await add(h);
  }
  assert.equal(await h.text("hint"), "Confirmed 25: Note ↧.25. All 25 are confirmed. Next: save.");
  assert.equal(await h.run("document.activeElement.id"), "to-3");
  assert.equal(await inSight(h, "to-3"), true, "the button that goes on is in sight");
  await h.picture("the-last");
  await h.click("to-3");
  await h.until(`!${h.id("step-3")}.hidden`);
}

await test("after the last size, on a desktop", DESK, toTheEnd);
await test("after the last size, on a phone", PHONE, toTheEnd);

await test("words that a new person understands", DESK, async (h) => {
  await open(h, "15-shop-sheet");
  assert.match(await h.text("reading-text"), /13 of 14 lengths \(all but [^)]*\d[^)]*\) fit that: the scale is set\.$/);
  await h.run(`document.querySelector("#list .row").click()`);
  const said = await h.text("doubt-text");
  assert.equal(said, "The page read Ø.406 here, and is quite sure (93 %). Two circles lie one inside the other here, and the arrow ends at the other one. Look which of the two has this size.");
  // A confirmed one is changed, and then the page does not send the person to a next one that is not there.
  await add(h);
  await h.run(`document.querySelector('#list [data-id="d1"]').click()`);
  assert.equal(await h.text("form-title"), "Change 1. Diameter");
});

await test("a question about a loss keeps its color", DESK, async (h) => {
  await open(h, "01-plate");
  await h.click("confirm-all");
  await h.click("ask-yes");
  await h.says("6 sizes confirmed.");
  await h.click("another");
  assert.match(await h.text("ask-text"), /lose it\?/);
  assert.deepEqual([await main(h, "ask-yes"), await main(h, "ask-no")], [false, true]);
  await h.click("ask-no");
  // The last size with a doubt that stays: the page names it, and does not send the person to the save.
  await h.type("value", "Ø99");
  await add(h);
  assert.match(await h.text("hint"), /^Changed 1: Diameter .*Does not fit/);
  assert.notEqual(await h.run("document.activeElement.id"), "to-3");
});
