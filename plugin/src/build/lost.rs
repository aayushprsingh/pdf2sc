//! Edges that are drawn and that the part would not have (#78): two corners so close on the paper that they get one place, or
//! an edge so short that it falls into one corner. The outline would come out fuller than it is drawn: that is a question.
//! Provenance: original code; plane geometry.

use super::alike::one_circle;
use super::in_pieces::whole_sides;
use super::outer::{Corner, split};
use super::page::{Arc, Line, P, TOUCH, View, dist, near};
use super::places::Solver;
use super::side_holes::SideHole;
use super::{Res, Stop, stop};

pub const TOO_SMALL: &str = "an edge that is drawn too small to be built";
/// Points: 0.05 mm on the paper, much less than a line is wide. What differs by less is one place in a file that rounds.
pub const SEEN: f64 = 0.15;
/// Points: the same for the middle of a round, which follows from the places on it and is less exact than the end of a line.
const MIDDLE: f64 = 0.25;

/// Two corners, or a hole and what is beside it, that would get one place.
pub const ONE_PLACE: &str = "two places that are drawn too close to tell apart";

fn lost(view: &View, at: P) -> Stop {
    at_place(TOO_SMALL, view, at)
}

fn at_place(rule: &'static str, view: &View, at: P) -> Stop {
    let [x, y] = [at[0] - view.x0, at[1] - view.y0].map(|far| super::measured(far.max(0.0)));
    let about = format!(
        "{}, {x} from its left end and {y} from its upper end",
        view.called()
    );
    stop(rule, &about)
}

/// Whether two places of an edge or of an outline can be told apart on the paper.
pub fn apart(a: f64, b: f64) -> bool {
    !near(a, b, SEEN)
}

/// No line and no round of a view falls into one corner of it.
pub fn no_short_edge(view: &View) -> Res<()> {
    let open = view.arcs.iter().filter(|c| !c.whole());
    let long = |c: &super::page::Arc| c.radius * c.sweep;
    let sides = whole_sides(&view.lines);
    let lines = sides.iter().map(|l| (l.0, l.1, dist(l.0, l.1)));
    let rounds = open.map(|c| (c.ends()[0], c.ends()[1], long(c)));
    let mut short = lines
        .chain(rounds)
        .filter(|(a, b, long)| *long >= SEEN && dist(*a, *b) < 2.0 * TOUCH)
        .peekable();
    if short.peek().is_none() {
        return Ok(());
    }
    let pieces = split(view);
    match short.find(|(a, b, _)| pieces.near(*a) == pieces.near(*b)) {
        Some((a, ..)) => Err(lost(view, a)),
        None => Ok(()),
    }
}

/// Whether two places of a view that are so far apart on the paper get the place of one size: the same mark of the solver gives both.
fn share(solver: &Solver, (view, k): (usize, usize), by: f64, a: &P, b: &P) -> bool {
    let [(axis, p), (_, q)] = [a, b].map(|c| solver.on(view, k, c[k]));
    let known = [p, q].map(|at| solver.known(axis, at));
    !near(p, q, by) && matches!(known, [Some(a), Some(b)] if std::ptr::eq(a, b))
}

/// Places of a view that are so far apart on the paper do not share the place of one size, nor with one of the `others`.
fn all_apart(
    solver: &Solver,
    (view, k): (usize, usize),
    by: f64,
    places: &[P],
    others: &[P],
) -> Res<()> {
    for (i, a) in places.iter().enumerate() {
        let shares = |b: &P| share(solver, (view, k), by, a, b);
        if places[i + 1..].iter().chain(others).any(shares) {
            return Err(at_place(ONE_PLACE, &solver.views[view], *a));
        }
    }
    Ok(())
}

/// The corners of an outline.
pub fn no_shared_place(solver: &Solver, view: usize, corners: &[Corner]) -> Res<()> {
    let places: Vec<P> = corners.iter().map(|c| c.at).collect();
    (0..2).try_for_each(|k| all_apart(solver, (view, k), SEEN, &places, &[]))
}

/// The same for the middles of rounds that show a part of their circle. Two that lie on one circle have one middle: a file that
/// rounds its places draws the two apart (#188, alike.rs).
fn arcs_apart(solver: &Solver, (view, k): (usize, usize), arcs: &[Arc]) -> Res<()> {
    for (i, a) in arcs.iter().enumerate() {
        let shares = |b: &&Arc| share(solver, (view, k), MIDDLE, &a.centre, &b.centre);
        let mut others = arcs[i + 1..].iter().filter(shares);
        if others.any(|b| one_circle(a, b).is_none()) {
            return Err(at_place(ONE_PLACE, &solver.views[view], a.centre));
        }
    }
    Ok(())
}

/// The middles of the rounds that one view shows, and those of its holes also beside the ends of its lines. A hole can be seen
/// only from the side.
pub fn no_shared_middle(solver: &Solver, side: &[SideHole]) -> Res<()> {
    for (view, v) in solver.views.iter().enumerate() {
        let sides = whole_sides(&v.lines);
        let ends: Vec<P> = sides.iter().flat_map(|l| [l.0, l.1]).collect();
        let rounds = solver.radii.iter().filter(|r| r.0 == view);
        let (whole, open): (Vec<_>, Vec<_>) = rounds.map(|r| r.1.arc).partition(|c| c.whole());
        let middles = |all: &[Arc]| all.iter().map(|c| c.centre).collect::<Vec<P>>();
        for k in 0..2 {
            let mut holes = middles(&whole);
            let walls = side.iter().flat_map(|h| &h.sides);
            for w in walls.filter(|w| w.view == view && w.across_k == k) {
                let mut at = [w.edge; 2];
                at[k] = w.middle;
                holes.push(at);
            }
            all_apart(
                solver,
                (view, k),
                MIDDLE,
                &holes,
                &[middles(&open), ends.clone()].concat(),
            )?;
            arcs_apart(solver, (view, k), &open)?;
        }
    }
    Ok(())
}

/// Whether this end of a line lies on another one that does not go along the same straight line.
fn meets(p: P, own: &Line, all: &[&Line]) -> bool {
    all.iter().any(|l| {
        let long = dist(l.0, l.1).max(1e-9);
        let way = [(l.1[0] - l.0[0]) / long, (l.1[1] - l.0[1]) / long];
        let from = |q: P| [q[0] - l.0[0], q[1] - l.0[1]];
        let off = |q: P| (from(q)[0] * way[1] - from(q)[1] * way[0]).abs();
        let t = from(p)[0] * way[0] + from(p)[1] * way[1];
        let on = [
            l.0[0] + way[0] * t.clamp(0.0, long),
            l.0[1] + way[1] * t.clamp(0.0, long),
        ];
        dist(p, on) < SEEN && off(own.0).max(off(own.1)) > 0.1
    })
}

/// The places along a turned part where something begins or ends, from left to right. Two edges that are apart are two places.
pub fn stops(view: &View, dashed: &[Line]) -> Res<Vec<f64>> {
    let sides = whole_sides(&view.lines);
    let mut hidden = dashed.to_vec();
    if !dashed.is_empty() {
        // A small round goes from place to place as a chamfer does.
        let open = view.dashed_arcs.iter().filter(|c| !c.whole());
        hidden.extend(open.map(|c| Line::from(c.ends())));
    }
    let all: Vec<&Line> = sides.iter().chain(&hidden).collect();
    // The rest of a dash is as short, but it does not go from one line to another one.
    let is_edge = |l: &&Line| {
        let by = (l.0[0] - l.1[0]).abs();
        (SEEN..TOUCH).contains(&by) && meets(l.0, l, &all) && meets(l.1, l, &all)
    };
    if let Some(l) = hidden.iter().find(is_edge) {
        return Err(lost(view, l.0));
    }
    let mut out: Vec<f64> = Vec::new();
    let ends = |lines: &[Line]| -> Vec<P> { lines.iter().flat_map(|l| [l.0, l.1]).collect() };
    for p in ends(&sides) {
        match out.iter().find(|s| near(**s, p[0], TOUCH)) {
            Some(s) if apart(*s, p[0]) => return Err(lost(view, p)),
            Some(_) => {}
            None => out.push(p[0]),
        }
    }
    // A dashed line can end in a gap, a little before the edge that it goes to.
    for p in ends(dashed) {
        if !out.iter().any(|s| near(*s, p[0], TOUCH)) {
            out.push(p[0]);
        }
    }
    out.sort_by(f64::total_cmp);
    Ok(out)
}

/// Two edges of a turned part that are not equally wide on the paper go by one diameter only when a mark says so. `drawn`: the
/// size of each edge, and half of how wide it is. `told`: the sizes with a mark, because an edge is drawn otherwise (scale.rs).
pub fn no_shared_width(view: &View, drawn: &[(usize, f64, bool)], told: &[usize]) -> Res<()> {
    let shares = |a: &&(usize, f64, bool)| {
        !told.contains(&a.0) && drawn.iter().any(|b| a.0 == b.0 && apart(a.1, b.1))
    };
    let Some(a) = drawn.iter().find(shares) else {
        return Ok(());
    };
    let y = (view.y0 + view.y1) / 2.0 - a.1;
    let lines = view.lines.iter().chain(&view.dashed);
    let at = lines.flat_map(|l| [l.0, l.1]).find(|p| near(p[1], y, 1e-6));
    Err(lost(view, at.unwrap_or([view.x0, y])))
}

/// A slanted edge of a turned part whose two ends go by one diameter would be a level one.
pub fn no_flat_cone(view: &View, a: P, b: P) -> Res<()> {
    if apart(a[1], b[1]) {
        return Err(lost(view, a));
    }
    Ok(())
}
