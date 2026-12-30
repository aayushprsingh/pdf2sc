//! The corners of an outline in true size: from the confirmed sizes, and where a round meets a line or
//! another round from the round itself. In the paper's directions: to the right, and up.
//! Provenance: original code; plane geometry. The rules of tools/roundtrip/corners.py, and more for a round at a slanted edge.

use super::apart::apart;
use super::lost::no_shared_place;
use super::num::{Num, sizes_in};
use super::outer::{Corner, Loop};
use super::page::{Arc, P, dist, near};
use super::places::{AGREE, Round, Solver};
use super::sides::{runs, upward};
use super::{Res, Stop, stop};

pub type Spot = [Num; 2];

/// mm: a place that was measured may lie so far beside the round that it is on. More is a question.
const SLIP: f64 = 0.2;

/// One side of an outline in true size.
#[derive(Clone, Debug)]
pub enum Side {
    Line(Spot, Spot),
    /// Middle, start, end, and whether it runs clockwise on the paper.
    Arc(Spot, Spot, Spot, bool),
    Circle(Spot, Num),
}

fn gap(a: &Spot, b: &Spot) -> f64 {
    dist([a[0].value, a[1].value], [b[0].value, b[1].value])
}

/// A point of the page in the paper's directions of its view, in true size.
pub fn spot(solver: &Solver, view: usize, p: P) -> Res<Spot> {
    let role = solver.views[view].role;
    let along = |k: usize| -> Res<Num> {
        let (_, at) = solver.place(view, k, p[k])?;
        Ok(at.times(upward(role, k)))
    };
    Ok([along(0)?, along(1)?])
}

/// mm: so near to its round a corner is on it.
const EXACT: f64 = 1e-7;

struct Outline<'a> {
    solver: &'a Solver<'a>,
    view: usize,
    rounds: &'a [Round],
    all: &'a [Corner],
}

fn off(what: &Num) -> Stop {
    apart(what)
}

impl Outline<'_> {
    fn spot(&self, p: P) -> Res<Spot> {
        spot(self.solver, self.view, p)
    }

    fn corner(&self, i: usize) -> &Corner {
        &self.all[i % self.all.len()]
    }

    fn before(&self, i: usize) -> &Corner {
        self.corner(i + self.all.len() - 1)
    }

    /// The true middle and radius of an arc.
    fn round(&self, arc: &Arc) -> Res<(Spot, Num)> {
        let known = self.rounds.iter().find(|r| r.arc.id == arc.id);
        let round = known.ok_or_else(|| stop("a round without a size", ""))?;
        Ok((self.spot(arc.centre)?, round.radius.clone()))
    }

    /// A corner of an outline. Where a round meets a straight side, it has to lie on that round: two places
    /// that look like one on paper are told apart by it, and a corner without a size of its own follows
    /// from it.
    fn joint(&self, i: usize, depth: usize) -> Res<Spot> {
        if let Some(at) = self.smooth(i, depth)? {
            return Ok(at);
        }
        let p = self.corner(i).at;
        let (after, before) = (self.corner(i).arc, self.before(i).arc);
        if let Some(at) = self.at_slanted(i)? {
            return Ok(at);
        }
        let mut at = self.spot(p);
        let sides = [
            (after, before, self.before(i).at),
            (before, after, self.corner(i + 1).at),
        ];
        for (arc, other, q) in sides {
            let Some(arc) = arc else { continue };
            let (c, r) = self.round(&arc)?;
            let k = (0..2)
                .find(|k| near(p[*k], q[*k], 0.1))
                .filter(|_| other.is_none());
            // A size to this corner can be rounded. Then the round says where it is, or the arc would not end there (#188).
            let most = if k.is_some() { EXACT } else { AGREE };
            let wrong = match &at {
                Ok(at) if (gap(at, &c) - r.value).abs() < most => continue,
                Ok(at) => {
                    off(&Num::root(&[(1.0, &at[0].sub(&c[0])), (1.0, &at[1].sub(&c[1]))]).sub(&r))
                }
                Err(why) => why.clone(),
            };
            let Some(k) = k else {
                return Err(wrong);
            };
            let (_, side) = self.solver.place(self.view, k, p[k])?;
            let side = side.times(upward(self.solver.views[self.view].role, k));
            let far = match (beside(&c, &r, k, &side, p[1 - k] > arc.centre[1 - k]), &at) {
                (Ok(far), _) => far,
                // The round is a hair too small for its side: then the given place is as good as before.
                (Err(_), Ok(at)) if (gap(at, &c) - r.value).abs() < AGREE => continue,
                (Err(why), _) => return Err(why),
            };
            at = Ok(if k == 0 { [side, far] } else { [far, side] });
        }
        at
    }

    /// A corner where a round meets a slanted line with a bend, when its two places are not both given: one is enough, and the
    /// other follows from the round (#201). Measured apart, the two would lie beside it.
    fn at_slanted(&self, i: usize) -> Res<Option<Spot>> {
        let p = self.corner(i).at;
        let (arc, q) = match (self.corner(i).arc, self.before(i).arc) {
            (Some(arc), None) => (arc, self.before(i).at),
            (None, Some(arc)) => (arc, self.corner(i + 1).at),
            _ => return Ok(None),
        };
        if (0..2).any(|k| near(p[k], q[k], 0.1)) {
            return Ok(None);
        }
        let place = |k: usize| -> Res<Num> {
            let (_, at) = self.solver.place(self.view, k, p[k])?;
            Ok(at.times(upward(self.solver.views[self.view].role, k)))
        };
        // Along this way a slip moves the corner least. When both are alike, one size may serve more corners.
        let away = |k: usize| (p[k] - arc.centre[k]).abs();
        let level = |k: usize| self.all.iter().filter(|c| near(c.at[k], p[k], 0.1)).count();
        let best = usize::from(if near(away(0), away(1), 0.1) {
            level(1) > level(0)
        } else {
            away(1) < away(0)
        });
        let (k, side, other) = match (place(best), place(1 - best)) {
            (Ok(side), Ok(other)) => match (self.is_measured(&side), self.is_measured(&other)) {
                (false, false) => return Ok(None),
                (true, false) => (1 - best, other, Some(side)),
                (_, true) => (best, side, Some(other)),
            },
            // What was measured for something else would move the other place by more than its own slip.
            (Err(_), Ok(side)) if !self.is_measured(&side) => (1 - best, side, None),
            (side, _) => (best, side?, None),
        };
        let (c, r) = self.round(&arc)?;
        let far = beside(&c, &r, k, &side, p[1 - k] > arc.centre[1 - k])?;
        if other.is_some_and(|other| !near(other.value, far.value, SLIP)) {
            return Ok(None);
        }
        Ok(Some(if k == 0 { [side, far] } else { [far, side] }))
    }

    /// Whether a size that no text gives leads to this place.
    fn is_measured(&self, at: &Num) -> bool {
        let sizes = self.solver.sizes;
        sizes_in(&at.text()).any(|i| sizes.iter().any(|s| s.size == i && s.measured))
    }

    /// A corner where a round runs without a bend into a slanted line or into another round: it follows from
    /// the round and from what lies at the other end of the line. The page only says on which side.
    fn smooth(&self, i: usize, depth: usize) -> Res<Option<Spot>> {
        let n = self.all.len();
        let p = self.corner(i).at;
        let (after, before) = (self.corner(i).arc, self.before(i).arc);
        if let (Some(b), Some(a)) = (before, after) {
            return self.two_rounds(p, &b, &a);
        }
        let (arc, k) = match (after, before) {
            (Some(arc), _) => (arc, (i + n - 1) % n),
            (_, Some(arc)) => (arc, (i + 1) % n),
            _ => return Ok(None),
        };
        let far = self.all[k].at;
        let level = (p[0] - far[0]).abs().min((p[1] - far[1]).abs()) < 0.1;
        if level || !touches(&arc, p, far) {
            return Ok(None);
        }
        let other = if after.is_some() {
            self.before(k).arc
        } else {
            self.all[k].arc
        };
        let (c, r) = self.round(&arc)?;
        let (d, s, beyond) = match other.filter(|o| touches(o, far, p)) {
            Some(o) => {
                let (d, s) = self.round(&o)?;
                (d, s, [far[0] - o.centre[0], far[1] - o.centre[1]])
            }
            // Each step goes on to the next corner: around the whole outline is far enough.
            None if depth < n => (self.joint(k, depth + 1)?, Num::zero(), [0.0; 2]),
            None => return Err(stop("a place without a size", "")),
        };
        // The paper's y goes down.
        let look = [
            (p[0] - arc.centre[0]) / arc.radius,
            (arc.centre[1] - p[1]) / arc.radius,
        ];
        let same = beyond[0] * look[0] - beyond[1] * look[1] > 0.0;
        let s = s.times(if same { 1.0 } else { -1.0 });
        let way = [d[0].sub(&c[0]), d[1].sub(&c[1])];
        let (long, gap) = (Num::root(&[(1.0, &way[0]), (1.0, &way[1])]), r.sub(&s));
        if long.value <= gap.value.abs() {
            return Err(off(&gap.sub(&long)));
        }
        let across = Num::root(&[(1.0, &long), (-1.0, &gap)]);
        let toward = |sign: f64| -> Spot {
            let t = across.times(sign);
            [
                gap.mul(&way[0]).sub(&t.mul(&way[1])),
                gap.mul(&way[1]).add(&t.mul(&way[0])),
            ]
        };
        let square = long.value * long.value;
        let miss = |w: &Spot| dist([w[0].value / square, w[1].value / square], look);
        let ways = [toward(1.0), toward(-1.0)];
        let best = &ways[usize::from(miss(&ways[1]) < miss(&ways[0]))];
        let along = |k: usize| c[k].add(&r.mul(&best[k].div(&long.mul(&long))));
        Ok(Some([along(0), along(1)]))
    }

    fn two_rounds(&self, p: P, before: &Arc, after: &Arc) -> Res<Option<Spot>> {
        let apart = dist(before.centre, after.centre);
        let inside = near((apart - before.radius).abs(), after.radius, 0.1);
        if !inside && !near(apart + before.radius, after.radius, 0.1) {
            return Ok(None);
        }
        let ((c, r), (d, s)) = (self.round(before)?, self.round(after)?);
        let way = [d[0].sub(&c[0]), d[1].sub(&c[1])];
        let long = Num::root(&[(1.0, &way[0]), (1.0, &way[1])]);
        if long.value < AGREE {
            return Ok(None);
        }
        let (b, a) = (before.centre, after.centre);
        let same = (p[0] - b[0]) * (a[0] - b[0]) + (p[1] - b[1]) * (a[1] - b[1]) > 0.0;
        let r = r.times(if same { 1.0 } else { -1.0 });
        let along = |k: usize| c[k].add(&r.mul(&way[k].div(&long)));
        let at = [along(0), along(1)];
        if (gap(&at, &d) - s.value).abs() > AGREE {
            return Err(off(&long.sub(&r).sub(&s)));
        }
        Ok(Some(at))
    }
}

/// Where the round with this middle and radius is at `side` along k: the place along the other way. `right`: beyond the
/// middle on the page.
fn beside(c: &Spot, r: &Num, k: usize, side: &Num, right: bool) -> Res<Num> {
    let beside = side.sub(&c[k]);
    if r.value < beside.value.abs() {
        return Err(off(&beside.sub(r)));
    }
    let half = Num::root(&[(1.0, r), (-1.0, &beside)]);
    // The paper's y goes down, the true one up.
    let sign = if right == (k == 1) { 1.0 } else { -1.0 };
    Ok(c[1 - k].add(&half.times(sign)))
}

/// Does the line from p, an end of the arc, to `far` go on without a bend?
fn touches(arc: &Arc, p: P, far: P) -> bool {
    let (c, long) = (arc.centre, dist(p, far));
    let along = (p[0] - c[0]) * (far[0] - p[0]) + (p[1] - c[1]) * (far[1] - p[1]);
    long > 0.0 && along.abs() / long < 0.03 * arc.radius + 0.05
}

/// A loop of a view in true size.
pub fn outline(solver: &Solver, view: usize, of: &Loop, rounds: &[Round]) -> Res<Vec<Side>> {
    let all = of.corners();
    let me = Outline {
        solver,
        view,
        rounds,
        all,
    };
    if let Loop::Circle(c) = of {
        let (centre, radius) = me.round(c)?;
        return Ok(vec![Side::Circle(centre, radius)]);
    }
    no_shared_place(solver, view, all)?;
    let points = (0..all.len())
        .map(|i| me.joint(i, 0))
        .collect::<Res<Vec<Spot>>>()?;
    let mut out = Vec::new();
    for (i, corner) in all.iter().enumerate() {
        let (p, q) = (points[i].clone(), points[(i + 1) % points.len()].clone());
        out.push(match corner.arc {
            None => Side::Line(p, q),
            // The page's arcs run clockwise as the page is seen.
            Some(arc) => Side::Arc(me.spot(arc.centre)?, p, q, corner.forward),
        });
    }
    Ok(out)
}

/// The axis along the paper's k of a view and the true place, from a place in the paper's directions.
pub fn on_axis(role: super::page::Role, k: usize, at: &Num) -> (usize, Num) {
    (runs(role)[k].0, at.times(upward(role, k)))
}
