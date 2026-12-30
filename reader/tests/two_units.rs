//! A sheet that gives each size in both units, one above the other, and names neither for the whole drawing (#201). Original code.

mod common;

use common::drawn::{length, one, sizes_of};
use common::{text, with};
use pdf2sc_reader::sizes::{Doubt, Sizes, Unit};

/// A dimension line with a gap, in which two texts stand above each other. 72 points are one inch.
fn both_in([above, below]: [&str; 2], [x, y, long]: [f64; 3]) -> String {
    let (end, half) = (x + long, x + long / 2.0);
    let head = |tip: f64, way: f64| {
        let foot = tip - 7.0 * way;
        let (a, b) = (y + 1.2, y - 1.2);
        format!("{tip} {y} m {foot} {a} l {foot} {b} l f\n")
    };
    let (from, to) = (half - 30.0, half + 30.0);
    let mut out = format!("{x} {y} m {from} {y} l S\n{to} {y} m {end} {y} l S\n");
    for at in [x, end] {
        out += &format!("{at} {} m {at} {} l S\n", y - 25.0, y + 4.0);
    }
    out += &(head(x, -1.0) + &head(end, 1.0));
    out + &text(above, half - 14.0, y - 2.0) + &text(below, half - 22.0, y - 14.0)
}

fn sheet(sizes: [[&str; 2]; 3]) -> Sizes {
    let at = [
        [60.0, 340.0, 144.0],
        [300.0, 290.0, 216.0],
        [60.0, 200.0, 180.0],
    ];
    let all = sizes.into_iter().zip(at).map(|(t, at)| both_in(t, at));
    sizes_of(&with(&all.collect::<String>()))
}

const INCH: [[&str; 2]; 3] = [
    ["2.00\"", "50.80 mm"],
    ["3.00\"", "76.20 mm"],
    ["2.50\"", "63.50 mm"],
];

#[test]
fn the_size_above_is_taken_and_the_one_below_is_told() {
    for (sizes, unit, value) in [
        (INCH, Unit::Inch, 2.0),
        (INCH.map(|[a, b]| [b, a]), Unit::Mm, 50.8),
    ] {
        let all = sheet(sizes);
        assert_eq!((all.unit, all.sizes.len()), (Some(unit), 3), "{all:#?}");
        let size = all.sizes.iter().find(|s| s.value == Some(value));
        let size = size.unwrap_or_else(|| panic!("no {value}: {all:#?}"));
        assert!(size.sure(), "{:?}", size.doubts);
        assert!(size.told[0].contains(sizes[0][1]), "{:?}", size.told);
    }
}

/// Two sizes that only stand close to each other stay two, and nothing says the unit then.
#[test]
fn two_sizes_that_differ_are_never_one() {
    let all = sheet([
        ["2.00\"", "60.00 mm"],
        ["3.00\"", "90.00 mm"],
        ["2.50\"", "70.00 mm"],
    ]);
    assert_eq!((all.unit, all.units.len()), (None, 2), "{all:#?}");
}

/// 2.0 in is 50.8 mm. 49.4 mm would be 1.94 in, which is 2.0 only when it is rounded: that one is asked about.
#[test]
fn a_rounded_size_is_asked_about() {
    let [_, b, c] = INCH;
    let all = sheet([["2.0 in", "49.4 mm"], b, c]);
    let size = all.sizes.iter().find(|s| s.value == Some(2.0));
    let doubts = size.map(|s| s.doubts.clone()).unwrap_or_default();
    let rough = |d: &Doubt| matches!(d, Doubt::Rough(_));
    assert!(doubts.iter().any(rough), "{all:#?}");
}

/// The person has to learn that the sheet has two units, also when each pair is close enough to be one size: 10 mm is .394 in.
#[test]
fn the_largest_difference_is_kept() {
    let all = sheet([
        [".39\"", "10 mm"],
        ["3.00\"", "76.20 mm"],
        ["2.50\"", "63.50 mm"],
    ]);
    assert_eq!((all.unit, all.sizes.len()), (Some(Unit::Inch), 3));
    let both = all.both.expect("both units");
    assert_eq!((both.inch.as_str(), both.mm.as_str()), (".39\"", "10 mm"));
    assert!((both.apart - 0.094).abs() < 1e-9, "{both:?}");
    assert_eq!(sheet(INCH).both.map(|b| b.apart < 1e-9), Some(true));
    // Words name one unit: nothing was chosen.
    let at = [60.0, 340.0, 144.0];
    let named = both_in(INCH[0], at) + &text("ALL DIMENSIONS IN MM", 60.0, 60.0);
    assert_eq!(sizes_of(&with(&named)).both, None);
}

/// Whole inches and fractions are not rounded, so these are two sizes each.
#[test]
fn a_whole_or_broken_inch_is_exact() {
    let all = sheet([["1\"", "40 mm"], ["1/2\"", "20 mm"], ["3\"", "90 mm"]]);
    assert_eq!((all.unit, all.units.len()), (None, 2), "{all:#?}");
    let all = sheet([["1\"", "25.4 mm"], ["1/2\"", "12.7 mm"], ["3\"", "76.2 mm"]]);
    assert_eq!((all.unit, all.sizes.len()), (Some(Unit::Inch), 3));
}

/// The tolerance in the other unit is compared, and is no word that nobody understands.
#[test]
fn a_tolerance_in_both_units_asks_only_when_it_differs() {
    for (second, asks) in [("50.8 mm \\2610.25", false), ("50.8 mm \\2610.5", true)] {
        let [_, b, c] = INCH;
        let all = sheet([["2.00\" \\261.01", second], b, c]);
        let size = all.sizes.iter().find(|s| s.value == Some(2.0));
        let size = size.unwrap_or_else(|| panic!("no 2.0: {all:#?}"));
        assert_eq!(size.doubts.is_empty(), !asks, "{second}: {size:#?}");
        assert!(size.tolerance.is_some(), "{size:#?}");
    }
}

/// One size has only inches. In millimeters it would have no number of its own, so the inches are taken for all.
#[test]
fn no_size_loses_its_number_to_the_other_unit() {
    let more = both_in(["1.50\"", ""], [60.0, 100.0, 108.0]);
    let at = [
        [60.0, 340.0, 144.0],
        [300.0, 290.0, 216.0],
        [60.0, 200.0, 180.0],
    ];
    let all = INCH
        .into_iter()
        .zip(at)
        .map(|([a, b], at)| both_in([b, a], at));
    let all = sizes_of(&with(&(all.collect::<String>() + &more)));
    assert_eq!(
        (all.unit, all.sizes.len()),
        (Some(Unit::Inch), 4),
        "{all:#?}"
    );
    assert!(all.sizes.iter().all(|s| s.value.is_some()), "{all:#?}");
}

/// 4.5 in is 114.3 mm. One wrong digit of a number with few of them was near enough before, and nobody was told.
#[test]
fn a_wrong_digit_is_said_with_both_numbers_and_the_difference() {
    let two =
        length("4.5 [115.3]", 60.0, 340.0, 200.0) + &length("2.25 [57.2]", 340.0, 340.0, 100.0);
    let in_brackets = sizes_of(&with(
        &(two + &text("ALL DIMENSIONS IN INCHES", 60.0, 60.0)),
    ));
    let [_, b, c] = INCH;
    let above = sheet([["2.0\"", "51.8 mm"], b, c]);
    for (all, own, other) in [(in_brackets, "4.5", "[115.3]"), (above, "2.0\"", "51.8 mm")] {
        let size = common::drawn::one(&all, own);
        let said: Vec<String> = size.doubts.iter().map(ToString::to_string).collect();
        let said = said.join(" ");
        assert!(said.contains(own) && said.contains(other), "{said}");
        assert!(said.contains("they are 1 mm apart"), "{said}");
        let others = all.sizes.iter().filter(|s| s.text != own);
        assert!(
            others.clone().count() > 0 && others.clone().all(|s| s.sure()),
            "{all:#?}"
        );
    }
}

/// The second unit in brackets with its own tolerance, in one row. The row is long, and stood in the list of the notes (#301).
#[test]
fn a_tolerance_in_the_brackets_is_compared() {
    let words = text("ALL DIMENSIONS IN MM", 60.0, 60.0);
    let read = |said: &str| sizes_of(&with(&(length(said, 60.0, 200.0, 60.0) + &words)));
    let all = read("45 \\2610.1 [1.772 \\261.004]");
    let size = one(&all, "45");
    assert!(size.doubts.is_empty(), "{size:?}");
    assert!(size.tolerance.is_some_and(|t| t.upper == 0.1), "{size:?}");
    assert!(
        size.told.iter().any(|t| t.contains("1.772 ±.004")),
        "{size:?}"
    );
    for other in ["[1.772 \\261.010]", "[1.872 \\261.004]"] {
        let all = read(&format!("45 \\2610.1 {other}"));
        let doubts = &one(&all, "45").doubts;
        let differs = |d: &Doubt| matches!(d, Doubt::NotTheSame { .. });
        assert!(doubts.iter().any(differs), "{other}: {doubts:?}");
    }
}
