//! A window, such as a slot with corners, that only its own view shows, on a sheet without any hidden line (#201). It goes through and
//! says so, as a hole does there (unseen.rs): one of its sizes says "?? check this:". When a line of another view speaks against it,
//! it stays a question.
//! Provenance: original code; plane geometry. The rule is docs/decisions/201-always-a-file.md.

use super::num::sizes_in;
use super::page::{Line, View, near};
use super::prism::Prism;
use super::sides::toward;
use super::unseen::ONLY_END;
use super::windows::{NOT_THROUGH, Window, covered, depths, goes_through};
use super::{Res, stop};
use crate::file::Kind;

/// Points: a floor is so far from both faces.
const INSIDE: f64 = 1.0;

/// The size that the mark stands at: the last one that leads to a corner of the window, so rather its own than one of the outline.
fn own_size(part: &Prism, view: usize, w: &Window) -> Option<usize> {
    let corners = w.outline.corners().iter();
    let places = corners.flat_map(|c| [0, 1].map(|k| part.solver.place(view, k, c.at[k])));
    let texts = places.flatten().map(|(_, at)| at.text());
    let all: Vec<usize> = texts
        .flat_map(|t| sizes_in(&t).collect::<Vec<_>>())
        .collect();
    let length = |i: &usize| {
        let mut sizes = part.solver.sizes.iter();
        sizes.any(|s| s.size == *i && s.kind == Kind::Length)
    };
    all.into_iter().filter(length).max()
}

/// What is taken for a window of a view, when no other view shows that it goes through; None when one does.
pub fn through(part: &Prism, view: usize, n: usize, windows: &[Window]) -> Res<Option<String>> {
    if part.thick.is_some_and(|t| t.through) {
        return Ok(None);
    }
    let (solver, loops) = (&part.solver, &part.loops);
    let why = match goes_through(solver, loops, part.hatched, view, n, windows) {
        Ok(()) => return Ok(None),
        Err(why) => why,
    };
    let deep = toward(solver.views[view].role).0;
    let same_way = solver.views.iter().filter(|v| toward(v.role).0 == deep);
    // A view of the other face can show that it ends inside, and a section shows its floor.
    let open = why.rule == NOT_THROUGH
        && !solver.views.iter().any(View::shows_hidden)
        && part.hatched.is_none()
        && same_way.count() == 1;
    let seen = depths(solver, loops, view, &windows[n]);
    let size = own_size(part, view, &windows[n]).filter(|_| open && !seen.is_empty());
    let Some(size) = size else {
        return Err(why);
    };
    for d in &seen {
        let &[from, to] = d.at.as_slice() else {
            return Err(why);
        };
        let w = &solver.views[d.view];
        let m = 1 - d.k;
        let [low, high] = [d.spots[0].min(d.spots[1]), d.spots[0].max(d.spots[1])];
        let inside = |at: f64| from + INSIDE < at && at < to - INSIDE;
        let ends_inside = |(a, b): &Line| {
            let beside = a[m].min(b[m]) < high + INSIDE && a[m].max(b[m]) > low - INSIDE;
            // A line across the whole face may be drawn in two pieces.
            let whole = near(a[m], b[m], 0.05) && covered(&w.lines, m, a[m], from, to);
            beside && !whole && (inside(a[d.k]) || inside(b[d.k]))
        };
        if w.lines.iter().any(ends_inside) {
            let why = format!("; a line in {} ends inside the part there", w.called());
            return Err(stop(
                NOT_THROUGH,
                &(solver.views[view].called().to_string() + &why),
            ));
        }
    }
    // The page gives a size without its unit, and "12 in the front view" reads as inches.
    let its = solver.views[view].called();
    Ok(Some(format!(
        "in {its}, the window at {{{size}}} goes through: nothing says so, and {ONLY_END}"
    )))
}
