//! Drilling and checking holes seen only from the side (#105): extrudes each matched hole along its unshown axis,
//! explains its dashed walls, and passes its middles and threads to the solver and look-back check.
//! Provenance: original code; plane geometry.

use super::corners::{Side, Spot};
use super::look_thread::{Threaded, shown_as};
use super::num::Num;
use super::page::{Role, View, dist, near};
use super::prism::{Hole, Prism};
use super::sides::{runs, upward};
use super::steps::{Cut, Script};
use super::{Draft, Given, Res, stop};

/// A hole whose circle no view shows, seen only from the side as dashed walls.
pub const SIDE_ONLY: &str = "a hole that is seen only from the side";

#[derive(Clone, Copy)]
pub struct SideWall {
    pub view: usize,
    pub across_k: usize,
    pub trans_axis: usize,
    pub middle: f64,
    pub r: f64,
    pub outer: f64,
    pub edge: f64,
}

#[derive(Clone)]
pub struct SideHole {
    pub axis: usize,
    pub size: usize,
    pub drawn: f64,
    pub outer: f64,
    pub sides: Vec<SideWall>,
}

/// Marks the `Diameter` sizes belonging to `holes` as used in `solver`.
pub(super) fn mark_used(solver: &mut super::places::Solver, holes: &[SideHole]) {
    for (i, s) in solver.sizes.iter().enumerate() {
        if holes.iter().any(|h| h.size == s.size) {
            solver.used.insert(i);
        }
    }
}

/// Whether two dashed lines in `v` running along `1 - k` lie evenly about `value`.
pub(super) fn between_dashed(v: &View, k: usize, value: f64) -> bool {
    let xs: Vec<f64> = v
        .dashed
        .iter()
        .filter(|(a, b)| near(a[k], b[k], 0.05) && dist(*a, *b) > 0.5)
        .map(|(a, _)| a[k])
        .collect();
    xs.iter().any(|&a| {
        xs.iter()
            .any(|&b| a < b - 0.5 && near((a + b) / 2.0, value, 0.4))
    })
}

/// Whether `explain::hidden_too` sees a dashed line of a side-only hole at `(view, k, at)`.
pub fn explains(holes: &[SideHole], view: usize, k: usize, at: f64) -> bool {
    holes.iter().any(|h| {
        h.sides.iter().any(|s| {
            s.view == view && s.across_k == k && {
                let off = (s.middle - at).abs();
                h.drawn - 0.6 < off && off < h.outer + 0.6
            }
        })
    })
}

/// All threads for `Sheet` and `over::passed_over`, including side-only holes.
pub fn all_threads(views: &[View], sizes: &[Given], holes: &[SideHole]) -> Vec<Threaded> {
    let mut out = super::look_thread::threaded(views, sizes);
    out.extend(threaded(holes, sizes));
    out
}

/// Side-only threads for `Sheet` and `over::passed_over`.
pub fn threaded(holes: &[SideHole], sizes: &[Given]) -> Vec<Threaded> {
    let mut out = Vec::new();
    for h in holes {
        let Some(s) = sizes.iter().find(|s| s.size == h.size) else {
            continue;
        };
        let Some(tap) = &s.tap else { continue };
        for sw in &h.sides {
            let mut middle = [0.0; 2];
            middle[sw.across_k] = sw.middle;
            middle[1 - sw.across_k] = sw.edge;
            out.push(Threaded {
                size: s.size,
                view: sw.view,
                middle,
                drawn: h.drawn,
                outside: h.outer.max(1.1 * h.drawn * tap.major / s.value),
                radius: shown_as(tap),
                side: Some(sw.across_k),
            });
        }
    }
    out
}

impl Prism<'_> {
    /// Drills holes seen only from the side along their unshown axis.
    pub fn drill_side(
        &self,
        holes: &[SideHole],
        script: &mut Script,
        draft: &mut Draft,
    ) -> Res<()> {
        let mut grouped: Vec<(usize, Role, Cut, Vec<Side>)> = Vec::new();
        for hole in holes {
            let Some((given_idx, given)) = self
                .solver
                .sizes
                .iter()
                .enumerate()
                .find(|(_, s)| s.size == hole.size)
            else {
                continue;
            };
            self.known_words(given)?;
            if given.wider {
                return Err(stop("a counterbore without the hole in it", &given.name()));
            }
            if given.through && given.depth.is_some() {
                return Err(stop("a hole that is THRU and has a depth", &given.name()));
            }
            if given.depth.is_some() {
                return Err(stop("a depth that no hole of the part has", &given.name()));
            }
            let role = [Role::Right, Role::Front, Role::Above][hole.axis];
            let [low, high] = self.reach_axis(hole.axis, role)?;
            let axes = runs(role).map(|r| r.0);
            let place_on_axis = |target: usize, k: usize| -> Res<_> {
                let sw = hole
                    .sides
                    .iter()
                    .find(|s| s.trans_axis == target)
                    .ok_or_else(|| stop(SIDE_ONLY, &given.name()))?;
                let (_, pos) = self.solver.place(sw.view, sw.across_k, sw.middle)?;
                Ok(pos.times(upward(role, k)))
            };
            let centre: Spot = [place_on_axis(axes[0], 0)?, place_on_axis(axes[1], 1)?];
            let cut = Cut::Through([low, high]);
            let circle = Side::Circle(centre, given.num().times(0.5));
            if !given.is_through() && !self.thick.is_some_and(|t| t.through) {
                let mut names: Vec<&'static str> = hole
                    .sides
                    .iter()
                    .map(|s| self.solver.views[s.view].called())
                    .collect();
                names.dedup();
                let told = format!(
                    "the hole {} goes through: the drawing does not say it, and {} show its walls from face to face",
                    given.name(),
                    names.join(" and ")
                );
                draft.takes(given.noted, told);
            }
            if let Some(entry) = grouped
                .iter_mut()
                .find(|(idx, r, c, _)| *idx == given_idx && *r == role && *c == cut)
            {
                entry.3.push(circle);
            } else {
                grouped.push((given_idx, role, cut, vec![circle]));
            }
        }
        for (given_idx, role, cut, circles) in grouped {
            let hole = Hole {
                given: given_idx,
                cut,
                circles,
            };
            self.drill_on(role, hole, script, draft);
        }
        Ok(())
    }

    fn reach_axis(&self, axis: usize, role: Role) -> Res<[Num; 2]> {
        if let Some(thick) = self.thick {
            return Ok([Num::zero(), thick.num()]);
        }
        for (i, w) in self.solver.views.iter().enumerate() {
            for k in 0..2 {
                if runs(w.role)[k].0 != axis {
                    continue;
                }
                let ends = if k == 0 { [w.x0, w.x1] } else { [w.y0, w.y1] };
                let (_, a) = self.solver.place(i, k, ends[0])?;
                let (_, b) = self.solver.place(i, k, ends[1])?;
                return Ok(if a.value < b.value { [a, b] } else { [b, a] });
            }
        }
        let called = match role {
            Role::Right => "the view from the right",
            Role::Front => "the front view",
            _ => "the view from above",
        };
        Err(stop("a direction that no view shows", called))
    }
}
