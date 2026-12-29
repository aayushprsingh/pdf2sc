//! Why no size was found: the reason that a person reads has to be true (#188). Original code.

mod common;

use common::{text, with};
use pdf2sc_reader::sizes::NoSizes;

/// A word that is drawn as shapes, as a logo is: ten letters in a row, each a filled bracket.
fn logo() -> String {
    let one = |i: u32| {
        let x = 60.0 + 9.0 * f64::from(i);
        let points = [
            (0, 0),
            (6, 0),
            (6, 2),
            (2, 2),
            (2, 8),
            (6, 8),
            (6, 10),
            (0, 10),
        ];
        let path = points.iter().enumerate().map(|(k, (u, v))| {
            let how = if k == 0 { "m" } else { "l" };
            format!("{} {} {how} ", x + f64::from(*u), 360 + v)
        });
        path.collect::<String>() + "h f\n"
    };
    (0..10).map(one).collect()
}

/// A dimension line with its number in a gap, and at its ends circles, which nobody knows as arrows.
fn in_a_gap(number: &str, y: f64) -> String {
    let wide = 5.6 * number.len() as f64;
    let ends = [(100.0, 197.0), (203.0 + wide, 300.0 + wide)];
    let line = |(a, b): (f64, f64)| format!("{a} {y} m {b} {y} l S\n");
    ends.map(line).concat() + &text(number, 200.0, y - 3.5)
}

fn why(content: &str) -> Option<NoSizes> {
    let page = with(content).read().expect("a page");
    let sizes = page.sizes().expect("sizes");
    page.no_sizes(&sizes)
}

#[test]
fn a_logo_does_not_say_that_the_numbers_are_drawn() {
    let numbers = ["42", "18", "R7"];
    let lines: Vec<String> = (0..3)
        .map(|i| in_a_gap(numbers[i], 300.0 - 60.0 * i as f64))
        .collect();
    let said = why(&(logo() + &lines.concat()));
    let Some(NoSizes::NotJoined { texts }) = said else {
        panic!("{said:?}");
    };
    for number in numbers {
        assert!(texts.iter().any(|t| t == number), "{number}: {texts:?}");
    }
}

/// Here the numbers can be drawn: no text stands where a size does.
#[test]
fn letters_that_are_drawn_are_said_when_no_number_is_text() {
    let title = text("PART 7 OF 12", 60.0, 40.0) + &text("SHELF 18", 60.0, 60.0);
    // Rules above and below a number, as in a table, do not end at it.
    let table: String = (0..4)
        .map(|i| {
            let y = 100.0 + 20.0 * f64::from(i);
            format!("60 {y} m 160 {y} l S\n") + &text(&format!("1{i}"), 70.0, y + 6.0)
        })
        .collect();
    assert_eq!(why(&(logo() + &title + &table)), Some(NoSizes::Drawn));
}

/// Two can be chance.
#[test]
fn few_numbers_at_lines_do_not_say_that_the_others_are_text() {
    let two = in_a_gap("42", 300.0) + &in_a_gap("18", 240.0);
    assert_eq!(why(&(logo() + &two)), Some(NoSizes::Drawn));
}
