//! A sheet that does not name its projection says it with its full lines (#201): an edge that something stands before would be
//! dashed. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, angle, down, round, step_in_lines};
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::plan::{Plan, Which, plan_with};
use pdf2sc_plugin::file::read;
use serde_json::{Value, json};

const OPEN: &str = "the sheet does not name its projection";

fn planned(d: &Drawing, projection: Value) -> Result<Plan, Stop> {
    let mut json = d.file();
    json["drawing"]["projection"] = projection;
    plan_with(
        &read(json.to_string().as_bytes()).ok().unwrap(),
        Which::None,
    )
}

/// The angle with a hole of 6 in its foot, 10 mm from the upper side of the view above the front view: seen from the other side it
/// is another part, its mirror image.
fn drilled(up: bool, above: &[f64], beside: &[f64]) -> Drawing {
    let mut d = angle(up, above, beside);
    let hole = [320.0, 130.0];
    d.arcs
        .push([hole[0], hole[1], 9.0, 0.0, std::f64::consts::TAU]);
    d.sizes.extend([
        round("diameter", 6.0, hole, 9.0, [0.3, 2.4, 4.5]).words("THRU"),
        across(40.0, 200.0, hole[0], 80.0),
        down(10.0, 100.0, hole[1], 170.0),
    ]);
    d
}

fn steps(plan: &Plan) -> String {
    serde_json::to_string(&plan.steps).unwrap()
}

fn named(d: &Drawing, projection: &str) -> String {
    let plan = planned(d, json!(projection));
    let plan = plan.unwrap_or_else(|stop| panic!("{projection}: {} {}", stop.rule, stop.about));
    assert!(!plan.assumed.iter().any(|t| t.contains("-angle projection")));
    steps(&plan)
}

/// Without a word about it the part is that of the one projection, not of the other, and that is told.
fn says(d: &Drawing, right: &str, wrong: &str) {
    assert_ne!(named(d, right), named(d, wrong));
    let plan = planned(d, Value::Null);
    let plan = plan.unwrap_or_else(|stop| panic!("{} {}", stop.rule, stop.about));
    assert_eq!(steps(&plan), named(d, right));
    let told = format!("the views are in {right}-angle projection, which the sheet does not say");
    let all = &plan.assumed;
    assert!(all.iter().any(|t| t.starts_with(&told)), "{all:?}");
}

#[test]
fn an_edge_in_a_full_line_says_from_which_side_a_view_is_seen() {
    // The leg goes up at the left: its inner side is seen from above, and the upper side of the foot from the right.
    says(&drilled(true, &[6.0], &[34.0]), "third", "first");
    // It goes down: its inner side is seen from below, and that view stands above the front view.
    says(&drilled(false, &[6.0], &[6.0]), "first", "third");
}

#[test]
fn full_lines_that_fit_both_or_none_leave_it_a_question() {
    for d in [
        // No edge in a full line.
        drilled(true, &[], &[]),
        // No edge of the front view is at the place of the second line.
        drilled(true, &[6.0, 30.0], &[34.0]),
        // A step that no other view shows.
        step_in_lines(),
    ] {
        assert_eq!(planned(&d, Value::Null).err().unwrap().rule, OPEN);
    }
}
