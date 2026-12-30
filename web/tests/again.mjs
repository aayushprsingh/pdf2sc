// A saved work that is opened again, and what the page says of the file (#54): a size that a program read then and that the
// page does not find on this drawing now says so, without the percentage of the old reading; and the file holds the lines
// of the drawing only where the page says that it does. Without a browser: the modules of the built page, made-up
// drawings and a stand-in for the elements. Usage: node web/tests/again.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";

const nothing = () => {};
const element = () => ({ classList: { toggle: nothing, add: nothing, remove: nothing, contains: () => false }, dataset: {}, textContent: "", replaceChildren: nothing, append: nothing, click: nothing });
const elements = {};
globalThis.document = { getElementById: (id) => (elements[id] ??= element()), createElement: element, querySelectorAll: () => [] };

const { app, from, H, propose, read, sheet } = await import("./sheet.mjs");
const { told } = await from("judge.js");
const { showDoubt } = await from("read-by.js");
const { showSave, startSave } = await from("save.js");

let [count, failed] = [0, 0];
function check(name, body) {
  count += 1;
  try {
    body();
  } catch (e) {
    failed += 1;
    console.error(`${name}: ${e.message.split("\n").slice(0, 8).join("\n   ")}`);
  }
}

const GONE = /does not read it on this drawing now/g;
const PERCENT = /\d+ %/;
// The row in the list and the box over the form.
function said(d) {
  showDoubt(d, nothing);
  return { row: told(d, app.work.drawing, app.reading).map(({ text }) => text).join(" | "), form: elements["doubt-text"].textContent };
}
// The work of a plate with a length of 60, opened again on the drawing `now`. `change`: what is another one in the work.
function again(now, change = nothing) {
  const { result } = read(now);
  const { work } = read(sheet("60"));
  const d = work.dimensions.find((x) => x.value === 60);
  change(d);
  propose(work, result, false);
  return d;
}
const without = () => sheet("Ø20", [], H); // the same plate, and no 60 on it

check("a size that is found again says how sure the page is", () => {
  const { row, form } = said(again(sheet("60")));
  assert.match(row, PERCENT);
  assert.match(form, PERCENT);
  assert.doesNotMatch(row + form, GONE);
});
for (const [name, change] of [
  ["that fits its line", nothing],
  ["that does not fit its line", (d) => { [d.text, d.value] = ["66", 66]; }],
  ["that was in doubt", (d) => { d.doubtful = true; }],
  ["with another reading", (d) => { d.other_readings = ["80"]; }],
  ["from a scan", (d) => { d.read_by.name = "pdf2sc scan reader 1"; }],
  ["from a scan, in doubt", (d) => { [d.read_by.name, d.confidence] = ["pdf2sc scan reader 1", 0.5]; }],
]) check(`a size ${name} and is not found again says so, once, and no old percentage`, () => {
  const { row, form } = said(again(without(), change));
  assert.equal(row.match(GONE)?.length, 1, row);
  assert.equal(form.match(GONE)?.length, 1, form);
  assert.doesNotMatch(row, PERCENT);
  assert.doesNotMatch(form, PERCENT);
});
check("what does not fit is still said", () => {
  assert.match(said(again(without(), (d) => { [d.text, d.value] = ["66", 66]; })).row, /Does not fit: measures 60 mm/);
});
check("a page that could not be read says it too", () => {
  const d = again(without());
  propose(app.work, { state: "no text", sizes: [], others: [], tell: [], scale: { state: "none" } }, false);
  const { row, form } = said(d);
  assert.match(row, GONE);
  assert.doesNotMatch(row + form, PERCENT);
});
check("a confirmed size, one by hand and one of another program stay as they are", () => {
  assert.equal(said(again(without(), (d) => { d.confirmed = true; })).row, "");
  assert.doesNotMatch(said(again(without(), (d) => { Object.assign(d, { read_by: { who: "person", name: null }, confidence: null }); })).row, GONE);
  assert.match(said(again(without(), (d) => { d.read_by.name = "another reader"; })).form, PERCENT); // its own number, and not an old one of the page
});

const HOLDS = /^The file holds the lines of your drawing/;
const LACKS = /^The file does not hold the lines of your drawing/;
check("the file holds the lines only while the box is ticked", () => {
  const { work } = read(sheet("60"));
  const lines = [{ width: 1, dash: "none", lines: [[1, 1, 2, 2]], arcs: [] }];
  work.drawing.lines = lines;
  app.file = { name: "a.pdf" };
  startSave(nothing);
  showSave();
  const [box, note] = [elements["keep-lines"], () => elements["lines-note"].textContent];
  assert.equal(box.checked, true);
  assert.match(note(), HOLDS);
  for (const [on, words] of [[false, LACKS], [true, HOLDS], [false, LACKS]]) {
    box.checked = on;
    box.onchange();
    assert.equal(Boolean(work.drawing.lines), on);
    assert.match(note(), words);
    if (!on) assert.doesNotMatch(note(), HOLDS);
  }
  // Opened again, a work whose lines were taken out says so at once.
  app.reading.result.lines = lines;
  showSave();
  assert.equal(box.checked, false);
  assert.match(note(), LACKS);
});

if (failed) {
  console.error(`${failed} of ${count} failed`);
  process.exit(1);
}
console.log(`a work that is opened again, and what is said of the file: ${count} checks ok`);
