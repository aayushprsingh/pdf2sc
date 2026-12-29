//! A straight part on a sheet that does not name its projection (#188), up to the finished part: what is taken without a question also
//! has to look like its sheet. All drawings are made up.
//! Provenance: original code.

use crate::answers_tests::common::sheet::{Drawing, across, angle, box_of, down, round};
use crate::one_plate_tests::{changed, opened_from};
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_4, PI};

/// The angle bar of 60 x 40 x 30 mm, 6 mm thick.
const BAR: f64 = 30.0 * (60.0 * 6.0 + 34.0 * 6.0);

/// The angle bar whose leg goes up, with dashed lines so far from the left above and so far from the top beside, in mm.
fn dashed(mut d: Drawing, above: &[f64], beside: &[f64]) -> Drawing {
    let at = |mm: &f64| [200.0 + 3.0 * mm, 100.0, 200.0 + 3.0 * mm, 190.0];
    d.dashed.extend(above.iter().map(at));
    let at = |mm: &f64| [430.0, 250.0 + 3.0 * mm, 520.0, 250.0 + 3.0 * mm];
    d.dashed.extend(beside.iter().map(at));
    d
}

/// The summary with the rows of the report, and the volume of the part.
fn made(d: &Drawing, projection: Value, options: Value) -> (String, Option<f64>) {
    let bytes = changed(d, |f| f["drawing"]["projection"] = projection);
    let (_, summary, rows, volume) = opened_from(&bytes, options);
    (format!("{summary} {}", rows.join("; ")), volume)
}

fn stop() -> Value {
    json!({"if_missing": "Stop and tell me"})
}

/// Without a word about the projection it is the part that it is with the right word, and with the other word there is none when
/// `only` one is right.
fn is_built(d: &Drawing, right: &str, only: bool, volume: f64) {
    let other = if right == "third" { "first" } else { "third" };
    let (summary, got) = made(d, json!(other), json!({}));
    assert_eq!(got.is_none(), only, "{other}: {summary}");
    for projection in [json!(right), Value::Null] {
        let (summary, got) = made(d, projection.clone(), json!({}));
        let got = got.unwrap_or_else(|| panic!("{projection}: {summary}"));
        assert!((got / volume - 1.0).abs() < 1e-3, "{projection}: {got}");
        assert!(summary.starts_with("The part is built"), "{summary}");
    }
}

/// Who wants to be told gets a question, not a part that is refused because it does not look like its sheet.
fn is_asked(d: &Drawing) {
    let (summary, got) = made(d, Value::Null, stop());
    let asks = ["first or third angle", "is it a flat plate?"];
    let asks = asks.iter().any(|words| summary.contains(words));
    assert!(got.is_none() && asks, "{summary}");
}

#[test]
fn full_lines_that_only_one_projection_has_make_the_part() {
    is_built(&angle(true, &[6.0], &[34.0]), "third", true, BAR);
    is_built(&angle(false, &[6.0], &[6.0]), "first", true, BAR);
}

#[test]
fn dashed_lines_that_only_one_projection_has_make_the_part() {
    let d = dashed(angle(true, &[], &[]), &[6.0], &[34.0]);
    is_built(&d, "first", true, BAR);
}

/// No view shows the inner edges: it can be a sheet without hidden lines, or one that is not right.
#[test]
fn without_these_lines_the_plate_is_asked_about_and_a_yes_makes_the_part() {
    let d = angle(true, &[], &[]);
    let (summary, got) = made(&d, Value::Null, stop());
    assert!(got.is_none() && summary.contains("flat plate"), "{summary}");
    // With "Build it" that plate is a guess, and it is said (#263).
    let (summary, got) = made(&d, Value::Null, json!({}));
    assert!((got.expect("a part") / BAR - 1.0).abs() < 1e-3, "{summary}");
    assert!(summary.starts_with("Built as one flat plate"), "{summary}");
    let yes = json!({"is_flat_plate": true, "how_thick": 30.0});
    let (summary, got) = made(&d, Value::Null, yes);
    assert!((got.expect("a part") / BAR - 1.0).abs() < 1e-3, "{summary}");
}

#[test]
fn views_that_fit_no_projection_make_no_part() {
    // From above as in third angle, from the side as in first.
    let d = dashed(angle(true, &[6.0], &[]), &[], &[34.0]);
    assert!(made(&d, Value::Null, json!({})).1.is_none());
    // One more line than the part has: a full one, and a dashed one.
    is_asked(&angle(true, &[6.0, 30.0], &[34.0]));
    let mut d = plate(true);
    d.dashed.push([400.0, 100.0, 400.0, 130.0]);
    is_asked(&d);
}

/// A plate of 80 x 40 x 10 mm in three views, 3 points for a mm. `long`: with a long hole of 20 x 8 mm, whose round ends run into its
/// sides without a bend, and with its dashed lines. Else with a round one of 8 mm, and the sheet has no dashed line.
fn plate(long: bool) -> Drawing {
    let mut d = Drawing::new();
    let (x, y) = (200.0, 250.0);
    let (left, right, middle) = (x + 90.0, x + 126.0, y + 60.0);
    d.solid.extend(box_of(x, y, x + 240.0, y + 120.0));
    d.solid.extend(box_of(500.0, y, 530.0, y + 120.0));
    d.solid.extend(box_of(x, 100.0, x + 240.0, 130.0));
    d.sizes.extend([
        across(80.0, x, x + 240.0, 400.0),
        down(40.0, y, y + 120.0, 170.0),
        across(30.0, x, left, 390.0),
        down(20.0, y, middle, 180.0),
        across(10.0, 500.0, 530.0, 400.0),
    ]);
    let (hole, at) = ([left, middle], [2.2, 3.1, 4.0]);
    if !long {
        d.arcs.push([left, middle, 12.0, 0.0, 2.0 * PI]);
        d.sizes.push(round("diameter", 8.0, hole, 12.0, at));
        return d;
    }
    for side in [middle - 12.0, middle + 12.0] {
        d.solid.push([left, side, right, side]);
        d.dashed.push([500.0, side, 530.0, side]);
    }
    for end in [left - 12.0, right + 12.0] {
        d.dashed.push([end, 100.0, end, 130.0]);
    }
    d.arcs.push([left, middle, 12.0, PI / 2.0, PI]);
    d.arcs.push([right, middle, 12.0, 1.5 * PI, PI]);
    d.sizes.push(across(12.0, left, right, 390.0));
    d.sizes.push(round("radius", 4.0, hole, 12.0, at).times(2));
    d
}

/// What goes through is hidden from both sides, so its lines, or that a sheet has no hidden lines at all, say nothing.
#[test]
fn a_hole_that_both_projections_hide_is_no_question() {
    let volume = |hole: f64| 10.0 * (80.0 * 40.0 - hole - FRAC_PI_4 * 64.0);
    is_built(&plate(true), "third", false, volume(12.0 * 8.0));
    is_built(&plate(false), "third", false, volume(0.0));
}
