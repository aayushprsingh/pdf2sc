//! What a note says about the whole sheet stands in the report, and is no text that was left out: the shop sheet with one note more.
//! Original code.

use crate::open;
use crate::said_tests::{reports, text, with};
use crate::tests::{MODEL, StandIn, built_from};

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

/// One of two parts is drawn: the name, the first line and a row say which one it is, and that the other one was not made.
#[test]
fn one_of_two_parts_has_its_name() {
    let bytes = with(&(text("-1 SHOWN", 0) + &text("-2 OPPOSITE", 1)));
    let mut host = StandIn::new(&built_from(bytes.clone()).solid);
    let opened = open(bytes, "arm.pdf", MODEL, &mut host).expect("opened");
    let line = opened.report["summary"].as_str().expect("a line");
    let begins = "This is -1 as shown. Its mirror image -2 was not made. ";
    assert!(line.starts_with(begins), "{line}");
    assert!(line.ends_with('.') && line.len() <= 240, "{line}");
    let name = "CHECK: -1 as shown, not its mirror image -2: arm";
    assert!(opened.design.contains(name));
    for (_, items) in reports(&(text("-1 SHOWN", 0) + &text("-2 OPPOSITE", 1))) {
        let its = items
            .iter()
            .filter(|i| i[2].contains("-1 SHOWN / -2 OPPOSITE"));
        let its: Vec<&str> = its.map(|i| i[1].as_str()).collect();
        assert!(
            its.len() == 1 && its[0].contains("mirror image -2"),
            "{its:?}"
        );
    }
}
