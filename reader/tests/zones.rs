//! What stands at the edge of a sheet: the zone numbers of a frame that lies anywhere on the paper are no sizes, and a size
//! between its own arrows is one (#201). Original code.

mod common;

use common::drawn::{one, others_are_sure, read, sizes_of};
use common::{text, with};
use pdf2sc_reader::sizes::Why;

fn row_at(y: f64, numbers: &[&str], step: f64) -> String {
    let all = numbers.iter().enumerate();
    all.map(|(i, n)| text(n, 80.0 + step * i as f64, y))
        .collect()
}

/// In the middle of the paper, with nothing across from it.
fn row(numbers: &[&str], step: f64) -> String {
    row_at(140.0, numbers, step)
}

/// The same row below all other texts and above them.
fn frame(numbers: &[&str], step: f64) -> String {
    row_at(45.0, numbers, step) + &row_at(370.0, numbers, step)
}

#[test]
fn zone_numbers_of_a_frame_are_no_sizes() {
    for numbers in [["1", "2", "3", "4", "5"], ["8", "7", "6", "5", "4"]] {
        let all = read(&frame(&numbers, 60.0));
        others_are_sure(&all);
        assert_eq!(all.sizes.len(), 2, "{all:#?}");
        let zones = all.left.iter().filter(|l| l.why == Why::Zone);
        assert_eq!(zones.count(), 10);
    }
}

/// Sizes that all begin at one edge of a plate, in inches: their steps on the paper are as equal as those of zones. They are
/// sizes whose line was not found, and the person is told each of them. Also when another view has the same ones above it: then
/// other texts stand outside of the two rows.
#[test]
fn sizes_from_one_edge_are_no_zones() {
    let numbers = ["0", "1", "2", "3", "4"];
    let one = row(&numbers, 60.0);
    let two = one.clone() + &row_at(280.0, &numbers, 60.0);
    let without_zero = row_at(140.0, &numbers[1..], 60.0) + &row_at(280.0, &numbers[1..], 60.0);
    for content in [one, two, without_zero, frame(&numbers, 60.0)] {
        let all = read(&content);
        let zones = all.left.iter().filter(|l| l.why == Why::Zone);
        assert_eq!(zones.count(), 0, "{all:#?}");
        for number in &numbers[1..] {
            let found = all.sizes.iter().filter(|s| s.text == *number);
            assert_eq!(
                found.count(),
                content.matches(&format!("({number})")).count()
            );
        }
    }
}

/// The other row has to be whole and at another side of the sheet: a row that has all other texts above it proves nothing alone.
#[test]
fn a_row_without_its_other_side_is_no_zone() {
    let own = row_at(45.0, &["1", "2", "3", "4", "5"], 60.0);
    let part = own.clone() + &row_at(370.0, &["1", "2", "3"], 60.0);
    for (all, most) in [(read(&part), 8), (sizes_of(&with(&own)), 5)] {
        let zones = all.left.iter().filter(|l| l.why == Why::Zone);
        assert_eq!(zones.count(), 0, "{all:#?}");
        let numbers = all.sizes.iter().filter(|s| s.text.len() == 1);
        assert_eq!(numbers.count(), most, "{all:#?}");
    }
}

/// Three numbers, others than the next ones, or no equal steps: a person is shown each of them, also when they stand twice.
#[test]
fn numbers_that_only_stand_in_a_row_are_shown() {
    let uneven: String = [45.0, 370.0]
        .map(|y| {
            [("1", 80.0), ("2", 120.0), ("3", 220.0), ("4", 280.0)]
                .map(|(n, x)| text(n, x, y))
                .concat()
        })
        .concat();
    for (more, content) in [
        (6, frame(&["1", "2", "3"], 60.0)),
        (8, frame(&["2", "4", "6", "8"], 60.0)),
        (8, uneven),
    ] {
        let all = read(&content);
        assert_eq!(all.sizes.len(), 2 + more, "{all:#?}");
    }
}

/// The number of an overall length often stands closer to the edge of the paper than any frame would.
#[test]
fn a_size_in_the_gap_of_its_line_is_no_zone() {
    let (y, left, right) = (392.0, 60.0, 200.0);
    let head = |x: f64, foot: f64| {
        let (a, b) = (y + 1.2, y - 1.2);
        format!("{x} {y} m {foot} {a} l {foot} {b} l f\n")
    };
    let line = format!("{left} {y} m 115 {y} l S\n145 {y} m {right} {y} l S\n");
    let ends: String = [left, right]
        .map(|x| format!("{x} 372 m {x} 396 l S\n"))
        .concat();
    let heads = head(left, left + 7.0) + &head(right, right - 7.0);
    let all = read(&(line + &ends + &heads + &text("70", 124.0, y - 3.5)));
    let size = one(&all, "70");
    assert!(size.sure(), "{:?}", size.doubts);
}

/// A length up the left edge of the sheet, its number as far from its line as any other number is, but among the zones.
#[test]
fn a_number_at_the_edge_that_fits_its_free_line_is_a_size() {
    let of = |number: &str| {
        let head = |y: f64, back: f64| format!("18 {y} m 16.8 {back} l 19.2 {back} l f\n");
        let line = "18 100 m 18 280 l S 14 100 m 40 100 l S 14 280 m 40 280 l S\n";
        let said = format!("BT /F1 10 Tf 0 1 -1 0 12 185 Tm ({number}) Tj ET\n");
        read(&(line.to_string() + &head(100.0, 107.0) + &head(280.0, 273.0) + &said))
    };
    let all = of("90");
    others_are_sure(&all);
    // It asks for a look all the same.
    assert_eq!(one(&all, "90").points.len(), 2);
    assert!(!one(&all, "90").sure());
    let all = of("95");
    assert!(all.sizes.iter().all(|s| s.text != "95"), "{all:#?}");
}
