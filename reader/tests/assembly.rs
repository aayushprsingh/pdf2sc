//! What says that a sheet shows several parts, and what only looks like it (#293). All sheets are made up here. Original code.

mod common;

use common::drawn::{read, round};
use common::text;
use pdf2sc_reader::sizes::{Sign, Sizes, are_several};

/// A number in a circle, with a line to a place that has a dot.
fn pointing(n: &str, x: f64, y: f64, [u, v]: [f64; 2]) -> String {
    let dot = format!(
        "{} {v} m {u} {} l {} {v} l {u} {} l f\n",
        u - 1.5,
        v + 1.5,
        u + 1.5,
        v - 1.5
    );
    circled(n, x, y) + &format!("{x} {} m {u} {v} l S\n", y - 8.0) + &dot
}

fn circled(n: &str, x: f64, y: f64) -> String {
    round(x, y, 8.0) + &text(n, x - 2.6 * n.len() as f64, y - 3.5)
}

/// A table without lines, its first row at the top.
fn table(rows: &[&[&str]]) -> String {
    let cell =
        |i: usize, k: usize, t: &str| text(t, 60.0 + 90.0 * k as f64, 220.0 - 16.0 * i as f64);
    let rows = rows.iter().enumerate();
    rows.flat_map(|(i, row)| row.iter().enumerate().map(move |(k, t)| cell(i, k, t)))
        .collect()
}

fn signs(more: &str) -> Vec<Sign> {
    let all: Sizes = read(more);
    all.assembly
}

#[test]
fn numbers_in_circles_that_point_at_something_are_a_sign() {
    let two =
        pointing("1", 100.0, 200.0, [120.0, 150.0]) + &pointing("4", 200.0, 200.0, [220.0, 150.0]);
    assert_eq!(signs(&two), [Sign::Circles(vec![1, 4])]);
    assert!(!are_several(&signs(&two)), "it can be something else");
    // The same number twice is one part.
    let same =
        pointing("1", 100.0, 200.0, [120.0, 150.0]) + &pointing("1", 200.0, 200.0, [220.0, 150.0]);
    assert_eq!(signs(&same), []);
}

#[test]
fn numbers_in_circles_for_something_else_are_none() {
    let bare = circled("1", 100.0, 200.0) + &circled("2", 200.0, 200.0);
    assert_eq!(signs(&bare), [], "without a line");
    let stubs = bare.clone() + "106 194 m 114 184 l S 206 194 m 214 184 l S\n";
    assert_eq!(signs(&stubs), [], "a line into an empty place");
    // Each stands at a size: 100 has its line at y 340 from 60 on, 50 from 340 on.
    let at_size = circled("1", 120.0, 310.0) + &circled("2", 380.0, 310.0);
    let at_size = at_size + "120 318 m 120 340 l S 380 318 m 380 340 l S\n";
    assert_eq!(signs(&at_size), [], "an inspection plan");
    let two =
        pointing("1", 100.0, 200.0, [120.0, 150.0]) + &pointing("2", 200.0, 200.0, [220.0, 150.0]);
    let notes = text("1. HARDEN THIS FACE", 60.0, 120.0) + &text("2. POLISH", 60.0, 105.0);
    assert_eq!(signs(&(two + &notes)), [], "the numbers of notes");
}

#[test]
fn a_list_with_two_numbered_parts_is_a_sign() {
    for rows in [
        &[
            &["ITEM", "QTY", "NAME"][..],
            &["1", "1", "BODY"],
            &["2", "4", "PIN"],
        ][..],
        &[&["ITEM NO.", "DESCRIPTION"], &["1", "BODY"], &["2", "PIN"]],
        &[
            &["POS.", "MENGE", "BENENNUNG"],
            &["1", "1", "WELLE"],
            &["2", "2", "RING"],
        ],
        // It is read upwards.
        &[
            &["2", "4", "PIN"],
            &["1", "1", "BODY"],
            &["ITEM", "QTY", "NAME"],
        ],
        // Each row is one text.
        &[
            &["ITEM QTY NAME MATERIAL"],
            &["1 1 BODY STEEL"],
            &["2 4 PIN STEEL"],
        ],
    ] {
        assert_eq!(signs(&table(rows)), [Sign::List(2)], "{rows:?}");
    }
}

#[test]
fn another_table_is_none() {
    for rows in [
        &[&["ITEM", "QTY", "NAME"][..], &["1", "2", "BODY"]][..],
        &[
            &["HOLE", "QTY", "DESCRIPTION"],
            &["1", "4", "THRU"],
            &["2", "2", "M6"],
        ],
        &[
            &["ITEM", "DIMENSION", "MATERIAL"],
            &["1", "100", "OK"],
            &["2", "50", "OK"],
        ],
        &[
            &["REV", "DESCRIPTION", "DATE"],
            &["1", "FIRST ISSUE", "2026"],
            &["2", "NEW NAME", "2026"],
        ],
        &[
            &["PART NO", "NAME", "LENGTH"],
            &["1", "PIN", "20"],
            &["2", "PIN", "30"],
        ],
    ] {
        assert_eq!(signs(&table(rows)), [], "{rows:?}");
    }
}

#[test]
fn as_listed_is_a_sign_where_it_is_the_whole_text() {
    for said in [
        "AS LISTED",
        "MATERIAL: AS LISTED",
        "SEE PARTS LIST",
        "MATERIAL PER BOM",
        "SEE BILL OF MATERIALS",
    ] {
        assert_eq!(signs(&text(said, 60.0, 200.0)).len(), 1, "{said}");
    }
    for said in [
        "AS NOTED",
        "SEE NOTE 1",
        "TOLERANCES AS LISTED IN TABLE 2",
        "SEE TOOL LIST",
    ] {
        assert_eq!(signs(&text(said, 60.0, 200.0)), [], "{said}");
    }
    assert_eq!(signs(&text("EXPLODED VIEW", 60.0, 200.0)).len(), 1);
}

#[test]
fn parts_that_are_called_by_name_are_a_sign() {
    let both = |a: &str, b: &str| signs(&(text(a, 60.0, 200.0) + &text(b, 300.0, 200.0)));
    for (a, b) in [
        ("ITEM 1 - 1 REQD", "ITEM 2 - 4 REQD"),
        ("DETAIL 1, 2 OFF", "DETAIL 2, 1 OFF"),
        ("PART A (QTY 1)", "PART B (QTY 2)"),
    ] {
        assert!(are_several(&both(a, b)), "{a}: {:?}", both(a, b));
    }
    // Without how many of each, they can be named for a note.
    let found = both("ITEM 1", "ITEM 2");
    assert!(found.len() == 1 && !are_several(&found), "{found:?}");
    for (a, b) in [
        ("DETAIL 1", "DETAIL 2"),
        ("ITEM 1 - 1 REQD", "ITEM 1 - 1 REQD"),
        ("PART 1 OF 2", "PART 2 OF 2"),
        ("SECTION A-A", "VIEW B"),
    ] {
        assert_eq!(both(a, b), [], "{a}, {b}");
    }
}
