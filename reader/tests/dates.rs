//! A month and its year in the title block, 12/2026, is a date and no scale (#115). Original code.

mod common;

use common::drawn::{others_are_sure, sizes_of, two};
use common::{text, with};
use pdf2sc_reader::sizes::{Aside, Sizes, State};

/// The title block at the bottom right, a row for each pair of a label and its text; its lengths say 1:1.41 in mm.
fn block(rows: &[(&str, &str)]) -> (Sizes, Vec<Aside>) {
    let top = 20 + 15 * rows.len();
    let mut out = format!("340 20 m 340 {top} l S 440 20 m 440 {top} l S 580 20 m 580 {top} l S\n");
    for (i, (label, said)) in rows.iter().enumerate() {
        let y = 20.0 + 15.0 * i as f64;
        out += &format!("340 {y} m 580 {y} l S\n");
        out += &(text(label, 344.0, y + 4.0) + &text(said, 444.0, y + 4.0));
    }
    let sheet = with(&(two() + &out + &format!("340 {top} m 580 {top} l S\n")));
    let (page, sizes) = (sheet.read().unwrap(), sizes_of(&sheet));
    others_are_sure(&sizes);
    let asides = page.asides(&sizes).into_iter();
    let own = asides.filter(|a| !a.text.contains("ALL DIMENSIONS IN MM"));
    let own = own.collect();
    (sizes, own)
}

const TITLE: (&str, &str) = ("TITLE", "PLATE");

#[test]
fn a_month_and_its_year_are_no_scale() {
    for date in ["12/2026", "1/1998", "07/2026", "5 / 2026"] {
        let (all, more) = block(&[TITLE, ("SCALE", "1:2"), ("DATE", date)]);
        assert_eq!(all.scale.said.as_deref(), Some("1:2"), "{date}");
        assert_eq!(all.scale.unsure, Vec::<String>::new(), "{date}");
        assert!(more.is_empty(), "{date}: {more:?}");
        // Without a scale in words the lengths alone say it.
        let (all, _) = block(&[TITLE, ("DATE", date)]);
        assert_eq!((all.scale.state, all.scale.said), (State::Lines, None));
        // Nor is it the number of the drawing.
        let (all, _) = block(&[TITLE, ("DRAWING NO", date)]);
        assert_eq!(all.title.drawing_number.text, None, "{date}");
    }
}

/// What can be a scale still is one, and two that differ are still a question.
#[test]
fn what_is_no_month_stays_a_scale() {
    for said in ["1/2", "13/2026", "12:2026", "1/20", "0/2026", "1/2100"] {
        let (all, _) = block(&[TITLE, ("SCALE", "1:2"), ("SIZE", said)]);
        let is_same = said == "1/2" || said.starts_with('0');
        assert_eq!(all.scale.unsure.is_empty(), is_same, "{said}");
    }
    // With its word it is a scale, whatever its numbers are.
    let (all, _) = block(&[TITLE, ("SHEET", "SCALE 1/2000")]);
    assert_eq!(all.scale.said.as_deref(), Some("1:2000"));
}
