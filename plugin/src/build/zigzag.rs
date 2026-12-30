//! A long part that is drawn broken (#301): its middle is left out between two equal break lines, and a size across the break is larger
//! than it is drawn. The sheet is pulled apart there, as far as that size says, and the edges are joined. So the two pieces are one view.
//! Provenance: original code; plane geometry, and the usual way to draw a long part in every book of drawing: the zigzag line of a break.

use super::frame::from_line;
use super::page::{P, TOUCH, circle, dist, near};
use crate::file::{Dash, Dimension, File, Kind, LineKind};
use crate::measure::tidy;

type Flat = [f64; 4];

/// Points: how far the two break lines stand from each other, at most.
const APART: f64 = 80.0;
/// Points: a line of a break is no longer than this, in each of its pieces that lie aslant.
const LONG: f64 = 80.0;
/// Points: two places are one.
const SAME: f64 = 0.15;
/// Two scales are one when they differ by no more than this share.
const SHARE: f64 = 0.02;
/// The sheet does not become longer than so many of it.
const PAGES: f64 = 20.0;
/// More aslant lines than this are a pattern, and no break.
const ASLANT: usize = 400;

fn ends(l: &Flat) -> [P; 2] {
    [[l[0], l[1]], [l[2], l[3]]]
}

fn is_one(a: &Flat, b: &Flat) -> bool {
    let ([p, q], [u, v]) = (ends(a), ends(b));
    (dist(p, u) < SAME && dist(q, v) < SAME) || (dist(p, v) < SAME && dist(q, u) < SAME)
}

/// A line further along the paper's k.
fn along(l: &Flat, k: usize, by: f64) -> Flat {
    let mut out = *l;
    out[k] += by;
    out[k + 2] += by;
    out
}

/// Two break lines that are equal, one `apart` points behind the other along k.
struct Break {
    k: usize,
    first: Vec<Flat>,
    second: Vec<Flat>,
}

/// An edge that ends at the first break line and goes on behind the second one: where it is beside the way, and both of its pieces.
struct Side {
    before: Flat,
    behind: Flat,
}

impl Break {
    /// The pieces of the first line that hang together with `start`, each with its double.
    fn new(all: &[Flat], start: &Flat, k: usize, by: f64) -> Self {
        let twice: Vec<Flat> = all
            .iter()
            .filter(|l| all.iter().any(|o| is_one(&along(l, k, by), o)))
            .copied()
            .collect();
        let touches = |a: &Flat, b: &Flat| {
            let [p, q] = [ends(a), ends(b)];
            p.iter().any(|p| q.iter().any(|q| dist(*p, *q) < SAME))
        };
        let mut first = vec![*start];
        while let Some(next) = twice.iter().find(|l| {
            // An edge of the part itself runs along the way, and is no piece of a break line.
            !near(l[1 - k], l[3 - k], SAME)
                && !first.iter().any(|f| is_one(f, l))
                && first.iter().any(|f| touches(f, l))
        }) {
            first.push(*next);
        }
        let second = first.iter().map(|l| along(l, k, by)).collect();
        Break { k, first, second }
    }

    fn holds(&self, l: &Flat) -> bool {
        self.first.iter().chain(&self.second).any(|b| is_one(b, l))
    }

    /// The edges along the way that this breaks.
    fn sides(&self, all: &[Flat]) -> Vec<Side> {
        let k = self.k;
        let level: Vec<&Flat> = all
            .iter()
            .filter(|l| near(l[1 - k], l[3 - k], SAME) && !near(l[k], l[k + 2], TOUCH))
            .collect();
        let on = |p: P, line: &[Flat]| {
            let near_it = |l: &Flat| from_line(p, (ends(l)[0], ends(l)[1])) < TOUCH;
            line.iter().any(near_it)
        };
        // Those that come from before to the first line, and those that go on from the second.
        let sorted = |l: &Flat| {
            let [p, q] = ends(l);
            if p[k] < q[k] { [p, q] } else { [q, p] }
        };
        let before = level.iter().filter(|l| on(sorted(l)[1], &self.first));
        before
            .filter_map(|a| {
                let same =
                    |b: &&&Flat| near(a[1 - k], b[1 - k], SAME) && on(sorted(b)[0], &self.second);
                let b = level.iter().find(same)?;
                Some(Side {
                    before: **a,
                    behind: **b,
                })
            })
            .collect()
    }

    /// Where the sheet is cut: in the middle between the ends of the edges.
    fn cut(&self, sides: &[Side]) -> f64 {
        let k = self.k;
        let low = |l: &Flat| l[k].min(l[k + 2]);
        let high = |l: &Flat| l[k].max(l[k + 2]);
        let a = sides
            .iter()
            .map(|s| high(&s.before))
            .fold(f64::MIN, f64::max);
        let b = sides
            .iter()
            .map(|s| low(&s.behind))
            .fold(f64::MAX, f64::min);
        (a + b) / 2.0
    }
}

/// All breaks that these lines may show.
fn breaks(all: &[Flat]) -> Vec<(Break, Vec<Side>)> {
    let aslant = |l: &&Flat| {
        let [p, q] = ends(l);
        !near(p[0], q[0], 0.5) && !near(p[1], q[1], 0.5) && dist(p, q) < LONG
    };
    let some: Vec<&Flat> = all.iter().filter(aslant).collect();
    let mut out: Vec<(Break, Vec<Side>)> = Vec::new();
    if some.len() > ASLANT {
        return out;
    }
    for a in &some {
        for (k, b) in (0..2).flat_map(|k| some.iter().map(move |b| (k, b))) {
            let by = b[k].min(b[k + 2]) - a[k].min(a[k + 2]);
            if !(1.0..APART).contains(&by) || !is_one(&along(a, k, by), b) {
                continue;
            }
            if out.iter().any(|(known, _)| known.holds(a)) {
                continue;
            }
            let one = Break::new(all, a, k, by);
            let sides = one.sides(all);
            let mut at: Vec<f64> = sides.iter().map(|s| s.before[1 - k]).collect();
            at.sort_by(f64::total_cmp);
            // The break goes from one side of the part to the other.
            if at.len() >= 2 && at[at.len() - 1] - at[0] > TOUCH {
                out.push((one, sides));
            }
        }
    }
    out
}

/// How long a size is on the page, and how much it says for each point.
fn scale_of(d: &Dimension) -> Option<(f64, f64)> {
    let long = match (d.kind, d.points.as_slice()) {
        (Kind::Length, &[p, q]) => dist(p, q),
        (Kind::Diameter, all) => 2.0 * circle(all)?.1,
        _ => return None,
    };
    let value = d.value.filter(|v| *v > 0.0)?;
    (long > 2.0).then_some((long, value / long))
}

/// How many points are missing at the cut: all sizes across it have to say the same, in the scale of the others.
fn missing(file: &File, k: usize, cut: f64) -> Option<f64> {
    let across = |d: &&Dimension| {
        let on = |behind: bool| d.points.iter().any(|p| (p[k] > cut) == behind);
        d.kind == Kind::Length && on(false) && on(true)
    };
    let (over, beside): (Vec<&Dimension>, Vec<&Dimension>) =
        file.dimensions.iter().partition(across);
    let mut scales: Vec<(f64, f64)> = beside.iter().filter_map(|d| scale_of(d)).collect();
    // The longest line says the scale most exactly.
    scales.sort_by(|a, b| b.0.total_cmp(&a.0));
    let scale = scales.first()?.1;
    let agree = |s: &&(f64, f64)| near(s.1 / scale, 1.0, SHARE + 0.7 / s.0);
    if 2 * scales.iter().filter(agree).count() <= scales.len() {
        return None;
    }
    let far = over.iter().filter_map(|d| {
        let &[p, q] = d.points.as_slice() else {
            return None;
        };
        let drawn = (p[k] - q[k]).abs();
        // One that is measured the other way says nothing about the break.
        let is = d.kind == Kind::Length && drawn > 0.99 * dist(p, q);
        is.then_some(d.value? / scale - drawn)
    });
    let far: Vec<f64> = far.collect();
    let by = *far.first()?;
    let is_one = far.iter().all(|f| near(*f, by, 2.0 + SHARE * by.abs()));
    (is_one && by > 2.0).then_some(by)
}

/// Whether an edge of something else crosses the cut: it would be pulled apart too. The frame of the sheet may.
fn crosses(l: &Flat, k: usize, cut: f64, page: f64) -> bool {
    let (low, high) = (l[k].min(l[k + 2]), l[k].max(l[k + 2]));
    low < cut && cut < high && high - low < page / 2.0
}

/// Takes the break lines out, and makes one edge of the two pieces of each.
fn join(kind: &mut LineKind, one: &Break, sides: &[Side]) {
    let k = one.k;
    kind.lines.retain(|l| !one.holds(l));
    let is = |l: &Flat, s: &Side| is_one(l, &s.before) || is_one(l, &s.behind);
    kind.lines.retain(|l| !sides.iter().any(|s| is(l, s)));
    for s in sides {
        let mut whole = s.before;
        whole[k] = s.before[k].min(s.before[k + 2]);
        whole[k + 2] = s.behind[k].max(s.behind[k + 2]);
        kind.lines.push(whole);
    }
}

/// The sheet without its break, and in words what was done. None when none is drawn, or when nothing says how long the part is.
pub fn whole(file: &File) -> Option<(File, String)> {
    let kinds = file.drawing.lines.as_deref()?;
    let solid = |i: &usize| kinds[*i].dash == Dash::None;
    for i in (0..kinds.len()).filter(solid) {
        for (one, sides) in breaks(&kinds[i].lines) {
            let (k, cut) = (one.k, one.cut(&sides));
            let page = [file.drawing.page.width, file.drawing.page.height][k];
            let other = |l: &&Flat| !one.holds(l) && crosses(l, k, cut, page);
            if kinds[i].lines.iter().any(|l| other(&l)) {
                continue;
            }
            let Some(by) = missing(file, k, cut).filter(|by| *by < PAGES * page) else {
                continue;
            };
            let mut out = file.clone();
            let far = |v: &mut f64| {
                if *v > cut {
                    *v += by;
                }
            };
            for (n, kind) in out.drawing.lines.iter_mut().flatten().enumerate() {
                if n == i {
                    join(kind, &one, &sides);
                }
                for l in &mut kind.lines {
                    far(&mut l[k]);
                    far(&mut l[k + 2]);
                }
                kind.arcs.iter_mut().for_each(|c| far(&mut c[k]));
            }
            for d in &mut out.dimensions {
                // The places of a round stay on their circle.
                match circle(&d.points) {
                    Some((centre, _)) if centre[k] > cut => {
                        d.points.iter_mut().for_each(|p| p[k] += by);
                    }
                    Some(_) => {}
                    None => d.points.iter_mut().for_each(|p| far(&mut p[k])),
                }
            }
            let unread = out.unread.iter_mut().flatten().flatten();
            unread.for_each(|p| far(&mut p[k]));
            let lost = out.unusable.iter_mut().flat_map(|u| &mut u.points);
            lost.for_each(|p| far(&mut p[k]));
            match k {
                0 => out.drawing.page.width += by,
                _ => out.drawing.page.height += by,
            }
            let long = tidy((page + by) / page, 1);
            let told = format!(
                "A part is drawn broken: a piece of its middle is left out between two break lines. It was put together as long as its size says, which makes the sheet {long} times as long"
            );
            return Some((out, told));
        }
    }
    None
}
