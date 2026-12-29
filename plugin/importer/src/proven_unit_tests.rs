//! The unit that a sheet names against the one that its scale and its lines prove (#301): the part is built in the proven one, each
//! size is marked, and the first line says why. The sheets are those of tests/unit with one text more. Original code.

use crate::part::part;
use crate::points::ROW;
use crate::said_tests::{onto, text};
use crate::sizes::Source;
use crate::tests::{MODEL, StandIn};
use crate::tried::{Answers, Doubt};
use crate::unit_tests::{read_in, sheet};
use crate::{Want, open};
use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::Unit;
use serde_json::Value;

struct Seen {
    line: String,
    rows: Vec<String>,
    unit: String,
    name: String,
    /// The comments of its sizes.
    comments: Vec<String>,
}

/// What a sheet of tests/unit with these texts more gives.
fn seen(name: &str, more: &[&str], doubt: Doubt, unit: Option<Unit>) -> Seen {
    let lines = more.iter().zip(0..).map(|(t, row)| text(t, row));
    let bytes = onto(sheet(name), &lines.collect::<String>());
    let solid = part(read_in(name, unit).unwrap_or_else(|w| panic!("{}", w.rule)));
    let mut host = StandIn::new(&solid.unwrap_or_else(|w| panic!("{}", w.rule)).solid);
    let answers = Answers {
        doubt,
        ..Answers::default()
    };
    let want = Want {
        answers,
        unit,
        ..MODEL
    };
    let all = open(bytes, "x.pdf", want, &mut host).expect("opened");
    let design: Value = serde_json::from_str(&all.design).expect("JSON");
    let word = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let list = |v: &Value, key: &str| -> Vec<String> {
        let all = v.as_array().map(Vec::as_slice).unwrap_or_default();
        all.iter().map(|i| word(&i[key])).collect()
    };
    // Without the mark of this plugin, which has the sum of the file. A length that follows from others has no comment.
    let comments = list(&design["params"], "comment").into_iter();
    let comments = comments.filter_map(|c| {
        let said = c.split(" [pdf2sc").next().map(String::from);
        said.filter(|s| !s.is_empty())
    });
    Seen {
        line: word(&all.report["summary"]),
        rows: list(&all.report["items"], "title"),
        unit: word(&design["text_params"][0]["text"]),
        name: word(&design["name"]),
        comments: comments.collect(),
    }
}

fn is_in_doubt(got: &Seen, says: &str, its: &str) {
    let line = format!(
        "Built, but its unit is in doubt: {says}, and its scale fits the lines only in {its}. It is taken as {its}. Next: "
    );
    assert!(got.line.starts_with(&line), "{}", got.line);
    assert!(got.line.chars().count() < 240 && !got.line.ends_with("..."));
    let row = format!("Check the unit: {says}, its scale only fits {its}");
    assert!(row.chars().count() <= ROW, "{row}");
    assert!(got.rows.contains(&row), "{:?}", got.rows);
    assert_eq!(got.unit, its);
    assert!(got.name.starts_with("CHECK: "), "{}", got.name);
    let is_marked = |c: &String| c.starts_with("?? check this: ") && c.contains("in doubt");
    assert!(!got.comments.is_empty());
    assert!(got.comments.iter().all(is_marked), "{:?}", got.comments);
}

#[test]
fn a_named_unit_against_the_scale_is_in_doubt() {
    let form = ["DIMENSIONS ARE IN INCHES"];
    for name in ["mm-by-title", "mm-by-title-alone"] {
        let got = seen(name, &form, Doubt::Build, None);
        is_in_doubt(&got, "the sheet says inches", "mm");
    }
    let form = ["DIMENSIONS ARE IN MILLIMETERS"];
    let got = seen("inch-by-title-alone", &form, Doubt::Build, None);
    is_in_doubt(&got, "the sheet says mm", "inches");
}

#[test]
fn the_stamp_metric_on_a_form_for_inches_is_in_doubt() {
    let form = ["DIMENSIONS ARE IN INCHES", "METRIC"];
    let got = seen("mm-by-title", &form, Doubt::Build, None);
    is_in_doubt(&got, "the sheet names both", "mm");
}

#[test]
fn who_wants_to_be_told_gets_no_part_from_a_unit_in_doubt() {
    for (more, first) in [
        (
            &["DIMENSIONS ARE IN INCHES"][..],
            "No part: its scale does not fit the unit that it names.",
        ),
        (
            &["DIMENSIONS ARE IN INCHES", "METRIC"][..],
            "No part: it names both mm and inches.",
        ),
    ] {
        let got = seen("mm-by-title", more, Doubt::Stop, None);
        assert_eq!(got.rows[0], first);
    }
}

/// The unit of something else, and a named unit that the scale fits: nothing is in doubt but what was before.
#[test]
fn a_note_about_something_else_changes_nothing() {
    for (name, note) in [
        ("mm-by-title", "TIGHTEN SCREWS TO 25 POUND-INCHES."),
        ("mm-by-title", "PIPE SIZES IN INCHES."),
        ("inch-by-title-alone", "FILM THICKNESS IN MM: 0.02 TO 0.05."),
        ("inch-by-title-alone", "PLATING 0.005 MILLIMETERS MINIMUM."),
    ] {
        let [with, without] = [&[note][..], &[]].map(|more| seen(name, more, Doubt::Build, None));
        assert_eq!(with.unit, without.unit, "{note}");
        assert_eq!(with.comments, without.comments, "{note}");
        let is_unit = |r: &&String| r.contains("unit");
        let rows = |s: &Seen| s.rows.iter().filter(is_unit).cloned().collect::<Vec<_>>();
        assert_eq!(rows(&with), rows(&without), "{note}");
    }
    for more in ["DIMENSIONS ARE IN MILLIMETERS", "METRIC"] {
        let got = seen("mm-by-title", &[more], Doubt::Build, None);
        assert!(got.line.starts_with("The part is built"), "{}", got.line);
        assert!(!got.comments.iter().any(|c| c.contains("unit")), "{more}");
    }
}

/// Centimeters are metric too.
#[test]
fn the_word_metric_does_not_make_mm_of_centimeters() {
    let more = ["DIMENSIONS ARE IN CENTIMETERS", "METRIC"];
    let got = seen("mm-by-title", &more, Doubt::Build, None);
    assert!(
        got.rows[0].contains("it is in centimeters"),
        "{:?}",
        got.rows
    );
}

#[test]
fn a_person_who_chooses_the_named_unit_is_told_of_the_scale() {
    let form = ["DIMENSIONS ARE IN INCHES"];
    let got = seen("mm-by-title", &form, Doubt::Build, Some(Unit::Inch));
    let said = "You chose inches, but the scale fits the lines only in mm.";
    assert!(got.line.contains(said), "{}", got.line);
    assert_eq!(got.unit, "inches");
}

/// A size that has the unit at its own number is not read in the other one: it would have no value there.
#[test]
fn sizes_with_their_own_unit_keep_it_and_ask() {
    let bytes = onto(sheet("mm-by-title"), &text("DIMENSIONS ARE IN INCHES", 0));
    let drawing = Drawing::open(bytes).expect("a PDF");
    let page = drawing.read(0).expect("a page");
    let mut sizes = page.sizes().expect("its sizes");
    assert_eq!(sizes.scale.other, Some(Unit::Mm));
    sizes.marks.inch = 1;
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
    };
    let read = crate::sizes::read(&page, &sizes, &source, None, Doubt::Build);
    let read = read.unwrap_or_else(|w| panic!("{}", w.rule));
    let line = read.guesses.unit.expect("a line");
    assert!(line.ends_with("It is taken as inches."), "{line}");
    assert!(
        read.unit
            .is_some_and(|u| u[1].contains("as at the sizes themselves"))
    );
    assert!(read.file.dimensions.iter().any(|d| d.doubtful));
}
