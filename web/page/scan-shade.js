// Takes the shaded picture view out of a screenshot before it is read (#163): it is no view of the part, and its edges
// belong to no size. It is known by its fill: areas of an even grey, in more than one tone, that hang together with their
// edges. A picture with sizes of its own around it stays, for then it is the drawing. Original code.

const STEP = 3; // so far apart are two pixels of one even tone
const SMALLEST = 40; // pixels: a smaller filled thing is a letter or an arrow
const SOFT = 0.65; // of the ink is grey when a program painted it: 0.71 and more, on scans of paper 0.47 and less
const CALM = 0.002; // of a picture can be specks when its lines are too thick for that; on the scans that we have it was 0.003 or more
const LETTERS = 6; // so many pieces as small as letters at a picture say that sizes stand there

// The paper of a picture that a program made: the one grey that more than half of it has; null: a scan or a photo. A scan can
// have one even white too, when it was cleaned. But a program paints the edges of thin lines and letters grey, and a scanner
// leaves mostly dark ink, and specks that are nearly as light as the paper.
export function paperOf({ g }) {
  const seen = new Uint32Array(256);
  for (let i = 0; i < g.length; i += 1) seen[g[i]] += 1;
  const most = seen.indexOf(Math.max(...seen));
  if (most <= 200 || seen[most] <= 0.6 * g.length) return null;
  const sum = (from, to) => seen.subarray(from, to).reduce((n, v) => n + v, 0);
  const specks = g.length - seen[most] - sum(0, most - 12);
  return sum(30, most - 12) > SOFT * sum(0, most - 12) || specks < CALM * g.length ? most : null;
}

// What is no paper and hangs together: [{x0, y0, x1, y1, n, fill, tones, at: the pixels}].
function blots({ w, h, g }, paper) {
  const on = (i) => Math.abs(g[i] - paper) > 12;
  const even = (i, x, y) => x > 1 && y > 1 && x < w - 2 && y < h - 2 && g[i] > 40 && [-2, 2, -2 * w, 2 * w].every((d) => Math.abs(g[i + d] - g[i]) <= STEP);
  const seen = new Uint8Array(w * h);
  const out = [];
  for (let start = 0; start < g.length; start += 1) {
    if (seen[start] || !on(start)) continue;
    const p = { x0: w, y0: h, x1: 0, y1: 0, fill: 0, tones: new Uint32Array(32), at: [start] };
    seen[start] = 1;
    for (let k = 0; k < p.at.length; k += 1) {
      const i = p.at[k];
      const [x, y] = [i % w, Math.floor(i / w)];
      [p.x0, p.x1, p.y0, p.y1] = [Math.min(p.x0, x), Math.max(p.x1, x), Math.min(p.y0, y), Math.max(p.y1, y)];
      if (even(i, x, y)) {
        p.fill += 1;
        p.tones[g[i] >> 3] += 1;
      }
      for (let dy = -1; dy <= 1; dy += 1) for (let dx = -1; dx <= 1; dx += 1) {
        const [u, v] = [x + dx, y + dy];
        const j = v * w + u;
        if (u < 0 || v < 0 || u >= w || v >= h || seen[j] || !on(j)) continue;
        seen[j] = 1;
        p.at.push(j);
      }
    }
    out.push(p);
  }
  return out;
}

const isShaded = (p) => p.x1 - p.x0 > SMALLEST && p.y1 - p.y0 > SMALLEST && p.fill > 0.25 * p.at.length && [...p.tones].filter((n) => n > 0.08 * p.fill).length > 1;

// For the person, since a view can be shaded too, and what only it shows is then not in the part.
export const LEFT_OUT = "A shaded picture on this drawing was left out. If it shows more than the other views, the part does not have it: compare them.";

// The same picture with paper where a shaded view was, or the picture itself when there was none. Nothing is done to a scan or a photo.
export function withoutShade(grey) {
  const paper = paperOf(grey);
  if (paper === null) return grey;
  const all = blots(grey, paper);
  const shaded = all.filter(isShaded);
  const letter = (p) => Math.max(p.x1 - p.x0, p.y1 - p.y0) < 0.5 * SMALLEST && p.at.length > 8;
  const own = (s) => {
    const [dx, dy] = [0.15 * (s.x1 - s.x0), 0.15 * (s.y1 - s.y0)];
    return all.filter((p) => letter(p) && p.x0 > s.x0 - dx && p.x1 < s.x1 + dx && p.y0 > s.y0 - dy && p.y1 < s.y1 + dy).length;
  };
  const gone = shaded.filter((s) => own(s) < LETTERS);
  if (!gone.length) return grey;
  const g = grey.g.slice();
  for (const { at } of gone) for (const i of at) g[i] = paper;
  return { ...grey, g };
}
