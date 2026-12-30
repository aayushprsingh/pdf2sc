//! What stands beside a number on many drawings and is no unknown sign (#301): square brackets that are drawn around the second unit, a
//! leader that turns to its number, a slanted line that its number breaks. Each with what must ask all the same. The sheets are made
//! here. Original code.

mod common;

use common::drawn::{length, others_are_sure, read, round};
use common::text;
use pdf2sc_reader::sizes::{Doubt, Size};

/// A bracket with its upright stroke at x and its level strokes to `to`, higher than a wall between two cells has to be.
fn bracket(x: f64, to: f64, foot: f64) -> String {
    let head = foot + 12.5;
    format!(
        "{x} {foot} m {x} {head} l S {x} {foot} m {to} {foot} l S {x} {head} m {to} {head} l S\n"
    )
}

/// A length of 40 mm with this second number below its line, from 330.5 on, and this drawn.
fn two_units(second: &str, drawn: &str) -> Size {
    let all = read(&(length("40", 300.0, 200.0, 80.0) + &text(second, 330.5, 187.0) + drawn));
    others_are_sure(&all);
    let found = all.sizes.iter().find(|s| s.value == Some(40.0));
    found.unwrap_or_else(|| panic!("no 40: {all:#?}")).clone()
}

/// Around "1.575", which goes from 330.5 to 355.5.
fn both() -> String {
    bracket(327.0, 329.0, 185.0) + &bracket(359.0, 357.0, 185.0)
}

fn asks(s: &Size) -> bool {
    (s.doubts.iter()).any(|d| matches!(d, Doubt::Beside | Doubt::OddSign))
}

#[test]
fn brackets_around_the_second_unit_ask_nothing() {
    let size = two_units("1.575", &both());
    assert!(size.sure(), "{size:?}");
    // Some programs write each stroke twice.
    let size = two_units("1.575", &(both() + &both()));
    assert!(size.sure(), "{size:?}");
}

#[test]
fn a_number_in_brackets_that_is_no_second_unit_asks() {
    let around = bracket(332.0, 334.0, 201.0) + &bracket(349.5, 347.5, 201.0);
    let all = read(&(length("40", 300.0, 200.0, 80.0) + &around));
    let size = all.sizes.iter().find(|s| s.text.ends_with("40")).unwrap();
    assert!(asks(size), "{size:?}");
}

#[test]
fn what_is_no_pair_of_brackets_asks() {
    let (left, right) = (bracket(327.0, 329.0, 185.0), bracket(359.0, 357.0, 185.0));
    for (name, drawn) in [
        ("only the left one", left.clone()),
        ("only the right one", right.clone()),
        (
            "both open to the left",
            bracket(329.0, 327.0, 185.0) + &right,
        ),
        ("one higher", left.clone() + &bracket(359.0, 357.0, 188.0)),
        (
            "a third level stroke",
            both() + "327 190.5 m 329.5 190.5 l S\n",
        ),
        ("a stroke in it", both() + "328.5 188 m 330 194 l S\n"),
        ("a round in it", both() + &round(357.5, 192.0, 1.0)),
        (
            "a blot in it",
            both() + "328 188 m 330 188 l 330.2 191 l 329 192 l 328 191 l h f\n",
        ),
    ] {
        let size = two_units("1.575", &drawn);
        // The third stroke makes a ± of it, and that asks too.
        assert!(!size.sure(), "{name}: {size:?}");
    }
}

#[test]
fn a_sign_outside_of_the_brackets_asks() {
    let cross = "362 187 m 367 193 l S 362 193 m 367 187 l S\n";
    assert!(asks(&two_units("1.575", &(both() + cross))));
    let before = "319 187 m 324 193 l S 319 193 m 324 187 l S\n";
    assert!(asks(&two_units("1.575", &(both() + before))));
}

/// What only the second unit says must not get lost.
#[test]
fn a_sign_in_the_brackets_asks() {
    let around = bracket(319.0, 321.0, 184.5) + &bracket(359.0, 357.0, 184.5);
    let slash = "323 186.5 m 328 194.5 l S\n";
    let size = two_units("1.575", &(around + &round(325.5, 190.5, 3.0) + slash));
    assert!(!size.sure(), "{size:?}");
}

#[test]
fn a_sign_at_the_first_unit_asks() {
    let cross = "349 203 m 354 209 l S 349 209 m 354 203 l S\n";
    assert!(asks(&two_units("1.575", &(both() + cross))));
}

fn doubts(number: &str, drawn: &str) -> Vec<Doubt> {
    let all = read(&(length(number, 300.0, 200.0, 80.0) + drawn));
    others_are_sure(&all);
    let size = all.sizes.iter().find(|s| s.text.ends_with("40"));
    size.unwrap_or_else(|| panic!("no 40: {all:#?}"))
        .doubts
        .clone()
}

/// An arrow that points up, with a line from it that turns to the number.
#[test]
fn a_leader_that_turns_to_its_number_asks_nothing() {
    let head = "318.8 211 m 320 216 l 321.2 211 l h f 318.8 211 m 320 216 l S 320 216 m 321.2 211 l S 321.2 211 m 318.8 211 l S\n";
    let line = "320 216 m 320 206.5 l S\n";
    let with = |more: &str| doubts("40", &format!("{head}{line}{more}"));
    assert_eq!(with("320 206.5 m 333 206.5 l S\n"), []);
    for (name, more) in [
        ("a short level stroke", "320 206.5 m 330 206.5 l S\n"),
        (
            "a level stroke on both sides, as in a depth",
            "314 206.5 m 330 206.5 l S\n",
        ),
        (
            "one more stroke",
            "320 206.5 m 333 206.5 l S 328 206.5 m 330 210 l S\n",
        ),
    ] {
        assert_ne!(with(more), [], "{name}");
    }
}

/// A slanted line through the number: its first piece meets a dash of a centre line, its arrow stands behind the number.
#[test]
fn a_line_that_is_broken_by_its_number_asks_nothing() {
    let dashes = "324 201.2 m 324 207 l S 324 210 m 324 230 l S\n";
    let piece = "324 201.2 m 328 202.8 l S\n";
    let far = "351 212 m 361 216 l S 361 216 m 355.6 215 l 356.4 213 l h f\n";
    let asks = |drawn: String| doubts("R40", &drawn).contains(&Doubt::Beside);
    assert!(!asks(format!("{dashes}{piece}{far}")));
    assert!(
        asks(format!("{dashes}{piece}")),
        "no line behind the number"
    );
    let corner = "324 201.2 m 324 207 l S\n";
    assert!(
        asks(format!("{corner}{piece}{far}")),
        "no centre line goes through it"
    );
    let more = "327 207 m 326 202 l S\n";
    assert!(
        asks(format!("{dashes}{piece}{far}{more}")),
        "one more stroke"
    );
}
