// What the reader assumed about the whole sheet, because no word on it says it (#303): the projection from a symbol, one of two units,
// a mark that is no hole, rows of a table without a circle. It is in the work, so the rules, the plugin and the design say it too.
// Why so: docs/decisions/303-assumed-about-the-sheet.md. Original code.

function put(drawing, all) {
  if (all.length) drawing.assumed = all;
  else delete drawing.assumed;
}

// For a new work, or one that goes over to another drawing. The unit is filled in before.
export function fillAssumed({ drawing }, result) {
  put(drawing, (result?.assumed ?? []).filter(({ about }) => about !== "unit" || drawing.unit_from === "drawing"));
}

// The person has said it: then nothing is assumed about it any more.
export function chosen({ drawing }, about) {
  put(drawing, (drawing.assumed ?? []).filter((a) => a.about !== about));
}
