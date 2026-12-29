//! A thin line that goes on along the circle of an edge, as the line does that a radius points at when there is no room at the edge
//! itself. An outline that crosses it leaves pieces of it, each too short to be round alone.
//! Provenance: original code.

use super::fit::{dot, minus};
use super::lines::{Bow, Found, Stroke, alike};
use crate::shapes::Point;
use std::f64::consts::TAU;

/// Heights of a capital: from the edge to the first piece, and from one piece to the next.
const GAP: f64 = 0.9;
/// So many times the slip the last end lies away from the straight line that leaves the edge there.
const BENT: f64 = 3.0;
/// The same for pieces that are as wide as the arc and touch it.
const BENT_AT_ONCE: f64 = 2.0;

/// One piece of a chain: its number, and how far along the circle it begins and ends.
type Piece = (usize, f64, f64);

/// The pieces that go on from one end of an arc, nearest first. `sign`: 1 goes on behind its end, -1 before its start. `same`: they are
/// as wide as the arc, and not thinner or wider. `gap`: from one to the next.
fn chain(b: &Bow, sign: f64, strokes: &[Stroke], same: bool, slip: f64, gap: f64) -> Vec<Piece> {
    let c = &b.circle;
    let end = if sign > 0.0 { b.from + b.sweep } else { b.from };
    let turn = |p: Point| (sign * (c.angle(p) - end) + 0.1).rem_euclid(TAU) - 0.1;
    let of = |(k, s): (usize, &Stroke)| {
        let middle = [0, 1].map(|k| (s.a[k] + s.b[k]) / 2.0);
        let out = minus(middle, c.centre);
        let along = dot(out, s.way()).abs() < 0.05 * c.radius;
        let is_on = along && c.worst(&[s.a, middle, s.b]) < slip && s.long() < 0.5 * c.radius;
        let (p, q) = (turn(s.a) * c.radius, turn(s.b) * c.radius);
        (is_on && alike(s.weight, b.weight) == same).then_some((k, p.min(q), p.max(q)))
    };
    let mut near: Vec<Piece> = strokes.iter().enumerate().filter_map(of).collect();
    near.sort_by(|p, q| p.1.total_cmp(&q.1));
    let mut at = 0.0;
    let own = near.into_iter().take_while(|p| {
        let goes_on = p.1 > at - slip && p.1 < at + gap;
        at = p.2.max(at);
        goes_on
    });
    own.collect()
}

/// Gives an arc the short straight pieces at its ends that lie on its circle: where a long side runs into it, its first piece can come
/// out as those.
pub fn completed(found: &mut Found, slip: f64) {
    let Found { strokes, bows } = found;
    for b in bows.iter_mut().filter(|b| !b.is_whole()) {
        for sign in [1.0, -1.0] {
            let own = chain(b, sign, strokes, true, slip, slip);
            let radius = b.circle.radius;
            let long = own.last().map_or(0.0, |p| p.2);
            if long * long / (2.0 * radius) < BENT_AT_ONCE * slip {
                continue;
            }
            if sign < 0.0 {
                b.from -= long / radius;
            }
            b.sweep += long / radius;
            taken(strokes, &own);
        }
    }
}

fn taken(strokes: &mut Vec<Stroke>, own: &[Piece]) {
    let mut gone: Vec<usize> = own.iter().map(|p| p.0).collect();
    gone.sort_unstable();
    for k in gone.into_iter().rev() {
        strokes.remove(k);
    }
}

/// Makes such pieces one arc, thin as they are. `edges`: all arcs, also those of the other tone.
pub fn continued(found: &mut Found, edges: &[Bow], slip: f64, cap: f64) {
    let Found { strokes, bows } = found;
    let is_long = |b: &&Bow| !b.is_whole() && b.sweep * b.circle.radius > cap;
    for b in edges.iter().filter(is_long) {
        for sign in [1.0, -1.0] {
            let own = chain(b, sign, strokes, false, slip, GAP * cap);
            let (Some(first), Some(last)) = (own.first(), own.last()) else {
                continue;
            };
            let radius = b.circle.radius;
            if last.2 * last.2 / (2.0 * radius) < BENT * slip {
                continue;
            }
            let sweep = (last.2 - first.1) / radius;
            let from = if sign > 0.0 {
                b.from + b.sweep + first.1 / radius
            } else {
                b.from - last.2 / radius
            };
            bows.push(Bow {
                circle: b.circle,
                from,
                sweep,
                weight: own.iter().find_map(|p| strokes[p.0].weight),
            });
            taken(strokes, &own);
        }
    }
}
