//! Why a diameter or a radius has no round of the outlines (#89): only dashed lines show it, the lines where it is marked are no
//! arc, or no round is drawn there. Each is said only when it is so.
//! Provenance: original code; plane geometry.

use super::page::{Line, P, View, circle, dist, joined};
use super::places::Solver;
use super::round_sizes::ONLY_DASHED;
use super::unplaced::{is_round, own};
use super::{Given, Res, stop};

pub const NO_ARC: &str = "a diameter or radius that is marked at lines that are no arc";
pub const NO_ROUND: &str = "a diameter or radius that is marked where no outline is round";

/// Points, and a share of the radius: a mark on the round that a few straight strokes stand for is so near to one of them.
const BESIDE: f64 = 1.0;
const SHARE: f64 = 0.1;

/// How far a place is from a line, between its two ends.
pub(super) fn away(p: P, (a, b): &Line) -> f64 {
    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let long = (u[0] * u[0] + u[1] * u[1]).max(f64::MIN_POSITIVE);
    let share = ((u[0] * v[0] + u[1] * v[1]) / long).clamp(0.0, 1.0);
    dist(p, [a[0] + share * u[0], a[1] + share * u[1]])
}

/// Whether the dashed lines of a view have this round, whole or a part of it.
fn dashed(view: &View, s: &Given) -> bool {
    let arcs = joined(&view.dashed_arcs);
    own(
        &View {
            arcs,
            ..view.clone()
        },
        s,
    )
    .is_some()
}

fn at_lines(view: &View, s: &Given) -> bool {
    circle(&s.points).is_some_and(|(_, radius)| {
        let by = BESIDE + SHARE * radius;
        let near = |p: &P| view.lines.iter().any(|l| away(*p, l) <= by);
        s.points.iter().all(near)
    })
}

impl Solver<'_> {
    /// Every diameter and radius has to belong to a round that is seen.
    pub fn all_used(&self) -> Res<()> {
        let mut all = self.sizes.iter().enumerate();
        let Some((_, s)) = all.find(|(i, s)| is_round(s) && !self.used.contains(i)) else {
            return Ok(());
        };
        let rule = if self.views.iter().any(|v| dashed(v, s)) {
            ONLY_DASHED
        } else if self.views.iter().any(|v| at_lines(v, s)) {
            NO_ARC
        } else {
            NO_ROUND
        };
        Err(stop(rule, &s.name()))
    }
}
