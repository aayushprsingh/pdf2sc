//! What a note says about the whole sheet stands in the report, and is no text that was left out: the shop sheet with one note more.
//! Original code.

use crate::said_tests::{reports, text};

/// The rows that have this text behind them, with the part and without one.
fn rows(note: &str) -> [Vec<[String; 3]>; 2] {
    reports(&text(note, 0)).map(|(_, items)| {
        let mut its = items;
        its.retain(|i| i[2].contains(note));
        its
    })
}

#[test]
fn a_note_that_makes_plain_sizes_exact_has_its_row() {
    for its in rows("UNTOLERANCED DIMENSIONS ARE BASIC") {
        assert_eq!(its.len(), 1, "{its:?}");
        let row = &its[0][1];
        assert!(row.starts_with("Sizes without a tolerance are exact"));
    }
}
