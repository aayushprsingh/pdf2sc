//! What the page takes when a size is missing (#201): the same as the importer, and the person reads it before saving.
//! Provenance: original code.

#[path = "../../tests/common/mod.rs"]
mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_page::make::look;
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// A plate of 80 x 40 x 10 mm with a hole that has no place, 3 points for a mm. `r`: its radius on the page. A middle line
/// ends `past` points behind it.
fn plate(at: [f64; 2], r: f64, past: f64) -> Value {
    let [x, y] = at;
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    d.arcs.push([x, y, r, 0.0, TAU]);
    d.dashed
        .extend([y - r, y + r].map(|y| [440.0, y, 470.0, y]));
    d.chain.push([x - r - past, y, x + r + past, y]);
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", r / 1.5, at, r, [0.3, 2.4, 4.5]),
    ]);
    d.file()
}

const BESIDE: [f64; 2] = [190.0, 190.0];
const MIDDLE: [f64; 2] = [220.0, 210.0];

/// As the page asks: it has read the sheet, and `more` is what else it says.
fn said(file: &Value, more: Value) -> Value {
    let mut asked = json!({"file": file, "unread": [], "texts": []});
    common::set(&mut asked, more);
    look(asked.to_string().as_bytes())
}

fn asks_for_a_place(said: &Value) {
    let is = [&said["state"], &said["what"]];
    assert_eq!(is, [&json!("ask"), &json!("place")], "{said}");
}

#[test]
fn a_measured_place_is_said_and_no_size_of_the_page_is_named_for_it() {
    let can = said(&plate(BESIDE, 9.0, 5.0), json!({}));
    assert_eq!(can["state"], "can", "{can}");
    assert_eq!(can["measures"], "80 x 40 x 10 mm");
    let assumed = can["assumed"].to_string();
    assert!(assumed.contains("and 30 mm was taken"), "{assumed}");
    // The page has four sizes, and opens the one with the number that stands here.
    let given = |c: &Value| c["size"].as_u64().is_some_and(|i| i < 4);
    assert!(can["check"].as_array().unwrap().iter().all(given), "{can}");
}

#[test]
fn what_speaks_against_it_reaches_the_rule() {
    let file = plate(BESIDE, 9.0, 5.0);
    let line = json!([[100.0, 130.0], [190.0, 130.0]]);
    for more in [
        json!({"texts": ["DO NOT SCALE"]}),
        json!({"texts": ["SCALE", "NONE"], "boxes": [
            [[500.0, 400.0], [530.0, 400.0], [530.0, 392.0], [500.0, 392.0]],
            [[540.0, 400.0], [565.0, 400.0], [565.0, 392.0], [540.0, 392.0]],
        ]}),
        json!({"unread": [line]}),
        json!({"unread": null}),
    ] {
        asks_for_a_place(&said(&file, more));
    }
}

#[test]
fn a_count_of_one_reaches_the_rule() {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 150.0, 340.0, 270.0));
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    for x in [160.0, 280.0] {
        d.arcs.push([x, 210.0, 9.0, 0.0, TAU]);
    }
    d.dashed
        .extend([201.0, 219.0].map(|y| [440.0, y, 470.0, y]));
    d.sizes.extend([
        across(80.0, 100.0, 340.0, 300.0),
        down(40.0, 150.0, 270.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", 6.0, [160.0, 210.0], 9.0, [0.3, 2.4, 4.5]),
        across(20.0, 100.0, 160.0, 130.0),
        across(60.0, 100.0, 280.0, 120.0),
        down(20.0, 150.0, 210.0, 370.0),
    ]);
    let file = d.file();
    assert_eq!(said(&file, json!({}))["state"], "can");
    let once = said(&file, json!({"counted": [3]}));
    assert_ne!(once["state"], "can", "{once}");
}

#[test]
fn a_hole_in_the_middle_is_marked_and_a_no_is_kept() {
    let file = plate(MIDDLE, 9.0, 5.0);
    let can = said(&file, json!({}));
    assert_eq!(can["state"], "can", "{can}");
    assert_eq!(can["check"][0]["size"], 3);
    let why = can["check"][0]["why"].as_str().unwrap();
    assert!(why.contains("drawn in the middle of its view"), "{why}");
    asks_for_a_place(&said(&file, json!({"not_in_the_middle": true})));
}

#[test]
fn a_middle_line_goes_on_further_at_a_large_round() {
    let state = |r: f64, past: f64| said(&plate(MIDDLE, r, past), json!({}))["state"].clone();
    assert_eq!([state(9.0, 6.0), state(9.0, 12.0)], ["can", "cannot"]);
    assert_eq!([state(42.0, 12.0), state(42.0, 20.0)], ["can", "cannot"]);
}
