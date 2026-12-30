//! What a drawing made at home needs (#301): a line that its program closes is one line, a hole can be named in words, and on a
//! sheet without a unit a size can have the other unit when its own line says so. All sheets are made here. Original code.

mod common;

use common::drawn::{leader, length, one, read, sizes_of};
use common::{text, with};
use pdf2sc_reader::sizes::{Doubt, Kind, Proof, Sizes, State, Unit};

/// Some programs close each path, also one line: `m l h S`. That is the same line there and back, and not two.
#[test]
fn a_line_that_is_closed_is_one_line() {
    let page = with("100 100 m 300 100 l h S\n").read().expect("a page");
    let level = page
        .lines
        .iter()
        .filter(|l| (l.0[0][1] - 300.0).abs() < 0.01);
    assert_eq!(level.count(), 1);
    // A triangle keeps its third side.
    let page = with("100 100 m 300 100 l 200 200 l h S\n").read();
    assert_eq!(page.expect("a page").lines.len(), 4);
}

/// The piece of a leader that leads to its text is found also when each of its lines is closed.
#[test]
fn a_leader_of_closed_lines_ends_at_its_text() {
    let bent =
        "280 300 m 320 340 l h S\n320 340 m 340 340 l h S\n280 300 m 286 303 l 283 306 l f\n";
    let hole = common::drawn::round(259.0, 279.0, 29.7);
    let all = read(&(hole + bent + &text("\\33030", 343.0, 336.5)));
    let size = one(&all, "Ø30");
    assert_eq!(size.kind, Kind::Diameter);
    assert_eq!(size.points.len(), 3, "{size:?}");
}

/// HOLE says what DRILL says: it is round. No count is missing, and nothing is to ask.
#[test]
fn a_hole_in_words_is_a_diameter() {
    for (said, text) in [
        ("30MM HOLE", "Ø30 mm"),
        ("HOLE 30 MM", "Ø30 mm"),
        ("DRILL 30MM THRU", "Ø30 mm"),
        ("30 DRILL", "Ø30"),
    ] {
        let all = read(&leader(said, 100.0, 200.0, 30.0));
        let size = one(&all, text);
        assert_eq!((size.kind, size.value), (Kind::Diameter, Some(30.0)));
        assert!(size.sure(), "{said}: {:?}", size.doubts);
    }
    // HOLE 1 can be the name of a hole: a bare whole number asks, whether its circle fits or not.
    for (said, text, wide) in [("HOLE 30", "Ø30", 30.0), ("HOLE 1", "Ø1", 12.0)] {
        let all = read(&leader(said, 100.0, 200.0, wide));
        let size = one(&all, text);
        assert!(size.doubts.contains(&Doubt::DrillNumber), "{size:?}");
    }
    // A whole number before it can be how many there are: that is no size, as before.
    for said in ["30 HOLE", "30 HOLES"] {
        let all = read(&leader(said, 100.0, 200.0, 30.0));
        assert!(all.sizes.iter().all(|s| s.kind != Kind::Diameter), "{said}");
    }
}

/// How far holes are apart is no diameter, also when the leader of the words points at one of them.
#[test]
fn how_far_holes_are_apart_is_no_diameter() {
    for said in [
        "HOLES SPACED 10 APART",
        "10 APART",
        "HOLES SPACED AT 10",
        "HOLE SPACING 10",
    ] {
        let all = read(&leader(said, 100.0, 200.0, 30.0));
        let is_ten = |s: &pdf2sc_reader::sizes::Size| s.value == Some(10.0);
        assert!(!all.sizes.iter().any(is_ten), "{said}: {all:#?}");
        assert!(all.left.iter().any(|l| l.text == said), "{said}: {all:#?}");
    }
}

/// A plate in inches at 2:1 with a hole whose number is `hole`, drawn 6 mm wide: 144 points are an inch.
fn at_two_to_one(hole: &str, scale: &str) -> Sizes {
    let sheet = length("1", 60.0, 340.0, 144.0)
        + &length("2", 300.0, 340.0, 288.0)
        + &length("1/4", 60.0, 260.0, 36.0)
        + &leader(hole, 400.0, 150.0, 3.0 / 25.4 * 144.0)
        + &text(scale, 60.0, 60.0);
    sizes_of(&with(&sheet))
}

/// The scale that the sheet states is that of its lines in inches only. So 6 is in mm, and says "check this".
#[test]
fn without_a_unit_a_size_has_the_unit_of_its_own_line() {
    let all = at_two_to_one("\\3306", "SCALE 2:1");
    // The sheet names no unit, as before: who takes the one of its scale says so.
    assert_eq!((all.unit, all.scale.unit), (None, Some(Unit::Inch)));
    assert_eq!(all.scale.state, State::Unit);
    let hole = one(&all, "Ø6");
    assert!(hole.value.is_some_and(|v| (v - 6.0 / 25.4).abs() < 1e-6));
    assert!(hole.doubts.contains(&Doubt::TakenIn(Unit::Mm)), "{hole:?}");
    let [other] = all.kinds.others.as_slice() else {
        panic!("{:?}", all.kinds);
    };
    assert_eq!((other.unit, other.by), (Unit::Mm, Proof::Line));
    assert!(one(&all, "1/4").sure() && one(&all, "2").sure());
}

#[test]
fn it_keeps_its_number_when_the_lines_do_not_say_the_other_unit() {
    // No scale is stated: the lines alone say nothing about the unit.
    let all = at_two_to_one("\\3306", "PLATE");
    assert!(one(&all, "Ø6").value == Some(6.0) && all.kinds.others.is_empty());
    // The hole is drawn 6 mm wide and says 7: it fits in neither unit.
    let all = at_two_to_one("\\3307", "SCALE 2:1");
    let hole = one(&all, "Ø7");
    assert!(hole.value == Some(7.0) && !hole.sure(), "{hole:?}");
    assert!(all.kinds.others.is_empty());
}
