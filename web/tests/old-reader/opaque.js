// What the reader of a PDF page does not look into (#88): its pictures, and filled shapes of many corners. Only their boxes are kept,
// each [x0, y0, x1, y1] in points of the page. Operators: pdf.js, ISO 32000-1. Original code.

const MOST = 2000; // boxes: a page with more has the rest in one

// The places of the pictures that this operator paints, each as the way of a square of 1 x 1; pdf.js puts equal and small ones together.
export function picturesAt(op, args, OPS) {
  const repeated = (m, at) => Array.from({ length: at.length >> 1 }, (_, i) => [...m, at[2 * i], at[2 * i + 1]]);
  if (op === OPS.paintImageXObjectRepeat) return repeated([args[1], 0, 0, args[2]], args[3]);
  if (op === OPS.paintImageMaskXObjectRepeat) return repeated(args.slice(1, 5), args[5]);
  if (op === OPS.paintImageMaskXObjectGroup) return args[0].map((o) => o.transform);
  if (op === OPS.paintInlineImageXObjectGroup) return args[1].map((o) => o.transform);
  return [OPS.paintImageXObject, OPS.paintInlineImageXObject, OPS.paintImageMaskXObject, OPS.paintSolidColorImageMask].includes(op) ? [[1, 0, 0, 1, 0, 0]] : [];
}

const both = (a, b) => [Math.min(a[0], b[0]), Math.min(a[1], b[1]), Math.max(a[2], b[2]), Math.max(a[3], b[3])];
// Do these two go on in each other, as the bands and the tiles of one picture do?
const goesOn = (a, b) => [0, 1].some((i) => Math.abs(a[i] - b[i]) < 1 && Math.abs(a[i + 2] - b[i + 2]) < 1 && a[1 - i] < b[3 - i] + 1 && b[1 - i] < a[3 - i] + 1);

export function addOpaque(list, box) {
  if (!(box[0] < box[2] && box[1] < box[3])) return;
  list.push(box);
  while (list.length > 1 && (list.length > MOST || goesOn(list.at(-2), list.at(-1)))) list.push(both(list.pop(), list.pop()));
}
