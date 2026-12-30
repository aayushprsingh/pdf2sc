//! A view that shows no hidden line of its own can lack them while the others have theirs (#188), so it is no proof that something is
//! not there (#201): not that a face does not lean back, not that a window has no floor, and not that no hole from behind has drawn a
//! part of the walls of another one. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use common::{asked, built, told};
use pdf2sc_plugin::build::walls::NO_DEPTH_AT_ALL;
use std::f64::consts::TAU;

const X: f64 = 200.0;
const Y: f64 = 200.0;
const RIGHT: f64 = X + 240.0;
const LOW: f64 = Y + 120.0;
/// Where the views from the sides begin.
const SIDE: f64 = RIGHT + 100.0;
const LEFT_SIDE: f64 = X - 150.0;
/// The radius of each hole, of 6 mm, and where it is marked.
const R: f64 = 9.0;
const ALL: [f64; 3] = [0.3, 2.4, 4.5];

/// The sizes of a block of 80 x 40 x 30 mm, 3 points for a mm: from the front, and from above with its front at the page's y 150.
fn block() -> Drawing {
    let mut d = Drawing::new();
    d.sizes.extend([
        across(80.0, X, RIGHT, 380.0),
        down(40.0, Y, LOW, X - 20.0),
        down(30.0, 60.0, 150.0, X - 20.0),
    ]);
    d
}

/// A hole from above through that block, with its walls in the front view.
fn from_above(d: &mut Drawing, x: f64) {
    d.arcs.push([x, 105.0, R, 0.0, TAU]);
    d.dashed.extend([-R, R].map(|o| [x + o, Y, x + o, LOW]));
    d.sizes.extend([
        round("diameter", 6.0, [x, 105.0], R, ALL).words("THRU"),
        across((x - X) / 3.0, X, x, 30.0),
        down(15.0, 60.0, 105.0, X - 40.0),
    ]);
}

/// The walls of that hole in a view from the side: it lies in the middle of the depth.
fn walls_in(side: f64) -> [[f64; 4]; 2] {
    [-R, R].map(|o| [side + 45.0 + o, Y, side + 45.0 + o, LOW])
}

const DIVIDES: &str = "one line right across it only divides a flat face";

/// The view from the left lacks the walls of the hole, so it does not show either that the right half leans back.
#[test]
fn a_view_without_hidden_lines_does_not_show_that_no_face_leans_back() {
    let at = X + 90.0;
    let sheet = |sides: &[f64], hidden: bool| {
        let mut d = block();
        d.solid.extend(box_of(X, Y, RIGHT, LOW));
        d.solid.push([at, Y, at, LOW]);
        d.solid.extend([
            [X, 60.0, RIGHT, 60.0],
            [RIGHT, 60.0, RIGHT, 150.0],
            [X, 60.0, X, 150.0],
            [X, 150.0, at, 150.0],
            [at, 150.0, RIGHT, 150.0],
        ]);
        for side in sides {
            d.solid.extend(box_of(*side, Y, side + 90.0, LOW));
            d.dashed.extend(walls_in(*side).iter().filter(|_| hidden));
        }
        from_above(&mut d, X + 150.0);
        told(&d.file())
    };
    let text = sheet(&[LEFT_SIDE], false);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(!text.contains(DIVIDES), "{text}");
    // With its own hidden lines it would show such a face, and views from both sides would show it in full lines.
    for text in [sheet(&[LEFT_SIDE], true), sheet(&[LEFT_SIDE, SIDE], false)] {
        assert!(text.starts_with("Will be built: "), "{text}");
        assert!(text.contains(DIVIDES), "{text}");
    }
}

/// A notch in the right edge and one in the upper edge, and a window as high as the one and as wide as the other: both other views
/// have full lines at all its sides. `hidden`: they also have what is hidden there.
fn window(hidden: bool) -> Drawing {
    let mut d = block();
    let corners = [
        [X, Y],
        [X + 120.0, Y],
        [X + 120.0, Y + 15.0],
        [X + 180.0, Y + 15.0],
        [X + 180.0, Y],
        [RIGHT, Y],
        [RIGHT, Y + 42.0],
        [RIGHT - 15.0, Y + 42.0],
        [RIGHT - 15.0, Y + 78.0],
        [RIGHT, Y + 78.0],
        [RIGHT, LOW],
        [X, LOW],
    ];
    for (i, [x, y]) in corners.iter().enumerate() {
        let [u, v] = corners[(i + 1) % corners.len()];
        d.solid.push([*x, *y, u, v]);
    }
    let its = box_of(X + 120.0, Y + 42.0, X + 180.0, Y + 78.0);
    d.solid.extend(its);
    d.solid.extend(box_of(X, 60.0, RIGHT, 150.0));
    let across_it = [120.0, 180.0].map(|x| [X + x, 60.0, X + x, 150.0]);
    d.solid.extend(across_it);
    d.solid.extend(box_of(SIDE, Y, SIDE + 90.0, LOW));
    let along_it = [42.0, 78.0].map(|y| [SIDE, Y + y, SIDE + 90.0, Y + y]);
    d.solid.extend(along_it);
    from_above(&mut d, X + 45.0);
    if hidden {
        d.dashed.extend(walls_in(SIDE));
        // The floor of each notch.
        d.dashed.push([SIDE, Y + 15.0, SIDE + 90.0, Y + 15.0]);
        d.dashed.push([RIGHT - 15.0, 60.0, RIGHT - 15.0, 150.0]);
    }
    d.sizes.extend([
        across(40.0, X, X + 120.0, 40.0),
        across(20.0, X + 120.0, X + 180.0, 40.0),
        down(14.0, Y, Y + 42.0, X - 30.0),
        down(12.0, Y + 42.0, Y + 78.0, X - 30.0),
        down(5.0, Y, Y + 15.0, X - 50.0),
        across(5.0, RIGHT - 15.0, RIGHT, 360.0),
    ]);
    d
}

#[test]
fn a_view_without_hidden_lines_does_not_show_that_a_window_has_no_floor() {
    asked(&window(false).file(), "a window that could be a pocket");
    built(&window(true).file(), "window");
}

/// A step in the front of the block, and a hole of 6 mm beside it. In the view from the right its walls go from face to face.
/// `line`: the step is there too, across them.
fn stepped(line: bool) -> Drawing {
    let mut d = block();
    let at = X + 150.0;
    d.solid.extend(box_of(X, Y, RIGHT, LOW));
    d.solid.push([at, Y, at, LOW]);
    d.solid.extend([
        [X, 60.0, RIGHT, 60.0],
        [RIGHT, 60.0, RIGHT, 105.0],
        [RIGHT, 105.0, at, 105.0],
        [at, 105.0, at, 150.0],
        [at, 150.0, X, 150.0],
        [X, 150.0, X, 60.0],
    ]);
    d.solid.extend(box_of(SIDE, Y, SIDE + 90.0, LOW));
    let step = [SIDE + 45.0, Y, SIDE + 45.0, LOW];
    d.solid.extend([step].iter().filter(|_| line));
    let hole = [X + 60.0, Y + 60.0];
    d.arcs.push([hole[0], hole[1], R, 0.0, TAU]);
    let walls = [-R, R].map(|o| [SIDE, hole[1] + o, SIDE + 90.0, hole[1] + o]);
    d.dashed.extend(walls);
    d.sizes.extend([
        across(50.0, X, at, 360.0),
        down(15.0, 105.0, 150.0, X - 40.0),
        across(20.0, X, hole[0], 40.0),
        down(20.0, Y, hole[1], X - 30.0),
        round("diameter", 6.0, hole, R, ALL),
    ]);
    d
}

/// Two holes from both faces, each as deep as the step, draw the same walls, and their floors lie in the line of the step. The front
/// view would have the one from behind as a hidden circle.
#[test]
fn a_view_without_hidden_lines_does_not_show_that_no_hole_comes_from_behind() {
    const WALLS: &str = "shows its walls from face to face";
    asked(&stepped(true).file(), NO_DEPTH_AT_ALL);
    // The view from above has the walls too, and no line there where a hole can end.
    let mut whole = stepped(true);
    let walls = [-R, R].map(|o| X + 60.0 + o);
    whole.dashed.extend(walls.map(|x| [x, 60.0, x, 150.0]));
    built(&whole.file(), "the view from above shows its walls");
    // Without a line where both can end, the walls are those of one hole.
    built(&stepped(false).file(), WALLS);
    // The front view has a hidden line: that of a groove in the back.
    let mut d = stepped(true);
    d.sizes.retain(|s| s.value != 30.0);
    d.dashed.push([X + 105.0, Y, X + 105.0, LOW]);
    d.solid
        .retain(|l| *l != [X, 60.0, RIGHT, 60.0] && *l != [X, 150.0, X, 60.0]);
    d.solid.extend([
        [X + 105.0, 60.0, RIGHT, 60.0],
        [X + 105.0, 60.0, X + 105.0, 75.0],
        [X + 105.0, 75.0, X, 75.0],
        [X, 75.0, X, 150.0],
    ]);
    d.dashed.push([SIDE + 75.0, Y, SIDE + 75.0, LOW]);
    d.sizes.extend([
        down(30.0, 60.0, 150.0, RIGHT + 20.0),
        across(35.0, X, X + 105.0, 20.0),
        down(5.0, 60.0, 75.0, X - 50.0),
    ]);
    built(&d.file(), WALLS);
}
