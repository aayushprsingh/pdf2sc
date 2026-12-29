//! Whether a hole goes through when no word beside it says so (#128): another view shows its two walls, hidden or cut, all the
//! way from face to face, or as far as the floor of a counterbore around it. A wall that something else at the same height may
//! have drawn says nothing: then only the view of its end shows the hole (unseen.rs).
//! Provenance: original code; plane geometry.

use super::outer::Loop;
use super::page::{Arc, Line, dist, near};
use super::places::{Round, Solver};
use super::prism::Prism;
use super::sides::{page_at, runs, toward};
use super::thread_depth::UNCLEAR;
use super::unseen::hole;
use super::windows::{covered, crossings};
use super::{Given, Res, stop};

/// Points: two places that are one.
pub const NEAR: f64 = 0.6;
/// Points: two holes at one height whose radii differ by less may be drawn by the same lines.
const ALIKE: f64 = 1.5;

/// The rule for a hole that nobody can know the depth of.
pub const NO_DEPTH_AT_ALL: &str = "a circle that is neither THRU nor has a depth";

/// How far from its middle the walls of a round may be drawn. A thread is drawn at its core, its drill or its outside.
pub fn reach(r: f64, given: Option<&Given>) -> [f64; 2] {
    let tap = given.and_then(|g| Some((g.tap.as_ref()?, r / g.value)));
    tap.map_or([r, r], |(t, by)| {
        [r.min(t.core * by), 1.1 * r.max(t.major * by)]
    })
}

/// From where to where along `axis` something else than this hole may have drawn a line that looks like a wall of it: another
/// round, a slot, a window, a step of the outline, a hidden edge or a hole from behind, in each view that looks the way the hole goes.
fn others(solver: &Solver, view: usize, round: &Round, axis: usize) -> Vec<[f64; 2]> {
    let deep = toward(solver.views[view].role).0;
    let middle = [0, 1].map(|j| solver.on(view, j, round.arc.centre[j]));
    let r = round.arc.radius;
    let mut out = Vec::new();
    for (n, v) in solver.views.iter().enumerate() {
        let way = (0..2).find(|j| runs(v.role)[*j].0 == axis);
        let Some(j) = way.filter(|_| toward(v.role).0 == deep) else {
            continue;
        };
        let along = |at: f64| solver.on(n, j, at).1;
        let mut spot = |at: f64| out.push([along(at) - NEAR, along(at) + NEAR]);
        for (a, b) in v.lines.iter().chain(&v.dashed) {
            spot(a[j]);
            spot(b[j]);
        }
        let rounds = || v.arcs.iter().chain(&v.dashed_arcs);
        let open = rounds().filter(|c| !c.whole());
        open.flat_map(Arc::extremes).for_each(|p| spot(p[j]));
        // The hole itself, also as it is seen from the other side, with the other rounds about its middle.
        let itself = |c: &Arc| {
            (0..2).all(|m| {
                let (its, at) = solver.on(n, m, c.centre[m]);
                middle.iter().any(|q| q.0 == its && near(q.1, at, 1.0))
            })
        };
        for c in rounds().filter(|c| c.whole() && !itself(c)) {
            let is = |o: &&(usize, Round)| o.0 == n && o.1.arc == *c;
            let its = solver.radii.iter().find(is).map(|o| o.1.given);
            if its == Some(round.given) {
                continue; // One size for both, so both are equally deep.
            }
            let at = along(c.centre[j]);
            let [low, high] = reach(c.radius, its.map(|i| &solver.sizes[i]));
            let level = middle.iter().any(|q| q.0 == axis && near(q.1, at, NEAR));
            let more = if level && near(c.radius, r, ALIKE) {
                ALIKE
            } else {
                NEAR
            };
            out.push([at + low - more, at + high + more]);
            out.push([at - high - more, at - low + more]);
        }
    }
    out
}

/// Whether these lines run along both walls of a hole, at `middle` along the paper's k, wherever there is the part. `walls`: the
/// least and the greatest distance of a wall from the middle. `wider`: the radii of larger holes about the same middle.
/// `counts`: whether a line at this place says anything.
pub fn both_walls(
    lines: &[Line],
    of: &Loop,
    (k, middle): (usize, f64),
    walls: [f64; 2],
    wider: &[f64],
    counts: &dyn Fn(f64) -> bool,
) -> bool {
    // From one face to the floor of a larger hole, and the wall of that one from there to the other face.
    let in_two = |at: f64, sign: f64, e: &[f64]| {
        let is = |wide: f64, floor: f64| {
            let (low, high) = (at.min(wide), at.max(wide));
            let up = |a: f64, b: f64| {
                covered(lines, k, a, e[0], floor) && covered(lines, k, b, floor, e[1])
            };
            covered(lines, 1 - k, floor, low, high) && (up(at, wide) || up(wide, at))
        };
        let floors = lines.iter().filter(|l| near(l.0[1 - k], l.1[1 - k], 0.05));
        let floors: Vec<f64> = floors.map(|l| l.0[1 - k]).collect();
        let inside = |f: &&f64| e[0] + NEAR < **f && **f < e[1] - NEAR;
        wider.iter().any(|r| {
            let wide = middle + sign * r;
            counts(wide) && floors.iter().filter(inside).any(|f| is(wide, *f))
        })
    };
    let along = |sign: f64| {
        let level = lines.iter().filter(|l| near(l.0[k], l.1[k], 0.05));
        level
            .map(|l| l.0[k])
            .filter(|at| {
                let off = (at - middle) * sign;
                walls[0] - NEAR < off && off < walls[1] + NEAR && counts(*at)
            })
            .any(|at| {
                let ends = crossings(of, k, at);
                let whole = !ends.is_empty() && ends.len().is_multiple_of(2);
                let through = |e: &[f64]| covered(lines, k, at, e[0], e[1]) || in_two(at, sign, e);
                whole && ends.chunks(2).all(through)
            })
    };
    along(1.0) && along(-1.0)
}

/// The view that shows a hole going through, by walls that nothing else can have drawn. `hatched`: the view that is a section.
fn goes_on(
    solver: &Solver,
    loops: &[Loop],
    hatched: Option<usize>,
    view: usize,
    round: &Round,
) -> Option<&'static str> {
    let role = solver.views[view].role;
    let deep = toward(role).0;
    let walls = reach(round.arc.radius, Some(&solver.sizes[round.given]));
    for (i, w) in solver.views.iter().enumerate().filter(|(i, _)| *i != view) {
        let Some(k) = (0..2).find(|k| runs(w.role)[1 - k].0 == deep) else {
            continue;
        };
        let axis = runs(w.role)[k].0;
        let Some(j) = (0..2).find(|j| runs(role)[*j].0 == axis) else {
            continue;
        };
        let mut lines = w.dashed.clone();
        if hatched == Some(i) {
            lines.extend(&w.lines);
        }
        let along = solver.on(view, j, round.arc.centre[j]).1;
        let at = (k, page_at(w, k, along));
        let others = others(solver, view, round, axis);
        let around = |c: &&Arc| {
            let one = dist(c.centre, round.arc.centre) < NEAR;
            c.whole() && one && c.radius > round.arc.radius + ALIKE
        };
        let wider = solver.views[view].arcs.iter().filter(around);
        let wider: Vec<f64> = wider.map(|c| c.radius).collect();
        let own = |at: f64| {
            let along = solver.on(i, k, at).1;
            !others.iter().any(|o| o[0] < along && along < o[1])
        };
        if both_walls(&lines, &loops[i], at, walls, &wider, &own) {
            return Some(w.called());
        }
    }
    None
}

impl Prism<'_> {
    /// The depth in the note of a thread can be that of the thread alone. A view that shows the hole from face to face says so, and
    /// then it is a question. `deep`: that depth, and how far it is to the other face.
    pub fn as_deep_as_drawn(&self, view: usize, round: &Round, [deep, room]: [f64; 2]) -> Res<()> {
        let given = &self.solver.sizes[round.given];
        if given.tap.is_none() || deep > room - 1e-6 {
            return Ok(());
        }
        let shown = goes_on(&self.solver, &self.loops, self.hatched, view, round);
        shown.map_or(Ok(()), |by| {
            let about = format!(
                "{}, and {by} shows its walls from face to face",
                given.name()
            );
            Err(stop(UNCLEAR, &about))
        })
    }
}

/// What was assumed about a hole that nobody says to go through, or the question how deep it is.
pub fn through(
    solver: &Solver,
    loops: &[Loop],
    hatched: Option<usize>,
    view: usize,
    round: &Round,
) -> Res<String> {
    let name = solver.sizes[round.given].name();
    match goes_on(solver, loops, hatched, view, round) {
        Some(by) => Ok(format!(
            "the hole {name} goes through: the drawing does not say it, and {by} shows its walls from face to face"
        )),
        None => hole(solver, loops, hatched, view, round),
    }
}
