//! Sheets on which not each shape is a view of the part (#301), one cause in each test. A made-up bar with a slot, and a made-up shaft.
//! Each volume is school arithmetic.
//! Provenance: original code.

use crate::answers_tests::common::sheet::{Drawing, L, across, box_of, down, round};
use crate::points::ROW;
use crate::some_views::{BROKEN, ENLARGED, SOME};
use crate::tests::StandIn;
use crate::tried::{Doubt, NO_THICKNESS, Tried};
use crate::tried_tests::{is_about, made, opened};
use pdf2sc_plugin::build::readings::{Misfit, readings};
use pdf2sc_plugin::build::views::NO_LINE_UP;
use serde_json::json;
use std::f64::consts::PI;

/// 100 x 40 x 30 mm without a slot of 6 x 5 mm.
const BAR: f64 = 100.0 * 40.0 * 30.0 - 6.0 * 5.0 * 30.0;

/// The bar from the front and from the right, 3 points for a mm. The sizes of its slot are the last two.
fn bar() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend([
        [100.0, 100.0, 280.0, 100.0],
        [280.0, 100.0, 280.0, 115.0],
        [280.0, 115.0, 298.0, 115.0],
        [298.0, 115.0, 298.0, 100.0],
        [298.0, 100.0, 400.0, 100.0],
        [400.0, 100.0, 400.0, 220.0],
        [400.0, 220.0, 100.0, 220.0],
        [100.0, 220.0, 100.0, 100.0],
    ]);
    d.solid.extend(box_of(460.0, 100.0, 550.0, 220.0));
    d.dashed.push([460.0, 115.0, 550.0, 115.0]);
    d.sizes.extend([
        across(100.0, 100.0, 400.0, 250.0),
        down(40.0, 100.0, 220.0, 70.0),
        across(60.0, 100.0, 280.0, 70.0),
        across(30.0, 460.0, 550.0, 250.0),
        across(6.0, 280.0, 298.0, 85.0),
        down(5.0, 100.0, 115.0, 430.0),
    ]);
    d
}

fn build(d: &Drawing) -> Tried {
    match made(d, None, Doubt::Build) {
        Ok(tried) => tried,
        Err(why) => panic!("{why:?}"),
    }
}

/// The reason, and which place it is about.
fn asked(d: &Drawing) -> (String, String) {
    match made(d, None, Doubt::Build) {
        Ok(tried) => panic!("a part of {}", tried.measures),
        Err(why) => (why.rule, why.about),
    }
}

#[test]
fn the_bar_alone_needs_no_guess() {
    let tried = build(&bar());
    is_about(tried.built.solid.volume(), BAR);
    assert!(!tried.guesses.of_the_sheet);
    assert!(SOME.chars().count() <= ROW && ENLARGED.chars().count() <= ROW);
}

/// The slot once more, 2.5 times as large, with its two sizes. They stand nowhere else.
fn with_a_detail() -> Drawing {
    let mut d = bar();
    d.sizes.truncate(4);
    d.solid.extend([
        [100.0, 400.0, 137.5, 400.0],
        [137.5, 400.0, 137.5, 437.5],
        [137.5, 437.5, 182.5, 437.5],
        [182.5, 437.5, 182.5, 400.0],
        [182.5, 400.0, 220.0, 400.0],
    ]);
    d.sizes.push(across(6.0, 137.5, 182.5, 380.0));
    d.sizes.push(down(5.0, 400.0, 437.5, 250.0));
    d
}

#[test]
fn a_detail_gives_its_sizes_to_the_view_that_it_enlarges() {
    let d = with_a_detail();
    let tried = build(&d);
    is_about(tried.built.solid.volume(), BAR);
    assert!(tried.guesses.of_the_sheet && tried.guesses.steps > 0);
    let (design, _, rows) = opened(&d, json!({}));
    assert!(design["name"].as_str().unwrap().starts_with("CHECK: "));
    assert!(rows.iter().any(|r| r.contains(ENLARGED)), "{rows:#?}");
    // Both sizes that were moved ask to be looked at.
    let asks = design
        .to_string()
        .matches("was put to the same place of the view")
        .count();
    assert!(asks >= 2, "{asks}: {design:#}");
}

#[test]
fn who_wants_no_guess_gets_none() {
    let why = made(&with_a_detail(), None, Doubt::Stop)
        .err()
        .expect("no part");
    assert!(
        why.rule.starts_with("views that make no part"),
        "{}",
        why.rule
    );
}

/// A second part from the front and from below. Its only size is as near to the one view as to the other, and says nothing sure.
#[test]
fn a_size_that_may_belong_to_two_shapes_is_told() {
    let mut d = bar();
    d.solid.extend(box_of(600.0, 300.0, 660.0, 340.0));
    d.solid.extend(box_of(600.0, 400.0, 660.0, 450.0));
    d.sizes.push(across(20.0, 600.0, 660.0, 370.0));
    let file = pdf2sc_plugin::file::read(d.file().to_string().as_bytes()).expect("a file");
    let told = readings(&file).0.remove(0).told;
    assert_eq!(told.len(), 2, "{told:?}");
    let shared = |t: &String| t.contains("its size may belong to another shape too");
    assert!(told.iter().all(shared), "{told:?}");
}

/// The front view once more, twice as large, with one of its sizes.
#[test]
fn a_view_in_another_scale_does_not_have_to_line_up() {
    let mut d = bar();
    d.solid.extend(box_of(100.0, 300.0, 700.0, 540.0));
    d.sizes.push(across(100.0, 100.0, 700.0, 570.0));
    is_about(build(&d).built.solid.volume(), BAR);
}

/// The side view says 44 for the 40 mm of the front view, which gives it another scale. It stands in line, so it is a view of the bar all
/// the same, and is not left out with its wrong number.
#[test]
fn a_view_in_line_is_not_left_out_because_of_a_wrong_number() {
    let mut d = bar();
    d.sizes[3] = down(44.0, 100.0, 220.0, 580.0);
    let file = pdf2sc_plugin::file::read(d.file().to_string().as_bytes()).expect("a file");
    let (ways, against) = readings(&file);
    assert!(ways.is_empty(), "{:?}", ways[0].told);
    let is_named = |m: &Misfit| m.text.contains("lines up with another one");
    assert!(against.iter().any(is_named), "{against:?}");
}

/// Three rows and three columns, and no size.
fn table(x: f64, y: f64) -> Vec<L> {
    let mut out = Vec::new();
    for i in 0..4 {
        let (u, v) = (x + 70.0 * f64::from(i), y + 20.0 * f64::from(i));
        out.push([x, v, x + 210.0, v]);
        out.push([u, y, u, y + 60.0]);
    }
    out
}

#[test]
fn a_table_is_no_view_and_the_report_says_that_it_was_left_out() {
    let mut d = bar();
    d.solid.extend(table(150.0, 400.0));
    is_about(build(&d).built.solid.volume(), BAR);
    let (_, _, rows) = opened(&d, json!({}));
    let said = |words: &str| rows.iter().any(|r| r.contains(words));
    assert!(said(SOME) && !said("what you did not choose"), "{rows:#?}");
}

/// A block with sizes of its own beside the bar, `n` points for a mm: 50 x 20 x 25 mm without a step of 20 x 10 mm.
fn block_beside(d: &mut Drawing, n: f64) {
    let (x, y, u) = (120.0, 400.0, 180.0 + 50.0 * n);
    let corners = [
        [0.0, 0.0],
        [30.0, 0.0],
        [30.0, 10.0],
        [50.0, 10.0],
        [50.0, 20.0],
        [0.0, 20.0],
        [0.0, 0.0],
    ];
    let at = |p: &[f64; 2]| [x + p[0] * n, y + p[1] * n];
    let line = |two: &[[f64; 2]]| [at(&two[0]), at(&two[1])].concat();
    d.solid.extend(
        corners
            .windows(2)
            .map(line)
            .map(|l| [l[0], l[1], l[2], l[3]]),
    );
    d.solid.extend(box_of(u, y, u + 25.0 * n, y + 20.0 * n));
    d.solid.push([u, y + 10.0 * n, u + 25.0 * n, y + 10.0 * n]);
    d.sizes.extend([
        across(50.0, x, x + 50.0 * n, y + 20.0 * n + 30.0),
        across(30.0, x, x + 30.0 * n, y - 30.0),
        down(20.0, y, y + 20.0 * n, x - 30.0),
        down(10.0, y + 10.0 * n, y + 20.0 * n, x + 50.0 * n + 20.0),
        across(25.0, u, u + 25.0 * n, y + 20.0 * n + 30.0),
    ]);
}

#[test]
fn two_parts_in_one_scale_are_a_question_that_names_the_views() {
    let mut d = bar();
    block_beside(&mut d, 3.0);
    let (rule, about) = asked(&d);
    assert_eq!(rule, NO_LINE_UP);
    assert!(
        about.contains("has sizes of its own and lines up with none"),
        "{about}"
    );
}

/// Nobody but the person chooses between two parts (docs/decisions/102-one-part-of-a-sheet.md).
#[test]
fn two_parts_in_two_scales_are_a_question_too() {
    let mut d = bar();
    block_beside(&mut d, 5.0);
    let (rule, about) = asked(&d);
    assert_eq!(rule, NO_LINE_UP, "{about}");
    assert!(about.contains("has sizes of its own"), "{about}");
}

#[test]
fn a_view_far_out_of_line_is_named_by_its_place() {
    let mut d = bar();
    let side = d.solid.split_off(8);
    d.solid
        .extend(side.iter().map(|l| [l[0], l[1] + 60.0, l[2], l[3] + 60.0]));
    d.dashed = vec![[460.0, 175.0, 550.0, 175.0]];
    d.sizes[3] = across(30.0, 460.0, 550.0, 310.0);
    let why = made(&d, None, Doubt::Build).err().expect("no part");
    // Its front view could be a plate, so it is asked how thick that is, and the view is named behind that.
    assert_eq!(why.rule, NO_THICKNESS);
    assert!(
        why.more.contains("stands out of line with it"),
        "{}",
        why.more
    );
}

/// A shaft with a head: Ø30 x 10 and Ø20 x 90 mm, 3 points for a mm. Between two zigzag lines a piece of it is left out.
fn broken() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 85.0, 130.0, 175.0));
    for (x0, x1, end) in [(130.0, 180.0, None), (190.0, 270.0, Some(270.0))] {
        d.solid.push([x0, 100.0, x1, 100.0]);
        d.solid.push([x0, 160.0, x1, 160.0]);
        d.solid.extend(end.map(|x| [x, 100.0, x, 160.0]));
    }
    let zigzag = [
        [180.0, 94.0],
        [180.0, 125.0],
        [176.0, 127.0],
        [184.0, 133.0],
        [180.0, 135.0],
        [180.0, 166.0],
    ];
    for by in [0.0, 10.0] {
        let line = |two: &[[f64; 2]]| [two[0][0] + by, two[0][1], two[1][0] + by, two[1][1]];
        d.solid.extend(zigzag.windows(2).map(line));
    }
    let end = [400.0, 130.0];
    d.arcs.push([400.0, 130.0, 45.0, 0.0, 2.0 * PI]);
    d.arcs.push([400.0, 130.0, 30.0, 0.0, 2.0 * PI]);
    d.sizes.extend([
        across(10.0, 100.0, 130.0, 200.0),
        round("diameter", 30.0, end, 45.0, [0.0, 2.0, 4.0]),
        round("diameter", 20.0, end, 30.0, [0.5, 2.5, 4.5]),
        across(100.0, 100.0, 270.0, 220.0),
    ]);
    d
}

#[test]
fn a_shaft_that_is_drawn_broken_is_as_long_as_its_size_says() {
    let d = broken();
    let tried = build(&d);
    is_about(
        tried.built.solid.volume(),
        PI * (225.0 * 10.0 + 100.0 * 90.0),
    );
    assert!(tried.guesses.of_the_sheet);
    let (_, _, rows) = opened(&d, json!({}));
    assert!(rows.iter().any(|r| r.contains(BROKEN)), "{rows:#?}");
}

#[test]
fn a_break_without_one_length_across_it_stays_a_question() {
    let mut none = broken();
    none.sizes.pop();
    let mut two = broken();
    two.sizes.push(across(140.0, 130.0, 270.0, 240.0));
    for d in [none, two] {
        assert!(made(&d, None, Doubt::Build).is_err());
    }
}

/// The report of a sheet that is no part has its reason first, and then which view does not fit.
#[test]
fn the_report_names_the_view_that_does_not_fit() {
    let mut d = bar();
    block_beside(&mut d, 3.0);
    let bytes = d.file().to_string().into_bytes();
    let out = crate::saved::open(&bytes, "{}", &mut StandIn::default()).expect("opened");
    let report = out.report.to_string();
    assert!(
        report.contains("No part: its views do not line up"),
        "{report}"
    );
    assert!(report.contains("has sizes of its own"), "{report}");
}
