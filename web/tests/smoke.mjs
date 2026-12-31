// The whole work with a mouse in headless Chrome (#2, #3): straighten, scale, every kind of dimension, the
// list and the marks, zoom and turn, save, open, the same again; and that nothing can be sent.
// Usage: node web/tests/smoke.mjs <built page> <folder for pictures and downloads> [chrome]
// Original code, no packages.

import assert from "node:assert/strict";
import { readFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { read } from "../../format/check.js";
import { plate, sleep, test } from "./hands.mjs";

const schema = async (n) => JSON.parse(await readFile(new URL(`../../format/pdf2sc-${n}.schema.json`, import.meta.url), "utf8"));
const schemas = { 1: await schema(1), 2: await schema(2) };
const near = (a, b, by) => assert.ok(Math.abs(a - b) <= by, `${a} is not ${b}`);
const round = (x, y, r) => [20, 140, 260].map((a) => plate(x + r * Math.cos((a * Math.PI) / 180), y + r * Math.sin((a * Math.PI) / 180)));

await test("the whole work with a mouse", {}, async (h) => {
  const { run, click, type, press, says, text, rows, picture } = h;
  assert.match(await run(`document.querySelector(".today").textContent`), /reads its sizes by itself, asks for what is missing, and saves the part for SolidCraft\. You compare/);
  assert.equal(await run(`document.querySelector("h1").textContent`), "pdf2sc Mark and check the sizes on a shop drawing");
  assert.match(await text("version"), /^pdf2sc, commit [0-9a-f]{12}$/);
  const notice = () => run(`document.querySelector(".wip").offsetHeight`);
  assert.match(await run(`document.querySelector(".wip").textContent`), /^Work in progress: not ready for real work yet/);
  assert.ok((await notice()) > 0, "the notice is not seen at the start");
  await picture("1-start");
  await h.example();
  assert.equal(await notice(), 0, "the notice takes room from the drawing");

  // Step 1. The drawing lies 1.2 degrees askew.
  await click("straighten");
  await press(plate(10, 0));
  await press(plate(110, 0));
  await says("Straightened");
  near(await run(`${h.id("turn")}.valueAsNumber`), -1.2, 0.35); // a pixel of the mouse on 100 mm
  await click("set-scale");
  await says("Press one end of the length. (1 of 2)");
  await press(plate(0, 40));
  await press(plate(120, 40));
  await type("distance", "120");
  await click("to-2"); // leaving is allowed at any time; what was half done is gone only after a yes
  await click("ask-yes");
  await h.until(`!${h.id("step-2")}.hidden`);
  await run(`document.querySelector('[data-step="1"]').click()`);
  assert.equal(await run(`${h.id("scale-form")}.hidden`), true);
  await click("set-scale");
  await press(plate(0, 40));
  await press(plate(120, 40));
  await type("distance", "120");
  assert.equal(await text("unit-why"), "From the drawing.");
  await run(`${h.id("scale-form")}.requestSubmit()`);
  await says("The scale is set.");
  assert.match(await text("scale-now"), /marked length is 120 mm/);
  await picture("2-scale");
  await click("to-2");

  // Step 2: each kind.
  const tool = (name) => run(`document.querySelector('[data-tool="${name}"]').click()`);
  const add = () => run(`${h.id("dimension")}.requestSubmit()`);
  await tool("length");
  await press(plate(15, 65));
  await press(plate(105, 65));
  await type("value", "90");
  assert.match(await text("measured"), /That fits\./);
  await type("name", "hole distance");
  await type("tolerance", "+0.1 -0.05");
  await add();
  await says("Added 1: Length 90 mm.");

  await tool("diameter");
  for (const p of round(60, 40, 15)) await press(p);
  await type("value", "Ø 30");
  assert.match(await text("measured"), /measure (29|30)(\.\d+)? mm\. That fits/);
  await add();

  await tool("radius");
  for (const a of [5, 45, 85]) await press(plate(112 + 8 * Math.cos((a * Math.PI) / 180), 72 + 8 * Math.sin((a * Math.PI) / 180)));
  await type("value", "R8");
  await add();

  await tool("angle");
  await press(plate(100, 40));
  await press(plate(60, 40));
  await press(plate(60, 75));
  await type("value", "90°");
  assert.match(await text("measured"), /measure (89|90)(\.\d+)?°\. That fits/);
  await add();

  await tool("note");
  await press(plate(-25, -50));
  await add();
  assert.match(await text("form-error"), /Type what the note says/);
  await type("note", "BREAK SHARP EDGES <img src=x onerror=window.injected=1>");
  await run(`${h.id("about")}.value = "other"`);
  await add();

  // A number that does not fit, one that nobody can read, one that is not on the drawing, one in doubt.
  await tool("length");
  await press(plate(0, 0));
  await press(plate(0, 80));
  await type("value", "1,250");
  await add();
  assert.match(await text("form-error"), /Write 1\.250 or 1250/);
  await type("value", "60");
  assert.match(await text("measured"), /measure (79|80)(\.\d+)? mm\. That does not fit 60/);
  await picture("3-does-not-fit");
  await add();
  await says("Does not fit");
  await tool("diameter");
  for (const p of round(15, 15, 4.5)) await press(p);
  await type("count", "4");
  await run(`${h.id("in-view")}.value = "kind:front"`);
  await click("unreadable");
  await tool("absent");
  await click("unreadable");
  assert.match(await text("form-error"), /Type what this size is/);
  await type("name", "plate thickness");
  await click("unreadable");
  await tool("length");
  await press(plate(0, 80));
  await press(plate(15, 80));
  await type("value", "15");
  await run(`${h.id("doubtful")}.click()`);
  await add();
  let list = await rows();
  assert.equal(list.length, 9);
  assert.match(list[0], /^1 90 mm \+0\.1 -0\.05 Length: hole distance The part is built with 90 mm, as written\. That is not the middle of its limits 89\.95 mm and 90\.1 mm\.$/);
  assert.match(list[1], /^2 Ø30 mm Diameter$/);
  assert.match(list[5], /^6 60 mm Length ≠ ?Does not fit: measures (79|80)/);
  assert.match(list[6], /^7 \? Diameter ! ?No value$/);
  assert.match(list[7], /Missing on the drawing/);
  assert.match(list[8], /\? ?Not sure/);
  assert.equal(await run("window.injected"), undefined, "a note stays text");
  assert.equal(await run("document.querySelectorAll('img').length"), 0);

  // A press on a row shows the place; a press on the place shows the row. A correction is kept.
  const chosen = () => run(`document.querySelector('#list [aria-pressed="true"]')?.dataset.id ?? null`);
  await run(`document.querySelectorAll("#list .row")[5].click()`);
  await h.still();
  const mark = await h.color(plate(0, 7)); // near an end: its middle is left free for the number
  assert.ok(mark[0] < 160 && mark[1] < 80, `the chosen mark is brown, or purple under a dash, not ${mark}`);
  await type("value", "80");
  await add();
  assert.match((await rows())[5], /^6 80 mm Length ✎ ?Corrected, was 60$/);
  await press(plate(60 + 15 * Math.cos(2.4), 40 + 15 * Math.sin(2.4)));
  assert.equal(await chosen(), "d2");
  await picture("4-marks");
  await click("move");
  const release = await h.dragTo(round(60, 40, 15)[0], plate(60 + 15, 40));
  await picture("5-magnifier");
  await release();
  assert.match(await text("measured"), /That fits/);
  await click("move"); // done; the point was moved, so the page asks
  await run(`${h.id("view")}.focus()`);
  await h.key("Escape");
  await click("ask-yes");
  await h.until(`${h.id("dimension")}.hidden`);

  // The marks stay in place when the drawing is zoomed, moved and turned: the same points of the page,
  // and on the screen a mark still lies on its line.
  const before = await rows();
  const onMark = async (where) => {
    const [r, g, b] = await h.color(plate(...where));
    assert.ok(b > 150 && r < 90 && g < 140, `the mark at ${where} is blue, not ${[r, g, b]}`);
  };
  await onMark([40, 65]);
  await h.wheel(plate(40, 65), -400);
  await onMark([40, 65]);
  await picture("6-zoomed");
  await run(`document.querySelector('[data-step="1"]').click()`);
  await click("turn-right");
  await onMark([40, 65]);
  await h.wheel(plate(40, 65), -300);
  await onMark([40, 65]);
  await click("zoom-fit");
  await picture("7-turned");
  await click("turn-left");
  await onMark([40, 65]);
  await run(`document.querySelector('[data-step="2"]').click()`);
  assert.deepEqual(await rows(), before);
  await type("part_name", "Cover plate");

  // Step 3: save, open, the same again.
  await click("to-3");
  assert.match(await text("summary"), /^9 dimensions, 3 still open:/);
  assert.equal(await run(`${h.id("open-list")}.children.length`), 3);
  await picture("8-save");
  const first = await h.save();
  const checked = read(await readFile(join(h.out, h.as())), schemas);
  assert.equal(checked.problems, undefined);
  assert.equal(first.drawing.file_name, null, "no file name unless the person wants it");
  assert.deepEqual(first.dimensions[5].corrected_from, { text: "60", value: 60 });
  assert.equal(first.dimensions[6].count, 4);
  assert.equal(new Set(first.dimensions.map((d) => d.key)).size, 9, "each mark has a key of its own");
  assert.equal(first.drawing.views[0].kind, "front");
  assert.equal(first.drawing.title_block.part_name, "Cover plate");
  first.dimensions[0].points.forEach((p, i) => {
    const [x, y] = plate([15, 105][i], 65);
    near(p[0], x, 1.5);
    near(p[1], y, 1.5);
  });
  await click("save-picture");
  const png = await h.downloaded(h.as("-marked.png"));
  assert.deepEqual([...png.subarray(1, 4)], [0x50, 0x4e, 0x47]);

  const [work, drawing] = [join(h.out, h.as()), h.askew];
  await h.load();
  await h.choose(work);
  await says("Now drop its drawing here too.");
  await h.choose(drawing);
  await says("Choose what you want to mark.");
  assert.deepEqual(await rows(), before, "the same list");
  await onMark([40, 65]);
  await click("to-3");
  await run(`${h.id("keep-name")}.click()`);
  const named = await h.save("askew.pdf2sc.json");
  assert.equal(named.drawing.file_name, "askew.pdf");
  named.drawing.file_name = null;
  assert.deepEqual(named, first, "saved, opened and saved again: the same");

  // Both at once, and then the page's lock: a request to another site or to our own is refused, also
  // from a worker such as the one that reads the drawing.
  await h.load();
  await h.choose(work, drawing);
  await says("Choose what you want to mark.");
  assert.equal((await rows()).length, 9);

  // A changed mark keeps its key. A deleted one leaves its id to the next mark, but never its key.
  const again = async () => {
    await run(`document.querySelector('[data-step="3"]').click()`);
    await rm(work, { force: true });
    const { dimensions } = await h.save();
    await run(`document.querySelector('[data-step="2"]').click()`);
    return dimensions;
  };
  const open = (i) => run(`document.querySelectorAll("#list .row")[${i}].click()`);
  await open(0);
  await type("name", "distance of the holes");
  await add();
  await open(8);
  await click("delete");
  await click("ask-yes");
  await says("is deleted");
  await tool("length");
  await press(plate(0, 0));
  await press(plate(120, 0));
  await type("value", "120");
  await add();
  const now = await again();
  assert.deepEqual([now[0].name, now[0].key], ["distance of the holes", first.dimensions[0].key]);
  assert.equal(now[8].id, first.dimensions[8].id);
  assert.notEqual(now[8].key, first.dimensions[8].key, "a new mark is not taken for the deleted one");

  // A work from before the key was added opens, and has keys when it is saved again.
  for (const d of named.dimensions) delete d.key;
  const older = await h.file("older.pdf2sc.json", JSON.stringify(named));
  await h.load();
  await h.choose(older, drawing);
  await says("Choose what you want to mark.");
  assert.equal(new Set((await again()).map((d) => d.key)).size, 9);
  await sleep(500);
  await h.quiet();
  const sent = h.requests.length;
  for (const url of ["https://example.invalid/", h.site.url]) await assert.rejects(run(`fetch(${JSON.stringify(url)})`));
  const fromWorker = await run(`new Promise((done) => {
    const w = new Worker(URL.createObjectURL(new Blob(["fetch(" + JSON.stringify(${JSON.stringify(h.site.url)}) + ").then(() => postMessage('sent'), () => postMessage('refused'))"], { type: "text/javascript" })));
    w.onmessage = (e) => done(e.data);
  })`);
  assert.equal(fromWorker, "refused");
  assert.match((await run("window.blocked")).join(), /connect-src https:\/\/example\.invalid/);
  assert.equal(h.requests.length, sent, "nothing arrived at the server");
  await run("window.blocked.length = 0");
  h.events.length = 0; // the refusals above are errors in the log
});
