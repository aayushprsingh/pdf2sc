//! A number with a line under it is not to scale, and other lines below a number are none of this (#301). Original code.

mod common;

use common::drawn::{length, one, others_are_sure, read};
use pdf2sc_reader::sizes::Doubt;

/// 100 points are 50 mm on this sheet. The number begins at 155 and is two letters wide.
fn with(more: &str) -> Vec<Doubt> {
    let all = read(&(length("70", 60.0, 200.0, 200.0) + more));
    others_are_sure(&all);
    let size = one(&all, "70");
    assert_eq!((size.fits, size.value), (Some(false), Some(70.0)));
    size.doubts.clone()
}

#[test]
fn an_underlined_number_is_not_to_scale() {
    assert_eq!(with("155 201.8 m 166.1 201.8 l S\n"), [Doubt::Underlined]);
}

#[test]
fn other_lines_below_a_number_call_nothing_so() {
    assert_eq!(with(""), [Doubt::DoesNotFit]);
    for line in [
        "150 201.8 m 200 201.8 l S\n",
        "155 201.8 m 166.1 201.8 l S 166.1 201.8 m 190 230 l S\n",
        "[2 1] 0 d 155 201.8 m 166.1 201.8 l S [] 0 d\n",
        "155 201.8 m 160 201.8 l S\n",
    ] {
        assert!(!with(line).contains(&Doubt::Underlined), "{line}");
    }
}

#[test]
fn an_underlined_number_that_fits_its_line_asks_nothing() {
    let all = read(&(length("30", 60.0, 200.0, 60.0) + "85 201.8 m 96.1 201.8 l S\n"));
    assert!(one(&all, "30").sure(), "{:?}", one(&all, "30").doubts);
}
