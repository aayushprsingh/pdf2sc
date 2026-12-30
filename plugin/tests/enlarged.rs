//! An enlarged detail is no view (#301): its sizes go back to the place that it shows, when the lines in both circles are the same.
//! All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_plugin::build::enlarged::set_back;
use pdf2sc_plugin::file::{File, read};
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::{part, table};
use std::f64::consts::TAU;

/// How much larger the detail is, and its middle.
const TIMES: f64 = 2.0;
const AT: [f64; 2] = [600.0, 350.0];
/// The place that it shows: the lower end of the view from the side.
const FROM: [f64; 2] = [415.0, 220.0];
const R: f64 = 28.0;

fn file(d: &Drawing) -> File {
    read(d.file().to_string().as_bytes()).ok().unwrap()
}

fn built(file: File) -> String {
    let mut kept = Kept::new(file, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    part::lines(&kept, &rows).join("\n")
}

/// A plate of 80 x 40 x 10 mm with a hole of 12 mm, 3 points for a mm, and nothing says how thick it is.
fn plate() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 340.0, 220.0));
    d.solid.extend(box_of(400.0, 100.0, 430.0, 220.0));
    let c = [160.0, 160.0];
    d.arcs.push([c[0], c[1], 18.0, 0.0, TAU]);
    for y in [142.0, 178.0] {
        d.dashed.push([400.0, y, 430.0, y]);
    }
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 100.0, 220.0, 60.0),
        across(20.0, 100.0, 160.0, 280.0),
        down(20.0, 100.0, 160.0, 80.0),
        round("diameter", 12.0, c, 18.0, [0.3, 2.4, 4.5]).words("THRU"),
    ]);
    d
}

/// The same with a detail, `times` as large as the place in the circle and drawn in a circle that is twice as large.
fn with_detail(times: f64) -> Drawing {
    let mut d = plate();
    d.thin_arcs.extend([
        [FROM[0], FROM[1], R, 0.0, TAU],
        [AT[0], AT[1], TIMES * R, 0.0, TAU],
    ]);
    let (half, up) = (15.0 * times, (R * R - 225.0).sqrt() * times);
    let [left, right] = [AT[0] - half, AT[0] + half];
    d.solid.extend([
        [left, AT[1], right, AT[1]],
        [left, AT[1], left, AT[1] - up],
        [right, AT[1], right, AT[1] - up],
    ]);
    for x in [left, right] {
        d.thin.push([x, AT[1] + 4.0, x, 434.0]);
    }
    d.thin.push([left, 430.0, right, 430.0]);
    d.sizes.push(across(10.0, left, right, 430.0));
    d
}

fn stays(d: &Drawing) {
    let mut file = file(d);
    assert!(set_back(&mut file).is_empty());
    let text = built(file);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

#[test]
fn its_size_is_built_at_the_place_that_it_shows() {
    let mut right = plate();
    right.sizes.push(across(10.0, 400.0, 430.0, 260.0));
    let right = built(file(&right));
    assert!(right.starts_with("Will be built: "), "{right}");
    let d = with_detail(TIMES);
    let as_it_is = built(file(&d));
    assert!(as_it_is.starts_with("The part cannot"), "{as_it_is}");
    let mut file = file(&d);
    let told = set_back(&mut file);
    assert_eq!(told.len(), 1);
    assert!(told[0].contains("2.0 times as large"), "{}", told[0]);
    assert_eq!(built(file), right);
}

#[test]
fn what_is_not_drawn_as_the_place_is_stays() {
    // Its lines are not as much larger as its circle.
    stays(&with_detail(1.9));
    // It shows an edge that the view does not have, or the view has one more.
    let mut more = with_detail(TIMES);
    more.solid.push([570.0, 330.0, 630.0, 330.0]);
    stays(&more);
    let mut less = with_detail(TIMES);
    less.solid.push([400.0, 210.0, 430.0, 210.0]);
    stays(&less);
    // A hidden line counts as well.
    let mut hidden = with_detail(TIMES);
    hidden.dashed.push([600.0, 350.0, 600.0, 310.0]);
    stays(&hidden);
    // No circle says which place it shows.
    let mut none = with_detail(TIMES);
    none.thin_arcs.remove(0);
    stays(&none);
}

#[test]
fn two_places_that_look_the_same_are_a_question() {
    let mut d = with_detail(TIMES);
    d.solid.extend(box_of(480.0, 100.0, 510.0, 220.0));
    d.thin_arcs.push([495.0, 220.0, R, 0.0, TAU]);
    stays(&d);
}

#[test]
fn a_length_that_ends_at_no_line_of_the_detail_is_a_question() {
    let mut d = with_detail(TIMES);
    d.sizes[5] = across(10.0, 575.0, 630.0, 430.0);
    stays(&d);
}

#[test]
fn views_that_the_person_chose_stay() {
    let mut file = file(&with_detail(TIMES));
    file.picked = vec![1, 2];
    assert!(set_back(&mut file).is_empty());
}
