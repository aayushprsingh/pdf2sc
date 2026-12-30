//! A made-up plate with a large hole that has no diameter: a plain length from side to side of it can be its size, or the distance
//! of two small holes above it.
//! Provenance: original code.

use super::sheet::{Drawing, across, box_of, down, round};
use serde_json::Value;
use std::f64::consts::TAU;

/// The middle of the large hole on the page.
pub const C: [f64; 2] = [190.0, 210.0];

/// A hole through the plate: its circle in the front view, and its walls as hidden lines in the view from the side. The view from
/// above is drawn without its hidden lines, so no wall stands there below an end of the length.
fn hole(d: &mut Drawing, c: [f64; 2], r: f64) {
    d.arcs.push([c[0], c[1], r, 0.0, TAU]);
    for off in [-r, r] {
        d.dashed.push([440.0, c[1] + off, 470.0, c[1] + off]);
    }
}

/// A plate of 80 x 40 x 10 in three views, three points for a mm, with a large hole that has no diameter. `r`: how large it is drawn.
pub fn plate(r: f64, more: impl FnOnce(&mut Drawing)) -> Value {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    d.solid.extend(box_of(100.0, 60.0, 340.0, 90.0));
    hole(&mut d, C, r);
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(30.0, 100.0, C[0], 130.0),
        down(20.0, 150.0, C[1], 370.0),
        across(10.0, 440.0, 470.0, 300.0),
    ]);
    more(&mut d);
    d.file()
}

/// 20 from side to side of the large hole.
pub fn long(d: &mut Drawing) {
    d.sizes.push(across(20.0, C[0] - 30.0, C[0] + 30.0, 285.0));
}

/// Two small holes above the large one, 20 apart: their middles stand above its outermost points.
pub fn two_small(d: &mut Drawing) {
    for x in [C[0] - 30.0, C[0] + 30.0] {
        hole(d, [x, 255.0], 4.5);
    }
    let small = round("diameter", 3.0, [C[0] - 30.0, 255.0], 4.5, [0.3, 0.8, 1.3]);
    d.sizes.push(small.times(2));
    long(d);
    d.sizes.push(across(20.0, 100.0, C[0] - 30.0, 140.0));
    d.sizes.push(down(5.0, 255.0, 270.0, 380.0));
}
