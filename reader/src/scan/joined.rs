//! Pieces of lines that belong together: what lies in one straight line, and short pieces at the end of an arc.
//! Provenance: port of `joined` in `web/page/scan-lines.js`, of this repository; the arcs are original code.

use super::fit::{cross, dot, minus};
use super::lines::{Bow, Sight, Stroke, alike};
use crate::shapes::Point;
use std::f64::consts::TAU;

/// Under another line the gap can be so many times as wide as elsewhere. Next to an edge a line for a size leaves a gap of paper on purpose.
const OVER: f64 = 4.5;

/// Where a line begins and ends along the way of its own fit.
struct Reach {
    at: Point,
    way: Point,
    s: [f64; 2],
}

impl Reach {
    fn of(l: &Stroke) -> Self {
        let (at, way) = l.sums.line();
        let on = |p: Point| dot(minus(p, at), way);
        let (s, t) = (on(l.a), on(l.b));
        Reach {
            at,
            way,
            s: [s.min(t), s.max(t)],
        }
    }

    fn off(&self, p: Point) -> f64 {
        cross(self.way, minus(p, self.at)).abs()
    }

    fn end(&self, s: f64) -> Point {
        [0, 1].map(|k| self.at[k] + self.way[k] * s)
    }
}

/// Pieces that lie in one straight line, and are as heavy, become one line.
pub fn joined(mut all: Vec<Stroke>, slip: f64, gap: f64, sight: &Sight) -> Vec<Stroke> {
    all.sort_by(|a, b| b.long().total_cmp(&a.long()));
    let mut out: Vec<(Stroke, Reach)> = Vec::new();
    for p in all {
        let mine = (p.long() > 12.0 * slip).then(|| p.sums.line().1);
        let mut best: Option<(f64, usize, [f64; 2])> = None;
        for (k, (l, r)) in out.iter().enumerate() {
            let on = [p.a, p.b].map(|q| dot(minus(q, r.at), r.way));
            let t = [on[0].min(on[1]), on[0].max(on[1])];
            let free = (t[0] - r.s[1]).max(r.s[0] - t[1]);
            if free > OVER * gap {
                continue;
            }
            let off = r.off(p.a).max(r.off(p.b));
            let bent = mine.is_some_and(|m| cross(r.way, m).abs() > 0.06);
            // A piece between two others that is too short to be weighed lies in the line all the same.
            if off > 1.4 * slip || bent || !alike(l.weight, p.weight) {
                continue;
            }
            let between = [r.s[1].min(t[1]), r.s[0].max(t[0])];
            if free > gap && !sight.is_dark(between.map(|s| r.end(s))) {
                continue;
            }
            if best.is_none_or(|b| off < b.0) {
                best = Some((off, k, t));
            }
        }
        match best {
            Some((_, k, t)) => {
                let (l, r) = &mut out[k];
                let (low, high) = (r.s[0].min(t[0]), r.s[1].max(t[1]));
                (l.a, l.b) = (r.end(low), r.end(high));
                l.sums = l.sums.and(&p.sums);
                l.weight = l.weight.or(p.weight);
                *r = Reach::of(l);
            }
            None => {
                let r = Reach::of(&p);
                out.push((p, r));
            }
        }
    }
    let out = out.into_iter().map(|(l, r)| Stroke {
        a: r.end(r.s[0]),
        b: r.end(r.s[1]),
        ..l
    });
    out.collect()
}

/// A short arc that is hardly bent and lies in a straight line, right at its end, is more of that line: where an arrow covers a side, what
/// is left of it there is not quite straight.
pub fn flattened(strokes: &mut [Stroke], bows: &mut Vec<Bow>, slip: f64, sight: &Sight) {
    bows.retain(|b| {
        let some = [0.0, 0.25, 0.5, 0.75, 1.0].map(|k| b.at(k));
        let long = b.sweep * b.circle.radius;
        if b.is_whole() || long > 12.0 * slip {
            return true;
        }
        let line = strokes.iter_mut().find(|l| {
            let r = Reach::of(l);
            let on = some.map(|p| dot(minus(p, r.at), r.way));
            let low = on.iter().copied().fold(f64::MAX, f64::min);
            let high = on.iter().copied().fold(f64::MIN, f64::max);
            let gap = (low - r.s[1]).max(r.s[0] - high);
            let between = [r.s[1].min(high), r.s[0].max(low)];
            let near = gap < 4.0 * slip
                || gap < 0.8 * sight.cap && sight.is_dark(between.map(|s| r.end(s)));
            near && l.long() > 0.8 * long
                && alike(l.weight, b.weight)
                && some.iter().all(|p| r.off(*p) < 1.2 * slip)
        });
        let Some(line) = line else {
            return true;
        };
        let r = Reach::of(line);
        let on = some.map(|p| dot(minus(p, r.at), r.way));
        let low = on.iter().copied().fold(r.s[0], f64::min);
        let high = on.iter().copied().fold(r.s[1], f64::max);
        (line.a, line.b) = (r.end(low), r.end(high));
        false
    });
}

/// Short straight pieces that lie on the circle of an arc, right at its end, are more of it: where other lines touch it, it falls
/// into pieces that are too short to be round.
pub fn absorbed(strokes: &mut Vec<Stroke>, bows: &mut [Bow], slip: f64) {
    for b in bows.iter_mut().filter(|b| !b.is_whole()) {
        loop {
            let near = |s: &Stroke| {
                let c = &b.circle;
                let middle = [0, 1].map(|k| (s.a[k] + s.b[k]) / 2.0);
                let on = c.worst(&[s.a, middle, s.b]) < slip && s.long() < 1.2 * c.radius;
                if !on || !alike(s.weight, b.weight) {
                    return None;
                }
                // From the start of the arc on, once around.
                let turn = |p: Point| (c.angle(p) - b.from).rem_euclid(TAU);
                let (p, q) = (turn(s.a), turn(s.b));
                let (low, high) = (p.min(q), p.max(q));
                let gap = 3.0 * slip / c.radius;
                if high - low > 3.0 {
                    return None;
                }
                if low <= b.sweep + gap {
                    return Some([0.0, b.sweep.max(high)]);
                }
                (high >= TAU - gap).then_some([TAU - low, b.sweep])
            };
            let Some((k, [before, after])) = strokes
                .iter()
                .enumerate()
                .find_map(|(k, s)| Some((k, near(s)?)))
            else {
                break;
            };
            strokes.remove(k);
            b.from -= before;
            b.sweep = before + after;
            if b.sweep > TAU - 6.0 * slip / b.circle.radius {
                b.sweep = TAU;
                break;
            }
        }
    }
}
