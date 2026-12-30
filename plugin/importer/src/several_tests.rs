//! Sheets that show several parts, and those that only look like it (#293): the made-up ones of tests/assembly, with what has to come
//! from each in its truth.json. Original code.

use crate::count_tests::opened;
use crate::edges::Skin;
use crate::tests::{MODEL, REVIEW, StandIn};
use crate::tried::Doubt;
use crate::{Want, open};
use pdf2sc_reader::sizes::Unit;
use serde_json::Value;

fn sheet(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/../../tests/assembly/{name}.pdf",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(path).expect("a sheet")
}

fn truth() -> serde_json::Map<String, Value> {
    serde_json::from_str(include_str!("../../../tests/assembly/truth.json")).expect("JSON")
}

fn marks(design: &Value) -> [usize; 2] {
    let params = design["params"].as_array().expect("parameters");
    let is = |p: &&Value| {
        p["comment"]
            .as_str()
            .is_some_and(|c| c.starts_with("?? check this: "))
    };
    [params.iter().filter(is).count(), params.len()]
}

fn summary(report: &Value) -> &str {
    report["summary"].as_str().expect("a line")
}

fn first_rows(report: &Value) -> Vec<&str> {
    let rows = report["items"].as_array().expect("rows").iter();
    rows.filter_map(|r| r["title"].as_str()).collect()
}

#[test]
fn each_sheet_gives_what_its_truth_says() {
    for (name, right) in truth() {
        let (design, report, solid) = opened(&sheet(&name)).expect("opened");
        let line = summary(&report);
        let is = right["is"].as_str().expect("a state");
        if is == "none" {
            assert!(solid.is_none(), "{name}: {line}");
            // The first line says why, and what to do.
            assert!(line.contains("The sheet shows several parts, not one. Next: open a drawing that shows one of these parts alone."), "{name}: {line}");
            let row = first_rows(&report)[0];
            assert_eq!(
                row, "No part: the sheet shows several parts, not one.",
                "{name}"
            );
            continue;
        }
        let solid = solid.unwrap_or_else(|| panic!("{name}: no part: {line}"));
        let volume = right["volume_mm3"].as_f64().expect("a number");
        assert!(
            (solid.volume() / volume - 1.0).abs() < 1e-3,
            "{name}: {}",
            solid.volume()
        );
        let ends = Skin::new(&solid).ends().expect("a box");
        for k in 0..3 {
            let long = right["box_mm"]
                .as_array()
                .expect("a box")
                .iter()
                .filter_map(Value::as_f64);
            let own = ends[1][k] - ends[0][k];
            assert!(
                long.into_iter().any(|l| (l - own).abs() < 1e-3),
                "{name}: {ends:?}"
            );
        }
        let [marked, all] = marks(&design);
        let ask = "Guess: it is one part. Does the sheet show several?";
        let asks = first_rows(&report).contains(&ask);
        let named = design["name"]
            .as_str()
            .is_some_and(|n| n.starts_with("CHECK: "));
        if is == "marked" {
            assert!(asks && named && marked == all, "{name}: {line}");
            assert!(
                line.starts_with("Built as one part, but "),
                "{name}: {line}"
            );
        } else {
            // Nothing asks because of a circle or a list that a sheet with one part has too.
            assert!(!asks && marked == 0, "{name}: {line}");
            assert!(line.starts_with("The part is built, "), "{name}: {line}");
        }
    }
}

/// Which signs they are stands in the rows, whole.
#[test]
fn the_signs_are_named() {
    let (_, report, _) = opened(&sheet("all-signs")).expect("opened");
    let rows = first_rows(&report).join(" | ");
    for sign in [
        "circles point into it: 1, 2, 3",
        "A list on it names 3 parts",
        "It says \"AS LISTED\"",
    ] {
        assert!(rows.contains(sign), "{rows}");
    }
    assert!(!rows.contains("inspection plan"), "{rows}");
}

/// Who wants to be asked gets a question where another one gets a guess, and the sizes alone are shown all the same.
#[test]
fn one_sign_is_a_question_for_who_wants_no_guess() {
    let mut stop = MODEL;
    stop.answers.doubt = Doubt::Stop;
    let said = |name: &str, want: Want| {
        let mut host = StandIn::default();
        let report = open(sheet(name), "x.pdf", want, &mut host)
            .expect("opened")
            .report;
        summary(&report).to_string()
    };
    let line = said("list-alone", stop);
    assert!(
        line.starts_with("There is no part yet") && line.contains("Build it, and mark each guess"),
        "{line}"
    );
    let line = said("all-signs", REVIEW);
    assert!(
        line.starts_with("The sheet is open, with 8 sizes in Parameters and no part."),
        "{line}"
    );
}

/// Another unit makes no single part of it, so nobody is sent to the unit.
#[test]
fn a_chosen_unit_is_not_why() {
    let want = Want {
        unit: Some(Unit::Inch),
        ..MODEL
    };
    let mut host = StandIn::default();
    let report = open(sheet("all-signs"), "x.pdf", want, &mut host)
        .expect("opened")
        .report;
    let line = summary(&report);
    assert!(
        line.contains("The sheet shows several parts, not one.")
            && line.contains("open a drawing that shows one of these parts alone"),
        "{line}"
    );
    assert!(
        !report.to_string().contains("If the unit is right"),
        "{report}"
    );
}
