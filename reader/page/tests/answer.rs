//! What the page gets for a file: the sizes with their doubts, or a state that it has words for, and never the end of the program
//! (#303). That they are the sizes the page showed before is tested by `web/tests/same.mjs`. Original code.

#[path = "../../tests/common/mod.rs"]
mod common;

use common::holes::{HEADS, ROWS, sheet};
use common::{Sheet, drawn::two, text, with};
use pdf2sc_reader_page::answer::answer;
use serde_json::{Value, json};

fn said(bytes: Vec<u8>) -> (String, String) {
    let all = answer(bytes, 0);
    assert_eq!(
        all["sizes"],
        json!([]),
        "no size of a file that is not read"
    );
    let tell = all["tell"][0].as_str().unwrap_or_default().to_owned();
    (all["state"].as_str().expect("a state").to_owned(), tell)
}

fn size<'a>(all: &'a Value, text: &str) -> &'a Value {
    let sizes = all["sizes"].as_array().expect("sizes");
    sizes.iter().find(|s| s["text"] == text).expect("this size")
}

#[test]
fn a_broken_file_is_told_in_one_sentence() {
    let whole = with(&two()).bytes();
    for bytes in [Vec::new(), b"hello".to_vec(), whole[..300].to_vec()] {
        let (state, tell) = said(bytes);
        assert_eq!(state, "failed");
        assert!(tell.starts_with("This PDF was not read: ") && tell.ends_with('.'));
    }
    // One byte after the other is another one: some of these files are read, and none ends the program.
    for i in (0..whole.len()).step_by(7) {
        let mut bytes = whole.clone();
        bytes[i] ^= 0x15;
        assert!(answer(bytes, 0)["state"].is_string());
    }
}

#[test]
fn a_page_that_is_not_there() {
    let all = answer(with(&two()).bytes(), 7);
    assert_eq!(all["state"], "failed");
}

#[test]
fn too_much_is_said() {
    let lines: String = (0..60_001)
        .map(|i| format!("0 {i} m 9 {i} l S\n"))
        .collect();
    assert_eq!(said(with(&lines).bytes()).0, "too much");
}

#[test]
fn a_page_without_texts_is_a_scan_or_says_so() {
    let picture = Sheet {
        content: "q 600 0 0 400 0 0 cm BI /W 1 /H 1 /CS /G /BPC 8 ID a\nEI Q".into(),
        ..Sheet::default()
    };
    assert_eq!(said(picture.bytes()).0, "scan");
    assert_eq!(said(with("").bytes()).0, "no text");
}

#[test]
fn sizes_come_with_places_and_lines() {
    let all = answer(with(&two()).bytes(), 0);
    assert_eq!(all["state"], "read");
    assert_eq!([&all["width"], &all["height"]], [600.0, 400.0]);
    let sizes = all["sizes"].as_array().expect("sizes");
    assert!(sizes.len() >= 2);
    for s in sizes {
        assert_eq!(s["box"].as_array().map(Vec::len), Some(4));
        assert!(s["value"].is_number() && s["look"].is_boolean() && s["hints"].is_array());
        assert_eq!(s["points"].as_array().map(Vec::len), Some(2));
    }
    let lines = all["lines"][0]["lines"].as_array().expect("lines");
    assert!(lines.iter().all(|l| l.as_array().map(Vec::len) == Some(4)));
}

#[test]
fn a_number_without_a_line_is_asked_about() {
    let all = answer(with(&(two() + &text("77", 480.0, 340.0))).bytes(), 0);
    let s = size(&all, "77");
    assert_eq!([&s["look"], &s["points"]], [&json!(true), &json!([])]);
    assert_eq!(s["hints"][0], "Not joined to a line of the drawing.");
}

/// #89: a round in short strokes on a grid of 1/600 inch, as some programs print it. The importer does not have this yet.
#[test]
fn a_round_on_a_coarse_grid_is_one_arc() {
    let on = |i: i32| {
        let a = f64::from(i) * std::f64::consts::PI / 90.0;
        [300.0 + 40.0 * a.cos(), 250.0 + 40.0 * a.sin()].map(|v| (v / 0.12).round() * 0.12)
    };
    let mut path = String::from("340.08 180 m ");
    for i in 0..=60 {
        let [x, y] = on(i);
        path += &format!("{x:.2} {y:.2} l ");
    }
    let arcs = |content: &str| {
        let all = answer(with(&(two() + content)).bytes(), 0);
        let kinds = all["lines"].as_array().expect("lines").clone();
        let arcs = kinds.iter().filter_map(|k| k["arcs"].as_array().cloned());
        arcs.flatten().collect::<Vec<_>>()
    };
    let found = arcs(&format!("{path} S"));
    assert_eq!(found.len(), 1);
    assert!((found[0][2].as_f64().expect("a radius") - 40.0).abs() < 0.2);
}

/// #201: a table of holes gives sizes. What was assumed for it is said, and so is a row that gives none.
#[test]
fn a_table_of_holes_says_what_was_assumed() {
    let told = |all: &Value, what: &str| {
        let tell = all["tell"].as_array().expect("sentences");
        tell.iter()
            .any(|t| t.as_str().is_some_and(|t| t.contains(what)))
    };
    let arcs = |all: &Value| {
        let kinds = all["lines"].as_array().expect("lines").iter();
        kinds
            .map(|k| k["arcs"].as_array().map_or(0, Vec::len))
            .sum::<usize>()
    };
    let all = answer(sheet(HEADS, &ROWS).bytes(), 0);
    assert!(told(&all, "REF (0,0)\" is no hole") && !told(&all, "fits no circle"));
    let drawn = pdf2sc_reader::Drawing::open(sheet(HEADS, &ROWS).bytes()).and_then(|d| d.look(0));
    let drawn = drawn.expect("a drawing").arcs.len();
    assert_eq!(
        arcs(&all),
        drawn - 1,
        "the mark of the origin is no line of the part"
    );
    let mut rows = ROWS;
    rows[1] = ["H2", "58", "25", "\\33010"];
    let all = answer(sheet(HEADS, &rows).bytes(), 0);
    assert!(told(&all, "fits no circle: H2: X 58, Y 25, Ø10."));
    // It is a size without a number too, at its row, so that no part is built without a word.
    let sizes = all["sizes"].as_array().expect("sizes").iter();
    let off: Vec<&Value> = sizes.filter(|s| s["value"].is_null()).collect();
    assert_eq!(off.len(), 1);
    assert_eq!(
        [&off[0]["words"], &off[0]["look"]],
        [&json!("H2: X 58, Y 25, Ø10"), &json!(true)]
    );
    assert_eq!(off[0]["box"][0][1], 152.0, "the third line of the table");
}
