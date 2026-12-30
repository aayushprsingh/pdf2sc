//! Tests of the join (#301): the three ways on drawings of this repository, and the rules of `both` with parts of two
//! different drawings, so that each rule is tried whatever the ways read today.
//! Provenance: original code. The drawings are those of tests/README.md.

use super::both::{Agree, both};
use super::told::Probe;
use super::{New, Way, made, stop};
use crate::part::Why;
use pdf2sc_sheet::Slice;
use serde_json::Value;

/// A plate that both ways read.
const PLATE: &str = "../../tests/made/clean.pdf";
/// Another part that both ways read.
const BRACKET: &str = "../../tests/drawings/02-bracket.pdf";
/// A part that only the old way builds so far.
const SHOP: &str = "../../tests/drawings/15-shop-sheet.pdf";

fn probe(path: &str) -> Probe {
    let bytes = std::fs::read(path).expect("a drawing of the repository");
    Probe::open(bytes, "sheet.pdf", 0).expect("a page")
}

fn new_of(path: &str) -> New {
    probe(path).new_().expect("sizes")
}

fn sorted(part: &Value) -> Vec<f64> {
    let long = part["part"]["box"].as_array().expect("a part");
    let mut long: Vec<f64> = long.iter().filter_map(Value::as_f64).collect();
    long.sort_by(f64::total_cmp);
    long
}

#[test]
fn a_sheet_that_both_ways_read_gives_one_part_in_each_way() {
    let sheet = probe(PLATE);
    let (old, new, both) = (
        sheet.told(Way::Old),
        sheet.told(Way::New),
        sheet.told(Way::Both),
    );
    assert_eq!(sorted(&old), [16.0, 60.0, 120.0]);
    assert_eq!(sorted(&new), sorted(&old));
    assert_eq!(both["agree"], "same");
    // Where they agree, the part is that of the old way, as it is.
    assert_eq!(both["part"], old["part"]);
}

#[test]
fn a_part_of_the_old_way_alone_is_kept_and_the_new_way_says_where_it_stopped() {
    let sheet = probe(SHOP);
    let (old, new, both) = (
        sheet.told(Way::Old),
        sheet.told(Way::New),
        sheet.told(Way::Both),
    );
    assert!(new["part"].is_null());
    assert!(new["stop"]["slice"].is_string() && new["stop"]["why"].is_string());
    assert_eq!(both["part"]["box"], old["part"]["box"]);
    assert_eq!(both["part"]["volume"], old["part"]["volume"]);
    let agree = both["agree"].as_str().expect("what the comparison found");
    assert!(agree.starts_with("only old"));
}

#[test]
fn two_ways_that_give_different_parts_are_never_silent() {
    let (made, agree) = both(probe(PLATE).old(), new_of(BRACKET));
    assert!(matches!(agree, Agree::Differ(_)));
    let part = made.expect("the part of the old way");
    assert!(
        part.guesses
            .join
            .iter()
            .any(|s| s.contains("different parts"))
    );
    assert!(!part.guesses.title(&part.built, None).is_empty());
}

#[test]
fn a_part_of_the_new_way_alone_says_why_the_other_way_gave_none() {
    let (made, agree) = both(Err(Why::new("its views do not fit")), new_of(PLATE));
    assert!(matches!(agree, Agree::OnlyNew));
    let part = made.expect("the part of the new way");
    assert!(part.guesses.join[0].contains("its views do not fit"));
    assert!(!part.guesses.title(&part.built, None).is_empty());
}

#[test]
fn an_outer_size_of_the_new_way_that_differs_is_a_mark_on_the_old_part() {
    let stopped = |outer| New::stopped(stop(Slice::Depth, "a depth that is open"), outer);
    let (made, agree) = both(probe(PLATE).old(), stopped(Some([120.0, 60.0, 24.0])));
    assert!(matches!(agree, Agree::OnlyOld(Some(_))));
    let part = made.expect("the part of the old way");
    assert!(part.guesses.join.iter().any(|s| s.contains("outer size")));
    // The same box, however it stands, is no mark.
    let (made, agree) = both(probe(PLATE).old(), stopped(Some([16.0, 120.0, 60.0])));
    assert!(matches!(agree, Agree::OnlyOld(None)));
    assert!(made.expect("the part").guesses.join.is_empty());
}

#[test]
fn neither_way_gives_the_reason_of_the_old_one() {
    let new = New::stopped(stop(Slice::Views, "no view was found"), None);
    let (made, agree) = both(Err(Why::new("its views do not fit")), new);
    assert!(matches!(agree, Agree::Neither));
    assert_eq!(
        made.err().map(|why| why.rule),
        Some("its views do not fit".into())
    );
}

#[test]
fn each_open_doubt_of_the_new_way_is_a_sentence_of_its_part() {
    let new = new_of(BRACKET);
    assert!(!new.doubts.is_empty());
    let part = new.part.expect("a part");
    // Two doubts may share a sentence, and none may be without one.
    assert!(!part.guesses.join.is_empty());
    assert!(part.guesses.join.iter().all(|s| !s.trim().is_empty()));
    assert!(!part.guesses.title(&part.built, None).is_empty());
}

#[test]
fn what_the_part_lacks_is_a_mark() {
    let said = made::with_left(
        &["the mouth 2 of a hole, which has no depth".into()],
        Vec::new(),
    );
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with("Not in the part: the mouth 2"));
}

#[test]
fn a_file_that_is_no_drawing_ends_with_a_refusal() {
    assert!(Probe::open(b"%PDF-1.4 and nothing more".to_vec(), "broken.pdf", 0).is_err());
}
