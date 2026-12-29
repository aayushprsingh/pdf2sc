//! Tells a sharp corner from a small round one. Made thin, the corner of a wide or blurred line comes out round; but where its two sides
//! would cross there is ink, and beside a true round there is paper.
//! Provenance: original code.

use super::fit::{Circle, cross, minus};
use super::lines::{Bow, Sight, Stroke, alike};
use super::tidy::crossing;
use crate::shapes::{Point, distance};

/// Heights of a capital: a larger round is one.
const LARGEST: f64 = 0.9;
/// The place where the sides cross is at least so dark, as a part of how dark the round itself is. Painted at 100 dpi a sharp corner has
/// 0.42 or more, and a round of 1 mm at most 0.17.
const INK: f64 = 0.4;

/// The end of the line that goes on from the end of an arc: the number of the line, and whether it is its first end.
fn side(strokes: &[Stroke], b: &Bow, share: f64, reach: f64) -> Option<(usize, bool)> {
    let p = b.at(share);
    let out = minus(p, b.circle.centre).map(|v| v / b.circle.radius);
    let ends = strokes.iter().enumerate().flat_map(|(k, s)| {
        let own = [(true, s.a), (false, s.b)];
        own.map(|(first, q)| (k, first, distance(p, q), s))
    });
    ends.filter(|(_, _, gap, s)| {
        // It goes on where the arc ends. The circle of so short an arc is a rough one.
        *gap < reach && cross(s.way(), out).abs() > 0.5 && alike(s.weight, b.weight)
    })
    .min_by(|a, b| a.2.total_cmp(&b.2))
    .map(|(k, first, ..)| (k, first))
}

/// Takes such rounds out, and lets their sides meet in the corner.
pub fn squared(strokes: &mut [Stroke], bows: &mut Vec<Bow>, sight: &Sight) {
    let reach = 0.35 * sight.cap;
    let dark = |p: Point| sight.paper - sight.pic.between(p[0], p[1]);
    bows.retain(|b| {
        let Circle { radius, .. } = b.circle;
        if b.is_whole() || radius > LARGEST * sight.cap || !(0.3..2.8).contains(&b.sweep) {
            return true;
        }
        let ends = [0.0, 1.0].map(|share| side(strokes, b, share, reach));
        let [Some((i, first)), Some((k, second))] = ends else {
            return true;
        };
        let (s, t) = (&strokes[i], &strokes[k]);
        let Some(q) = crossing([s.a, s.b], [t.a, t.b]) else {
            return true;
        };
        let is_far = distance(q, b.at(0.5)) > radius;
        if i == k || is_far || dark(q) < INK * dark(b.at(0.5)) {
            return true;
        }
        for (n, first) in [(i, first), (k, second)] {
            if first {
                strokes[n].a = q;
            } else {
                strokes[n].b = q;
            }
        }
        false
    });
}
