//! A round whose size is written as a plain length: from its middle to its outermost point, or from one outermost point to the opposite one.
//! Provenance: original code.

use super::Given;
use super::page::{Arc, P, View, dist, near};
use super::places::{Round, Solver};
use crate::file::Kind;
use std::f64::consts::{FRAC_PI_2, TAU};

/// The places along x (k = 0) or y (k = 1) of the paper where a round goes farthest to a side.
pub fn outermost(c: &Arc, k: usize) -> impl Iterator<Item = f64> + use<> {
    let c = *c;
    [1.0, -1.0].into_iter().filter_map(move |sign| {
        let angle = FRAC_PI_2 * (k as f64 + 1.0 - sign);
        let has = (angle - c.from).rem_euclid(TAU) <= c.sweep + 0.01;
        has.then_some(c.centre[k] + sign * c.radius)
    })
}

/// Whether a round of this view goes farthest to a side here.
pub fn ends_at(v: &View, k: usize, value: f64) -> bool {
    let is = |c: &Arc| outermost(c, k).any(|at| near(at, value, 0.4));
    v.arcs.iter().any(is)
}

/// Along which way of the paper a length runs, and from where to where.
fn along(s: &Given) -> Option<(usize, P)> {
    let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) else {
        return None;
    };
    let k = (0..2).find(|k| near(p[1 - k], q[1 - k], 0.3))?;
    Some((k, [p[k].min(q[k]), p[k].max(q[k])]))
}

/// Whether a straight side ends the length at the same place: then the length can be about that.
fn at_side(v: &View, k: usize, value: f64) -> bool {
    let here = |(a, b): &(P, P)| near(a[k], b[k], 0.05) && near(a[k], value, 0.4);
    v.lines.iter().any(here)
}

impl Solver<'_> {
    /// The round with the size that a length gives it, when its own is not on the drawing.
    pub fn over_round(&self, view: usize, arc: &Arc) -> Option<Round> {
        let v = &self.views[view];
        // Other lines can break the round into arcs: a length goes from one of them to another.
        let same = |c: &&Arc| dist(c.centre, arc.centre) < 0.3 && near(c.radius, arc.radius, 0.3);
        let its: Vec<&Arc> = v.arcs.iter().filter(same).collect();
        self.sizes.iter().enumerate().find_map(|(given, s)| {
            let (k, [low, high]) = along(s)?;
            let ends: Vec<f64> = its.iter().flat_map(|c| outermost(c, k)).collect();
            let is_end = |at: f64| ends.iter().any(|e| near(*e, at, 0.4)) && !at_side(v, k, at);
            let is_middle = |at: f64| near(arc.centre[k], at, 0.4);
            let by = if is_end(low) && is_end(high) {
                0.5
            } else if is_end(low) && is_middle(high) || is_middle(low) && is_end(high) {
                1.0
            } else {
                return None;
            };
            Some(Round {
                arc: *arc,
                radius: s.num().times(by),
                given,
            })
        })
    }

    /// Joins the outermost points of such a round to its middle: another length can end there.
    pub fn join_ends(&mut self, view: usize, round: &Round) {
        for k in 0..2 {
            let (axis, middle) = self.on(view, k, round.arc.centre[k]);
            for end in outermost(&round.arc, k) {
                let (_, end) = self.on(view, k, end);
                let sign = if end > middle { 1.0 } else { -1.0 };
                self.step(axis, middle, end, round.radius.times(sign));
            }
        }
    }
}
