//! A round cut into the lip of a slot, from the sizes to the look at the part (#201): on a sheet without hidden lines its floor is
//! what the person is asked about. The sheet is made up. Original code.

use crate::answers_tests::common::sheet::{Drawing, clamp};
use crate::part::{Built, Why};
use crate::sizes::Read;
use crate::tried::{Answers, tried};
use serde_json::json;
use std::f64::consts::PI;

fn built(d: &Drawing) -> Result<Built, Why> {
    let mut file = d.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
    }
    let read = Read {
        file: pdf2sc_plugin::file::read(file.to_string().as_bytes()).expect("a file"),
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    tried(read, Answers::default(), &[]).1.map(|t| t.built)
}

#[test]
fn the_round_is_cut_and_its_depth_is_asked() {
    for r in [12.0, 18.0] {
        let made = built(&clamp(r, true)).map_err(|why| why.about);
        let made = made.unwrap_or_else(|why| panic!("R{r}: {why}"));
        let front = 100.0 * 12.0 + 25.0 * 38.0 + 15.0 * 10.0;
        let right = 60.0 * front - 10.0 * PI * r * r / 2.0;
        let volume = made.solid.volume();
        assert!((volume / right - 1.0).abs() < 1e-3, "{volume}, not {right}");
        let asks: Vec<&str> = made.params.checks.iter().map(|c| c.ask.as_str()).collect();
        assert_eq!(asks, ["is it as deep as its edge?"]);
    }
}

#[test]
fn what_is_seen_through_the_round_has_to_be_there() {
    // The wall behind the lip is seen through R18. Without its line the round may be another one.
    let mut d = clamp(18.0, true);
    d.solid.pop();
    let why = built(&d).err().expect("no part");
    assert!(why.about.contains("lacks a line"), "{}", why.about);
}

#[test]
fn a_sheet_with_hidden_lines_has_to_show_the_floor() {
    // The dashed wall in the view from above: this sheet has its hidden lines, and that of the floor is not among them.
    let mut d = clamp(18.0, true);
    d.dashed
        .extend([[175.0, 100.0, 175.0, 160.0], [175.0, 220.0, 175.0, 280.0]]);
    let why = built(&d).err().expect("no part");
    assert!(why.about.contains("hidden"), "{}", why.about);
}
