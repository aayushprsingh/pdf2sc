//! A made-up bolt that stands on its sheet (#188).
//! Provenance: original code.

use super::sheet::{Drawing, P, across, down, round};
use std::f64::consts::TAU;

pub const ALL: [f64; 3] = [0.3, 2.4, 4.5];

/// A bolt with a head of 20 x 6 mm on a shank of 12 x 24 mm, 3 points for a mm. Its lower left corner is at `at`; up on the paper it
/// goes 90 points and to the right 60. The view of its end is about `end`.
pub fn standing(at: P, end: P) -> Drawing {
    let [x, y] = at;
    let mut d = Drawing::new();
    let outline = [
        [x + 12.0, y],
        [x + 48.0, y],
        [x + 48.0, y - 72.0],
        [x + 60.0, y - 72.0],
        [x + 60.0, y - 90.0],
        [x, y - 90.0],
        [x, y - 72.0],
        [x + 12.0, y - 72.0],
        [x + 12.0, y],
    ];
    let sides = outline.windows(2);
    d.solid
        .extend(sides.map(|p| [p[0][0], p[0][1], p[1][0], p[1][1]]));
    d.solid.push([x + 12.0, y - 72.0, x + 48.0, y - 72.0]);
    d.arcs.push([end[0], end[1], 30.0, 0.0, TAU]);
    d.dashed_arcs.push([end[0], end[1], 18.0, 0.0, TAU]);
    d.sizes.extend([
        down(30.0, y - 90.0, y, x - 40.0),
        down(6.0, y - 90.0, y - 72.0, x + 80.0),
    ]);
    d
}

pub const AT: P = [150.0, 250.0];
/// Right above it.
pub const ABOVE: P = [180.0, 80.0];

pub fn with_signs(mut d: Drawing, at: P) -> Drawing {
    let x = at[0] + 30.0;
    d.sizes.extend([
        round("diameter", 20.0, [x, at[1] - 110.0], 30.0, ALL),
        round("diameter", 12.0, [x, at[1] + 20.0], 18.0, ALL),
    ]);
    d
}

pub fn without_signs(mut d: Drawing, at: P) -> Drawing {
    let [x, y] = at;
    d.sizes.extend([
        across(20.0, x, x + 60.0, y - 110.0),
        across(12.0, x + 12.0, x + 48.0, y + 20.0),
    ]);
    d
}
