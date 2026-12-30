//! Which side of the part each view shows, and which way its axes run. In the design the part stands as the front view shows it
//! (#153): X goes to the right, Z goes up, and Y goes away from the eye, as in SolidCraft's own front view.
//! Provenance: original code, the same rules as tools/roundtrip/places.py and shape.py of this repository.

use super::page::{Role, View, near};
use super::views::NO_LINE_UP;
use super::{Res, stop};
use crate::file::Projection;
use std::collections::BTreeSet;

/// The projections that the views of a sheet fit (#312): the one that the sheet names by its symbol or in words, else both.
/// The same pictures stand around the front view in both, so their places alone never say which one holds. Which one is taken
/// is chosen later, from the part that each one makes (slice 8, which_end.rs).
pub fn fit(named: Option<Projection>) -> Vec<Projection> {
    match named {
        Some(one) => vec![one],
        None => vec![Projection::Third, Projection::First],
    }
}

/// Which axis runs along the paper's x and y of a view, and its sign to the right and down.
pub fn runs(role: Role) -> [(usize, f64); 2] {
    match role {
        Role::Front => [(0, 1.0), (2, -1.0)],
        Role::Above => [(0, 1.0), (1, -1.0)],
        Role::Right => [(1, 1.0), (2, -1.0)],
        Role::Left => [(1, -1.0), (2, -1.0)],
        Role::Below => [(0, 1.0), (1, 1.0)],
    }
}

/// The axis that a view looks along, and its sign towards the eye.
pub fn toward(role: Role) -> (usize, f64) {
    match role {
        Role::Front => (1, -1.0),
        Role::Above => (2, 1.0),
        Role::Right => (0, 1.0),
        Role::Left => (0, -1.0),
        Role::Below => (2, -1.0),
    }
}

/// The axes of the design in the order in which a person reads a size: from left to right, up, from front to back.
pub const READ: [usize; 3] = [0, 2, 1];

/// The sign of an axis along the paper's x (k = 0) or up along its y (k = 1).
pub fn upward(role: Role, k: usize) -> f64 {
    let sign = runs(role)[k].1;
    if k == 0 { sign } else { -sign }
}

/// Gives each view its place in third-angle projection: above, below, left or right of the front view. In
/// `first`-angle projection the same pictures stand on the other side of it. Returns the number of the
/// front view.
pub fn roles(views: &mut [View], first: bool) -> Res<usize> {
    if views.len() == 1 {
        views[0].role = Role::Front;
        return Ok(0);
    }
    let same_x = |a: &View, b: &View| near(a.x0, b.x0, 1.0) && near(a.x1, b.x1, 1.0);
    let same_y = |a: &View, b: &View| near(a.y0, b.y0, 1.0) && near(a.y1, b.y1, 1.0);
    let n = views.len();
    let others = |i: usize| (0..n).filter(move |k| *k != i);
    let lines_up = |i: &usize| {
        others(*i).all(|k| same_x(&views[*i], &views[k]) || same_y(&views[*i], &views[k]))
    };
    let mut fits: Vec<usize> = (0..n).filter(lines_up).collect();
    if n > 2 && fits.len() > 1 {
        // All in one column or one row: the front view is the one in the middle.
        let in_the_middle = |i: &usize| {
            let v = &views[*i];
            let sides: BTreeSet<[bool; 4]> = others(*i)
                .map(|k| &views[k])
                .map(|w| [w.x0 > v.x1, w.x1 < v.x0, w.y0 > v.y1, w.y1 < v.y0])
                .collect();
            sides.len() == n - 1
        };
        fits.retain(in_the_middle);
    }
    let front = match (n, fits.as_slice()) {
        (2, [_, ..]) if same_x(&views[0], &views[1]) => {
            usize::from((views[1].y0 >= views[0].y0) != first)
        }
        (2, [_, ..]) => usize::from(views[1].x0 <= views[0].x0),
        (_, [one]) => *one,
        _ => return Err(stop(NO_LINE_UP, "")),
    };
    let v = views[front].clone();
    for w in views.iter_mut() {
        w.role = if same_x(w, &v) {
            if w.y1 < v.y0 {
                Role::Above
            } else {
                Role::Below
            }
        } else if w.x0 > v.x1 {
            Role::Right
        } else {
            Role::Left
        };
    }
    if first {
        for w in views.iter_mut() {
            w.role = match w.role {
                Role::Above => Role::Below,
                Role::Below => Role::Above,
                Role::Left => Role::Right,
                Role::Right => Role::Left,
                Role::Front => Role::Front,
            };
        }
    }
    views[front].role = Role::Front;
    let twice = |i: usize| (0..i).any(|k| views[k].role == views[i].role);
    if (0..n).any(twice) {
        return Err(stop("two views on the same side", ""));
    }
    Ok(front)
}

/// (axis, how far from the lowest end of the part) of a place on the page along the paper's x or y.
pub fn place_on(v: &View, k: usize, value: f64) -> (usize, f64) {
    let (axis, sign) = runs(v.role)[k];
    let (from, to) = if k == 0 { (v.x0, v.x1) } else { (v.y0, v.y1) };
    let low = if sign > 0.0 { from } else { to };
    (axis, (value - low) * sign)
}

/// The place on the page along the paper's x or y that lies so far along its axis: the way back from `place_on`.
pub fn page_at(v: &View, k: usize, along: f64) -> f64 {
    let sign = runs(v.role)[k].1;
    let (from, to) = if k == 0 { (v.x0, v.x1) } else { (v.y0, v.y1) };
    (if sign > 0.0 { from } else { to }) + sign * along
}

#[cfg(test)]
mod fit_tests {
    use super::*;

    #[test]
    fn a_sheet_that_names_no_projection_fits_both() {
        assert_eq!(fit(None), [Projection::Third, Projection::First]);
        assert_eq!(fit(Some(Projection::First)), [Projection::First]);
    }
}
