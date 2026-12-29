//! A thread whose note says how deep it is (#74): the hole gets that depth and says that the drill can go deeper, or the depth of
//! the drill when the note has both. What the note and the drawing do not say in one way is a question. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, round, tapped_plate};
use common::{after, depth, made, told};
use pdf2sc_plugin::build::thread_depth::{CAN_BE_DEEPER, UNCLEAR};

fn said(deep: f64, note: &'static str) -> String {
    told(&tapped_plate(deep, note).file())
}

#[test]
fn one_depth_is_that_of_the_hole_and_says_what_it_leaves_open() {
    for note in ["M3 x 6 DEEP", "M3 ↧6"] {
        let text = said(6.0, note);
        assert!(text.starts_with("Will be built: "), "{note}: {text}");
        assert!(text.contains("(6 mm deep) deep"), "{note}: {text}");
        assert!(after(&text, "Assumed: ").contains(CAN_BE_DEEPER), "{text}");
    }
}

#[test]
fn the_depth_is_a_parameter() {
    let all = made(&tapped_plate(6.0, "M3 x 6 DEEP").file());
    let depth = all.iter().find(|p| p.name == "hole_1_depth");
    assert_eq!(depth.and_then(|p| p.value), Some(6.0));
}

#[test]
fn a_depth_of_the_drill_wins_and_nothing_is_assumed_about_it() {
    let text = said(8.0, "M3 6 DEEP, DRILL 8 DEEP");
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(text.contains("(8 mm deep) deep"), "{text}");
    assert!(!text.contains(CAN_BE_DEEPER), "{text}");
}

#[test]
fn a_drill_that_goes_through_makes_the_hole_go_through() {
    let text = said(10.0, "M3 6 DEEP, DRILL THRU");
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(text.contains(", through"), "{text}");
    assert!(!text.contains(CAN_BE_DEEPER), "{text}");
}

#[test]
fn a_view_that_shows_another_depth_is_a_question() {
    // From face to face, also when the note names the drill.
    for note in ["M3 x 6 DEEP", "M3 6 DEEP, DRILL 8 DEEP"] {
        let text = said(10.0, note);
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains(UNCLEAR), "{note}: {text}");
        assert!(text.contains("walls from face to face"), "{note}: {text}");
    }
    // A floor where the note has none.
    let text = said(8.0, "M3 x 6 DEEP");
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

#[test]
fn a_depth_that_is_not_clear_is_a_question() {
    for note in ["M3 THRU 6 DEEP", "M3 6 DEEP 8 DEEP", "M3 .25 IN DEEP"] {
        let text = said(6.0, note);
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains(UNCLEAR), "{note}: {text}");
    }
}

#[test]
fn a_note_that_does_not_fit_the_size_of_its_hole_is_a_question() {
    // The hole is Ø2.5 mm and 6 mm deep, or goes through.
    for (far, note, fits) in [
        (6.0, "M3 5 DEEP", true),
        (6.0, "M3 5 DEEP, DRILL 6 DEEP", true),
        (6.0, "M3 8 DEEP", false),
        (6.0, "M3 4 DEEP, DRILL 5 DEEP", false),
        (10.0, "M3 6 DEEP", true),
        (10.0, "M3 6 DEEP, DRILL 8 DEEP", false),
    ] {
        let mut d = tapped_plate(far, note);
        let hole = round("diameter", 2.5, [190.0, 210.0], 3.75, [0.3, 2.4, 4.5]);
        let through = if far < 10.0 { "" } else { "THRU" };
        d.sizes.push(hole.words(through));
        let mut file = d.file();
        if through.is_empty() {
            let its = d.sizes.len() - 1;
            depth(&mut file, "6 DEEP", its);
        }
        let text = told(&file);
        assert_eq!(text.starts_with("Will be built: "), fits, "{note}: {text}");
        assert_eq!(text.contains(UNCLEAR), !fits, "{note}: {text}");
    }
}

#[test]
fn a_depth_beyond_the_part_is_a_question() {
    let text = said(10.0, "M3 x 14 DEEP");
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(
        text.contains("deeper than the views show the part"),
        "{text}"
    );
}

#[test]
fn a_depth_that_nobody_has_confirmed_builds_nothing() {
    let mut file = tapped_plate(6.0, "M3 x 6 DEEP").file();
    let last = file["dimensions"].as_array().unwrap().len() - 1;
    file["dimensions"][last]["confirmed"] = serde_json::json!(false);
    assert!(told(&file).contains("nobody has confirmed"));
}

#[test]
fn a_thread_in_the_end_of_a_turned_part_is_as_deep_as_both_say() {
    // 40 mm wide and 30 long, 3 points for a mm, with a hole for M12 that is drawn 10 deep from the right.
    let (m, r) = (210.0, 15.45);
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, m - 60.0, 190.0, m + 60.0));
    for wide in [60.0, r] {
        d.arcs.push([440.0, m, wide, 0.0, std::f64::consts::TAU]);
    }
    d.dashed
        .extend([-r, r].map(|off| [160.0, m + off, 190.0, m + off]));
    d.dashed.push([160.0, m - r, 160.0, m + r]);
    d.sizes.extend([
        across(30.0, 100.0, 190.0, 300.0),
        across(10.0, 160.0, 190.0, 285.0),
        round("diameter", 40.0, [60.0, m], 60.0, [0.3, 2.4, 4.5]),
    ]);
    for (note, says) in [
        ("M12 10 DEEP", CAN_BE_DEEPER),
        ("M12 8 DEEP", "a depth that no hole of the part has"),
    ] {
        let mut d = d.clone();
        d.notes.push((note, "thread", [460.0, m - 60.0]));
        let text = told(&d.file());
        assert!(text.contains(says), "{note}: {text}");
        assert_eq!(text.starts_with("Will be built"), says == CAN_BE_DEEPER);
    }
}
