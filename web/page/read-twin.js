// A number between two places that are equally long, on one straight line, when only one of them has a number (#78): it fits both,
// so its length does not say which one it belongs to. It goes by the lines and the arrows alone. Original code.

const SLIP = 0.7; // points: so far beside its line an arrow is still on it (pairsOf in read-lines.js)

const across = (d, [x, y]) => Math.abs(d.way[0] * (y - d.p[1]) - d.way[1] * (x - d.p[0]));
const along = (d, [x, y]) => d.way[0] * (x - d.p[0]) + d.way[1] * (y - d.p[1]);

// How far `o` is from `d` on the same straight line; null when it is not on it, or lies over it.
function beside(d, o) {
  if (across(d, o.p) > SLIP || across(d, o.q) > SLIP) return null;
  const [from, to] = [along(d, o.p), along(d, o.q)].sort((a, b) => a - b);
  const far = Math.max(from - d.long, -to);
  return far > -SLIP ? far : null;
}

// Marks what was joined to one of two such places (`twin`). A number in the gap of its line stands where only its own can stand.
export function twins(pairs, done, fits) {
  const has = new Set([...done].filter(([item, { place }]) => place.pair && fits(item, place.pair)).map(([, { place }]) => place.pair));
  for (const [item, got] of done) {
    const d = got.place.pair;
    if (!d || d.gap || !has.has(d)) continue;
    got.twin = pairs.some((o) => o !== d && !has.has(o) && fits(item, o) && (beside(d, o) ?? Infinity) < 2 * d.long);
  }
}
