//! A turned part that the sheet shows standing, with the view of its end anywhere, or with diameters that have no sign (#188). All
//! drawings are made up.
//! Provenance: original code.

mod common;

use common::post::{ABOVE, ALL, AT, shaft_with_end, standing, with_signs, without_signs};
use common::sheet::{Drawing, across, box_of, down, round};
use common::{after, asked, built, told};
use pdf2sc_plugin::build::Res;
use pdf2sc_plugin::build::plan::{Plan, Which, plan_with};
use pdf2sc_plugin::build::turned_reading::{ANYWHERE, LIES, NO_SIGN};
use pdf2sc_plugin::file::read;
use std::f64::consts::TAU;

fn plan(d: &Drawing) -> Res<Plan> {
    plan_with(
        &read(d.file().to_string().as_bytes()).ok().unwrap(),
        Which::None,
    )
}

#[test]
fn a_standing_part_is_built() {
    let d = with_signs(standing(AT, ABOVE), AT);
    let file = d.file();
    built(&file, "a turned part total_length (30 mm) long");
    built(&file, LIES);
    let plan = plan(&d).ok().unwrap();
    assert!(plan.stands);
    // It lies on its lower end: the shank is at the left.
    let text = after(&told(&file), "Will be built: ").to_string();
    let [shank, head] = ["Ø12", "Ø20"].map(|t| text.find(t).unwrap());
    assert!(shank < head, "{text}");
    assert!(!text.contains(ANYWHERE) && !plan.assumed.iter().any(|t| t.ends_with(NO_SIGN)));
}

#[test]
fn the_view_of_the_end_can_stand_anywhere_and_it_is_told() {
    for end in [[400.0, 205.0], [400.0, 90.0], [300.0, 330.0]] {
        let d = with_signs(standing(AT, end), AT);
        built(&d.file(), "a turned part");
        built(&d.file(), ANYWHERE);
    }
}

#[test]
fn a_length_across_the_middle_is_a_diameter_and_it_is_told() {
    let d = without_signs(standing(AT, ABOVE), AT);
    built(&d.file(), "a turned part");
    let plan = plan(&d).ok().unwrap();
    let taken: Vec<&String> = plan
        .assumed
        .iter()
        .filter(|t| t.ends_with(NO_SIGN))
        .collect();
    assert_eq!(taken.len(), 2, "{:?}", plan.assumed);
    assert!(taken[0].starts_with("{2} ") && taken[1].starts_with("{3} "));
}

/// A square end looks the same from the side. The sign for it is read as a word beside the length, and so is any other word.
#[test]
fn a_length_with_words_that_are_not_known_is_no_diameter() {
    let plain = plan(&shaft_with_end(None)).ok().unwrap();
    assert!(plain.assumed.iter().any(|t| t.ends_with(NO_SIGN)));
    for words in ["square", "SQ", "ACROSS FLATS"] {
        let d = shaft_with_end(Some(words));
        assert!(plan(&d).is_err(), "{words}: {}", told(&d.file()));
    }
}

/// A shank that is drawn as 12 and says 14 or 21. A wrong length is found by the look at the finished part (importer/ci/test_import.py).
#[test]
fn a_diameter_that_the_lines_do_not_show_is_said() {
    for d in [with_signs, without_signs].map(|f| f(standing(AT, ABOVE), AT)) {
        for wrong in [14.0, 21.0] {
            let mut d = d.clone();
            d.sizes[3].value = wrong;
            // Either there is no part, or the size is named as one that is drawn in another size.
            let named = |p: &Plan| p.otherwise.contains(&3);
            let is_said = plan(&d).as_ref().map_or(true, named);
            assert!(is_said, "{wrong}: {}", told(&d.file()));
        }
    }
}

#[test]
fn a_missing_size_stays_a_question() {
    let full = without_signs(standing(AT, ABOVE), AT);
    for n in 0..full.sizes.len() {
        let mut d = full.clone();
        d.sizes.remove(n);
        assert!(plan(&d).is_err(), "without size {n}: {}", told(&d.file()));
    }
}

/// Without a circle and without a sign it is a plate as well as a pin.
#[test]
fn nothing_says_that_it_is_round() {
    let mut d = without_signs(standing(AT, ABOVE), AT);
    (d.arcs, d.dashed_arcs) = (Vec::new(), Vec::new());
    assert!(plan(&d).map_or(true, |p| p.kind != "turned part"));
}

/// A part that is as long as it is wide, and a circle that lines up with nothing: it can lie or stand, and its two sizes change
/// places.
#[test]
fn two_ways_that_make_two_parts_are_a_question() {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 190.0, 190.0));
    d.arcs.push([400.0, 300.0, 45.0, 0.0, TAU]);
    d.sizes.extend([
        across(30.0, 100.0, 190.0, 220.0),
        down(30.0, 100.0, 190.0, 70.0),
    ]);
    assert!(plan(&d).is_err());
    // As soon as one of them has its sign, only one way is left.
    d.sizes[1] = round("diameter", 30.0, [70.0, 145.0], 45.0, ALL);
    assert!(plan(&d).is_ok(), "{}", told(&d.file()));
}

/// The side of a plate is even too, and its face has corners.
#[test]
fn a_plate_is_no_turned_part() {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 130.0, 220.0));
    d.solid.extend(box_of(300.0, 130.0, 420.0, 250.0));
    d.arcs.push([360.0, 190.0, 15.0, 0.0, TAU]);
    d.sizes.extend([
        across(10.0, 100.0, 130.0, 240.0),
        down(40.0, 100.0, 220.0, 70.0),
    ]);
    assert!(plan(&d).is_err());
    asked(&d.file(), "line up");
}
