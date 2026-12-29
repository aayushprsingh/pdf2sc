//! How deep a hole is when no word beside its diameter says it and the section shows its floor (#74): the two walls come down
//! from the face as far as a line that goes from wall to wall, and the sizes say where that line lies. A drawing of a
//! counterbore often has its depth only there, at a dimension line of its own.
//! Provenance: original code; plane geometry.

use super::num::Num;
use super::outer::Loop;
use super::page::{Arc, Line, near};
use super::places::{AGREE, Round, Solver};
use super::sides::{page_at, runs, toward};
use super::windows::{covered, crossings};
use super::{Given, Res, stop};

/// Points: a wall and the side of its circle; two places that are one.
const NEAR: f64 = 0.3;
/// Points: a floor is so far from both faces.
const INSIDE: f64 = 1.0;

/// The places of the straight lines across the paper's k, each once.
pub fn places(lines: &[Line], k: usize) -> Vec<f64> {
    let level = lines.iter().filter(|l| near(l.0[k], l.1[k], 0.05));
    let mut out: Vec<f64> = level.map(|l| l.0[k]).collect();
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| near(*a, *b, 0.05));
    out
}

/// A place that a view shows: its number, along which of the paper's ways, and where.
#[derive(Clone, Copy)]
pub struct Face {
    pub view: usize,
    pub k: usize,
    pub at: f64,
}

/// Where a hole begins: the lowest one of the faces that the views show there, since a rib beside it can stand higher. None
/// when it goes through more than one wall; the inner one is none when no view shows a face.
pub fn face_of(solver: &Solver, loops: &[Loop], view: usize, arc: &Arc) -> Option<Option<Face>> {
    let role = solver.views[view].role;
    let (deep, sign) = toward(role);
    let up = |f: &Face| sign * solver.on(f.view, f.k, f.at).1;
    let mut tops: Vec<Face> = Vec::new();
    for (i, w) in solver.views.iter().enumerate().filter(|(i, _)| *i != view) {
        for k in (0..2).filter(|k| runs(w.role)[1 - k].0 == deep) {
            let mine = usize::from(runs(role)[0].0 != runs(w.role)[k].0);
            let along = solver.on(view, mine, arc.centre[mine]).1;
            let at = crossings(&loops[i], k, page_at(w, k, along));
            if at.len() > 2 {
                return None;
            }
            if at.len() == 2 {
                let ends = at.into_iter().map(|at| Face {
                    view: i,
                    k: 1 - k,
                    at,
                });
                tops.extend(ends.max_by(|a, b| up(a).total_cmp(&up(b))));
            }
        }
    }
    Some(tops.into_iter().min_by(|a, b| up(a).total_cmp(&up(b))))
}

/// The depth of the hole with this round in a view, from the view that is a section. None when the section does not cut it,
/// when the floor can be the one of another hole, or when no size leads to it.
pub fn depth_in(
    solver: &Solver,
    loops: &[Loop],
    section: usize,
    view: usize,
    round: &Round,
) -> Option<Num> {
    let (v, w) = (&solver.views[view], &solver.views[section]);
    let (deep, sign) = toward(v.role);
    let down = (0..2).find(|k| runs(w.role)[*k].0 == deep)?;
    let across = 1 - down;
    let axis = runs(w.role)[across].0;
    let j = (0..2).find(|j| runs(v.role)[*j].0 == axis)?;
    let along = solver.on(view, j, round.arc.centre[j]).1;
    let middle = page_at(w, across, along);
    // The face where the hole begins, and the one behind it.
    let face = face_of(solver, loops, view, &round.arc)??;
    let top = page_at(w, down, solver.on(face.view, face.k, face.at).1);
    let up = |at: &f64| sign * solver.on(section, down, *at).1;
    let ends = crossings(&loops[section], across, middle);
    let bottom = ends.into_iter().min_by(|a, b| up(a).total_cmp(&up(b)))?;
    let walls = places(&w.lines, across);
    let floor = |level: &f64| -> Option<f64> {
        let (low, high) = (top.min(*level), top.max(*level));
        let wall = |at: f64| covered(&w.lines, across, at, low, high);
        let halves = walls.iter().map(|x| middle - x).filter(|half| {
            *half > INSIDE
                && *half < round.arc.radius + NEAR
                && wall(middle - half)
                && wall(middle + half)
                && covered(&w.lines, down, *level, middle - half, middle + half)
        });
        halves.max_by(f64::total_cmp)
    };
    let inside = |y: &f64| up(&bottom) + INSIDE < up(y) && up(y) < up(&top) - INSIDE;
    let mut found: Vec<(f64, f64)> = Vec::new();
    for level in places(&w.lines, down).into_iter().filter(inside) {
        found.extend(floor(&level).map(|half| (level, half)));
    }
    let &[(level, half)] = found.as_slice() else {
        return None;
    };
    // Another round that is as wide and as far along can be the one that is cut there.
    let other = |(i, r): &(usize, Round)| {
        let role = solver.views[*i].role;
        let way = (0..2).find(|j| runs(role)[*j].0 == axis);
        let there = way.map(|j| solver.on(*i, j, r.arc.centre[j]).1);
        r.given != round.given
            && toward(role).0 == deep
            && r.arc.whole()
            && r.arc.radius > half - NEAR
            && there.is_some_and(|t| near(t, along, 1.0))
    };
    if solver.radii.iter().any(other) {
        return None;
    }
    let place = |view: usize, k: usize, at: f64| solver.place(view, k, at).ok().map(|p| p.1);
    let face = place(face.view, face.k, face.at)?;
    let depth = face.sub(&place(section, down, level)?).times(sign);
    (depth.value > AGREE).then_some(depth)
}

/// The same for all equal rounds of a view: one of them is cut, and the size of all says that they are equal.
pub fn depth_of(
    solver: &Solver,
    loops: &[Loop],
    section: usize,
    view: usize,
    given: usize,
) -> Option<Num> {
    let equal = solver
        .radii
        .iter()
        .filter(|(i, r)| *i == view && r.given == given);
    let mut all = equal.filter_map(|(_, r)| depth_in(solver, loops, section, view, r));
    let first = all.next()?;
    all.all(|d| d == first).then_some(first)
}

/// How a text of `assumed` ends when a hole goes through and the person should say whether it does.
pub const NOT_SHOWN: &str = "its one view shows no depth";
pub const AS_DEEP: &str = "it is as deep as the part is thick there";
/// What is taken for a hole of a part with one view when nothing beside its size says how deep it is (#207).
pub fn taken_through(given: &Given) -> String {
    let hole = given.name();
    format!("the hole {hole} goes through: nothing beside its size says so, and {NOT_SHOWN}")
}

/// The depth of a hole and the thickness that the person typed do not go together: one of the two is wrong.
pub const TOO_DEEP: &str = "a hole that is deeper than the part is thick";
/// The same with a thickness that the views show.
pub const DEEPER: &str = "a hole that is deeper than the views show the part";

/// Whether a hole that is so deep fits into the part, which has so much room below its face. The lines need not show it, so
/// nothing else would find out that one of the two numbers is wrong. Just as deep: what the person should be asked.
pub fn fits(given: &Given, [depth, room]: [&Num; 2], typed: bool) -> Res<Option<String>> {
    let (hole, deep) = (given.name(), depth.text());
    let more = depth.value - room.value;
    if more > AGREE {
        let rule = if typed { TOO_DEEP } else { DEEPER };
        let both = format!("{hole}: {deep}, the part is {} thick", room.text());
        return Err(stop(rule, &both));
    }
    let told = || format!("the hole {hole} goes through: with {deep} {AS_DEEP}");
    Ok((more >= -AGREE).then(told))
}
