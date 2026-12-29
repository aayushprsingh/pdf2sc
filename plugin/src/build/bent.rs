//! The outer round of a bent wall (#108): it has the middle of the round inside of it, so its radius is how far that middle lies
//! from the outer side.
//! Provenance: original code; plane geometry. The lines of the page only say which round is meant, never how large it is.

use super::lack::Open;
use super::num::Num;
use super::page::{Arc, View, dist, near};
use super::places::{Round, Solver};
use super::unplaced::{OFF, ONE_PLACE, ROUNDED, WHICH_ROUND, can_mean};
use super::{Res, Stop, measured, stop};
use crate::measure::tidy;
use std::f64::consts::TAU;

pub const OTHER_ROUND: &str = "a round that is not drawn as large as the wall makes it";

/// Radians: two rounds that turn by the same angles.
const SAME: f64 = 0.1;

fn about(v: &View, arc: &Arc) -> String {
    format!("{}, {} in radius", v.called(), measured(arc.radius))
}

/// `view`: the number of `v`.
pub fn unsized_round(view: usize, v: &View, arc: &Arc) -> Stop {
    Stop {
        open: Some(Open::Round { view, arc: *arc }.into()),
        ..stop("a round without a size", &about(v, arc))
    }
}

/// The largest round with a size inside of this one, with the same middle and the same angles.
pub fn inside<'r>(arc: &Arc, rounds: &'r [Round]) -> Option<&'r Round> {
    let fits = |r: &&Round| {
        let by = (r.arc.from - arc.from).rem_euclid(TAU);
        !r.arc.whole()
            && r.arc.radius < arc.radius
            && dist(r.arc.centre, arc.centre) < ONE_PLACE
            && by.min(TAU - by) < SAME
            && near(r.arc.sweep, arc.sweep, SAME)
    };
    let found = rounds.iter().filter(fits);
    found.max_by(|a, b| a.arc.radius.total_cmp(&b.arc.radius))
}

impl Solver<'_> {
    /// How far the middle of an arc lies from a side that it runs into, when the sizes lead to both.
    fn beside_its_side(&self, view: usize, arc: &Arc) -> Option<Num> {
        self.sides_at(view, arc).into_iter().find_map(|(k, side)| {
            let (axis, side) = self.on(view, k, side);
            let (_, middle) = self.on(view, k, arc.centre[k]);
            let by = self.known(axis, middle)?.sub(self.known(axis, side)?);
            Some(by.times(by.value.signum()))
        })
    }

    /// Whether a straight side that an arc runs into is that of a wall without a size: no sizes lead from it to the middle.
    fn open_wall(&self, view: usize, arc: &Arc) -> bool {
        self.sides_at(view, arc).into_iter().any(|(k, side)| {
            let (axis, side) = self.on(view, k, side);
            let (_, middle) = self.on(view, k, arc.centre[k]);
            !self.joined(axis, side, middle)
        })
    }

    /// Gives each of these arcs, with the number of its view, its radius. One can need the place that another one leads to, so
    /// it is a question only when none of those that are left can be worked out. Returns what is told about that.
    pub fn bent(
        &mut self,
        mut open: Vec<(usize, Arc)>,
        rounds: &mut [Vec<Round>],
    ) -> Res<Vec<String>> {
        let views = self.views;
        let mut told = Vec::new();
        while let Some(&(first, alone)) = open.first() {
            let found = open.iter().enumerate().find_map(|(i, (view, arc))| {
                let inner = inside(arc, &rounds[*view])?.clone();
                Some((i, inner, self.beside_its_side(*view, arc)?))
            });
            let Some((i, inner, radius)) = found else {
                return Err(unsized_round(first, &views[first], &alone));
            };
            let (view, arc) = open.remove(i);
            let v = &views[view];
            let size = &self.sizes[inner.given];
            if can_mean(v, size, &arc) {
                let both = format!(
                    "{} and {}",
                    measured(inner.arc.radius),
                    measured(arc.radius)
                );
                let why = format!("{}, in {}, {both} in radius", size.name(), v.called());
                return Err(stop(WHICH_ROUND, &why));
            }
            let by = radius.value / inner.radius.value;
            let slip = OFF * arc.radius + ROUNDED * (1.0 + by);
            if !near(inner.arc.radius * by, arc.radius, slip) {
                let made = format!("{} is {} mm", radius.text(), tidy(radius.value, 3));
                let why = format!("{}, and {made}", about(v, &arc));
                return Err(stop(OTHER_ROUND, &why));
            }
            let (name, called) = (size.name(), v.called());
            let mut lines = vec![format!(
                "the outer round in {called} has the middle of the round {name}, so its radius is {}",
                radius.text()
            )];
            if self.open_wall(view, &arc) {
                lines.push(format!(
                    "in {called}, each wall without a size beside the round {name} is {} thick, because the outer round there has the same middle",
                    radius.sub(&inner.radius).text()
                ));
            }
            lines.retain(|line| !told.contains(line));
            told.extend(lines);
            let round = Round {
                arc,
                radius,
                given: inner.given,
            };
            self.touch(view, &round);
            self.radii.push((view, round.clone()));
            rounds[view].push(round);
            self.solve()?;
        }
        Ok(told)
    }
}
