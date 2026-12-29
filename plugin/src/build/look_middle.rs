//! The middle lines of the drawing against the built part: each runs through a round, or between the sides of one, or around
//! through the middles of some holes.
//! Provenance: original code, the same rules as tools/roundtrip/looks.py of this repository; plane geometry.

use super::look::{Built, NEAR, steps};
use super::page::{Arc, Line, P, dist, near};
use super::sheet::Lines;
use super::sides::{place_on, runs, toward};
use crate::file::Drawing;

/// Points that a middle line goes on past its round: 2 mm on a sheet.
const BEYOND: f64 = 7.0;
/// Radii of a round: a long cross in its middle goes no farther (#188).
const CROSS: f64 = 3.0;

/// Points of the longer side of a small sheet, 297 mm.
const SHEET: f64 = 842.0;

/// How far that is on this page. A picture is measured in pixels, and says no size of its paper: one with more pixels than
/// a small sheet has points shows the same sheet, only finer (#163).
pub fn beyond(drawing: &Drawing) -> f64 {
    let long = drawing.page.width.max(drawing.page.height);
    if drawing.is_picture() {
        BEYOND * (long / SHEET).max(1.0)
    } else {
        BEYOND
    }
}

/// The same for a record from before it was kept.
pub fn usual() -> f64 {
    BEYOND
}

/// Does the middle line belong to a round of the built part, and end where that ends? Either it goes through
/// the middle of a circle, there also as one arm of a long cross that is even about it, or it runs between the two sides of a round
/// that another view shows as a circle. Or it runs between the walls of one of `holes`, which are seen only from the side (look.rs).
/// `marks`: the middle lines of its view. `side`: the side view of a turned part. `thread`: how far the thread at a place of the
/// page goes. `beyond`: how far a middle line goes on past its round.
pub fn on_middle(
    line: &Line,
    marks: &Lines,
    part: &Built,
    all: &[Built],
    (side, holes): (bool, &[(usize, f64, f64)]),
    thread: impl Fn(P) -> f64,
    beyond: f64,
) -> bool {
    let (a, b) = *line;
    let long = dist(a, b);
    let across =
        |c: P| ((c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])).abs() / long;
    let through = |(c, r): &(P, f64)| {
        let c = part.place(*c);
        let far = thread(c).max(r * part.scale) + beyond;
        let reach = dist(a, c).max(dist(b, c));
        let there = |p: P| [2.0 * c[0] - p[0], 2.0 * c[1] - p[1]];
        let is_even = || {
            let mirrored = Lines {
                lines: vec![(there(a), there(b))],
                arcs: Vec::new(),
            };
            mirrored.all_on(&[marks])
        };
        across(c) < NEAR && (reach < far || reach < CROSS * r * part.scale + beyond && is_even())
    };
    let v = &part.view;
    let axis = side && near(a[1], b[1], 0.1) && near(a[1], (v.y0 + v.y1) / 2.0, 0.6);
    if axis || part.rounds.iter().any(through) {
        return true;
    }
    let Some(k) = (0..2).find(|k| near(a[*k], b[*k], 0.05)) else {
        return false;
    };
    let (axis, at) = place_on(v, k, a[k]);
    let along = runs(v.role)[1 - k].0;
    let mut walls: Vec<f64> = Vec::new();
    for other in all.iter().filter(|o| toward(o.view.role).0 == along) {
        let j = usize::from(runs(other.view.role)[0].0 != axis);
        for (c, r) in &other.rounds {
            let wall = r * part.scale;
            let here = place_on(&other.view, j, other.place(*c)[j]).1;
            if near(here, at, 0.6) && walls.iter().all(|w| (w - wall).abs() > 0.01) {
                walls.push(wall);
            }
        }
    }
    let own = holes
        .iter()
        .filter(|(j, m, _)| *j == k && near(*m, a[k], 0.6));
    walls.extend(own.map(|h| h.2));
    let shift = |p: P, off: f64, on: f64| {
        if k == 0 {
            [p[0] + off, p[1] + on]
        } else {
            [p[0] + on, p[1] + off]
        }
    };
    let by_wall = |p: P, r: f64| {
        let along = -(beyond as i32)..=beyond as i32;
        along.into_iter().any(|on| {
            [r, -r]
                .iter()
                .any(|s| part.any(shift(p, *s, f64::from(on))))
        })
    };
    // A counterbored hole has one wall and then another.
    let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let beside = |t: f64| walls.iter().any(|r| by_wall(at(t), *r));
    steps(long).into_iter().all(beside)
}

/// Is this the middle line that runs through the middles of three holes or more?
pub fn pitch(part: &Built, c: &Arc) -> bool {
    let mut spots: Vec<P> = Vec::new();
    for (o, _) in &part.rounds {
        if spots.iter().all(|s| dist(*s, *o) > 0.01) {
            spots.push(*o);
        }
    }
    let on = |o: &&P| {
        near(
            dist(c.centre, part.place(**o)),
            c.radius,
            super::page::TOUCH,
        )
    };
    spots.iter().filter(on).count() >= 3
}
