//! Tells a sharp corner from a small round one. Made thin, the corner of a wide or blurred line comes out round; but where its two sides
//! would cross there is ink, and beside a true round there is paper.
//! Provenance: original code.

use super::fit::{Circle, cross, minus};
use super::lines::{Bow, Sight, Stroke, alike};
use super::tidy::crossing;
use crate::shapes::{Point, distance};

/// Heights of a capital: a larger round is one.
const LARGEST: f64 = 0.9;
/// A longer piece aslant is a chamfer.
const SHORTEST: f64 = 0.5;
/// The place where the sides cross is at least so dark, as a part of how dark the round itself is. Painted at 100 dpi a sharp corner has
/// 0.42 or more, and a round of 1 mm at most 0.17.
const INK: f64 = 0.4;
/// Widths of the line: from end to end.
const NOTCH: f64 = 1.6;

/// A small round, or a short piece aslant: what can be a corner.
struct Small {
    ends: [Point; 2],
    middle: Point,
    /// The ways of its sides are across these: where they do not fit, it is something else.
    across: [Point; 2],
    weight: Option<f64>,
    /// How far the corner is from its middle at most.
    far: f64,
}

/// The end of the line that goes on from one end of it: the number of the line, and whether it is its first end.
fn side(strokes: &[Stroke], c: &Small, k: usize, reach: f64) -> Option<(usize, bool)> {
    let ends = strokes.iter().enumerate().flat_map(|(n, s)| {
        let own = [(true, s.a), (false, s.b)];
        own.map(|(first, q)| (n, first, distance(c.ends[k], q), s))
    });
    ends.filter(|(_, _, gap, s)| {
        // The circle of so short an arc is a rough one, so they fit roughly.
        let fits = cross(s.way(), c.across[k]).abs() > 0.5;
        *gap < reach && fits && s.long() > c.far && alike(s.weight, c.weight)
    })
    .min_by(|a, b| a.2.total_cmp(&b.2))
    .map(|(n, first, ..)| (n, first))
}

/// Lets the sides of this meet where they cross, when there is ink.
fn meets(strokes: &mut [Stroke], c: &Small, sight: &Sight, reach: f64) -> bool {
    let dark = |p: Point| sight.paper - sight.pic.between(p[0], p[1]);
    let ends = [0, 1].map(|k| side(strokes, c, k, reach));
    let [Some((i, first)), Some((k, second))] = ends else {
        return false;
    };
    let (s, t) = (&strokes[i], &strokes[k]);
    let Some(q) = crossing([s.a, s.b], [t.a, t.b]) else {
        return false;
    };
    // Between two strokes that end bluntly there is a notch, as large as the line is wide. A chamfer of that size cannot be seen.
    let is_notch = distance(c.ends[0], c.ends[1]) < NOTCH * s.weight.unwrap_or(0.0);
    let is_ink = is_notch || dark(q) > INK * dark(c.middle);
    if i == k || distance(q, c.middle) > c.far || !is_ink {
        return false;
    }
    for (n, first) in [(i, first), (k, second)] {
        if first {
            strokes[n].a = q;
        } else {
            strokes[n].b = q;
        }
    }
    true
}

/// Takes the rounds and the short pieces out that are sharp corners.
pub fn squared(strokes: &mut Vec<Stroke>, bows: &mut Vec<Bow>, sight: &Sight) {
    let cap = sight.cap;
    bows.retain(|b| {
        let Circle { radius, centre } = b.circle;
        if b.is_whole() || radius > LARGEST * cap || !(0.3..2.8).contains(&b.sweep) {
            return true;
        }
        let ends = [b.at(0.0), b.at(1.0)];
        let small = Small {
            ends,
            middle: b.at(0.5),
            across: ends.map(|p| minus(p, centre).map(|v| v / radius)),
            weight: b.weight,
            far: radius,
        };
        !meets(strokes, &small, sight, 0.35 * cap)
    });
    let mut k = 0;
    while k < strokes.len() {
        let s = &strokes[k];
        let (way, long) = (s.way(), s.long());
        // Halfway between level and upright, as both sides are cut alike.
        let is_aslant = (way[0].abs() - way[1].abs()).abs() < 0.4;
        let small = Small {
            ends: [s.a, s.b],
            middle: [0, 1].map(|k| (s.a[k] + s.b[k]) / 2.0),
            across: [way, way],
            weight: s.weight,
            far: long,
        };
        if is_aslant && long < SHORTEST * cap && meets(strokes, &small, sight, 0.1 * cap) {
            strokes.remove(k);
        } else {
            k += 1;
        }
    }
}
