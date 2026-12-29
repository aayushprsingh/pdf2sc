// Counts what the reader of scans reads right and wrong, against sizes that are known (#4, #5, #6). Each size from a scan
// is marked for a look; here is also counted whether the page gave a reason of its own for it. Original code.

const away = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]);
const same = (a, b) => Math.abs((a ?? Infinity) - (b ?? Infinity)) < 1e-6 || (a ?? null) === (b ?? null);

export const zero = () => ({ sizes: 0, right: 0, rightDoubt: 0, loose: 0, wrongDoubt: 0, wrongBare: 0, silent: 0, missed: 0, told: 0, invented: 0, inventedBare: 0, seen: 0 });
export const add = (a, b) => Object.fromEntries(Object.keys(a).map((k) => [k, a[k] + b[k]]));

// Is a number wrong: kind, value, tolerance, count? A size that is read right and joined to nothing is not wrong.
export function wrongIn(t, g) {
  if (t.kind === "note" || g.kind === "note") return t.kind === g.kind ? "" : "kind";
  if (g.value === null) return "no value";
  if (!same(g.value, t.value)) return "value";
  if (g.kind !== t.kind) return "kind";
  const [upper, lower] = t.tolerance ?? [0, 0];
  if (t.unclear !== "tolerance" && (!same(g.tolerance?.upper ?? 0, upper) || !same(g.tolerance?.lower ?? 0, lower))) return "tolerance";
  return g.count === t.count ? "" : "count";
}

// Could "Confirm all that fit" take it? Or is there no word that says to look? This must never happen, but for a size that
// stands there in two units, that its line settles, and that is right (docs/decisions/163-pictures.md).
const unmarked = (g) => !g.look || !g.scan || g.sure >= 0.8;
const isTwice = (g) => g.two?.state === "agree" && g.fits === true && !g.doubt;

// `at`: from a place of the truth to the place on this scan. `near`: how far a number may stand from it.
export function count(truth, got, at, near, tell = () => {}) {
  const n = zero();
  n.sizes = truth.length;
  const show = (g) => `${g.count > 1 ? `${g.count}x ` : ""}${g.kind} ${g.text ?? g.value ?? g.about}${g.tolerance ? ` ${JSON.stringify(g.tolerance)}` : ""}${g.words ? ` (${g.words})` : ""}`;
  const pairs = truth.flatMap((t) => got.sizes.map((g) => ({ t, g, d: away(at(t.at), g.at), bad: wrongIn(t, g) }))).filter(({ d }) => d < near);
  pairs.sort((a, b) => Boolean(a.bad) - Boolean(b.bad) || a.d - b.d);
  const [seen, used] = [new Set(), new Set()];
  for (const { t, g, bad } of pairs) {
    if (seen.has(t) || used.has(g)) continue;
    seen.add(t);
    used.add(g);
    if (unmarked(g) && (bad || !isTwice(g))) n.silent += 1;
    if (!bad) {
      if (g.kind !== "note" && !g.points.length) tell(`loose | ${show(g)} | ${g.hints.join(" ")}`);
      n[g.doubt ? "rightDoubt" : "right"] += 1;
      if (g.kind !== "note" && !g.points.length) n.loose += 1;
    } else {
      n[g.doubt ? "wrongDoubt" : "wrongBare"] += 1;
      if (g.others.some((o) => Math.abs(Number(o.replace(/[^\d.]/g, "")) - t.value) < 1e-6)) n.seen += 1;
      tell(`${bad}${g.doubt ? "" : " NO REASON"} | ${show(g)} | is ${show(t)} | also ${g.others.join(", ")} | ${g.hints.join(" ")}`);
    }
  }
  for (const t of truth) if (!seen.has(t)) {
    n.missed += 1;
    // Its place is told: a text that was not taken, or a line without a number.
    const [x, y] = at(t.at);
    const hit = got.others.find(({ box }) => box.some((p) => away(p, [x, y]) < near) || away([(box[0][0] + box[2][0]) / 2, (box[0][1] + box[2][1]) / 2], [x, y]) < near);
    if (hit) n.told += 1;
    tell(`missed${hit ? ` (told: ${hit.why} ${hit.text})` : ""} | ${show(t)}`);
  }
  for (const g of got.sizes) if (!used.has(g)) {
    if (unmarked(g)) n.silent += 1;
    n[g.doubt ? "invented" : "inventedBare"] += 1;
    tell(`invented${g.doubt ? "" : " NO REASON"} | ${show(g)} | ${g.hints.join(" ")}`);
  }
  return n;
}

export const HEAD = `| | Sizes | Right | Right, with a doubt | of both: not joined to a line | Wrong, with a doubt | of these: the right one shown beside it | Wrong, no doubt of its own | Missed | of these: the place is told | Invented, with a doubt | Invented, no doubt of its own | Without any mark |\n${"|---".repeat(13)}|`;
export const row = (name, n) => `| ${[name, n.sizes, n.right, n.rightDoubt, n.loose, n.wrongDoubt, n.seen, n.wrongBare, n.missed, n.told, n.invented, n.inventedBare, n.silent].join(" | ")} |`;
