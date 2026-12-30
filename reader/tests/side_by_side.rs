//! Sizes that stand side by side, each in the gap of its own dimension line (#301): the file gives them as one text. All sheets are
//! made here. Original code.

mod common;

use common::drawn::sizes_of;
use common::with;
use pdf2sc_reader::sizes::Sizes;

/// An upright dimension line from y0 to y1 with a gap for its number, and what it measures at the right.
fn upright(x: f64, y0: f64, y1: f64) -> String {
    let (low, high) = (194.0, 212.0);
    let mut out = format!("{x} {y0} m {x} {low} l S\n{x} {high} m {x} {y1} l S\n");
    for (y, way) in [(y0, 1.0), (y1, -1.0)] {
        let back = y + 7.0 * way;
        let (a, b) = (x - 1.2, x + 1.2);
        out += &format!(
            "{x} {y} m {a} {back} l {b} {back} l f\n{} {y} m 320 {y} l S\n",
            x - 4.0
        );
    }
    out
}

/// Two lines, 24 points from each other, and both numbers on one row. The second begins half a letter behind the first.
/// `turned`: it is written first, and then the file has two texts.
fn both(first: &str, second: &str, turned: bool) -> Sizes {
    let mut texts = [(100.3, first), (124.8, second)];
    if turned {
        texts.reverse();
    }
    let [a, b] = texts.map(|(x, said)| format!("1 0 0 1 {x} 199.5 Tm ({said}) Tj"));
    let sheet = upright(110.0, 100.0, 300.0)
        + &upright(134.5, 140.0, 260.0)
        + &format!("BT /F1 10 Tf {a} {b} ET\n");
    sizes_of(&with(&sheet))
}

#[test]
fn each_size_in_the_gap_of_its_line_is_read() {
    for (first, second, turned) in [
        ("6.25", "3.75", false),
        ("6.25", "3.75", true),
        ("62.5", "37.5", true),
    ] {
        let all = both(first, second, turned);
        for (said, long) in [(first, 200.0), (second, 120.0)] {
            let size = common::drawn::one(&all, said);
            assert!(size.doubts.is_empty(), "{said}: {:?}", size.doubts);
            let [a, b] = size.points[..] else {
                panic!("{said}: {:?}", size.points)
            };
            assert!(
                ((a[1] - b[1]).abs() - long).abs() < 0.1,
                "{said}: {a:?} {b:?}"
            );
        }
    }
}

/// Nothing shows whose the second number is. It is in no size, so it stands under what was left out.
#[test]
fn a_size_that_is_only_a_word_of_another_one_is_listed() {
    let line = common::drawn::length("6.25 3.75", 60.0, 200.0, 125.0);
    let all = sizes_of(&with(&line));
    let first = common::drawn::one(&all, "6.25");
    assert!(!first.doubts.is_empty(), "{first:?}");
    assert!(all.left.iter().any(|l| l.text == "3.75"), "{:?}", all.left);
}

/// What only belongs to a size is no size by itself.
#[test]
fn a_size_with_its_words_stays_one() {
    for said in [
        "1 1/2",
        "6.25 TYP",
        "6.25 \\261.01",
        "2X 6.25",
        "6.25 (158.75)",
    ] {
        let line = common::drawn::length(said, 60.0, 200.0, 125.0);
        let all = sizes_of(&with(&line));
        assert_eq!(all.sizes.len(), 1, "{said}: {:?}", all.sizes);
        assert_eq!(all.left.len(), 0, "{said}: {:?}", all.left);
    }
}
