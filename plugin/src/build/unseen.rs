//! A hole or a bore that only the view of its end shows, without a word about its depth (#201). It goes through, and its size
//! says "?? check this:", as on a part with one view (#207). It stays a question when anything on the sheet speaks against it.
//! Also the diameters of a turned part that stand beside the view of its end.
//! Provenance: original code; plane geometry. The rule is docs/decisions/201-always-a-file.md.

use super::bites::{AS_THE_EDGE, OTHER_DEPTH};
use super::diameters::Diameters;
use super::floors::NOT_SHOWN;
use super::num::sizes_in;
use super::outer::Loop;
use super::page::{Arc, Group, Line, P, TOUCH, View, circle, dist, near};
use super::places::{Round, Solver};
use super::sheet::Section;
use super::sides::{page_at, runs, toward};
use super::speaks::speaks_of_a_depth;
use super::walls::{NEAR, NO_DEPTH_AT_ALL, both_walls, reach};
use super::windows::crossings;
use super::{Given, Res, Stop, stop};
use crate::file::{File, Kind};
use crate::short;
use std::collections::BTreeSet;

/// How the text of `assumed` about such a hole ends. The importer and the page mark its size by it.
pub const ONLY_END: &str = "only the view of its end shows it for sure";
/// Another circle about the same middle: a step, and nobody knows how deep it is.
pub const NO_STEP: &str = "a counterbore without its depth";
/// Points: a floor is so far from both faces.
const INSIDE: f64 = 1.0;
/// Of its radius: a cut that is so near to the middle of a hole goes through it for sure.
const SURELY: f64 = 0.95;

fn taken(given: &Given) -> String {
    let hole = given.name();
    format!("the hole {hole} goes through: nothing beside its size says so, and {ONLY_END}")
}

/// `why`: what speaks against it, as the page can say it behind "But".
fn question(given: &Given, why: &str) -> Stop {
    stop(NO_DEPTH_AT_ALL, &format!("{}; {why}", given.name()))
}

/// The views of the ends of a turned part.
fn ends(views: &[View], side: usize) -> impl Iterator<Item = &View> {
    let others = views.iter().enumerate().filter(move |(i, _)| *i != side);
    others.map(|(_, v)| v)
}

fn has_circle(v: &View, r: f64) -> bool {
    let is = |c: &Arc| c.whole() && near(c.radius, r, TOUCH);
    v.arcs.iter().any(is)
}

/// Whether a diameter with its dimension line here belongs to a circle of an end view: it is as wide, and right above, below
/// or beside it.
pub fn beside_an_end(views: &[View], side: usize, middle: P, r: f64) -> bool {
    let level = |c: &Arc| (0..2).any(|k| near(c.centre[k], middle[k], 1.0));
    ends(views, side).any(|v| has_circle(v, r) && v.arcs.iter().any(level))
}

/// Half of how wide such a bore is drawn in the view of an end.
pub fn drawn_there(views: &[View], side: usize, bore: &Given) -> Option<f64> {
    let (_, r) = circle(&bore.points)?;
    let all = ends(views, side).flat_map(|v| &v.arcs).map(|c| c.radius);
    all.min_by(|a, b| (a - r).abs().total_cmp(&(b - r).abs()))
}

/// The bore that each end view shows and the side view does not, on a sheet without any hidden line, and what was taken for it.
/// `narrowest`: the least radius of the outside, in mm. `section`: the side view is one, and would show the bore. None when
/// there is no such bore, or when it can be something else.
pub fn unseen_bore<'a>(
    views: &[View],
    side: usize,
    known: &Diameters<'a>,
    narrowest: f64,
    section: bool,
) -> Res<Option<(&'a Given, Option<String>)>> {
    let bare = |v: &View| v.dashed.is_empty() && v.dashed_arcs.is_empty();
    let not_shown = known.not_shown();
    let Some(first) = not_shown.first() else {
        return Ok(None);
    };
    let (r, given) = (first.on_page, first.given);
    let is_bore = views.len() > 1
        && views.iter().all(bare)
        && ends(views, side).all(|v| not_shown.iter().all(|k| has_circle(v, k.on_page)))
        && given.depth.is_none()
        && given.value / 2.0 < narrowest;
    if !is_bore {
        return Ok(None);
    }
    let alike = not_shown.iter().all(|k| k.given.value == given.value);
    if not_shown.iter().any(|k| k.given.through) {
        return Ok(alike.then_some((given, None)));
    }
    if section {
        return Ok(None);
    }
    // Each circle of an end is the bore, the outside of its thread, or an edge that the side view has too.
    let middle = (views[side].y0 + views[side].y1) / 2.0;
    let outside = given.tap.as_ref().map(|t| r * t.major / given.value);
    let known = |c: &Arc| {
        let mut edges = views[side].lines.iter().flat_map(|(a, b)| [a, b]);
        let is = |at: f64| near(c.radius, at, TOUCH);
        is(r) || outside.is_some_and(is) || edges.any(|p| is((p[1] - middle).abs()))
    };
    let all_known = ends(views, side).all(|v| v.arcs.iter().all(known));
    if given.wider || !alike || !all_known {
        return Err(stop(NO_STEP, &given.name()));
    }
    Ok(Some((given, Some(taken(given)))))
}

/// Whether this view has another circle about the middle of a hole, that is no thread of it.
pub fn has_step(v: &View, round: &Round, given: &Given) -> bool {
    let walls = reach(round.arc.radius, Some(given));
    let own = |c: &Arc| walls[0] - NEAR < c.radius && c.radius < walls[1] + NEAR;
    let other = |c: &Arc| c.whole() && !own(c) && dist(c.centre, round.arc.centre) < 1.0;
    v.arcs.iter().chain(&v.dashed_arcs).any(other)
}

/// What is taken for a hole of a plate or a block that no other view shows for sure, or the question that is left.
/// `hatched`: the view that is a section. A note of the sheet that all holes go through answers where the drawing is silent,
/// and not where it shows something else, such as a floor.
pub fn hole(
    solver: &Solver,
    loops: &[Loop],
    hatched: Option<usize>,
    view: usize,
    round: &Round,
) -> Res<String> {
    let given = &solver.sizes[round.given];
    let deep = toward(solver.views[view].role).0;
    let walls = reach(round.arc.radius, Some(given));
    let same_way = |v: &View| toward(v.role).0 == deep;
    let middle = [0, 1].map(|j| solver.on(view, j, round.arc.centre[j]));
    for (n, v) in solver.views.iter().enumerate().filter(|(_, v)| same_way(v)) {
        let here = |c: &&Arc| {
            let same = |m: usize| {
                let (axis, at) = solver.on(n, m, c.centre[m]);
                middle.iter().any(|q| q.0 == axis && near(q.1, at, 1.0))
            };
            c.whole() && same(0) && same(1)
        };
        let own = |c: &Arc| walls[0] - NEAR < c.radius && c.radius < walls[1] + NEAR;
        let seen = || v.arcs.iter().filter(here);
        let hidden = || v.dashed_arcs.iter().filter(here);
        // A wider circle that is seen is a hole of its own, and is asked about there.
        let inner = seen().any(|c| !own(c) && c.radius < walls[0]);
        if given.wider || inner || hidden().any(|c| !own(c)) {
            return Err(stop(NO_STEP, &given.name()));
        }
        if n != view && !seen().chain(hidden()).any(own) {
            let why = format!("{} does not show it", v.called());
            return Err(question(given, &why));
        }
    }
    let bare = |v: &View| v.dashed.is_empty() && v.dashed_arcs.is_empty();
    let has_hidden = !solver.views.iter().all(bare);
    for (i, w) in solver.views.iter().enumerate() {
        let Some(k) = (0..2).find(|k| runs(w.role)[1 - k].0 == deep) else {
            continue;
        };
        let axis = runs(w.role)[k].0;
        let Some((_, along)) = middle.iter().find(|q| q.0 == axis) else {
            continue;
        };
        let at = page_at(w, k, *along);
        let is_wall = |x: f64| {
            let off = (x - at).abs();
            walls[0] - NEAR < off && off < walls[1] + NEAR
        };
        if loops[i].corners().iter().any(|c| is_wall(c.at[k])) {
            let why = format!("the outline of {} has a step as wide as it", w.called());
            return Err(question(given, &why));
        }
        let mut lines = w.dashed.clone();
        if hatched == Some(i) {
            lines.extend(&w.lines);
        }
        let faces = crossings(&loops[i], k, at);
        let ends_inside = |l: &Line| {
            let inside = |at: f64| {
                let within = |f: &[f64; 2]| f[0] + INSIDE < at && at < f[1] - INSIDE;
                faces.as_chunks::<2>().0.iter().any(within)
            };
            let level = near(l.0[k], l.1[k], 0.05);
            let (low, high) = (l.0[k].min(l.1[k]), l.0[k].max(l.1[k]));
            let crosses = low < at + walls[0] / 2.0 && high > at - walls[0] / 2.0;
            !level && crosses && (inside(l.0[1 - k]) || inside(l.1[1 - k]))
        };
        let whole = both_walls(&lines, &loops[i], (k, at), walls, &[], &|_| true);
        let has_wall = lines
            .iter()
            .any(|l| near(l.0[k], l.1[k], 0.05) && is_wall(l.0[k]));
        if lines.iter().any(ends_inside) || has_wall && !whole {
            let why = format!("a line in {} ends inside the part there", w.called());
            return Err(question(given, &why));
        }
        if has_hidden && !given.noted && !whole && hatched != Some(i) {
            let why = format!(
                "the drawing has hidden lines, and {} shows none of it",
                w.called()
            );
            return Err(question(given, &why));
        }
        // Two blind holes from both faces, at one height, draw the same lines as one that goes through.
        let from_behind = |(n, v): (usize, &View)| {
            let beside = |c: &Arc| {
                let m = (0..2).find(|m| solver.on(n, *m, 0.0).0 == axis);
                m.is_some_and(|m| {
                    let off = page_at(w, k, solver.on(n, m, c.centre[m]).1) - at;
                    off.abs() < c.radius + walls[1]
                })
            };
            same_way(v) && v.dashed_arcs.iter().any(beside)
        };
        if !given.noted && solver.views.iter().enumerate().any(from_behind) {
            let why = format!("a hidden circle can have drawn its lines in {}", w.called());
            return Err(question(given, &why));
        }
    }
    Ok(taken(given))
}

/// Where a line of the sheet says that a view is cut: it goes on beyond the view at both ends, and at each end stands an edge or an
/// arrow to the same side. A middle line has none. `k`: the paper's way across the cut.
fn cutting_lines(groups: &[Group], v: &View, k: usize) -> Vec<f64> {
    let side = |end: P| {
        let solid = groups.iter().filter(|g| !g.dash).flat_map(|g| &g.lines);
        let mut ways = solid.flat_map(|(a, b)| [(a, b), (b, a)]);
        let is = |(a, b): &(&P, &P)| {
            let across = near(a[1 - k], b[1 - k], 0.05) && (b[k] - a[k]).abs() > INSIDE;
            across && dist(**a, end) < TOUCH
        };
        ways.find(is).map(|(a, b)| b[k] > a[k])
    };
    let [low, high] = [[v.y0, v.y1], [v.x0, v.x1]][k];
    let is = |(a, b): &&Line| {
        let ends = [a[1 - k].min(b[1 - k]), a[1 - k].max(b[1 - k])];
        let beyond = ends[0] < low - INSIDE && high + INSIDE < ends[1];
        near(a[k], b[k], 0.05) && beyond && side(*a).is_some_and(|s| side(*b) == Some(s))
    };
    let dashed = groups.iter().filter(|g| g.dash).flat_map(|g| &g.lines);
    dashed.filter(is).map(|l| l.0[k]).collect()
}

/// A section that goes through a hole shows two walls of it. When it shows none of a hole that was taken as one that goes through,
/// that is a question. `cut`: the view that is a section, and where it is cut, when the walls of other holes say so; a line of
/// the sheet can say it too. When nothing does, the section can lie beside the hole. `all`: what was taken for the holes.
pub fn not_cut(
    solver: &Solver,
    groups: &[Group],
    (view, cut): (usize, Option<Section>),
    all: &[String],
) -> Res<()> {
    let w = &solver.views[view];
    for (n, round) in &solver.radii {
        let (given, v) = (&solver.sizes[round.given], &solver.views[*n]);
        if !round.arc.whole() || !all.contains(&taken(given)) {
            continue;
        }
        let look = toward(w.role).0;
        let Some(k) = (0..2).find(|k| runs(v.role)[*k].0 == look) else {
            continue;
        };
        let (centre, r) = (round.arc.centre, round.arc.radius);
        let mut through = cutting_lines(groups, v, k)
            .iter()
            .any(|at| near(*at, centre[k], SURELY * r));
        if let Some(s) = cut {
            let its = solver.place(*n, k, centre[k])?.1.value;
            through |= near(its, s.at, SURELY * given.value / 2.0);
        }
        let (axis, along) = solver.on(*n, 1 - k, centre[1 - k]);
        let Some(j) = (0..2).find(|j| through && runs(w.role)[*j].0 == axis) else {
            continue;
        };
        let middle = page_at(w, j, along);
        let walls = w.lines.iter().filter(|l| near(l.0[j], l.1[j], 0.05));
        let off: Vec<f64> = walls.map(|l| l.0[j] - middle).collect();
        // Beside the middle of the hole its walls stand closer together than it is wide.
        let most = reach(r, Some(given))[1] + NEAR;
        let wall = |a: &f64| INSIDE < *a && *a < most && off.iter().any(|b| near(*a, -b, NEAR));
        if !off.iter().any(wall) {
            let why = format!("{} is cut through it and shows no wall of it", w.called());
            return Err(question(given, &why));
        }
    }
    Ok(())
}

/// Whether a text of the sheet speaks of a depth that no hole has, wherever the reader has put it: it can be the one of a hole that
/// was taken as one that goes through, also on a part with one view, or that of a round in an edge (bites.rs). Only what stands at another hole is about that one. `skip`:
/// the sizes of what is not built. `all`: what was taken for the holes, also for those that the note ALL HOLES THROUGH answers for.
/// `drilled`: the sizes of the holes.
pub fn no_word_against(
    file: &File,
    skip: &BTreeSet<usize>,
    all: &[String],
    drilled: &BTreeSet<usize>,
) -> Res<()> {
    let ends = [
        (ONLY_END, NO_DEPTH_AT_ALL),
        (NOT_SHOWN, NO_DEPTH_AT_ALL),
        (AS_THE_EDGE, OTHER_DEPTH),
    ];
    let taken = all.iter().filter_map(|t| {
        let (_, rule) = ends.iter().find(|(end, _)| t.ends_with(end))?;
        Some((sizes_in(t).next()?, *rule))
    });
    for (hole, rule) in taken {
        let sizes = file.dimensions.iter().enumerate();
        let sizes = sizes.filter(|(i, d)| {
            let at = match (d.belongs_to.as_deref(), d.kind) {
                (Some(id), _) => file.dimensions.iter().position(|h| h.id == id),
                // A thread that became a hole speaks of its own depth.
                (None, Kind::Note) => Some(*i).filter(|i| drilled.contains(i)),
                (None, _) => Some(*i),
            };
            at.is_none_or(|at| at == hole || !drilled.contains(&at))
        });
        let sizes = sizes.filter(|(i, _)| !skip.contains(i));
        let texts = sizes.flat_map(|(_, d)| [(&d.text, false), (&d.words, true)]);
        let texts = texts.filter_map(|(text, beside)| Some((text.as_ref()?, beside)));
        let mut texts = texts.chain(file.texts.iter().map(|t| (t, false)));
        if let Some((text, _)) = texts.find(|(t, beside)| speaks_of_a_depth(t, *beside)) {
            // In braces stands the number of a size.
            let text = short(text, 40).replace(['{', '}'], " ");
            let why = format!("on the drawing stands \"{text}\"");
            return Err(stop(rule, &format!("{{{hole}}}; {why}")));
        }
    }
    Ok(())
}
