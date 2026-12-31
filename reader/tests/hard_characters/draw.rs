//! Draws letters of the open fonts of tests/charts/fonts as a scan would show them: filled outlines, a thicker pen, softer edges.
//! Only plus, minus, times and divided by, so that each computer paints the same pixels.
//! Provenance: original code. Nonzero winding, widening by a disc and a box blur are textbook.

use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};
use std::path::Path;

pub type Point = [f64; 2];
/// Closed outlines. A capital is 1 high, stands on 0, and y goes down.
pub type Shape = Vec<Vec<Point>>;

/// Fine places along each side of a pixel.
const FINE: usize = 4;

/// Numbers as if drawn by lot, the same each time (a linear congruential generator, textbook).
pub struct Lot(u64);

impl Lot {
    pub fn new(seed: u64) -> Self {
        let mut lot = Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x5851_f42d);
        for _ in 0..4 {
            lot.next();
        }
        lot
    }

    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005);
        self.0 = self.0.wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as f64 / (1_u64 << 31) as f64
    }

    pub fn between(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }

    pub fn often(&mut self, share: f64) -> bool {
        self.next() < share
    }

    pub fn of<T: Copy>(&mut self, all: &[T]) -> T {
        all[((self.next() * all.len() as f64) as usize).min(all.len() - 1)]
    }
}

#[derive(Default)]
struct Pen {
    out: Shape,
}

impl Pen {
    fn at(&self) -> Point {
        *self.out.last().unwrap().last().unwrap()
    }

    fn to(&mut self, p: Point) {
        self.out.last_mut().unwrap().push(p);
    }
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.out.push(vec![[x, y].map(f64::from)]);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.to([x, y].map(f64::from));
    }

    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        let [p, q, r] = [self.at(), [a, b].map(f64::from), [x, y].map(f64::from)];
        for k in 1..=8 {
            let t = f64::from(k) / 8.0;
            let s = 1.0 - t;
            self.to([0, 1].map(|k| s * s * p[k] + 2.0 * s * t * q[k] + t * t * r[k]));
        }
    }

    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        // The fonts of tests/charts have no curves of this kind; its middle is near enough.
        self.quad_to((a + c) / 2.0, (b + d) / 2.0, x, y);
    }

    fn close(&mut self) {}
}

/// The outline of a letter, with its left end at 0.
pub fn letter(font: &str, c: char) -> Shape {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/charts/fonts");
    let bytes = std::fs::read(path.join(font).with_extension("ttf")).unwrap();
    let font = FontRef::new(&bytes).unwrap();
    let outline = |c: char| {
        let id = font.charmap().map(c).unwrap();
        let mut pen = Pen::default();
        let size = Size::new(1000.0);
        let settings = DrawSettings::unhinted(size, LocationRef::default());
        let glyph = font.outline_glyphs().get(id).unwrap();
        glyph.draw(settings, &mut pen).unwrap();
        pen.out
    };
    let high = outline('H').iter().flatten().fold(0.0, |h, p| p[1].max(h));
    let own = outline(c);
    let left = own.iter().flatten().fold(f64::MAX, |x, p| p[0].min(x));
    placed(&own, [1.0 / high, -1.0 / high], [-left / high, 0.0])
}

/// Made larger, then moved.
pub fn placed(s: &Shape, by: Point, to: Point) -> Shape {
    let one = |p: &Point| [0, 1].map(|k| p[k] * by[k] + to[k]);
    s.iter().map(|c| c.iter().map(one).collect()).collect()
}

/// Left, top, right, foot.
pub fn sides(s: &Shape) -> [f64; 4] {
    let start = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    s.iter().flatten().fold(start, |b, [x, y]| {
        [b[0].min(*x), b[1].min(*y), b[2].max(*x), b[3].max(*y)]
    })
}

pub fn block(x0: f64, y0: f64, x1: f64, y1: f64) -> Shape {
    vec![vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]]
}

/// What the reader gets: grey pixels, and the rows where the capitals of the text end and stand.
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub grey: Vec<u8>,
    pub line: [f64; 2],
}

/// The ink in a window of the sheet, in fine places.
pub struct Ink {
    view: [f64; 4],
    /// Fine places for one height of a capital.
    scale: f64,
    w: usize,
    h: usize,
    b: Vec<bool>,
}

impl Ink {
    /// `cap`: how many pixels a capital is high.
    pub fn new(view: [f64; 4], cap: f64) -> Self {
        let wide = |a: f64, b: f64| ((b - a) * cap).ceil() as usize * FINE;
        let (w, h) = (wide(view[0], view[2]), wide(view[1], view[3]));
        let (scale, b) = (cap * FINE as f64, vec![false; w * h]);
        Self {
            view,
            scale,
            w,
            h,
            b,
        }
    }

    /// The same window, empty.
    pub fn empty(&self) -> Self {
        let b = vec![false; self.b.len()];
        Self { b, ..*self }
    }

    pub fn fill(&mut self, s: &Shape) {
        for j in 0..self.h {
            let y = self.view[1] + (j as f64 + 0.5) / self.scale;
            let mut cuts: Vec<(f64, i32)> = Vec::new();
            for c in s {
                for (k, p) in c.iter().enumerate() {
                    let q = c[(k + 1) % c.len()];
                    if (p[1] <= y) != (q[1] <= y) {
                        let x = p[0] + (y - p[1]) / (q[1] - p[1]) * (q[0] - p[0]);
                        cuts.push((x, if q[1] > p[1] { 1 } else { -1 }));
                    }
                }
            }
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut turns = 0;
            for pair in cuts.windows(2) {
                turns += pair[0].1;
                if turns != 0 {
                    let on = |x: f64| ((x - self.view[0]) * self.scale - 0.5).ceil().max(0.0);
                    let (a, z) = (on(pair[0].0) as usize, on(pair[1].0) as usize);
                    let (a, z) = (a.min(self.w), z.min(self.w));
                    self.b[j * self.w + a..j * self.w + z].fill(true);
                }
            }
        }
    }

    /// Takes away what the other has.
    pub fn without(&mut self, other: &Self) {
        for (own, o) in self.b.iter_mut().zip(&other.b) {
            *own &= !o;
        }
    }

    /// Each edge goes out by so much of a capital, as with a thicker pen or a dark copy.
    pub fn thicker(&mut self, by: f64) {
        let r = by * self.scale;
        let far = r as usize;
        let old = std::mem::replace(&mut self.b, vec![false; self.w * self.h]);
        for down in 0..=2 * far {
            let dy = down as f64 - far as f64;
            let half = (0..=far)
                .rev()
                .find(|x| (*x * *x) as f64 + dy * dy <= r * r);
            let Some(half) = half else { continue };
            for y in 0..self.h {
                let Some(from) = (y + down).checked_sub(far).filter(|v| *v < self.h) else {
                    continue;
                };
                let row = &old[from * self.w..(from + 1) * self.w];
                // Up to which place the ink reaches from the left.
                let mut reach = 0;
                for x in 0..self.w + half {
                    if row.get(x) == Some(&true) {
                        reach = x + 2 * half + 1;
                    }
                    if x >= half && x < reach {
                        self.b[y * self.w + x - half] = true;
                    }
                }
            }
        }
    }

    /// As grey pixels. `soft`: how often the edges are blurred. `black`: how dark ink is, 0 is black. `line`: where the capitals of the
    /// text end and stand.
    pub fn picture(&self, soft: usize, black: f64, line: [f64; 2]) -> Picture {
        self.painted(self.parts(), soft, black, line)
    }

    /// The same from a scanner that knows only black and white: a pixel that is half ink falls to one side by chance. `ragged`: how much.
    pub fn scanned(&self, ragged: f64, soft: usize, line: [f64; 2], lot: &mut Lot) -> Picture {
        let mut part = self.parts();
        for v in &mut part {
            let is = *v > 0.0 && *v + lot.between(-ragged, ragged) > 0.5;
            *v = if is { 1.0 } else { 0.0 };
        }
        self.painted(part, soft, 0.0, line)
    }

    /// How much of each pixel is ink.
    fn parts(&self) -> Vec<f64> {
        let (w, h) = (self.w / FINE, self.h / FINE);
        let mut part = vec![0.0; w * h];
        for (i, _) in self.b.iter().enumerate().filter(|(_, b)| **b) {
            part[i / self.w / FINE * w + i % self.w / FINE] += 1.0 / (FINE * FINE) as f64;
        }
        part
    }

    fn painted(&self, mut part: Vec<f64>, soft: usize, black: f64, line: [f64; 2]) -> Picture {
        let (w, h) = (self.w / FINE, self.h / FINE);
        for _ in 0..soft {
            for [step, long] in [[1, w], [w, h]] {
                let old = part.clone();
                for (i, v) in part.iter_mut().enumerate() {
                    let at = i / step % long;
                    let before = if at > 0 { old[i - step] } else { 0.0 };
                    let after = if at + 1 < long { old[i + step] } else { 0.0 };
                    *v = 0.5 * old[i] + 0.25 * (before + after);
                }
            }
        }
        let grey = |v: f64| (255.0 - (255.0 - black) * v.min(1.0)).round() as u8;
        let line = line.map(|y| (y - self.view[1]) * self.scale / FINE as f64);
        // Paper around it: the reader takes the most common grey for paper, and on a page most of it is.
        let more = w.max(h) / 2 + 2;
        let wide = w + 2 * more;
        let mut out = vec![255; wide * (h + 2 * more)];
        for (y, row) in part.chunks(w).enumerate() {
            let to = (y + more) * wide + more;
            for (to, v) in out[to..].iter_mut().zip(row) {
                *to = grey(*v);
            }
        }
        Picture {
            w: wide,
            h: h + 2 * more,
            grey: out,
            line: line.map(|y| y + more as f64),
        }
    }
}
