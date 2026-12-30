// The page reads a CAD PDF by itself (#6), and a person confirms: proposals, the scale, other readings, texts
// that are no sizes, a scan; and what the last review left over (#10). The drawings: tests/drawings.
// Usage: node web/tests/reads.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { pages, scan } from "./files.mjs";
import { sleep, test } from "./hands.mjs";

const drawing = (name) => new URL(`../../tests/drawings/${name}.pdf`, import.meta.url).pathname;
const j = JSON.stringify;
const add = (h) => h.run(`${h.id("dimension")}.requestSubmit()`);
const row = (h, n) => h.run(`document.querySelectorAll("#list .row")[${n}].click()`);
const groups = (h) => h.run(`[...document.querySelectorAll("#list .group")].map((e) => e.textContent)`);
const hidden = (h, id) => h.run(`${h.id(id)}.hidden`);
const answer = async (h, yes) => {
  await h.until(`${h.id("ask")}.open`, 5000);
  const text = await h.text("ask-text");
  await h.click(yes ? "ask-yes" : "ask-no");
  await sleep(100);
  return text;
};
const open = async (h, ...files) => {
  await h.choose(...files);
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
};
const again = async (h) => {
  await h.click("another");
  if (await h.run(`${h.id("ask")}.open`)) await h.click("ask-yes");
  await h.says("Drop your next drawing");
};

await test("read, looked at and confirmed", {}, async (h) => {
  await open(h, drawing("08-details"));
  await h.says("The page has read this drawing");
  assert.match(await h.text("reading-text"), /^9 sizes and notes read from the text of this PDF\. None is confirmed.*title block says 1:2 and millimeters, and 7 of 9 lengths \(all but [^)]+\) fit that: the scale is set\.$/);
  await h.picture("1-read");

  // As it comes out of the reader, nothing is confirmed.
  await h.click("to-3");
  assert.match(await h.text("summary"), /^9 dimensions, 9 still open:/);
  const raw = await h.save();
  assert.equal(raw.dimensions.length, 9);
  assert.ok(raw.dimensions.every((d) => d.confirmed === false && d.read_by.who === "reader" && d.confidence > 0), "the program confirms nothing");
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  assert.deepEqual(await groups(h), ["Look at these first (2)", "These fit or are notes, and are not confirmed yet (7)"]);
  const rows = await h.rows();
  for (const r of rows.slice(0, 2)) assert.match(r, /mm.*not confirmed|not confirmed.*mm/);
  assert.equal(rows.filter((r) => /not confirmed/.test(r)).length, 9);
  await h.picture("2-proposals");

  // All that fit, after a look: "Go back" confirms none, and the two of the detail are not among them.
  assert.equal(await h.text("confirm-all"), "Confirm all 7 that fit");
  await h.click("confirm-all");
  assert.match(await answer(h, false), /Have you looked at these 7 on the drawing\?.*3 x Ø12/);
  assert.equal((await groups(h)).length, 2);
  await h.click("confirm-all");
  await answer(h, true);
  await h.says("7 sizes confirmed. Now look at the others one by one.");
  assert.deepEqual(await groups(h), ["Look at these first (2)", "Confirmed (7)"]);
  assert.equal(await hidden(h, "confirm-all"), true);

  // One by one: the form says how sure the reader was and why it doubts; the first one and each next one open by themselves.
  assert.match(await h.text("doubt-text"), /The page read (8|14) here, and is not sure \(39 %\)\. The number does not fit the length of its line\. It fits the scale 2:1/);
  assert.equal(await h.text("add"), "Yes, this is right");
  await h.picture("3-doubt");
  await add(h);
  await h.says("Next: 2.");
  await add(h);
  await h.click("to-3");
  const saved = await h.save();
  assert.deepEqual(saved.dimensions.map((d) => [d.confirmed, d.read_by.who, d.corrected_from]), raw.dimensions.map(() => [true, "reader", null]));
});

await test("saved proposals are opened again", {}, async (h) => {
  await open(h, drawing("12-crowded"));
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  assert.equal((await h.rows()).length, 19);
  assert.match((await h.rows())[0], /6 x Ø6\.6 mm.*Does not fit: measures 6 mm/);
  await row(h, 0);
  await h.type("value", "Ø6");
  await add(h);
  await h.says("Next: 2.");
  await h.click("cancel");
  // A size that the person deletes does not come back.
  await row(h, 5);
  await h.click("delete");
  await answer(h, true);
  await h.click("to-3");
  const saved = await h.save();
  assert.equal(saved.dimensions.length, 18);
  assert.deepEqual([saved.dimensions[0].value, saved.dimensions[0].confirmed, saved.dimensions[0].corrected_from.value], [6, true, 6.6], "the corrected value wins");
  assert.equal(saved.dimensions.filter((d) => d.confirmed).length, 1);
  await again(h);
  const file = await h.file("work.json", Buffer.from(j(saved)));
  await open(h, drawing("12-crowded"), file);
  assert.equal((await h.rows()).length, 18, "nothing is added to a saved work");
  await h.click("to-3");
  assert.equal(await h.run(`dispatchEvent(new Event("beforeunload", { cancelable: true }))`), true, "opening changes nothing");

  // The same file with another page size or number of pages is damaged, also with the right hash (#10, 1).
  for (const change of [(d) => { d.page.width *= 1.01; d.page.height *= 1.01; }, (d) => { d.page.of = 2; }]) {
    await again(h);
    const bad = structuredClone(saved);
    change(bad.drawing);
    await h.choose(drawing("12-crowded"), await h.file("bad.json", Buffer.from(j(bad))));
    await h.says("Your saved work is damaged");
    assert.equal(await hidden(h, "work"), true);
    await h.click("without");
  }
});

await test("the scale is asked", {}, async (h) => {
  // Printed smaller: title block and lines do not agree, and no scale is set before the person says which.
  await open(h, drawing("07-printed-smaller"));
  assert.match(await h.text("reading-text"), /The title block says 1:1, but 6 of 6 lengths say something else.*Which one is right\?/);
  assert.match(await h.text("scale-now"), /not set yet/);
  await h.picture("differ");
  await h.click("use-words");
  await h.click("to-2");
  assert.equal(await hidden(h, "confirm-all"), true, "with the scale of the title block no length fits");
  await again(h);
  await open(h, drawing("07-printed-smaller"));
  await h.click("use-lines");
  await h.says("The scale is set.");
  await h.click("to-2");
  assert.equal(await h.text("confirm-all"), "Confirm all 6 that fit");

  // No scale and no unit: both are filled in, and the page says so (units.mjs).
  await again(h);
  await open(h, drawing("11-no-scale"));
  assert.match(await h.text("reading-text"), /No scale was found in the title block, but 4 of 5 lengths \(all but [^)]+\) agree with each other: the scale is set to fit them/);
  assert.equal(await hidden(h, "use-lines"), true);
  await h.click("to-2");
  assert.match((await h.rows())[0], /200 mm/, "the size that is not drawn true stands on top");
  assert.match((await h.rows())[0], /does not fit|not agree|measure/i);

  // An end of the scale is moved: it says so, and can be undone (#10, 5).
  await h.run(`document.querySelector('[data-step="1"]').click()`);
  const now = await h.text("scale-now");
  await h.click("to-3");
  const { from, to } = (await h.save()).drawing.scale;
  await h.run(`document.querySelector('[data-step="1"]').click()`);
  await h.click("change-scale");
  await (await h.dragTo(from, [from[0] + (to[0] - from[0]) / 4, from[1] + (to[1] - from[1]) / 4]))();
  await h.says("The scale has changed: you have moved an end of its length.");
  assert.notEqual(await h.text("scale-now"), now);
  await h.click("undo-scale");
  await h.says("The scale is as it was before.");
  assert.equal(await h.text("scale-now"), now);
});

// Words and lines that no program would draw so: a circle whose number has no sign, a number beside no line.
const LOOSE = `BT /F1 12 Tf 300 330 Td (20) Tj ET BT /F1 12 Tf 60 200 Td (33) Tj ET BT /F1 9 Tf 40 30 Td (NOTE: BORE 12.5 LATER) Tj ET
1 w 180 200 m 180 227.6 157.6 250 130 250 c 102.4 250 80 227.6 80 200 c 80 172.4 102.4 150 130 150 c 157.6 150 180 172.4 180 200 c S
165.36 235.36 m 256 326 l 296 334 m 256 326 l S 165.36 235.36 m 173.8 240.8 l 170.8 243.8 l f`;
const FONT = { resources: "/Font << /F1 4 0 R >>", more: ["<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"] };

await test("other readings, other texts and a place", {}, async (h) => {
  await open(h, await h.file("loose.pdf", pages(1, LOOSE, FONT)));
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  const rows = await h.rows();
  assert.equal(rows.length, 2, rows.join("\n"));
  const [loose, round] = [rows.findIndex((r) => /33 mm/.test(r)), rows.findIndex((r) => /20 mm/.test(r))];
  assert.match(rows[loose], /Not joined to a line of the drawing/);
  await h.picture("loose");

  // The line leads to a circle, but no sign says which size of it: the other reading is one press away.
  await row(h, round);
  assert.match(await h.text("doubt-text"), /no Ø or R stands before the number/);
  assert.deepEqual(await h.run(`[...document.querySelectorAll("#doubt-buttons button")].map((b) => b.textContent)`), ["R20"]);
  await h.picture("other-reading");
  await h.run(`document.querySelector("#doubt-buttons button").click()`);
  assert.match(await h.text("form-title"), /Radius/);
  await add(h);
  assert.ok((await h.rows()).some((r) => /R20 mm.*Radius.*Corrected/.test(r)), (await h.rows()).join("\n"));

  // The number without a line has opened by itself as the next one, and gets its place from the person.
  assert.equal(await h.run(`${h.id("value")}.value`), "33");
  assert.equal(await hidden(h, "place"), false);
  await h.click("place");
  await h.press([60, 150]);
  await h.press([60, 280]);
  await h.picture("place");
  await add(h);
  assert.ok(!(await h.rows()).some((r) => /Not joined/.test(r)), (await h.rows()).join("\n"));

  // A text that was no size becomes one.
  await h.run(`${h.id("others")}.open = true`);
  await h.run(`[...document.querySelectorAll("#others-list button")].find((b) => b.textContent.includes("BORE")).click()`);
  await h.says("This text is marked on the drawing.");
  await h.picture("other-text");
  await h.click("take");
  await h.press([100, 350]);
  await h.press([200, 350]);
  assert.match(await h.run(`${h.id("value")}.value`), /BORE 12\.5/);
  await h.type("value", "12.5");
  await add(h);
  assert.equal((await h.rows()).length, 3);

  // Changing only the tolerance is a correction, and giving a size up asks before its tolerance is lost (#10, 2).
  await h.run(`[...document.querySelectorAll("#list .row")].find((b) => b.innerText.includes("33 mm")).click()`);
  await h.type("tolerance", "±0.1 mm");
  await add(h);
  assert.ok((await h.rows()).some((r) => /33 mm ±0\.1.*Corrected: its tolerance/.test(r)), (await h.rows()).join("\n"));
  await h.run(`[...document.querySelectorAll("#list .row")].find((b) => b.innerText.includes("33 mm")).click()`);
  await h.click("unreadable");
  assert.match(await answer(h, false), /±0\.1/);
  await h.click("cancel");

  // The saved picture names the sizes that are not on the drawing (#10, 6).
  await h.run(`document.querySelector('[data-tool="absent"]').click()`);
  await h.type("name", "thickness of the plate");
  await h.click("unreadable");
  await h.click("to-3");
  await h.click("save-picture");
  const png = await h.downloaded(h.as("-marked.png"));
  assert.ok(png.readUInt32BE(20) / png.readUInt32BE(16) > 400 / 600 + 0.02, "there is a strip under the drawing");
});

// "It could also be" takes another number, also one of another kind: what the person has typed is asked about or stays.
await test("another reading keeps what was typed", {}, async (h) => {
  await open(h, await h.file("loose.pdf", pages(1, LOOSE, FONT)));
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  await row(h, (await h.rows()).findIndex((r) => /20 mm/.test(r)));
  const beside = { name: "hub", tolerance: "±0.2", count: "3", "in-view": "kind:top" };
  for (const [id, value] of Object.entries(beside)) await h.type(id, value);
  await h.run(`${h.id("doubtful")}.checked = true`);
  await h.type("value", "21");
  const form = async () => [await h.run(`${h.id("value")}.value`), Object.fromEntries(await Promise.all(Object.keys(beside).map(async (id) => [id, await h.run(`${h.id(id)}.value`)]))), await h.run(`${h.id("doubtful")}.checked`)];
  const other = () => h.run(`document.querySelector("#doubt-buttons button").click()`);
  await other();
  assert.match(await answer(h, false), /\(21\)/);
  assert.deepEqual(await form(), ["21", beside, true], "Go back keeps all of it");
  await other();
  await answer(h, true);
  assert.match(await h.text("form-title"), /Radius/);
  assert.deepEqual(await form(), ["R20", beside, true], "only the number is another one");
});

// A sign that the page did not read: who types it at a length makes the size a diameter (#126).
await test("a typed sign makes a length a diameter", {}, async (h) => {
  await open(h, await h.file("loose.pdf", pages(1, LOOSE, FONT)));
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  await row(h, (await h.rows()).findIndex((r) => /33 mm/.test(r)));
  assert.match(await h.text("form-title"), /Length/);
  await h.type("name", "hub");
  await h.type("value", "Ø33");
  await add(h);
  const rows = await h.rows();
  assert.equal(rows.length, 2, rows.join("\n"));
  assert.ok(rows.some((r) => /Ø33 mm.*Diameter/s.test(r) && /hub/.test(r)), rows.join("\n"));
});

await test("a drawing without text", {}, async (h) => {
  const by = async (name, bytes, says, others = true) => {
    await open(h, await h.file(name, bytes));
    await h.says(name.endsWith(".png") ? "The page cannot read the numbers in a picture" : "Turn the drawing upright, then set the scale.");
    assert.match(await h.text("reading-text"), says);
    assert.equal(await hidden(h, "by-hand"), true);
    await h.picture(name.replace(".", "-"));
    await h.run(`document.querySelector('[data-step="2"]').click()`);
    assert.deepEqual([await h.rows(), await hidden(h, "confirm-all"), await hidden(h, "others")], [[], true, others]);
    await again(h);
  };
  await by("scan.png", scan(3).bytes, /^This is a scan or a picture\. The page found no letters in it that it can read\. Mark the sizes by hand/);
  const image = ["/Type /XObject /Subtype /Image /Width 2 /Height 2 /ColorSpace /DeviceGray /BitsPerComponent 8", Buffer.from([250, 200, 230, 240])];
  const paper = "q 600 0 0 400 0 0 cm /I Do Q";
  const more = [FONT.more[0], image];
  const resources = "/Font << /F1 4 0 R >> /XObject << /I 5 0 R >>";
  await by("scan.pdf", pages(1, paper, { resources, more }), /^This is a scan or a picture\. The page found no letters/);
  // The invisible text that a scanner puts under the picture is a guess of another program: not read.
  await by("searchable.pdf", pages(1, `${paper} BT 3 Tr /F1 12 Tf 100 100 Td (120) Tj ET`, { resources, more }), /^This is a scan or a picture\. The page found no letters/);
  const strokes = Array.from({ length: 60 }, (_, i) => `${20 + i * 9} 100 m ${24 + i * 9} 112 l S`).join("\n");
  await by("letters-as-lines.pdf", pages(1, strokes, FONT), /^This is a scan or a picture\. The page found no (?:letters|size) in it/, false);
  // Far too much for one part: said, not tried for ever.
  const words = Array.from({ length: 6500 }, (_, i) => `1 0 0 1 ${(i * 31) % 590} ${(i * 17) % 390} Tm (${i}) Tj`).join("\n");
  await by("too-much.pdf", pages(1, `BT /F1 4 Tf ${words} ET`, FONT), /^This page holds far more lines or text than a drawing of one part/);
});

await test("a sharp picture that takes too long", {}, async (h) => {
  // The first sharp picture is never answered. The page gives the drawing a new worker and goes on (#10, 7).
  await h.send("Page.addScriptToEvaluateOnNewDocument", {
    source: `window.sharp = { lost: 0, done: 0 }; { const own = Worker; window.Worker = class extends own {
      constructor(...a) { super(...a); this.ids = new Set(); this.addEventListener("message", (e) => { if (this.ids.has(e.data?.id)) sharp.done += 1; }); }
      postMessage(m, ...rest) { if (m?.call === "detail") { if (sharp.hold) { sharp.lost += 1; return; } this.ids.add(m.id); } super.postMessage(m, ...rest); } }; }`,
  });
  await h.load();
  await h.example();
  await h.until("sharp.done > 0", 20_000).catch(() => {}); // the whole page may be sharp enough by itself
  await h.run("sharp.hold = true");
  for (let i = 0; i < 4; i += 1) await h.click("zoom-in");
  await h.until("sharp.lost > 0", 10_000);
  await sleep(21_000); // engine.js waits 20 s
  const before = await h.run("sharp.hold = false; sharp.done");
  await h.click("zoom-in");
  await h.until(`sharp.done > ${before}`, 20_000);
});

await test("the readings are put away", {}, async (h) => {
  await open(h, drawing("01-plate"));
  await h.click("by-hand");
  await h.says("Turn the drawing upright");
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  assert.deepEqual(await h.rows(), [], "all proposals are away");
  await h.run(`document.querySelector('[data-step="1"]').click()`);
  assert.match(await h.text("scale-now"), /not set yet/);
});
