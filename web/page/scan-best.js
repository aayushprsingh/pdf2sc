// Two readings of one clean picture (#163): with its lines cut out of the letters, and as a scan. Each sees sizes that the
// other one misses. The better one stays, and gets what the other one has more or reads better. Original code.

import { boxOf } from "./read-near.js";

const SAME = 0.02; // so far apart two scales are still one
const CLEAR = 0.45; // a bare number that stands at no line is taken from the other reading only when it is so sure

// How well the sizes of a reading fit the drawing. One that does not know the way up is worth less than one that does.
const worthOf = ({ state, sizes }) => (state === "read" ? 1 : state === "way" ? 0.5 : 0) + sizes.reduce((n, s) => n + (s.fits ? 2 : s.fits === false ? -1 : s.points.length ? 1 : 0), 0);

// Do these two stand at one place? More than a third of the smaller one lies in the other.
export function meet(a, b) {
  const [p, q] = [boxOf(a.box), boxOf(b.box)];
  const [w, h] = [0, 1].map((i) => Math.min(p[i + 2], q[i + 2]) - Math.max(p[i], q[i]));
  const area = ([x0, y0, x1, y1]) => (x1 - x0) * (y1 - y0);
  return w > 0 && h > 0 && 3 * w * h > Math.min(area(p), area(q));
}

// At one place the size that fits its line goes before one that does not, and then the one that was read more clearly.
const isBetter = (s, o) => (o.fits ? false : s.fits || s.sure > o.sure);

// The reading that stays, with what the other one has more. When both are worth the same it is the second.
export function bestOf(one, two) {
  const first = worthOf(one) > worthOf(two);
  const [read, other] = first ? [one, two] : [two, one];
  const [a, b] = [read, other].map(({ scale }) => scale.perPoint);
  if (read.state !== "read" || other.state !== "read" || read.turn !== other.turn || !a || !b || Math.abs(a / b - 1) > SAME) return read;
  const more = other.sizes.filter((s) => s.kind !== "note" && !read.sizes.some((o) => meet(s, o) && !isBetter(s, o)) && (s.fits || s.points.length || s.kind !== "length" || s.sure > CLEAR));
  const gone = (x) => x.box?.length && more.some((s) => meet(s, x));
  return { ...read, sizes: [...read.sizes.filter((s) => !gone(s)), ...more], others: read.others.filter((o) => o.why === "line" || !gone(o)) };
}
