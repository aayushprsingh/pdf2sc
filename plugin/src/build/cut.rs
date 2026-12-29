//! A view of a plate or a block that is a section: the walls and floors of the holes that it is cut through stand in it as
//! edges, and from them follows where it is cut. That is mostly the middle of the holes. When the walls stand closer
//! together than the hole is wide, it is cut beside the middle, and how far follows from the two.
//! Provenance: original code; plane geometry.

use super::explain::{Floor, floor_at, shown, way};
use super::outer::Loop;
use super::page::{Arc, Line, near};
use super::places::Solver;
use super::sheet::Section;
use super::sides::{runs, toward};
use super::{Res, stop};

pub const NOT_ONE: &str = "a section that does not show in one way where it is cut";

/// Points: how far a wall may be from where it should be. The places of a file can be rounded.
const SLIP: f64 = 0.25;

/// Where it can be cut: the view that shows a hole, the paper's way across the cut there, the middle of the hole on it, and
/// from where to where the cut can lie beside that middle, on the axis in points.
#[derive(Clone, Copy)]
struct Plane {
    view: usize,
    k: usize,
    middle: f64,
    along: f64,
    low: f64,
    high: f64,
}

impl Plane {
    fn both(&self, other: &Plane) -> Option<Plane> {
        let (low, high) = (self.low.max(other.low), self.high.min(other.high));
        let mut out = if self.is_middle() { *self } else { *other };
        (out.low, out.high) = (low, high);
        (low <= high).then_some(out)
    }

    /// Whether the cut can go through the middle of its hole.
    fn is_middle(&self) -> bool {
        self.low <= self.along && self.along <= self.high
    }

    fn at(&self) -> f64 {
        if self.is_middle() {
            self.along
        } else {
            (self.low + self.high) / 2.0
        }
    }
}

/// How a wall can stand to its hole.
#[derive(Clone, Copy)]
enum How {
    /// At the side of the circle, within so many points.
    Middle(f64),
    /// Nearer to the middle, and with another wall as far on the other side.
    Beside,
}

/// The cuts that have a wall of a hole at this place of an axis.
fn planes(
    solver: &Solver,
    loops: &[Loop],
    view: usize,
    line: (usize, f64),
    how: How,
) -> Vec<Plane> {
    let (k, on_page) = line;
    let (axis, at) = solver.on(view, k, on_page);
    let look = toward(solver.views[view].role).0;
    let mut out = Vec::new();
    for (i, w) in solver.views.iter().enumerate().filter(|(i, _)| *i != view) {
        let ways = runs(w.role);
        let Some(j) = (0..2).find(|j| ways[*j].0 == axis && ways[1 - j].0 == look) else {
            continue;
        };
        let own = loops[i].arcs();
        let seen = w.arcs.iter();
        let seen = seen.filter(|c| c.whole() && !own.contains(&c.id));
        let behind = solver.hidden.iter().filter(|(v, _)| *v == i);
        for c in seen.chain(behind.map(|(_, r)| &r.arc)) {
            let half = at - solver.on(i, j, c.centre[j]).1;
            let along = solver.on(i, 1 - j, c.centre[1 - j]).1;
            let plane = |low: f64, high: f64| Plane {
                view: i,
                k: 1 - j,
                middle: c.centre[1 - j],
                along,
                low: along + low,
                high: along + high,
            };
            match how {
                How::Middle(slip) if near(half.abs(), c.radius, slip) => {
                    out.push(plane(-0.25, 0.25));
                }
                How::Beside if half.abs() < c.radius + SLIP => {
                    // The other wall of the same hole.
                    let other = |l: &Line| {
                        let there = solver.on(view, k, l.0[k]).1;
                        near(l.0[k], l.1[k], 0.05) && near(there, at - 2.0 * half, SLIP)
                    };
                    if solver.views[view].lines.iter().any(other) {
                        out.extend(beside(c, half.abs()).map(|[a, b]| plane(a, b)));
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// How far from the middle of a circle a cut is whose walls are so far from the middle, to the one side or the other.
fn beside(c: &Arc, half: f64) -> [[f64; 2]; 2] {
    let off = |half: f64| {
        let square = c.radius * c.radius - half * half;
        square.max(0.0).sqrt()
    };
    let (low, high) = (off(half + SLIP), off((half - SLIP).max(0.0)));
    [[-high, -low], [low, high]]
}

type Found = (Vec<Line>, Option<Section>);

fn cut_so(
    solver: &Solver,
    loops: &[Loop],
    view: usize,
    floors: &[Floor],
    how: How,
) -> Res<(Found, bool)> {
    let v = &solver.views[view];
    let (mut lines, mut all) = (Vec::new(), true);
    let mut found: Option<Vec<Plane>> = None;
    for line in &v.lines {
        let Some(k) = way(line.0, line.1).filter(|_| !shown(solver, loops, view, line)) else {
            continue;
        };
        let at = solver.on(view, k, line.0[k]).1;
        let floor = |f: &Floor| floor_at(solver, f, view, k).is_some_and(|p| near(p, at, 0.6));
        let here = planes(solver, loops, view, (k, line.0[k]), how);
        if !here.is_empty() {
            found = Some(match found {
                None => here,
                Some(old) => old
                    .iter()
                    .flat_map(|p| here.iter().filter_map(|h| p.both(h)))
                    .collect(),
            });
            lines.push(*line);
        } else if floors.iter().any(floor) {
            lines.push(*line);
        } else {
            all = false;
        }
        // The same cut once, so that the list stays short.
        if let Some(planes) = &mut found {
            planes.sort_by(|a, b| a.at().total_cmp(&b.at()));
            planes.dedup_by(|a, b| near(a.at(), b.at(), 0.5));
        }
    }
    let Some(planes) = found else {
        return Ok(((lines, None), all));
    };
    let one = match planes.as_slice() {
        [one] => one,
        // The same picture from both sides of the middle. Which one it is the look at the built part decides.
        [one, other]
            if near(one.along, other.along, 0.5)
                && near(one.at() + other.at(), 2.0 * one.along, 1.0) =>
        {
            one
        }
        _ => return Err(stop(NOT_ONE, v.called())),
    };
    let (axis, sign) = toward(v.role);
    let w = &solver.views[one.view];
    let [low, high] = [[w.x0, w.x1], [w.y0, w.y1]][one.k];
    let place = |at: f64| Ok(solver.place(one.view, one.k, at)?.1.value);
    let mut at = place(one.middle)?;
    if !one.is_middle() {
        // So many mm for a point: only for the look, and never for a size of the part.
        let scale = (place(high)? - place(low)?).abs() / (high - low);
        at += (one.at() - one.along) * scale;
    }
    let section = Section {
        view,
        axis,
        sign,
        at,
    };
    Ok(((lines, Some(section)), all))
}

/// The lines of a hatched view that only a cut shows, and where it is cut. None when it shows no hole from inside.
pub fn cut(solver: &Solver, loops: &[Loop], view: usize, floors: &[Floor]) -> Res<Found> {
    let ways = [How::Middle(SLIP), How::Beside];
    for how in ways {
        if let Ok((found, true)) = cut_so(solver, loops, view, floors, how) {
            return Ok(found);
        }
    }
    cut_so(solver, loops, view, floors, How::Middle(0.6)).map(|out| out.0)
}
