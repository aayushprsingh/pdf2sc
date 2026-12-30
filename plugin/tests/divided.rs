//! A line right across a face that another view shows going straight on there (#201): it is left out and named, and a step is not.
//! All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use common::{after, told};
use std::f64::consts::TAU;

const X: f64 = 200.0;
const Y: f64 = 150.0;
const RIGHT: f64 = X + 240.0;
/// Where the views from the sides begin.
const RIGHT_SIDE: f64 = RIGHT + 100.0;
const LEFT_SIDE: f64 = X - 150.0;
const LOW: f64 = Y + 120.0;
/// Where the line is.
const AT: f64 = X + 90.0;

/// A block of 80 x 40 x 30 mm from the front, from both sides and from above, 3 points for a mm. `line`: from the front; `near`: the
/// edge at the front in the view from above.
fn block(line: [f64; 4], near: &[[f64; 4]]) -> Drawing {
    let mut d = seen_from(&[RIGHT_SIDE], line, near);
    d.solid.extend(box_of(LEFT_SIDE, Y, LEFT_SIDE + 90.0, LOW));
    d
}

/// The same with the views from these sides only.
fn seen_from(sides: &[f64], line: [f64; 4], near: &[[f64; 4]]) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, RIGHT, LOW));
    d.solid.push(line);
    for x in sides {
        d.solid.extend(box_of(*x, Y, x + 90.0, LOW));
    }
    d.solid.extend([
        [X, 30.0, RIGHT, 30.0],
        [X, 30.0, X, 120.0],
        [RIGHT, 30.0, RIGHT, near[near.len() - 1][3]],
    ]);
    d.solid.extend(near);
    d.sizes.extend([
        across(80.0, X, RIGHT, 300.0),
        down(40.0, Y, LOW, X - 20.0),
        down(30.0, 30.0, 120.0, X - 20.0),
        across(30.0, X, AT, 320.0),
    ]);
    d
}

const WHOLE: [f64; 4] = [AT, Y, AT, LOW];
const IN_TWO: [[f64; 4]; 2] = [[X, 120.0, AT, 120.0], [AT, 120.0, RIGHT, 120.0]];
const TOLD: &str = "one line right across it only divides a flat face";

#[test]
fn a_line_where_the_edge_goes_straight_on_is_left_out_and_named() {
    let text = told(&block(WHOLE, &IN_TWO).file());
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(after(&text, "Assumed: ").contains(TOLD), "{text}");
}

#[test]
fn a_line_that_is_or_can_be_an_edge_stays() {
    // The other view has one edge there, and no place where it is divided.
    let one = [[X, 120.0, RIGHT, 120.0]];
    // Only over a part of the height.
    let short = [AT, Y, AT, LOW - 30.0];
    // A step of 5 mm.
    let step = [
        [X, 120.0, AT, 120.0],
        [AT, 120.0, AT, 105.0],
        [AT, 105.0, RIGHT, 105.0],
    ];
    // The nearer edge has a groove there.
    let groove = [
        IN_TWO[0],
        [AT, 120.0, AT + 9.0, 110.0],
        [AT + 9.0, 110.0, RIGHT, 110.0],
    ];
    // Half of the height, drawn twice and not quite alike.
    let half = [AT, Y, AT, Y + 60.0];
    let mut twice = block(half, &IN_TWO);
    twice.solid.push([AT, Y, AT, Y + 60.5]);
    for (n, d) in [
        twice,
        block(WHOLE, &one),
        block(short, &IN_TWO),
        block(WHOLE, &step),
        block(WHOLE, &groove),
    ]
    .iter()
    .enumerate()
    {
        let text = told(&d.file());
        assert!(!text.contains(TOLD), "{n}: {text}");
    }
    // The step is built as one.
    let mut d = block(WHOLE, &step);
    d.sizes.push(down(5.0, 105.0, 120.0, RIGHT + 30.0));
    let text = told(&d.file());
    assert!(!text.contains(TOLD), "{text}");
}

/// The right half can lean back towards the bottom, from nothing at the top: the edge from above is straight all the same, and the
/// left half hides it from the left. So it is with the left half and the view from the right.
#[test]
fn a_line_stays_when_a_face_that_leans_back_would_not_be_seen() {
    for sides in [&[][..], &[LEFT_SIDE], &[RIGHT_SIDE]] {
        let mut d = seen_from(sides, WHOLE, &IN_TWO);
        let text = told(&d.file());
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(!text.contains(TOLD), "{text}");
        // A hidden line of such a face would stand in the view from the side, so there has to be one.
        d.arcs.push([X + 150.0, Y + 60.0, 9.0, 0.0, TAU]);
        let walls = [X + 141.0, X + 159.0].map(|x| [x, 30.0, x, 120.0]);
        d.dashed.extend(walls);
        for x in sides {
            let walls = [Y + 51.0, Y + 69.0].map(|y| [*x, y, x + 90.0, y]);
            d.dashed.extend(walls);
        }
        let hole = [X + 150.0, Y + 60.0];
        d.sizes.extend([
            round("diameter", 6.0, hole, 9.0, [0.3, 2.4, 4.5]),
            across(50.0, X, hole[0], 290.0),
            down(20.0, Y, hole[1], X - 40.0),
        ]);
        let text = told(&d.file());
        assert_eq!(text.contains(TOLD), !sides.is_empty(), "{text}");
        assert_eq!(
            text.starts_with("Will be built: "),
            !sides.is_empty(),
            "{text}"
        );
    }
}

/// A section from the right through the left half has the right half cut away, so it does not show that this one leans back: it is
/// no view from that side.
#[test]
fn a_section_is_no_view_from_the_side_of_a_line() {
    let hole = [X + 45.0, Y + 60.0];
    let sheet = |hatch: u32, with_hole: bool| {
        let mut d = block(WHOLE, &IN_TWO);
        let line = |i: f64| {
            let x = RIGHT_SIDE + 12.0 * i;
            [x, LOW - 2.0, x + 8.0, LOW - 10.0]
        };
        d.thin.extend((1..=hatch).map(|i| line(f64::from(i))));
        if with_hole {
            let walls = [Y + 51.0, Y + 69.0];
            let walls = walls.map(|y| [RIGHT_SIDE, y, RIGHT_SIDE + 90.0, y]);
            d.solid.extend(walls.iter().filter(|_| hatch > 0));
            d.arcs.push([hole[0], hole[1], 9.0, 0.0, TAU]);
            d.sizes.extend([
                round("diameter", 6.0, hole, 9.0, [0.3, 2.4, 4.5]),
                across(15.0, X, hole[0], 290.0),
                down(20.0, Y, hole[1], X - 40.0),
            ]);
        }
        told(&d.file())
    };
    // Through the hole, and through the solid with so few lines that it is not taken for a section elsewhere.
    for text in [sheet(5, true), sheet(3, false)] {
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(!text.contains(TOLD), "{text}");
    }
    // The same sheets with a whole view from the right.
    for text in [sheet(0, true), sheet(0, false)] {
        assert!(text.starts_with("Will be built: "), "{text}");
        assert!(text.contains(TOLD), "{text}");
    }
}

/// When the sheet shows that the right half leans back, no plain block is built.
#[test]
fn a_face_that_leans_back_in_the_view_from_the_side_is_no_flat_one() {
    // From the right it is seen, and from the left it is a hidden line.
    let mut seen = block(WHOLE, &IN_TWO);
    seen.solid.push([RIGHT_SIDE, Y, RIGHT_SIDE + 24.0, LOW]);
    let mut hidden = seen_from(&[LEFT_SIDE], WHOLE, &IN_TWO);
    hidden
        .dashed
        .push([LEFT_SIDE + 90.0, Y, LEFT_SIDE + 66.0, LOW]);
    for d in [seen, hidden] {
        let text = told(&d.file());
        assert!(text.starts_with("The part cannot be built: "), "{text}");
    }
}
