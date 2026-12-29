//! Rounds that lie behind the part and are drawn dashed there (#110): a boss on the far side, or a hole that begins there. The
//! other views say which of the two it is, or it is a question. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, P, across, box_of, down, round};
use common::{asked, built, depth, told};
use pdf2sc_plugin::build::plan::plan;
use serde_json::Value;
use std::f64::consts::TAU;

const X: f64 = 100.0;
const Y: f64 = 150.0;
const ALL: [f64; 3] = [0.3, 2.4, 4.5];
const BOSS: P = [220.0, 210.0];
const HOLE: P = [280.0, 240.0];
const DASHED: &str = "a round that only dashed lines show";

/// A plate of 80 x 40 x 10 mm from the front, 3 points for a mm.
fn front() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
    ]);
    d
}

/// The outline of the view from the right, with a step from `low` to `high`, 15 points high, on the far side.
fn stepped(d: &mut Drawing, [low, high]: [f64; 2]) {
    let end = Y + 120.0;
    d.solid.extend([
        [440.0, Y, 470.0, Y],
        [470.0, Y, 470.0, low],
        [470.0, low, 485.0, low],
        [485.0, low, 485.0, high],
        [485.0, high, 470.0, high],
        [470.0, high, 470.0, end],
        [470.0, end, 440.0, end],
        [440.0, end, 440.0, Y],
    ]);
}

/// The plate with a boss of 16 x 5 mm on its far side, from the front and from the right.
fn boss() -> Drawing {
    let mut d = front();
    stepped(&mut d, [186.0, 234.0]);
    // The edge of the plate goes on in front of the boss.
    d.solid.push([470.0, 186.0, 470.0, 234.0]);
    d.dashed_arcs.push([BOSS[0], BOSS[1], 24.0, 0.0, TAU]);
    d.sizes.extend([
        across(5.0, 470.0, 485.0, 320.0),
        round("diameter", 16.0, BOSS, 24.0, ALL),
        across(40.0, X, BOSS[0], 130.0),
        down(20.0, Y, BOSS[1], 80.0),
    ]);
    d
}

/// The view from above, with the boss or without it.
fn from_above(d: &mut Drawing, with_boss: bool) {
    let (right, back) = (X + 240.0, 60.0);
    d.solid.extend(box_of(X, back, right, 90.0));
    if with_boss {
        let (low, high) = (BOSS[0] - 24.0, BOSS[0] + 24.0);
        d.solid.extend([
            [low, back, low, 45.0],
            [low, 45.0, high, 45.0],
            [high, 45.0, high, back],
        ]);
    }
}

/// A hole of 10 mm from behind, with its walls and its floor in the two other views.
fn hole(d: &mut Drawing, size: Option<f64>) {
    let (r, deep) = (15.0, 18.0);
    d.dashed_arcs.push([HOLE[0], HOLE[1], r, 0.0, TAU]);
    let (right, above) = (470.0 - deep, 60.0 + deep);
    let ends = |k: usize| [HOLE[k] - r, HOLE[k] + r];
    d.dashed.extend(ends(1).map(|y| [right, y, 470.0, y]));
    d.dashed.push([right, ends(1)[0], right, ends(1)[1]]);
    d.dashed.extend(ends(0).map(|x| [x, 60.0, x, above]));
    d.dashed.push([ends(0)[0], above, ends(0)[1], above]);
    d.sizes.extend([
        round("diameter", 10.0, HOLE, r, ALL),
        across(60.0, X, HOLE[0], 120.0),
        down(30.0, Y, HOLE[1], 70.0),
    ]);
    d.sizes
        .extend(size.map(|mm| across(mm, right, 470.0, 340.0)));
}

/// The plate with a hole from behind, and no boss.
fn blind(size: Option<f64>) -> Drawing {
    let mut d = front();
    d.solid.extend(box_of(440.0, Y, 470.0, Y + 120.0));
    from_above(&mut d, false);
    hole(&mut d, size);
    d
}

/// What each feature does, in order.
fn operations(file: &Value) -> Vec<String> {
    let read = pdf2sc_plugin::file::read(file.to_string().as_bytes());
    let plan = plan(&read.ok().unwrap()).map_err(|why| why.rule).unwrap();
    let does = plan.steps.iter().filter_map(|s| s.1.get("operation"));
    does.map(|o| o.as_str().unwrap().to_string()).collect()
}

#[test]
fn a_boss_that_the_outline_shows_is_built_as_a_round_one() {
    let words =
        "boss_1_diameter (Ø16 mm), boss_1_height (5 mm) high, on the far side of the front view";
    let alone = boss();
    let mut above = boss();
    from_above(&mut above, true);
    // As in the report: the edge in front of the boss is not drawn.
    let mut short = boss();
    short.solid.pop();
    // The circle in two halves, as some programs cut it.
    let mut halves = boss();
    let [x, y, r, ..] = halves.dashed_arcs[0];
    halves.dashed_arcs = vec![[x, y, r, 0.0, TAU / 2.0], [x, y, r, TAU / 2.0, TAU / 2.0]];
    for d in [&alone, &above, &short, &halves] {
        built(&d.file(), words);
        let made = operations(&d.file());
        assert_eq!(made.last().map(String::as_str), Some("join"), "{made:?}");
    }
    assert_eq!(
        operations(&alone.file()),
        ["new", "intersect", "cut", "join"]
    );
}

#[test]
fn a_boss_under_a_plate_is_dashed_in_the_view_from_above() {
    let mut d = Drawing::new();
    let (low, high) = (BOSS[0] - 24.0, BOSS[0] + 24.0);
    d.solid.extend([
        [X, 300.0, X + 240.0, 300.0],
        [X + 240.0, 300.0, X + 240.0, 330.0],
        [X + 240.0, 330.0, high, 330.0],
        [high, 330.0, high, 345.0],
        [high, 345.0, low, 345.0],
        [low, 345.0, low, 330.0],
        [low, 330.0, X, 330.0],
        [X, 330.0, X, 300.0],
        [low, 330.0, high, 330.0],
    ]);
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.dashed_arcs.push([BOSS[0], BOSS[1], 24.0, 0.0, TAU]);
    d.sizes.extend([
        across(80.0, X, X + 240.0, 380.0),
        down(40.0, Y, Y + 120.0, 60.0),
        down(10.0, 300.0, 330.0, 60.0),
        down(5.0, 330.0, 345.0, 60.0),
        round("diameter", 16.0, BOSS, 24.0, ALL),
        across(40.0, X, BOSS[0], 130.0),
        down(20.0, Y, BOSS[1], 80.0),
    ]);
    built(&d.file(), "on the far side of the view from above");
}

#[test]
fn a_hole_goes_through_the_plate_and_the_boss() {
    let mut d = boss();
    d.arcs.push([BOSS[0], BOSS[1], 9.0, 0.0, TAU]);
    d.dashed
        .extend([201.0, 219.0].map(|y| [440.0, y, 485.0, y]));
    let six = round("diameter", 6.0, BOSS, 9.0, ALL);
    d.sizes.push(six.words("THRU"));
    built(&d.file(), "hole_1_diameter (Ø6 mm), through");
    // It is drilled when the boss is there.
    let made = operations(&d.file());
    assert_eq!(made, ["new", "intersect", "cut", "join", "cut"]);
}

#[test]
fn a_flat_outline_makes_it_a_hole_from_behind() {
    let words = "deep, as the hidden lines show it, from the far side of the front view";
    built(&blind(Some(6.0)).file(), words);
    built(&blind(Some(6.0)).file(), "hole_1_depth (6 mm)");
    // A note says the same.
    let mut file = blind(None).file();
    asked(&file, "a place without a size");
    depth(&mut file, "6 DEEP", 3);
    built(&file, "from the far side of the front view");
    // Beside a boss, which hides the face of the plate in the view from the right.
    let mut both = boss();
    from_above(&mut both, true);
    hole(&mut both, Some(6.0));
    built(&both.file(), "on the far side of the front view");
    built(&both.file(), words);
}

#[test]
fn what_no_view_tells_is_a_question() {
    // Nothing shows how deep it is.
    let mut d = blind(None);
    d.dashed.clear();
    asked(&d.file(), "no view shows how deep it is");
    // The step is wider than the circle, so nothing is as wide as a boss, or it stands beside it.
    let deep = "no view shows how deep it is";
    let unclear = "whether it is a boss or a hole";
    for (step, why) in [([10.0, 30.0], deep), ([3.0, 19.0], unclear)] {
        let mut d = front();
        let [low, high] = step.map(|mm| Y + 3.0 * mm);
        stepped(&mut d, [low, high]);
        d.sizes.extend_from_slice(&boss().sizes[3..]);
        d.sizes
            .extend([down(step[0], Y, low, 500.0), down(step[1], Y, high, 520.0)]);
        d.dashed_arcs = boss().dashed_arcs;
        asked(&d.file(), DASHED);
        asked(&d.file(), why);
    }
    // The words of a hole at a boss.
    let mut d = boss();
    d.sizes[4].words = Some("THRU");
    asked(&d.file(), "those of a hole, and the outline shows a boss");
    // Two bosses, and a size for one.
    let mut d = boss();
    d.dashed_arcs.push([300.0, BOSS[1], 24.0, 0.0, TAU]);
    asked(&d.file(), "a size at one of several equal rounds");
}

#[test]
fn one_size_is_not_taken_for_all_dashed_rounds() {
    let mut d = boss();
    d.dashed_arcs.push([295.0, BOSS[1], 24.0, 0.0, TAU]);
    d.sizes.push(across(65.0, X, 295.0, 110.0));
    let read = pdf2sc_plugin::file::read(d.file().to_string().as_bytes());
    let mut file = read.ok().unwrap();
    file.unread = Some(Vec::new());
    let (taken, _) = pdf2sc_plugin::assume::take_all(&mut file, true);
    assert!(taken.is_empty());
}

/// Two dashed rounds of one size and at one height, each with its own size and place, and a step that is as wide as both in the
/// view from the right, which is cut through the first one.
fn two_at_one_height() -> Drawing {
    let mut d = boss();
    let hatch = [165.0, 250.0].map(|y| [445.0, y + 10.0, 465.0, y - 10.0]);
    d.thin.extend(hatch);
    d.thin
        .extend([193.0, 227.0].map(|y| [474.0, y + 4.0, 482.0, y - 4.0]));
    d.arcs.push([BOSS[0], BOSS[1], 9.0, 0.0, TAU]);
    d.solid.extend([201.0, 219.0].map(|y| [440.0, y, 485.0, y]));
    let six = round("diameter", 6.0, BOSS, 9.0, ALL);
    let second = [295.0, BOSS[1]];
    d.dashed_arcs.push([second[0], second[1], 24.0, 0.0, TAU]);
    d.sizes.extend([
        six.words("THRU"),
        round("diameter", 16.0, second, 24.0, ALL),
        across(65.0, X, second[0], 110.0),
        down(20.0, Y, second[1], 90.0),
    ]);
    d
}

#[test]
fn a_step_that_is_as_wide_as_two_rounds_makes_neither_a_boss() {
    let unclear = "the other views do not show whether it is a boss or a hole";
    let mut d = two_at_one_height();
    asked(&d.file(), unclear);
    // Nor when the view is not cut.
    let mut whole = d.clone();
    whole.thin.clear();
    whole.solid.truncate(whole.solid.len() - 2);
    whole
        .dashed
        .extend([201.0, 219.0].map(|y| [440.0, y, 485.0, y]));
    asked(&whole.file(), unclear);
    // The view from above keeps them apart: the second one is a hole, and nothing shows how deep it is.
    from_above(&mut d, true);
    asked(&d.file(), "no view shows how deep it is");
    // One size for both says that they are the same.
    let mut same = boss();
    same.dashed_arcs.push([295.0, BOSS[1], 24.0, 0.0, TAU]);
    same.sizes[4] = same.sizes[4].clone().times(2);
    same.sizes.push(across(65.0, X, 295.0, 110.0));
    built(&same.file(), "on the far side of the front view");
}

#[test]
fn the_place_and_the_size_of_a_boss_are_asked_as_those_of_a_hole() {
    let mut d = boss();
    d.sizes.truncate(5);
    asked(&d.file(), "a place without a size");
    d.sizes[4].words = Some("CENTERED");
    built(&d.file(), "on the far side of the front view");
    // Its number counts, and it is said that it is drawn otherwise.
    let mut d = boss();
    d.sizes[4].value = 17.0;
    let text = told(&d.file());
    assert!(text.contains("is drawn 16 mm wide"), "{text}");
}
