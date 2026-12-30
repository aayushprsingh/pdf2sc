//! Sheets with mm and inches at each size (#301): which of the two counts, in each form, and what is told. Original code; all sheets
//! are made up.

mod common;

use common::drawn::{length, one, sizes_of};
use common::{text, with};
use pdf2sc_reader::sizes::{Doubt, MainSign as Sign, Sizes, Unit};

/// 120 mm is 4.72 in, but 4.72 in is not 120.0 mm. The same for the other two.
const MM: [[&str; 2]; 3] = [["120.0", "4.72"], ["70.0", "2.76"], ["30.0", "1.18"]];

/// One length below the other, all at one scale, each with a text above its line and one below it.
fn sheet(texts: &[[String; 2]], mm: [f64; 3], more: &str) -> Sizes {
    let mut out = more.to_string();
    for (i, ([above, below], mm)) in texts.iter().zip(mm).enumerate() {
        let (y, long) = (340.0 - 80.0 * i as f64, 2.0 * mm);
        out += &length(above, 60.0, y, long);
        // Below its number, with no line between them.
        if !below.is_empty() {
            out += &text(below, 60.0 + mm - 2.5 * above.len() as f64, y + 13.0);
        }
    }
    sizes_of(&with(&out))
}

/// `form`: {m} is the mm and {i} the inches; what stands behind a | is a text above the first one.
fn in_form(form: &str, more: &str) -> Sizes {
    let texts = MM.map(|[mm, inch]| {
        let all = form.replace("{m}", mm).replace("{i}", inch);
        let (a, b) = all.split_once('|').unwrap_or((&all, ""));
        [a.to_string(), b.to_string()]
    });
    sheet(&texts, [120.0, 70.0, 30.0], more)
}

#[test]
fn the_number_that_was_there_first_is_taken_in_each_form() {
    for form in [
        "{m} [{i}]",
        "{i} [{m}]",
        "[{i}] {m}",
        "[{m}] {i}",
        "{m} \\({i}\\)",
        "\\({m}\\) {i}",
        "{m} / {i}",
        "{i} / {m}",
        "{i}|{m}",
        "{m}|{i}",
        "[{i}]|{m}",
        "\\({m}\\)|{i}",
    ] {
        let all = in_form(form, "");
        assert_eq!(all.unit, Some(Unit::Mm), "{form}: {all:#?}");
        let mut values: Vec<_> = all.sizes.iter().map(|s| s.value).collect();
        values.sort_by(|a, b| b.partial_cmp(a).expect("numbers"));
        assert_eq!(values, [Some(120.0), Some(70.0), Some(30.0)], "{form}");
        assert!(all.sizes.iter().all(|s| s.sure()), "{form}: {all:#?}");
    }
}

/// A square bracket on each side of a number, drawn as three lines each.
fn drawn_brackets(number: &str, x: f64, y: f64) -> String {
    let long = |c: char| if c == '.' { 2.78 } else { 5.56 };
    let end = x + number.chars().map(long).sum::<f64>();
    let half = |at: f64, way: f64| {
        let (low, high, to) = (y - 2.5, y + 10.0, at + 3.0 * way);
        format!(
            "{at} {low} m {at} {high} l S\n{at} {low} m {to} {low} l S\n{at} {high} m {to} {high} l S\n"
        )
    };
    half(x - 2.5, 1.0) + &half(end + 2.5, -1.0)
}

/// The inches above, the mm below them in brackets that are lines and no letters: these are not "something before the number".
#[test]
fn a_bracket_that_is_drawn_is_no_unknown_sign() {
    let mut brackets = String::new();
    for (i, ([mm, inch], long)) in MM.iter().zip([120.0, 70.0, 30.0]).enumerate() {
        let x = 60.0 + long - 2.5 * inch.len() as f64;
        brackets += &drawn_brackets(mm, x, 353.0 - 80.0 * i as f64);
    }
    let all = in_form("{i}|{m}", &brackets);
    assert_eq!((all.unit, all.sizes.len()), (Some(Unit::Mm), 3), "{all:#?}");
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
}

/// Such brackets without a number in the other unit beside them say nothing that is known: it still asks.
#[test]
fn a_number_alone_in_drawn_brackets_asks() {
    let more = length("40", 340.0, 100.0, 80.0) + &drawn_brackets("40", 375.0, 103.0);
    let all = common::drawn::read(&more);
    assert!(one(&all, "40").doubts.contains(&Doubt::OddSign), "{all:#?}");
    common::drawn::others_are_sure(&all);
}

/// One size of a sheet in mm has its inches too, in drawn brackets and with the dimension line between the two numbers.
#[test]
fn a_line_between_a_number_and_a_drawn_bracket_makes_no_second_size() {
    let more = length("4.00", 60.0, 200.0, 203.2)
        + &text("101.60", 146.6, 188.0)
        + &drawn_brackets("4.00", 151.6, 203.0);
    let all = common::drawn::read(&more);
    assert_eq!(all.sizes.len(), 3, "{all:#?}");
    assert!(one(&all, "101.60").sure(), "{all:#?}");
    common::drawn::others_are_sure(&all);
}

/// The brackets hold the inches, and nothing speaks against it: that needs no word.
#[test]
fn a_sheet_that_says_it_itself_is_not_told() {
    assert_eq!(in_form("{m} [{i}]", "").both, None);
}

/// The note says inches, the numbers mm. One sign for the sheet, and no doubt at a size.
#[test]
fn what_is_against_the_unit_is_told_once() {
    let note = text("ALL DIMENSIONS IN INCHES", 60.0, 60.0);
    let all = in_form("{i} [{m}]", &note);
    assert_eq!(all.unit, Some(Unit::Mm), "{all:#?}");
    let both = all.both.as_ref().expect("both units");
    assert_eq!(both.by, Sign::Sum);
    assert_eq!(both.against, [Sign::Note, Sign::Brackets]);
    // 4.72 in is 119.888 mm.
    assert!((both.apart - 0.112).abs() < 1e-9, "{both:?}");
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
}

/// Numbers that are round in neither unit and were converted both ways, with no word and no bracket.
#[test]
fn where_nothing_says_it_the_first_number_is_taken_with_a_mark() {
    let odd = ["113.36 / 4.463", "70.18 / 2.763", "39.83 / 1.568"];
    let texts = odd.map(|t| [t.to_string(), String::new()]);
    let all = sheet(&texts, [113.36, 70.18, 39.83], "");
    assert_eq!(all.unit, Some(Unit::Mm), "{all:#?}");
    assert_eq!(all.both.map(|b| b.by), Some(Sign::First));
}

/// 114.30 ±0.13 is the converted one: the limits are those of 4.500.
#[test]
fn the_tolerance_is_that_of_the_main_number() {
    let texts = [
        "114.30 \\2610.13 [4.500 \\261.005]",
        "76.20 [3.000]",
        "38.10 [1.500]",
    ];
    let texts = texts.map(|t| [t.to_string(), String::new()]);
    let all = sheet(&texts, [114.3, 76.2, 38.1], "");
    let size = all.sizes.iter().find(|s| s.value == Some(4.5));
    let size = size.unwrap_or_else(|| panic!("{all:#?}"));
    let limits = size.tolerance.as_ref().map(|t| (t.upper, t.lower));
    assert_eq!(limits, Some((0.005, -0.005)), "{size:?}");
}

/// The words over a table of conversions are no unit of the sheet, and its numbers are no sizes.
#[test]
fn a_table_of_conversions_says_no_unit() {
    let mut table = text("INCH", 420.0, 200.0) + &text("MM", 470.0, 200.0);
    for (i, [mm, inch]) in MM.iter().enumerate() {
        let y = 186.0 - 14.0 * i as f64;
        table += &(text(inch, 420.0, y) + &text(mm, 470.0, y));
    }
    let all = in_form("{m} [{i}]", &table);
    assert_eq!((all.unit, all.sizes.len()), (Some(Unit::Mm), 3), "{all:#?}");
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
}

/// 51 (2) can be twice 51 mm, and also 51 mm that are 2 in: it asks.
#[test]
fn a_whole_number_in_round_brackets_can_be_a_count() {
    let texts = ["51 \\(2\\)", "70", "30"];
    let texts = texts.map(|t| [t.to_string(), String::new()]);
    let note = text("ALL DIMENSIONS IN MM", 60.0, 60.0);
    let all = sheet(&texts, [51.0, 70.0, 30.0], &note);
    let size = all.sizes.iter().find(|s| s.value == Some(51.0));
    assert!(size.is_some_and(|s| !s.sure()), "{all:#?}");
    assert!(one(&all, "70").sure());
}

/// Also when each number in brackets is its size converted: 51 (2) can still be two holes of 51.
#[test]
fn a_whole_number_in_round_brackets_asks_also_when_all_of_them_convert() {
    for (texts, unit, mm) in [
        (
            [["51", "(2)"], ["76", "(3)"], ["127", "(5)"]],
            "MM",
            [51.0, 76.0, 127.0],
        ),
        (
            [["1.260", "(32)"], ["2.520", "(64)"], ["3.780", "(96)"]],
            "INCHES",
            [32.0, 64.0, 96.0],
        ),
    ] {
        let note = text(&format!("ALL DIMENSIONS IN {unit}"), 60.0, 60.0);
        let escaped = |t: &str| t.replace('(', "\\(").replace(')', "\\)");
        let written = texts.map(|[a, b]| [format!("{a} {}", escaped(b)), String::new()]);
        let all = sheet(&written, mm, &note);
        for [own, count] in texts {
            let size = one(&all, own);
            assert_eq!(size.value, own.parse().ok(), "{size:?}");
            let asks = |d: &Doubt| *d == Doubt::Among(count.into());
            assert!(size.doubts.iter().any(asks), "{size:?}");
            assert!(size.words.iter().any(|w| w == count), "{size:?}");
        }
    }
}

/// One slip among sizes that agree: only this one asks.
#[test]
fn a_slip_is_told_at_its_size_only() {
    let texts = ["120.0 [4.27]", "70.0 [2.76]", "30.0 [1.18]"];
    let texts = texts.map(|t| [t.to_string(), String::new()]);
    let all = sheet(&texts, [120.0, 70.0, 30.0], "");
    let slip = |d: &Doubt| matches!(d, Doubt::NotTheSame { .. });
    for size in &all.sizes {
        let is = size.doubts.iter().any(slip);
        assert_eq!(is, size.value == Some(120.0), "{size:?}");
    }
}
