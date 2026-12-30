//! A sheet that names no unit and gives each size in both (#201): one unit is taken, and the report says which one and how far the
//! other numbers are from it, with sizes in the design and without. Original code.

use crate::points::ROW;
use crate::sizes::{Source, read};
use crate::tests::{MODEL, REVIEW, StandIn};
use crate::{Want, open};
use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::Unit;
use serde_json::Value;

#[path = "../../../reader/tests/common/mod.rs"]
pub mod common;

/// Lengths below each other, each with one number above the other one.
fn sheet(sizes: &[[&str; 2]]) -> Vec<u8> {
    let mut content = String::new();
    for (i, [above, below]) in sizes.iter().enumerate() {
        let (y, long) = (340.0 - 90.0 * i as f64, 144.0 + 72.0 * i as f64);
        content += &common::drawn::length(above, 60.0, y, long);
        content += &common::text(below, 60.0 + long / 2.0 - 20.0, y - 12.0);
    }
    common::with(&content).bytes()
}

fn opened(sizes: &[[&str; 2]], want: Want) -> (Value, Value) {
    let built = crate::tests::built_from(crate::tests::sheet());
    let opened = open(sheet(sizes), "x.pdf", want, &mut StandIn::new(&built.solid));
    let opened = opened.expect("opened");
    let design = serde_json::from_str(&opened.design).expect("JSON");
    (opened.report, design)
}

/// The rows about the unit, with what stands behind each.
fn rows(report: &Value) -> Vec<[String; 2]> {
    let items = report["items"].as_array().expect("items").iter();
    let text = |v: &Value| v.as_str().expect("a text").to_string();
    items
        .filter(|i| i["code"] == "unit")
        .map(|i| [text(&i["title"]), text(&i["message"])])
        .collect()
}

#[test]
fn the_report_says_which_unit_was_taken_and_the_largest_difference() {
    let apart = [[".39\"", "10 mm"], ["3.00\"", "76.20 mm"]];
    let agree = [["2.00\"", "50.80 mm"], ["3.00\"", "76.20 mm"]];
    let turned = apart.map(|[a, b]| [b, a]);
    let differ = "The sheet gives mm and inches: inches taken, up to 0.094 mm apart";
    for (sizes, row, more) in [
        (apart, differ, ".39\" and 10 mm stand at one size"),
        (
            turned,
            "The sheet gives mm and inches: mm taken, up to 0.094 mm apart",
            "If it should be inches",
        ),
        (
            agree,
            "The sheet gives mm and inches: inches taken, they agree",
            "two numbers of each size agree",
        ),
    ] {
        for want in [MODEL, REVIEW] {
            let (report, design) = opened(&sizes, want);
            let rows = rows(&report);
            assert_eq!(rows.len(), 1, "{report:#}");
            assert_eq!(rows[0][0], row);
            assert!(rows[0][1].contains(more), "{rows:?}");
            assert!(row.chars().count() <= ROW);
            let note = design["text_params"][0]["comment"].as_str();
            let start = "?? check this: The sheet gives sizes in both units";
            assert!(note.is_some_and(|n| n.starts_with(start)), "{note:?}");
        }
    }
}

/// 120 mm is 4.72 in, but 4.72 in is not 120.0 mm: the mm were there first, and the note is told once, not at each size.
#[test]
fn a_note_that_the_numbers_do_not_bear_out_is_told_once() {
    let note = "DIMENSIONS IN INCHES";
    let sizes = [
        ["4.72 [120.0]", ""],
        ["2.76 [70.0]", ""],
        ["1.18 [30.0]", note],
    ];
    let (report, design) = opened(&sizes, REVIEW);
    let rows = rows(&report);
    assert_eq!(rows.len(), 1, "{report:#}");
    assert_eq!(
        rows[0][0],
        "Check the unit: mm taken, but a note says inches"
    );
    for more in [
        "the conversion says mm",
        "But a note says inches",
        "The largest difference is 0.112 mm",
    ] {
        assert!(rows[0][1].contains(more), "{more}: {rows:?}");
    }
    let note = design["text_params"][0]["comment"].as_str();
    assert!(
        note.is_some_and(|n| n.starts_with("?? check this: ")),
        "{note:?}"
    );
}

/// Also the longest row fits its place.
#[test]
fn each_sign_has_a_row_that_fits() {
    use pdf2sc_reader::sizes::MainSign as Sign;
    for sign in [
        Sign::OneNumber,
        Sign::Sum,
        Sign::Round,
        Sign::Note,
        Sign::Title,
        Sign::Brackets,
        Sign::General,
        Sign::Limits,
    ] {
        for unit in [Unit::Mm, Unit::Inch] {
            let row = crate::unit::against_row(sign, unit);
            assert!(row.chars().count() <= ROW, "{row}");
        }
    }
}

/// Nobody says which of the two counts, so the name of the part begins with "CHECK: ". With a part: ci/both_units.py.
#[test]
fn one_of_two_units_is_a_guess() {
    let guessed = |sizes: &[[&str; 2]]| {
        let drawing = Drawing::open(sheet(sizes)).expect("a PDF");
        let page = drawing.read(0).expect("a page");
        let source = Source {
            name: "x.pdf",
            sha256: &"a".repeat(64),
            pages: 1,
            kind: "pdf",
        };
        let sizes = page.sizes().map_err(|e| e.to_string()).expect("sizes");
        let read =
            read(&page, &sizes, &source, None, crate::tried::Doubt::Build).map_err(|w| w.rule);
        read.expect("read").guesses.of_the_sheet
    };
    assert!(guessed(&[[".39\"", "10 mm"], ["3.00\"", "76.20 mm"]]));
    assert!(!guessed(&[["2.00\"", ""], ["3.00\"", ""]]));
}

/// The choice of a person is no reason to hide it.
#[test]
fn a_chosen_unit_is_told_with_the_other_one() {
    let sizes = [[".39\"", "10 mm"], ["3.00\"", "76.20 mm"]];
    for (unit, row, more) in [
        (
            Unit::Inch,
            "The sheet gives mm and inches: inches taken, up to 0.094 mm apart",
            "You chose inches. The largest difference is 0.094 mm",
        ),
        (
            Unit::Mm,
            "Check the unit: you chose mm, but the drawing names inches too",
            "The largest difference is 0.094 mm",
        ),
    ] {
        let unit = Some(unit);
        let (report, _) = opened(&sizes, Want { unit, ..REVIEW });
        let rows = rows(&report);
        assert_eq!(rows.len(), 1, "{report:#}");
        assert_eq!(rows[0][0], row);
        assert!(rows[0][1].contains(more), "{rows:?}");
    }
}
