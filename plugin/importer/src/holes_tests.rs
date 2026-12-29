//! A plate with a table of holes, from the PDF to the part (#201): a made-up sheet, whose holes are drawn thinner than its outline and
//! measured from its two axes. Original code.

use crate::answers_tests::said;
use crate::both_tests::common::drawn::{arm, round};
use crate::both_tests::common::holes::{HEADS, ORIGIN, ROWS, origin, plate, sheet, table};
use crate::both_tests::common::{Sheet, text, with};
use crate::holes::OFF;
use crate::part::Built;
use crate::sizes::{Source, read};
use crate::tests::{MODEL, StandIn};
use crate::tried::{Answers, tried};
use crate::{Opened, Want, open};
use pdf2sc_reader::Drawing;
use std::f64::consts::FRAC_PI_4;

const FACE: f64 = 120.0 * 80.0 - FRAC_PI_4 * 2.0 * (10.0 * 10.0 + 8.0 * 8.0);
const ANSWERS: Answers = Answers {
    thickness: Some(5.0),
    ..MODEL.answers
};

/// The part, or why there is none.
fn built(sheet: &Sheet) -> Result<Built, String> {
    let drawing = Drawing::open(sheet.bytes()).expect("a PDF");
    let page = drawing.read(0).expect("a page");
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
        kind: "pdf",
    };
    let sizes = page.sizes().map_err(|e| e.to_string()).expect("its sizes");
    let read = read(&page, &sizes, &source, None, ANSWERS.doubt).map_err(|w| w.rule)?;
    let made = tried(read, ANSWERS, &[]).1;
    made.map(|t| t.built)
        .map_err(|w| format!("{}: {}", w.rule, w.about))
}

/// The name of the design, the first line of the report and its rows.
fn reported(sheet: &Sheet, mut host: StandIn) -> (String, String, Vec<String>) {
    let want = Want {
        answers: ANSWERS,
        ..MODEL
    };
    let Opened { design, report } = open(sheet.bytes(), "x.pdf", want, &mut host).expect("opened");
    let (design, summary, rows) = said(&design, &report);
    let name = design["name"].as_str().unwrap_or_default().to_string();
    (name, summary, rows)
}

fn is_right(volume: f64) -> bool {
    (volume / 5.0 / FACE - 1.0).abs() < 1e-3
}

#[test]
fn a_table_of_holes_makes_the_part_and_the_mark_of_its_origin_is_no_hole() {
    let part = built(&sheet(HEADS, &ROWS)).expect("a part");
    let volume = part.solid.volume();
    assert!(is_right(volume), "{volume}");
    let (name, summary, rows) = reported(&sheet(HEADS, &ROWS), StandIn::new(&part.solid));
    // The mark is no hole by a guess only.
    assert!(name.starts_with("CHECK: "), "{name}");
    assert!(summary.starts_with("The part is built"), "{summary}");
    let mark = "Assumed: the small circle at \"REF (0,0)\" is no hole";
    assert!(rows.iter().any(|r| r == mark), "{rows:#?}");
}

#[test]
fn a_row_that_fits_no_circle_makes_no_part_and_is_named() {
    let mut wrong = ROWS;
    wrong[1][1] = "58";
    assert_eq!(built(&sheet(HEADS, &wrong)).err().as_deref(), Some(OFF));
    let (_, summary, rows) = reported(&sheet(HEADS, &wrong), StandIn::default());
    assert!(summary.starts_with("There is no part yet"), "{summary}");
    let mut all = include_str!("reasons.txt").lines();
    let why = all.find(|r| r.starts_with(OFF)).expect("a reason");
    let why = why.split(" | ").nth(1).expect("in words");
    assert!(rows[0].contains(why), "{rows:#?}");
}

/// The sheet with its table, and more on it.
fn sheet_with(mark: &str, more: &str) -> Sheet {
    with(&(plate() + mark + &table(HEADS, &ROWS) + more))
}

#[test]
fn a_table_that_says_the_callouts_once_more_takes_no_part_away() {
    let callout = |y: f64, r: f64, said: &str| {
        arm(320.0, y, r).replace(&round(320.0, y, r), "") + &text(said, 373.0, y - 3.5)
    };
    let both = |ten: &str| callout(210.0, 10.0, ten) + &callout(110.0, 8.0, "2X \\3308 THRU");
    let part = built(&sheet_with(&origin(), &both("2X \\33010 THRU"))).expect("a part");
    let volume = part.solid.volume();
    assert!(is_right(volume), "{volume}");
    // Another diameter than in the table, and another count, are questions.
    for ten in ["2X \\33010.2 THRU", "3X \\33010 THRU"] {
        assert!(built(&sheet_with(&origin(), &both(ten))).is_err(), "{ten}");
    }
}

#[test]
fn a_hole_at_the_origin_without_a_size_is_a_question() {
    let [x, y] = ORIGIN;
    let hole = format!("1.2 w {}0.5 w ", round(x, y, 9.0)) + &text("REF \\(0,0\\)", 210.0, 163.0);
    let why = built(&sheet_with(&hole, "")).err().expect("no part");
    assert!(why.starts_with("a circle without a size"), "{why}");
}

#[test]
fn a_word_in_a_row_marks_its_hole() {
    let sheet = sheet_with(&origin(), &text("CABLE", 560.0, 264.0));
    let part = built(&sheet).expect("a part");
    let (_, _, rows) = reported(&sheet, StandIn::new(&part.solid));
    let asks = |r: &&String| r.contains("what does \"CABLE\" mean?");
    assert_eq!(rows.iter().filter(asks).count(), 1, "{rows:#?}");
}
