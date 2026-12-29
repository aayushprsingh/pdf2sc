//! What the views show of a round that lies behind the part, so that its own view has it only dashed (#110): a boss on the far
//! side, or a hole that begins there and ends in the part. The outlines of the other views say which of the two it is. When they
//! do not, it is a question.
//! Provenance: original code; plane geometry.

use super::floors::{Face, places};
use super::num::Num;
use super::page::{Arc, View, dist, joined, near};
use super::places::{Round, Solver};
use super::prism::Prism;
use super::round_sizes::ONLY_DASHED;
use super::sides::{page_at, runs, toward};
use super::windows::{covered, crossings};
use super::{Given, Res, Stop, stop};

/// Points: two places that are one.
const NEAR: f64 = 0.6;
/// Points: just beside a place, and the least height of a boss or depth of a hole.
const BESIDE: f64 = 1.0;

/// A view from the side: its number, and the paper's way across the depth.
type Across = (usize, usize);

pub struct Boss<'a> {
    pub view: usize,
    pub round: &'a Round,
    /// The face that it stands on, and its own end.
    pub back: Face,
    pub end: Face,
}

/// A hole from behind: its view, its round, and the face that it begins at.
type Blind<'a> = (usize, &'a Round, Face);

/// What a view from the side shows at a hidden round.
enum Shown {
    /// The part goes farther back there, exactly as wide as the round.
    Boss { back: Face, end: Face },
    /// It does not.
    Flat(Face),
}

pub fn question(given: &Given, why: &str) -> Stop {
    stop(ONLY_DASHED, &format!("{}; {why}", given.name()))
}

impl Solver<'_> {
    /// The sizes that no round in full lines has, at the circles that only dashed lines show.
    pub fn hidden_rounds(&mut self) -> Res<()> {
        let views = self.views;
        for (i, v) in views.iter().enumerate() {
            let whole = joined(&v.dashed_arcs).into_iter().filter(Arc::whole);
            let arcs: Vec<Arc> = whole.enumerate().map(|(id, a)| Arc { id, ..a }).collect();
            if !arcs.is_empty() {
                let hidden = View { arcs, ..v.clone() };
                let (rounds, _) = self.sized(i, &hidden, true)?;
                self.hidden.extend(rounds.into_iter().map(|r| (i, r)));
            }
        }
        Ok(())
    }
}

impl Prism<'_> {
    /// How near to the eye of a view a place is, in points.
    fn up(&self, view: usize, f: &Face) -> f64 {
        toward(self.solver.views[view].role).1 * self.solver.on(f.view, f.k, f.at).1
    }

    pub fn true_place(&self, f: &Face) -> Res<Num> {
        Ok(self.solver.place(f.view, f.k, f.at)?.1)
    }

    fn across(&self, view: usize) -> Vec<Across> {
        let views = self.solver.views;
        let deep = toward(views[view].role).0;
        let way = |i: usize| (0..2).find(|k| runs(views[i].role)[1 - k].0 == deep);
        let all = (0..views.len()).filter(|i| *i != view);
        all.filter_map(|i| Some((i, way(i)?))).collect()
    }

    /// Where the middle of a round of `view` lies in a view from the side.
    fn middle(&self, view: usize, (i, k): Across, arc: &Arc) -> Option<f64> {
        let views = self.solver.views;
        let axis = runs(views[i].role)[k].0;
        let j = (0..2).find(|j| runs(views[view].role)[*j].0 == axis)?;
        let along = self.solver.on(view, j, arc.centre[j]).1;
        Some(page_at(&views[i], k, along))
    }

    /// The faces of the part there, from the farthest one from the eye of `view` to the nearest one.
    fn faces(&self, view: usize, (i, k): Across, at: f64) -> Vec<Face> {
        let ends = crossings(&self.loops[i], k, at).into_iter();
        let face = |at| Face {
            view: i,
            k: 1 - k,
            at,
        };
        let mut out: Vec<Face> = ends.map(face).collect();
        out.sort_by(|a, b| self.up(view, a).total_cmp(&self.up(view, b)));
        out
    }

    /// None when this view does not say it.
    fn shown_from(&self, view: usize, side: Across, arc: &Arc) -> Option<Shown> {
        let (middle, r) = (self.middle(view, side, arc)?, arc.radius);
        if r < 2.0 * BESIDE {
            return None;
        }
        let far = |off: f64| self.faces(view, side, middle + off).first().copied();
        let same = |a: &Face, b: &Face| near(self.up(view, a), self.up(view, b), NEAR);
        let (end, inside) = (far(0.0)?, [far(BESIDE - r)?, far(r - BESIDE)?]);
        let [back, other] = [far(-r - BESIDE)?, far(r + BESIDE)?];
        if !inside.iter().all(|f| same(f, &end)) || !same(&back, &other) {
            None
        } else if same(&back, &end) {
            Some(Shown::Flat(end))
        } else if self.up(view, &end) < self.up(view, &back) - BESIDE {
            Some(Shown::Boss { back, end })
        } else {
            None
        }
    }

    /// Whether the step that a view from the side shows at a hidden round is as wide as another one too, which has a size of its
    /// own: then nothing says whose it is.
    fn of_another_too(&self, view: usize, side: Across, round: &Round) -> bool {
        let middle = |r: &Round| self.middle(view, side, &r.arc);
        let steps = |r: &Round| {
            let shown = self.shown_from(view, side, &r.arc);
            matches!(shown, Some(Shown::Boss { .. }))
        };
        let there = |r: &Round| {
            let both = middle(round).zip(middle(r));
            both.is_some_and(|(a, b)| near(a, b, round.arc.radius))
        };
        let others = self.solver.hidden.iter().filter(|(v, _)| *v == view);
        others
            .map(|(_, r)| r)
            .any(|r| r.given != round.given && there(r) && steps(r))
    }

    /// Whether nothing else than these bosses of a view stands behind the face that they stand on: that is cut away for them.
    pub fn stand_alone(&self, view: usize, bosses: &[&Boss]) -> bool {
        let up = |f: &Face| self.up(view, f);
        let back = up(&bosses[0].back);
        if !bosses.iter().all(|b| near(up(&b.back), back, NEAR)) {
            return false;
        }
        self.across(view).into_iter().all(|(i, k)| {
            let one = |b: &&Boss| {
                let middle = self.middle(view, (i, k), &b.round.arc)?;
                let r = b.round.arc.radius;
                Some(([middle - r, middle + r], up(&b.end)))
            };
            let spans: Vec<([f64; 2], f64)> = bosses.iter().filter_map(one).collect();
            let mut at: Vec<f64> = spans.iter().flat_map(|s| s.0).collect();
            for c in self.loops[i].corners() {
                at.push(c.at[k]);
                at.extend(c.arc.iter().flat_map(Arc::extremes).map(|p| p[k]));
            }
            at.sort_by(f64::total_cmp);
            let wide = at.windows(2).filter(|w| w[1] - w[0] > 2.0 * NEAR);
            wide.map(|w| (w[0] + w[1]) / 2.0).all(|at| {
                let Some(far) = self.faces(view, (i, k), at).first().map(up) else {
                    return true;
                };
                let here = spans.iter().filter(|(s, _)| s[0] < at && at < s[1]);
                match here.map(|s| s.1).min_by(f64::total_cmp) {
                    Some(end) => near(far, end, NEAR),
                    None => far > back - NEAR,
                }
            })
        })
    }

    /// The floor of a hole from behind that begins at `top`, as the dashed lines of the other views show it, or the cut ones.
    pub fn floor_behind(&self, view: usize, round: &Round, top: &Face) -> Option<Face> {
        let views = self.solver.views;
        let (r, up) = (round.arc.radius, |f: &Face| self.up(view, f));
        let deep = toward(views[view].role).0;
        let mut found: Option<Face> = None;
        for (i, k) in self.across(view) {
            let (w, middle) = (&views[i], self.middle(view, (i, k), &round.arc)?);
            // Another round that is as wide and as far along can have drawn these lines.
            let other = |(n, o): &(usize, Round)| {
                let there = || self.middle(*n, (i, k), &o.arc);
                o.given != round.given
                    && toward(views[*n].role).0 == deep
                    && near(o.arc.radius, r, NEAR)
                    && there().is_some_and(|m| near(m, middle, NEAR))
            };
            if self.solver.radii.iter().any(other) {
                continue;
            }
            let mut lines = w.dashed.clone();
            if self.hatched == Some(i) {
                lines.extend(&w.lines);
            }
            let from = page_at(w, 1 - k, self.solver.on(top.view, top.k, top.at).1);
            let near_face = self.faces(view, (i, k), middle).last().map(up)?;
            let is_floor = |f: &Face| {
                let (low, high) = (from.min(f.at), from.max(f.at));
                let walls = [middle - r, middle + r];
                up(top) + BESIDE < up(f)
                    && up(f) < near_face - BESIDE
                    && walls.iter().all(|at| covered(&lines, k, *at, low, high))
                    && covered(&lines, 1 - k, f.at, walls[0], walls[1])
            };
            let level = |at| Face {
                view: i,
                k: 1 - k,
                at,
            };
            let levels = places(&lines, 1 - k).into_iter().map(level);
            let levels: Vec<Face> = levels.filter(is_floor).collect();
            let &[floor] = levels.as_slice() else {
                continue;
            };
            if found.is_some_and(|known| !near(up(&known), up(&floor), NEAR)) {
                return None;
            }
            found = Some(floor);
        }
        found
    }

    /// The bosses among the hidden rounds, and the holes, each with the face that it begins at.
    pub fn told_apart(&self) -> Res<(Vec<Boss<'_>>, Vec<Blind<'_>>)> {
        let (mut bosses, mut holes) = (Vec::new(), Vec::new());
        for (view, round) in &self.solver.hidden {
            let (view, given) = (*view, &self.solver.sizes[round.given]);
            let up = |f: &Face| self.up(view, f);
            let sides = self.across(view).into_iter();
            let (mut boss, mut flat): (Option<(Face, Face)>, Option<Face>) = (None, None);
            let unclear = || {
                question(
                    given,
                    "the other views do not show whether it is a boss or a hole",
                )
            };
            for (side, shown) in
                sides.filter_map(|s| Some((s, self.shown_from(view, s, &round.arc)?)))
            {
                match shown {
                    Shown::Boss { .. } if self.of_another_too(view, side, round) => {}
                    Shown::Boss { back, end } => {
                        let same = |b: &(Face, Face)| {
                            near(up(&b.0), up(&back), NEAR) && near(up(&b.1), up(&end), NEAR)
                        };
                        if boss.as_ref().is_some_and(|b| !same(b)) {
                            return Err(unclear());
                        }
                        boss = Some((back, end));
                    }
                    // Something beside it can stand farther back.
                    Shown::Flat(f) if flat.as_ref().is_none_or(|old| up(old) < up(&f)) => {
                        flat = Some(f);
                    }
                    Shown::Flat(_) => {}
                }
            }
            match (boss, flat) {
                (Some((back, end)), None) => bosses.push(Boss {
                    view,
                    round,
                    back,
                    end,
                }),
                (None, Some(face)) => holes.push((view, round, face)),
                _ => return Err(unclear()),
            }
        }
        for (view, round, face) in &mut holes {
            let mine: Vec<&Boss> = bosses.iter().filter(|b| b.view == *view).collect();
            let around = |b: &&&Boss| {
                let (wide, own) = (&b.round.arc, &round.arc);
                dist(wide.centre, own.centre) + own.radius < wide.radius + NEAR
            };
            let behind = |b: &&&Boss| self.up(*view, &b.back) > self.up(*view, face) + NEAR;
            let begins = match mine.iter().find(around) {
                Some(b) => Some(b.end),
                None => mine.iter().find(behind).map(|b| b.back),
            };
            if let Some(begins) = begins {
                *face = begins;
            }
        }
        Ok((bosses, holes))
    }
}
