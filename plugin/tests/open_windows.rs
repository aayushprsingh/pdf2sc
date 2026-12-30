//! A window that only its own view shows, on a sheet without hidden lines, goes through and says so (#201); and each thing that
//! speaks against it leaves a question. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use common::{after, asked, built, told};
use pdf2sc_plugin::build::unseen::ONLY_END;
use pdf2sc_plugin::build::windows::NOT_THROUGH;
use std::f64::consts::TAU;

const X: f64 = 100.0;
const Y: f64 = 150.0;
const RIGHT: f64 = 440.0;

/// A plate of 80 x 40 x 10 mm from the front, from the right and from above, 3 points for a mm, with a window of 20 x 12 mm. No line is hidden.
fn plate() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.solid
        .extend(box_of(X + 120.0, Y + 42.0, X + 180.0, Y + 78.0));
    d.solid.extend(box_of(RIGHT, Y, RIGHT + 30.0, Y + 120.0));
    d.solid.extend(box_of(X, 60.0, X + 240.0, 90.0));
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        across(10.0, RIGHT, RIGHT + 30.0, 300.0),
        across(40.0, X, X + 120.0, 120.0),
        across(20.0, X + 120.0, X + 180.0, 120.0),
        down(14.0, Y, Y + 42.0, 80.0),
        down(12.0, Y + 42.0, Y + 78.0, 80.0),
    ]);
    d
}

/// The same plate lies flat, with the window in the view from above. `below`: there is a view of the other face too, without it.
fn flat(below: bool) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, 210.0, X + 240.0, 240.0));
    d.solid.extend(box_of(X, 60.0, X + 240.0, 180.0));
    d.solid.extend(box_of(X + 120.0, 102.0, X + 180.0, 138.0));
    d.solid.extend(box_of(RIGHT, 210.0, RIGHT + 120.0, 240.0));
    if below {
        d.solid.extend(box_of(X, 270.0, X + 240.0, 390.0));
    }
    d.sizes.extend([
        across(80.0, X, X + 240.0, 420.0),
        down(40.0, 60.0, 180.0, 60.0),
        down(10.0, 210.0, 240.0, 60.0),
        across(40.0, X, X + 120.0, 40.0),
        across(20.0, X + 120.0, X + 180.0, 40.0),
        down(14.0, 60.0, 102.0, 80.0),
        down(12.0, 102.0, 138.0, 80.0),
    ]);
    d
}

#[test]
fn it_goes_through_and_the_part_says_that_nobody_said_so() {
    let text = told(&plate().file());
    assert!(text.starts_with("Will be built: "), "{text}");
    let says = after(&text, "Assumed: ");
    assert!(says.contains("the window at "), "{text}");
    assert!(says.contains(ONLY_END), "{text}");
}

#[test]
fn a_sheet_with_hidden_lines_that_go_through_says_it_itself() {
    let mut d = plate();
    let walls = [42.0, 78.0].map(|at| [RIGHT, Y + at, RIGHT + 30.0, Y + at]);
    d.dashed.extend(walls);
    d.dashed
        .extend([120.0, 180.0].map(|at| [X + at, 60.0, X + at, 90.0]));
    built(&d.file(), "window");
    assert!(!told(&d.file()).contains(ONLY_END));
}

#[test]
fn what_speaks_against_it_leaves_a_question() {
    // A hole beside it with its hidden walls: then those of the window are missing.
    let mut hidden = plate();
    let hole = [X + 60.0, Y + 60.0];
    hidden.arcs.push([hole[0], hole[1], 9.0, 0.0, TAU]);
    let size = round("diameter", 6.0, hole, 9.0, [0.3, 2.4, 4.5]);
    hidden.sizes.extend([
        size.words("THRU"),
        across(20.0, X, hole[0], 130.0),
        down(20.0, Y, hole[1], 70.0),
    ]);
    built(&hidden.file(), ONLY_END);
    for off in [-9.0, 9.0] {
        let (x, y) = (hole[0] + off, hole[1] + off);
        hidden.dashed.push([RIGHT, y, RIGHT + 30.0, y]);
        hidden.dashed.push([x, 60.0, x, 90.0]);
    }
    asked(&hidden.file(), NOT_THROUGH);
    // Its floor, seen in the view from the right, and one wall that ends there.
    let mut floor = plate();
    let at = RIGHT + 15.0;
    floor.solid.push([at, Y + 42.0, at, Y + 78.0]);
    let mut wall = plate();
    wall.solid.push([at, Y + 42.0, RIGHT + 30.0, Y + 42.0]);
    for d in [floor, wall] {
        asked(
            &d.file(),
            "a line in the view from the right ends inside the part there",
        );
    }
    asked(&flat(true).file(), NOT_THROUGH);
    built(&flat(false).file(), ONLY_END);
    // A word about a depth.
    let mut word = plate();
    word.notes.push(("POCKET 4 DEEP", "other", [300.0, 420.0]));
    asked(&word.file(), "on the drawing stands \"POCKET 4 DEEP\"");
}
