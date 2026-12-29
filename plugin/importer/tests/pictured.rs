//! A sheet whose views stand on it as pictures (#188): the report says that, and not that lines beside them do not line up. A logo, or
//! a picture behind the whole sheet, is no view. All sheets are made up: a shelf plate. Original code.

use pdf2sc_importer::Want;
use pdf2sc_importer::compare::Host;
use serde_json::Value;

#[path = "../../../reader/tests/common/mod.rs"]
mod common;

use common::drawn::length;

struct Nobody;

impl Host for Nobody {
    fn stage(&mut self, _: &str) -> Result<(), String> {
        Err("nobody is here".into())
    }

    fn run(&mut self, _: &str, _: &Value) -> Result<Value, String> {
        Err("nobody is here".into())
    }
}

/// A picture of one grey point, drawn as large as this.
fn picture(x: f64, y: f64, wide: f64, high: f64) -> String {
    format!("q {wide} 0 0 {high} {x} {y} cm\nBI /W 1 /H 1 /BPC 8 /CS /G ID A\nEI Q\n")
}

/// Two boxes that no view of a part has: they do not line up.
fn apart() -> String {
    "1 w 420 60 40 30 re S 500 120 50 36 re S\n".into()
}

/// Its sizes stand above two views, inside of the windows that the pictures fill.
fn sizes() -> String {
    length("80 mm", 60.0, 230.0, 160.0) + &length("20 mm", 300.0, 230.0, 40.0)
}

/// The first row of the report, and what stands behind it.
fn said(content: &str) -> [String; 2] {
    let bytes = common::with(content).bytes();
    let opened = pdf2sc_importer::open(bytes, "x.pdf", Want::default(), &mut Nobody);
    let report = opened.expect("opened").report;
    let items = report["items"].as_array().expect("items").iter();
    let part = items.clone().find(|i| i["code"] == "part").expect("a row");
    ["title", "message"].map(|k| part[k].as_str().expect("a text").to_string())
}

const PICTURES: &str = "No part: its views may be pictures, and only lines are read here.";

#[test]
fn views_that_are_pictures_are_named() {
    let views = picture(60.0, 100.0, 160.0, 140.0) + &picture(300.0, 100.0, 40.0, 140.0);
    let [row, more] = said(&(views + &apart() + &sizes()));
    assert_eq!(row, PICTURES);
    assert!(
        more.starts_with("2 of the 2 sizes at lines end at a picture"),
        "{more}"
    );
}

#[test]
fn a_logo_or_a_background_is_no_view() {
    let logo = picture(420.0, 300.0, 100.0, 60.0);
    let behind = picture(0.0, 0.0, 600.0, 400.0);
    // One size of four touches a picture.
    let more = length("60 mm", 60.0, 340.0, 120.0) + &length("50 mm", 240.0, 340.0, 100.0);
    let one = picture(300.0, 100.0, 40.0, 140.0) + &more;
    for other in ["", &logo, &behind, &one] {
        let [row, _] = said(&(format!("{other}{}", apart()) + &sizes()));
        assert!(row.starts_with("No part: ") && row != PICTURES, "{row}");
    }
}
