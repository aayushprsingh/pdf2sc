// A page of a book (#50, #134): the drawing is one picture, and the words around it are text. Its page number is no size of the
// drawing, so the picture is read as a scan. A sheet that says its sizes as text keeps them, also with a picture on it.
// Usage: node web/tests/scan-book.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { pages } from "./files.mjs";
import { begin } from "./hands.mjs";
import { painter } from "./scan-hands.mjs";

const FONT = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>";
const text = (x, y, words) => `BT /F1 9 Tf ${x} ${y} Td (${words}) Tj ET`;
const { paint, end } = await painter("scan-book");
const plate = await paint(new URL("../../tests/drawings/01-plate.pdf", import.meta.url).pathname, "pdf", 300);
await end();
const image = [`/Type /XObject /Subtype /Image /Width ${plate.w} /Height ${plate.h} /ColorSpace /DeviceGray /BitsPerComponent 8`, Buffer.from(plate.g)];
// The sheet is `wide` points wide on a page of 900 x 1200.
// `under`: words that the picture covers; `note`: a comment on the page.
const sheet = (wide, words, { under = [], note } = {}) => pages(1, [...under, `q ${wide} 0 0 ${(wide * plate.h) / plate.w} 30 450 cm /I Do Q`, ...words].join("\n"), {
  box: "0 0 900 1200", resources: "/Font << /F1 4 0 R >> /XObject << /I 5 0 R >>", more: [FONT, image, ...(note ? [note] : [])], page: note ? "/Annots [6 0 R]" : "",
});
const page = (wide, ...more) => sheet(wide, more);

// The words of the plate for its large hole, under the picture where it shows them.
const k = 840 / 842;
const under = (x, y, words) => `BT /F1 ${10 * k} Tf ${30 + x * k} ${450 + y * k} Td (${words}) Tj ET`;
const UNDER = under(435.6, 374, "\\33032 H7");

// A second view as lines, whose size stands at its line.
const own = ["1 w 500 60 200 100 re S 500 200 m 700 200 l S 500 165 m 500 205 l S 700 165 m 700 205 l S",
  ...[[500, 9], [700, -9]].map(([x, d]) => `${x} 200 m ${x + d} 201.6 l ${x + d} 198.4 l f`), text(590, 204, "200")];

const h = await begin("scan-book");
const read = async (name, bytes) => {
  await h.load();
  await h.choose(await h.file(`${name}.pdf`, bytes));
  await h.until(`${h.id("way")}.open || (!${h.id("work")}.hidden && !${h.id("view")}.inert)`, 130_000);
  assert.equal(await h.run(`${h.id("way")}.open`), false, `${name}: read as a scan, and the page asks for the way up`);
  const says = `${await h.text("reading-text")} ${await h.text("reading")}`;
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  return { says, rows: await h.rows(), others: await h.run(`[...document.querySelectorAll("#others-list li, #others-list button")].map((e) => e.textContent)`) };
};
const SIZES = ["80 mm", "50 mm", "15 mm", "100 mm", "130 mm"];
const CAPTION = "A plate for the first lesson";
// `number`: the one of the page, near its foot. The other one stands beside the caption, far from each line too.
for (const [name, words] of [["number", [text(60, 420, CAPTION), text(440, 40, "17")]], ["caption", [text(60, 420, CAPTION)]], ["numbers", [text(60, 420, CAPTION), text(440, 40, "17"), text(700, 420, "4.2")]],
  ["rule", [text(60, 420, CAPTION), text(440, 40, "17"), "1 w 60 52 m 840 52 l S"]]]) {
  const { says, rows, others } = await read(name, page(840, ...words));
  assert.match(says, /sizes and notes read from this scan/, name);
  assert.doesNotMatch(says, /is not read/, `${name}: the picture was read`);
  for (const size of SIZES) assert.ok(rows.some((r) => r.includes(size)), `${name}, ${size}: ${rows.join("; ")}`);
  assert.ok(rows.every((r) => /Read from a scan, not confirmed/.test(r)), `${name}: ${rows.join("; ")}`);
  assert.ok(!rows.some((r) => /\b(17|4\.2) mm/.test(r)), `${name}: a number of the page is a size: ${rows.join("; ")}`);
  // Each text of the file stands in the list, and only once.
  for (const said of [CAPTION, ...(words.length > 1 ? ["17"] : [])]) assert.equal(others.filter((t) => t.includes(said)).length, 1, `${name}, ${said}: ${others.join("; ")}`);
  assert.ok(!others.some((t) => t !== CAPTION && /plate for|first ?lesson/.test(t)), `${name}: read twice: ${others.join("; ")}`);
}
// A picture beside a view whose sizes are text: they stay, and the page says that it did not read the picture.
const kept = await read("own", page(400, ...own, text(440, 40, "17")));
assert.match(kept.says, /read from the text of this PDF/);
assert.match(kept.says, /What stands in a picture on the page is not read \(1\)\./);
assert.ok(kept.rows.some((r) => r.includes("200")), kept.rows.join("; "));
// So do sizes whose arrows have a form that the page does not know, here a small box: something is drawn at the ends of their line.
const open = [own[0], ...[500, 700].map((x) => `${x - 3} 197 6 6 re S`), text(590, 204, "200")];
const loose = await read("open", page(400, ...open, text(440, 40, "17")));
assert.match(loose.says, /read from the text of this PDF/);
assert.ok(loose.rows.some((r) => /200 mm.*Not joined to a line/.test(r)), loose.rows.join("; "));

// What the file says as text wins over what the picture is read as, and stands in one list only: a note, and a size at its line,
// here one that the picture covers and that is read from it with a digit less.
const plain = await read("plain", page(840));
assert.ok(plain.rows.some((r) => r.includes("Ø2 mm")), `the picture is read right now, so this proves nothing: ${plain.rows.join("; ")}`);
const words = await read("words", sheet(840, [text(700, 420, "4X M6")], { under: [UNDER] }));
const once = (what, where, n = 1) => assert.equal(where.filter((t) => t.includes(what)).length, n, `${what}: ${where.join("; ")}`);
once("4X M6", words.rows);
once("4X M6", words.others, 0);
once("Ø32 mm", words.rows);
once("Ø32", words.others, 0);
once("Ø2 mm", words.rows, 0);
assert.ok(words.rows.some((r) => /Ø32 mm Diameter: H7.*In the picture this was read as Ø2\. The text of the file here is: Ø32\./.test(r)), words.rows.join("; "));

// A sign that is read as a digit: the picture shows 130 and 15 where the file says Ø30 and R5. The line was found for a length, so the
// size of the file stands in the list without one. A sign that only the picture has takes no line away: 4x Ø9, and 4x 9 in the file.
const signs = await read("signs", sheet(840, [], { under: [under(305.9, 141, "\\33030"), under(145.7, 171, "R5"), under(520.4, 433.8, "4x 9")] }));
for (const [was, is] of [["130", "Ø30"], ["15", "R5"]]) {
  once(`${was} mm`, plain.rows);
  once(`${was} mm`, signs.rows, 0);
  once(`${is} mm`, signs.rows);
  once(is, signs.others, 0);
  assert.ok(signs.rows.some((r) => r.includes(`${is} mm`) && /Not joined to a line/.test(r) && r.includes(`In the picture this was read as ${was}. The text of the file here is: ${is}.`)), signs.rows.join("; "));
}
assert.ok(signs.rows.some((r) => r.includes("Ø9 mm") && !/Not joined to a line/.test(r)), signs.rows.join("; "));
once("4x 9", signs.others, 0);
assert.equal(signs.rows.length, plain.rows.length, signs.rows.join("; "));

// A comment around the whole view takes nothing away.
const comment = "<< /Type /Annot /Subtype /Square /F 4 /Border [0 0 0] /Rect [10 380 890 1190] /Contents (look here) >>";
const framed = await read("comment", sheet(840, [], { note: comment }));
assert.deepEqual(framed.rows, plain.rows);
assert.deepEqual(framed.others.filter((t) => !t.includes("look here")), plain.others);
await h.end();
console.log("A page of a book: ok");
process.exit(0); // the core keeps a handle open
