//! A hole that no word says to go through, and a view that shows it (#128); and one size for equal rounds that nobody
//! counted (#127). All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use common::{after, told};
use pdf2sc_plugin::build::unseen::ONLY_END;

const X: f64 = 100.0;
const Y: f64 = 150.0;
const ALL: [f64; 3] = [0.3, 2.4, 4.5];

/// A plate of 80 x 40 x 10 mm with a hole in its middle, 3 points for a mm; `r`: how large the hole is drawn. The view from
/// the right shows its two walls from `from` to `to`, as shares of the thickness.
fn plate(r: f64, from: f64, to: f64) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.solid.extend(box_of(440.0, Y, 470.0, Y + 120.0));
    d.arcs
        .push([X + 90.0, Y + 60.0, r, 0.0, std::f64::consts::TAU]);
    d.dashed.extend([-r, r].map(|off| {
        let y = Y + 60.0 + off;
        [440.0 + 30.0 * from, y, 440.0 + 30.0 * to, y]
    }));
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        across(30.0, X, X + 90.0, 130.0),
        down(20.0, Y, Y + 60.0, 370.0),
        across(10.0, 440.0, 470.0, 300.0),
    ]);
    d
}

/// The same with a view from above, so that nobody asks for one.
fn three_views(from: f64, to: f64) -> Drawing {
    let mut d = plate(3.75, from, to);
    d.solid.extend(box_of(X, 60.0, X + 240.0, 90.0));
    d
}

fn thread(mut d: Drawing, text: &'static str) -> Drawing {
    d.notes.push((text, "thread", [X + 100.0, Y + 50.0]));
    d
}

#[test]
fn a_thread_that_another_view_shows_from_face_to_face_goes_through() {
    let text = told(&thread(plate(3.75, 0.0, 1.0), "M3").file());
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(text.contains("for the thread M3x0.5, drilled"), "{text}");
    assert!(text.contains(", through"), "{text}");
    let assumed = after(&text, "Assumed: ");
    assert!(
        assumed.contains("goes through: the drawing does not say it, and the view from the right shows its walls from face to face"),
        "{text}"
    );
}

#[test]
fn so_does_a_plain_hole() {
    let mut d = plate(9.0, 0.0, 1.0);
    let c = [X + 90.0, Y + 60.0];
    d.sizes.push(round("diameter", 6.0, c, 9.0, ALL));
    let text = told(&d.file());
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(
        text.contains("goes through: the drawing does not say it"),
        "{text}"
    );
    // With the word nothing is assumed about it.
    let last = d.sizes.len() - 1;
    d.sizes[last].words = Some("THRU");
    let text = told(&d.file());
    assert!(!text.contains("goes through: the drawing"), "{text}");
}

#[test]
fn walls_that_end_inside_are_a_question() {
    for d in [three_views(0.4, 1.0), three_views(0.0, 0.6)] {
        let text = told(&thread(d, "M3").file());
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains("neither THRU nor has a depth"), "{text}");
        assert!(
            text.contains("Does it go through, or how deep is it?"),
            "{text}"
        );
    }
    // One wall alone is another thing.
    let mut one = three_views(0.0, 1.0);
    one.dashed.pop();
    let text = told(&thread(one, "M3").file());
    assert!(text.contains("neither THRU nor has a depth"), "{text}");
    // And so is a note that says another depth than the view.
    let text = told(&thread(plate(3.75, 0.0, 1.0), "M3 x 6 DEEP").file());
    assert!(
        text.contains("a thread with a depth that is not clear"),
        "{text}"
    );
}

#[test]
fn walls_that_may_be_those_of_another_hole_do_not_show_that_it_goes_through() {
    // Two holes of one height and one diameter: the walls of the one hide those of the other. A floor would still be seen.
    let mut d = plate(9.0, 0.0, 1.0);
    let far = [X + 180.0, Y + 60.0];
    d.arcs
        .push([far[0], far[1], 9.0, 0.0, std::f64::consts::TAU]);
    let c = [X + 90.0, Y + 60.0];
    d.sizes.push(round("diameter", 6.0, c, 9.0, ALL));
    d.sizes
        .push(round("diameter", 6.0, far, 9.0, ALL).words("THRU"));
    d.sizes.push(across(60.0, X, X + 180.0, 120.0));
    let text = told(&d.file());
    assert!(
        !text.contains("shows its walls from face to face"),
        "{text}"
    );
    assert!(text.contains(ONLY_END), "{text}");
}

#[test]
fn one_size_for_equal_rounds_is_one_question_and_the_answer_builds_the_part() {
    // Two corners of 5 mm, and R5 stands at one of them.
    let quarter = std::f64::consts::FRAC_PI_2;
    let mut d = Drawing::new();
    let (r, right, low) = (15.0, X + 240.0, Y + 120.0);
    d.solid.extend([
        [X + r, Y, right - r, Y],
        [right, Y + r, right, low],
        [right, low, X, low],
        [X, low, X, Y + r],
    ]);
    d.arcs.push([X + r, Y + r, r, 2.0 * quarter, quarter]);
    d.arcs.push([right - r, Y + r, r, 3.0 * quarter, quarter]);
    d.solid.extend(box_of(440.0, Y, 470.0, Y + 120.0));
    d.solid.extend(box_of(X, 60.0, right, 90.0));
    d.sizes.extend([
        across(80.0, X, right, 300.0),
        down(40.0, Y, low, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("radius", 5.0, [X + r, Y + r], r, [3.3, 3.9, 4.5]),
    ]);
    let text = told(&d.file());
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    for words in [
        "a size at one of several equal rounds",
        "2 equal rounds in the front view",
        "Do all of them have this size?",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }
    d.sizes[3] = d.sizes[3].clone().times(2);
    let text = told(&d.file());
    assert!(text.starts_with("Will be built: "), "{text}");
}

fn at_walls(r: f64, text: &'static str) -> Drawing {
    let mut d = plate(r, 0.0, 1.0);
    d.notes.push((text, "thread", [470.0, Y + 60.0]));
    d
}

#[test]
fn a_note_at_the_dashed_walls_is_the_one_of_the_circle_that_another_view_shows() {
    let text = told(&at_walls(3.75, "M3 THRU").file());
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(text.contains("for the thread M3x0.5, drilled"), "{text}");
}

#[test]
fn a_thread_with_a_depth_at_the_dashed_walls_of_a_hole_with_its_size_stays_a_note() {
    let mut d = at_walls(7.5, "M6 12 DEEP");
    let c = [X + 90.0, Y + 60.0];
    d.sizes
        .push(round("diameter", 5.0, c, 7.5, ALL).words("THRU"));
    let text = told(&d.file());
    assert!(text.starts_with("Will be built: "), "{text}");
}
