//! Teaches the net: how wrong it is goes back through the layers, and each number is moved a little (the common method Adam).
//! Provenance: original code.

use super::paint::Lot;
use pdf2sc_reader::scan::teach::{INPUT, SIDE, shape};

const FIRST: usize = 12;
const SECOND: usize = 24;
const HALF: usize = SIDE / 2;
const FOURTH: usize = SIDE / 4;

/// All weights and sums of the four layers behind each other.
#[derive(Clone)]
pub struct Numbers(pub [(Vec<f32>, Vec<f32>); 4]);

impl Numbers {
    pub fn zero() -> Self {
        Self(shape().map(|[w, b]| (vec![0.0; w], vec![0.0; b])))
    }

    pub fn start(lot: &mut Lot) -> Self {
        let mut out = Self::zero();
        for (w, b) in &mut out.0 {
            let goes_in = (w.len() / b.len()) as f32;
            let far = (6.0 / goes_in).sqrt();
            w.iter_mut().for_each(|v| *v = lot.between(-far, far));
        }
        out
    }

    /// The numbers of a net that knows all signs but the last `more` before "no sign". Those begin with nothing.
    pub fn with_more(bytes: &[u8], more: usize) -> Option<Self> {
        let mut out = Self::zero();
        let mut rest = bytes;
        let last = out.0.len() - 1;
        for (layer, (w, b)) in out.0.iter_mut().enumerate() {
            let more = if layer == last { more } else { 0 };
            let row = w.len() / b.len();
            let known = b.len() - more;
            let (step, after) = rest.split_first_chunk::<4>()?;
            let (weights, after) = after.split_at_checked(row * known)?;
            let (sums, after) = after.split_at_checked(4 * known)?;
            rest = after;
            let step = f32::from_le_bytes(*step);
            for k in 0..known {
                // "No sign" stays the last one.
                let to = if k + 1 == known { b.len() - 1 } else { k };
                for i in 0..row {
                    w[to * row + i] = f32::from(weights[k * row + i].cast_signed()) * step;
                }
                b[to] = f32::from_le_bytes(sums[4 * k..4 * k + 4].try_into().ok()?);
            }
        }
        rest.is_empty().then_some(out)
    }

    /// Only the rows of the added signs keep what they learned, and no weight in them is larger than the old ones: so each old one is
    /// written down as it was.
    pub fn only_more(&mut self, old: &Self, more: usize) {
        let last = self.0.len() - 1;
        for (layer, ((w, b), (w0, b0))) in self.0.iter_mut().zip(&old.0).enumerate() {
            let row = w.len() / b.len();
            let end = b.len() - 1;
            let start = if layer == last { end - more } else { end };
            let new = start * row..end * row;
            let most = w0.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
            for (i, v) in w.iter_mut().enumerate() {
                *v = if new.contains(&i) {
                    v.clamp(-most, most)
                } else {
                    w0[i]
                };
            }
            for (k, v) in b
                .iter_mut()
                .enumerate()
                .filter(|(k, _)| !(start..end).contains(k))
            {
                *v = b0[k];
            }
        }
    }

    fn lists(&mut self) -> impl Iterator<Item = &mut Vec<f32>> {
        self.0.iter_mut().flat_map(|(w, b)| [w, b])
    }

    pub fn add(&mut self, other: &mut Self) {
        for (a, b) in self.lists().zip(other.lists()) {
            a.iter_mut().zip(b.iter()).for_each(|(a, b)| *a += b);
        }
    }

    /// As `Net::from_bytes` reads them.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for (w, b) in &self.0 {
            let most = w.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
            let step = most / 127.0;
            out.extend(step.to_le_bytes());
            out.extend(w.iter().map(|v| (v / step).round() as i8 as u8));
            out.extend(b.iter().flat_map(|v| v.to_le_bytes()));
        }
        out
    }
}

/// For each place that comes out of a window: which places go in.
fn window(side: usize, size: usize, pad: usize) -> Vec<Vec<(usize, usize)>> {
    let half = side / 2;
    let places = (0..half * half).map(|o| {
        let (x, y) = (2 * (o % half), 2 * (o / half));
        let all = (0..size * size).filter_map(|k| {
            let i = (x + k % size).checked_sub(pad)?;
            let j = (y + k / size).checked_sub(pad)?;
            (i < side && j < side).then_some((k, j * side + i))
        });
        all.collect()
    });
    places.collect()
}

pub struct Paths {
    one: Vec<Vec<(usize, usize)>>,
    two: Vec<Vec<(usize, usize)>>,
}

impl Paths {
    pub fn new() -> Self {
        Self {
            one: window(SIDE, 5, 2),
            two: window(HALF, 3, 1),
        }
    }
}

fn full(w: &[f32], b: &[f32], input: &[f32]) -> Vec<f32> {
    let rows = w.chunks(input.len()).zip(b);
    rows.map(|(w, b)| b + w.iter().zip(input).map(|(w, v)| w * v).sum::<f32>())
        .collect()
}

fn full_back(back: &[f32], input: &[f32], g: &mut (Vec<f32>, Vec<f32>), w: &[f32]) -> Vec<f32> {
    let mut out = vec![0.0; input.len()];
    for (k, d) in back.iter().enumerate().filter(|(_, d)| **d != 0.0) {
        g.1[k] += d;
        let row = k * input.len()..(k + 1) * input.len();
        let rows = g.0[row.clone()].iter_mut().zip(&w[row]);
        for (((g, w), v), o) in rows.zip(input).zip(&mut out) {
            *g += d * v;
            *o += d * w;
        }
    }
    out
}

/// Adds to `g` how each number has to change for one sign. Gives how wrong the net was, and whether it said the right sign.
pub fn one(
    n: &Numbers,
    paths: &Paths,
    input: &[f32; INPUT],
    right: usize,
    g: &mut Numbers,
) -> (f32, bool) {
    let [(w1, b1), (w2, b2), (w3, b3), (w4, b4)] = &n.0;
    let (picture, extra) = input.split_at(SIDE * SIDE);
    let mut a = vec![0.0_f32; FIRST * HALF * HALF];
    for f in 0..FIRST {
        for (o, path) in paths.one.iter().enumerate() {
            let w = &w1[f * 25..];
            let sum: f32 = path.iter().map(|(k, i)| w[*k] * picture[*i]).sum();
            a[f * HALF * HALF + o] = (sum + b1[f]).max(0.0);
        }
    }
    let size = SECOND * FOURTH * FOURTH;
    let mut b = vec![0.0_f32; size];
    for f in 0..SECOND {
        for (o, path) in paths.two.iter().enumerate() {
            let mut sum = b2[f];
            for d in 0..FIRST {
                let (w, a) = (&w2[(f * FIRST + d) * 9..], &a[d * HALF * HALF..]);
                sum += path.iter().map(|(k, i)| w[*k] * a[*i]).sum::<f32>();
            }
            b[f * FOURTH * FOURTH + o] = sum.max(0.0);
        }
    }
    b.extend_from_slice(extra);
    let mut c = full(w3, b3, &b);
    c.iter_mut().for_each(|v| *v = v.max(0.0));
    let mut out = full(w4, b4, &c);
    let best = (0..out.len()).max_by(|i, j| out[*i].total_cmp(&out[*j]));
    let most = out.iter().copied().fold(f32::MIN, f32::max);
    out.iter_mut().for_each(|v| *v = (*v - most).exp());
    let all: f32 = out.iter().sum();
    out.iter_mut().for_each(|v| *v /= all);
    let wrong = -out[right].max(1e-9).ln();
    out[right] -= 1.0;

    let mut back = full_back(&out, &c, &mut g.0[3], w4);
    back.iter_mut()
        .zip(&c)
        .filter(|(_, c)| **c <= 0.0)
        .for_each(|(d, _)| *d = 0.0);
    let back = full_back(&back, &b, &mut g.0[2], w3);
    let mut back_a = vec![0.0_f32; a.len()];
    for f in 0..SECOND {
        for (o, path) in paths.two.iter().enumerate() {
            let at = f * FOURTH * FOURTH + o;
            if b[at] <= 0.0 {
                continue;
            }
            let own = back[at];
            g.0[1].1[f] += own;
            for d in 0..FIRST {
                let (w, from) = ((f * FIRST + d) * 9, d * HALF * HALF);
                for (k, i) in path {
                    g.0[1].0[w + k] += own * a[from + i];
                    back_a[from + i] += own * w2[w + k];
                }
            }
        }
    }
    for f in 0..FIRST {
        for (o, path) in paths.one.iter().enumerate() {
            let at = f * HALF * HALF + o;
            if a[at] <= 0.0 {
                continue;
            }
            let own = back_a[at];
            g.0[0].1[f] += own;
            for (k, i) in path {
                g.0[0].0[f * 25 + k] += own * picture[*i];
            }
        }
    }
    (wrong, best == Some(right))
}

/// Moves the numbers against how wrong they are.
pub struct Steps {
    mean: Numbers,
    square: Numbers,
    n: i32,
}

impl Steps {
    pub fn new() -> Self {
        Self {
            mean: Numbers::zero(),
            square: Numbers::zero(),
            n: 0,
        }
    }

    pub fn take(&mut self, to: &mut Numbers, g: &mut Numbers, count: f32, rate: f32) {
        self.n += 1;
        let (one, two) = (1.0 - 0.9_f32.powi(self.n), 1.0 - 0.999_f32.powi(self.n));
        let lists = to.lists().zip(g.lists());
        for ((v, g), (m, s)) in lists.zip(self.mean.lists().zip(self.square.lists())) {
            for k in 0..v.len() {
                let d = g[k] / count;
                m[k] = 0.9 * m[k] + 0.1 * d;
                s[k] = 0.999 * s[k] + 0.001 * d * d;
                v[k] -= rate * (m[k] / one / ((s[k] / two).sqrt() + 1e-8) + 1e-3 * v[k]);
            }
        }
    }
}
