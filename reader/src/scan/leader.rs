//! Draws a line up to the arrow at its end, where the line fell apart right behind it: beside a black arrow the ink of a pale line is lost,
//! and an edge that the arrow or its line lies over cuts it.
//! Provenance: original code.

use super::arrows::Arrow;
use super::fit::{dot, minus};
use super::lines::{Sight, Stroke};
use crate::shapes::{Point, distance};

/// Heights of a capital: how far a line may lie beside the arrow, how far the stroke with the arrow goes on behind it, and how wide a gap
/// may be, without and with ink all over it.
const BESIDE: f64 = 0.12;
const MORE: f64 = 1.5;
const GAP: f64 = 0.4;
const DARK_GAP: f64 = 0.8;

/// How far a place is behind the tip of an arrow, and how far beside its middle.
fn behind(a: &Arrow, p: Point) -> [f64; 2] {
    let [x, y] = minus(a.tip, p);
    [dot([x, y], a.way), (x * a.way[1] - y * a.way[0]).abs()]
}

/// Of the length of a line: with more of it under an arrow, its weight is that of the arrow.
const UNDER: f64 = 0.4;

/// A short line of a size is mostly arrow. How wide its pen is cannot be said then, and it must not count as an edge.
pub fn unweighed(lines: &mut [Stroke], arrows: &[Arrow]) {
    for s in lines {
        let long = s.long();
        let under = |a: &Arrow| {
            let [p, q] = [s.a, s.b].map(|p| behind(a, p));
            let on = p[1].abs().max(q[1].abs()) < 0.5 * a.wide;
            let from = p[0].min(q[0]).max(0.0);
            let to = p[0].max(q[0]).min(a.long);
            on && to - from > UNDER * long
        };
        if arrows.iter().any(under) {
            s.weight = None;
        }
    }
}

/// Each arrow whose own stroke is only a short piece gets the line that goes on behind it.
pub fn reached(lines: &mut Vec<Stroke>, arrows: &[Arrow], sight: &Sight) {
    let cap = sight.cap;
    for a in arrows {
        // From the tip on: where a line begins and ends, and how far it is beside the arrow there.
        let ends = |l: &Stroke| {
            let (p, q) = (behind(a, l.a), behind(a, l.b));
            if p[0] < q[0] { [p, q] } else { [q, p] }
        };
        let own = lines.iter().position(|l| {
            let [near, far] = ends(l);
            near[0].abs() < 0.3 * cap
                && far[0] < a.long + MORE * cap
                && near[1].max(far[1]) < BESIDE * cap
        });
        let Some(own) = own else {
            continue;
        };
        let back = ends(&lines[own])[1][0].max(a.long);
        let from = [0, 1].map(|k| a.tip[k] - a.way[k] * back);
        let fits = |l: &Stroke| {
            let [near, far] = ends(l);
            let gap = near[0] - back;
            let start = if behind(a, l.a)[0] < behind(a, l.b)[0] {
                l.a
            } else {
                l.b
            };
            gap > -0.3 * cap
                && far[0] - near[0] > 0.6 * cap
                && near[1] < (BESIDE + 0.03) * cap
                && far[1] < BESIDE * cap + 0.05 * far[0]
                && (gap < GAP * cap || (gap < DARK_GAP * cap && sight.is_dark([from, start])))
        };
        let all = lines.iter().enumerate();
        let mine = all.filter(|(k, l)| *k != own && fits(l));
        let nearest = mine.min_by(|p, q| ends(p.1)[0][0].total_cmp(&ends(q.1)[0][0]));
        let Some(line) = nearest.map(|n| n.0) else {
            continue;
        };
        let line = &mut lines[line];
        if distance(line.a, a.tip) < distance(line.b, a.tip) {
            line.a = a.tip;
        } else {
            line.b = a.tip;
        }
        lines.remove(own);
    }
}
