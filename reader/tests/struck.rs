//! A number with a line through it asks whether it is crossed out (#301), and what only stands near a line does not. Original code.

mod common;

use common::drawn::{length, one, others_are_sure, read, round};
use common::text;
use pdf2sc_reader::sizes::{Doubt, Sizes};

/// A length of 40 whose digits stand from 95 to 106 and from 203 up, 7 points high, with more on the sheet.
fn forty(more: &str) -> Sizes {
    let all = read(&(length("40", 60.0, 200.0, 80.0) + more));
    others_are_sure(&all);
    all
}

fn line([x, y, to_x, to_y]: [f64; 4]) -> String {
    format!("{x} {y} m {to_x} {to_y} l S\n")
}

/// The numbers that are offered for it, or None when nobody asks.
fn asks(all: &Sizes, size: &str) -> Option<Vec<String>> {
    let doubts = one(all, size).doubts.iter();
    let mut new = doubts.filter_map(|d| match d {
        Doubt::Struck(new) => Some(new.clone()),
        _ => None,
    });
    new.next()
}

const THROUGH: [f64; 4] = [92.0, 206.5, 109.0, 206.5];

#[test]
fn a_line_through_a_number_asks() {
    let cross = line([93.0, 202.0, 108.0, 211.0]) + &line([93.0, 211.0, 108.0, 202.0]);
    for more in [
        line(THROUGH),
        line([88.0, 204.0, 113.0, 204.0]),
        line([93.0, 204.0, 108.0, 209.0]),
        cross,
        // As a thin filled shape, which some programs write.
        "92 206.2 17 0.6 re f\n".to_string(),
    ] {
        let all = forty(&more);
        assert_eq!(asks(&all, "40"), Some(vec![]), "{more}: {all:#?}");
        // The number is still there, for the part that is built and marked.
        assert_eq!(one(&all, "40").value, Some(40.0));
        assert!(!one(&all, "40").sure());
    }
    let said = Doubt::Struck(Vec::new()).to_string();
    let right = "A line is drawn through this number: is it crossed out?";
    assert_eq!(said, right);
}

#[test]
fn a_line_near_a_number_does_not() {
    for (more, what) in [
        (line([93.0, 201.5, 108.0, 201.5]), "underlined"),
        (line([93.0, 212.0, 108.0, 212.0]), "a line over it"),
        (line([100.0, 195.0, 100.0, 215.0]), "upright"),
        (
            line([20.0, 206.5, 180.0, 206.5]),
            "a long line of the drawing",
        ),
        (line([80.0, 206.5, 97.0, 206.5]), "it ends in the number"),
        (
            "[3 2] 0 d ".to_string() + &line(THROUGH) + "[] 0 d\n",
            "dashes",
        ),
    ] {
        let all = forty(&more);
        assert_eq!(asks(&all, "40"), None, "{what}");
    }
}

/// An extension line that runs under a text, with the arrow of its dimension on it.
#[test]
fn a_line_with_an_arrow_on_it_is_no_stroke() {
    let arrow = "109 206.5 m 107.8 213.5 l 110.2 213.5 l f\n";
    let its = line([92.0, 206.5, 113.0, 206.5]) + &line([109.0, 206.5, 109.0, 240.0]) + arrow;
    assert_eq!(asks(&forty(&its), "40"), None);
}

#[test]
fn the_bar_of_a_fraction_is_none() {
    // 3 over 4 on a line of 144 points, with a bar between them.
    let small = |t: &str, y: f64| format!("BT /F1 7 Tf 1 0 0 1 98 {y} Tm ({t}) Tj ET\n");
    let its = length("", 60.0, 200.0, 80.0)
        + &small("3", 212.0)
        + &small("4", 203.0)
        + &line([97.0, 210.0, 103.0, 210.0]);
    let all = read(&its);
    let is_struck = |d: &Doubt| matches!(d, Doubt::Struck(_));
    let mut doubts = all.sizes.iter().flat_map(|s| &s.doubts);
    assert!(!doubts.any(is_struck), "{all:#?}");
}

#[test]
fn the_new_number_is_offered_and_not_taken() {
    let beside = text("45", 112.0, 203.0);
    let note = text("3. REV B: LENGTH 45 WAS 40.", 300.0, 100.0);
    for more in [beside, note] {
        let all = forty(&(line(THROUGH) + &more));
        assert_eq!(asks(&all, "40"), Some(vec!["45".into()]), "{all:#?}");
        assert_eq!(one(&all, "40").value, Some(40.0));
        // Without the line through it nobody asks this.
        assert_eq!(asks(&forty(&more), "40"), None);
    }
    let said = Doubt::Struck(vec!["45".into()]).to_string();
    assert!(
        said.contains("45") && said.contains("it was not taken"),
        "{said}"
    );
}

/// The frame of a basic size, whose digits stand so high that its upper or lower side runs through them.
#[test]
fn the_side_of_a_frame_is_no_stroke() {
    for (low, high) in [(195.0, 206.5), (206.5, 218.0)] {
        let sides = [
            [92.0, low, 109.0, low],
            [92.0, high, 109.0, high],
            [92.0, low, 92.0, high],
            [109.0, low, 109.0, high],
        ];
        let its: String = sides.map(line).concat();
        assert_eq!(asks(&forty(&its), "40"), None, "{low} to {high}");
        // Inside of a frame a number can be crossed out all the same.
        let and = its + &line([94.0, 208.5, 107.0, 204.5]);
        assert_eq!(asks(&forty(&and), "40"), Some(vec![]), "{low} to {high}");
    }
}

/// A circle around a number, as an inspector draws it, is no stroke.
#[test]
fn a_circle_around_a_number_is_none() {
    assert_eq!(asks(&forty(&round(100.5, 206.5, 12.0)), "40"), None);
}
