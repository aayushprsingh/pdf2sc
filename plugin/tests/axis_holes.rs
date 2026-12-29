//! A hole beside the axis of a turned part, and a diameter of such a part that no text gives and that is measured after a yes (#201).
//! All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use common::{asked, built, open};
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::{File, Kind, read};
use pdf2sc_plugin::measured::measure;
use serde_json::{Value, json};
use std::f64::consts::TAU;

const M: f64 = 210.0;
const ALL: [f64; 3] = [0.3, 2.4, 4.5];

/// The hole of the part below, its middle on the page and its radius there.
type Hole = ([f64; 2], f64);
const HOLE: Hole = ([440.0, M - 66.0], 9.0);

/// A flange of 60 x 8 mm on a shaft of 30 mm whose end is a cone down to 20 mm, 3 points for a mm. No plate with a boss is like that.
/// `holes`: circles of 6 mm in the view of the end, with their walls in the view from the side.
fn flange(holes: &[Hole]) -> Drawing {
    let mut d = Drawing::new();
    let half = [
        (100.0, 90.0),
        (124.0, 90.0),
        (124.0, 45.0),
        (184.0, 45.0),
        (199.0, 30.0),
    ];
    for way in [1.0, -1.0] {
        let sides = half.windows(2);
        d.solid
            .extend(sides.map(|p| [p[0].0, M + way * p[0].1, p[1].0, M + way * p[1].1]));
    }
    for (x, r) in [(100.0, 90.0), (124.0, 90.0), (184.0, 45.0), (199.0, 30.0)] {
        d.solid.push([x, M - r, x, M + r]);
    }
    d.arcs
        .extend([90.0, 45.0, 30.0].map(|r| [440.0, M, r, 0.0, TAU]));
    for ([x, y], r) in holes {
        d.arcs.push([*x, *y, *r, 0.0, TAU]);
        d.dashed
            .extend([y - r, y + r].map(|y| [100.0, y, 124.0, y]));
    }
    d.sizes.extend([
        across(33.0, 100.0, 199.0, 330.0),
        across(8.0, 100.0, 124.0, 315.0),
        across(5.0, 184.0, 199.0, 315.0),
        round("diameter", 60.0, [90.0, M], 90.0, ALL),
        round("diameter", 30.0, [230.0, M], 45.0, ALL),
        round("diameter", 20.0, [250.0, M], 30.0, ALL),
    ]);
    d
}

/// The same with the sizes of its one hole: how wide it is, and how far above the axis.
fn sized(hole: Hole) -> Drawing {
    let mut d = flange(&[hole]);
    let ([x, y], r) = hole;
    d.sizes
        .push(round("diameter", 6.0, [x, y], r, ALL).words("THRU"));
    d.sizes.push(down((M - y).abs() / 3.0, y, M, 560.0));
    d
}

fn steps(file: &Value) -> Vec<Value> {
    let file = read(file.to_string().as_bytes()).ok().unwrap();
    let plan = plan_with(&file, Which::None).ok().unwrap();
    plan.steps.into_iter().map(|s| s.1).collect()
}

#[test]
fn a_hole_in_the_flange_is_cut_along_the_axis() {
    built(&flange(&[]).file(), "a turned part");
    let file = sized(HOLE).file();
    built(&file, "a turned part");
    built(&file, "a hole hole_1_diameter (Ø6 mm) through, ");
    built(&file, "(22 mm) beside the axis");
    let cut = steps(&file);
    let circle = cut.iter().find(|s| s["center"].is_array()).unwrap();
    let up = &circle["center"];
    assert!(
        !up.to_string().contains('-') && up.to_string().contains("{7}"),
        "{up}"
    );
    assert_eq!(cut.last().unwrap()["operation"], json!("cut"));
    // Below the axis it is on the other side.
    let below = sized(([440.0, M + 66.0], 9.0)).file();
    let cut = steps(&below);
    let circle = cut.iter().find(|s| s["center"].is_array()).unwrap();
    assert!(circle["center"].to_string().contains('-'), "{circle}");
}

#[test]
fn which_end_the_view_shows_is_found_with_a_hole_too() {
    let mut file = sized(HOLE).file();
    file["drawing"]["projection"] = json!(null);
    built(&file, "a hole hole_1_diameter (Ø6 mm) through");
}

#[test]
fn what_is_not_clear_about_the_hole_is_a_question() {
    // Nothing says that it goes through.
    let mut d = sized(HOLE);
    d.sizes[6].words = None;
    asked(&d.file(), "");
    // Nor how far it is from the axis, nor how wide.
    for gone in [7, 6] {
        let mut d = sized(HOLE);
        d.sizes.remove(gone);
        asked(&d.file(), "");
    }
    // Two sizes that differ.
    let mut d = sized(HOLE);
    d.sizes.push(down(23.0, HOLE.0[1], M, 580.0));
    asked(&d.file(), "");
    // Beside the height of the axis, and only one of its two places has a size.
    asked(&sized(([452.0, M - 66.0], 9.0)).file(), "");
}

#[test]
fn a_hole_that_cuts_the_shaft_is_a_question() {
    asked(&sized(([440.0, M - 48.0], 9.0)).file(), "");
}

const WALLS: &str = "a hole through one wall or through more";

/// The same hole in a spool: two flanges of 60 x 8 mm on a neck of 30 mm, 36 mm long. Only one end has a view, and there is no
/// hidden line but the walls of the hole in the flanges that begin at `walls`.
fn spool(walls: &[f64]) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, M - 90.0, 124.0, M + 90.0));
    d.solid.extend(box_of(184.0, M - 90.0, 208.0, M + 90.0));
    d.solid
        .extend([M - 45.0, M + 45.0].map(|y| [124.0, y, 184.0, y]));
    let ([x, y], r) = HOLE;
    d.arcs.push([440.0, M, 90.0, 0.0, TAU]);
    d.arcs.push([x, y, r, 0.0, TAU]);
    for from in walls {
        d.dashed
            .extend([y - r, y + r].map(|y| [*from, y, from + 24.0, y]));
    }
    d.sizes.extend([
        across(36.0, 100.0, 208.0, 330.0),
        across(8.0, 100.0, 124.0, 315.0),
        across(8.0, 184.0, 208.0, 315.0),
        round("diameter", 60.0, [90.0, M], 90.0, ALL),
        round("diameter", 30.0, [150.0, M], 45.0, ALL),
        round("diameter", 6.0, [x, y], r, ALL).words("THRU"),
        down(22.0, y, M, 560.0),
    ]);
    d
}

#[test]
fn a_hole_that_can_go_through_one_flange_or_two_is_a_question() {
    asked(&spool(&[]).file(), WALLS);
    // Its walls are drawn in one of them: it does not go through the other one.
    asked(&spool(&[100.0]).file(), WALLS);
    asked(&spool(&[184.0]).file(), WALLS);
    built(
        &spool(&[100.0, 184.0]).file(),
        "a hole hole_1_diameter (Ø6 mm) through",
    );
}

#[test]
fn a_hole_that_runs_through_a_hollow_is_a_question_until_its_walls_are_drawn() {
    // 60 x 36 mm, with a bore of 20 mm that is 55 mm wide between its ends.
    let hollow = |walls: &[f64]| {
        let mut d = spool(walls);
        d.solid = box_of(100.0, M - 90.0, 208.0, M + 90.0).to_vec();
        d.arcs.push([440.0, M, 30.0, 0.0, TAU]);
        for way in [1.0, -1.0] {
            let wall = |from: f64, to: f64, r: f64| [from, M + way * r, to, M + way * r];
            d.dashed.extend([
                wall(100.0, 124.0, 30.0),
                wall(124.0, 184.0, 82.5),
                wall(184.0, 208.0, 30.0),
            ]);
            let step = |x: f64| [x, M + way * 30.0, x, M + way * 82.5];
            d.dashed.extend([124.0, 184.0].map(step));
        }
        d.sizes[4] = round("diameter", 20.0, [440.0, M], 30.0, ALL);
        d.sizes.push(round("diameter", 55.0, [150.0, M], 82.5, ALL));
        d.file()
    };
    asked(&hollow(&[]), WALLS);
    built(&hollow(&[100.0, 184.0]), "(Ø6 mm) through");
}

fn seen(d: &Drawing) -> File {
    let mut file = read(d.file().to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

/// What is measured on a drawing where a size is missing.
fn measured(d: &Drawing) -> Result<Vec<(Kind, f64)>, String> {
    measured_in(seen(d))
}

fn measured_in(mut file: File) -> Result<Vec<(Kind, f64)>, String> {
    // Not without a yes.
    assert!(assume(&mut file, true).is_err());
    let all = measure(&mut file, true).map_err(|why| why.about)?;
    let sizes = all.iter().map(|t| &file.dimensions[t.size]);
    let sizes: Vec<_> = sizes.collect();
    assert!(sizes.iter().all(|s| s.doubtful));
    Ok(sizes.iter().map(|s| (s.kind, s.value.unwrap())).collect())
}

#[test]
fn a_diameter_that_only_the_side_shows_is_measured_from_edge_to_edge() {
    // `up`: the places of a file are rounded. The upper edge alone would be wrong by more than the lines can be off.
    let drawn = |up: f64| {
        let mut d = flange(&[]);
        d.sizes.pop();
        for y in d.solid.iter_mut().flat_map(|[_, y, _, v]| [y, v]) {
            *y -= if (*y - M).abs() == 30.0 { up } else { 0.0 };
        }
        d
    };
    for up in [0.0, 0.22] {
        assert_eq!(measured(&drawn(up)), Ok(vec![(Kind::Diameter, 20.0)]));
    }
    let mut d = drawn(0.0);
    d.notes.push(("DO NOT SCALE", "other", [300.0, 420.0]));
    let why = measured(&d).unwrap_err();
    assert!(why.contains("DO NOT SCALE"), "{why}");
}

#[test]
fn a_diameter_from_the_side_is_measured_only_when_the_other_ones_prove_the_scale_up_and_down() {
    // The part without the size of its end, with its side view stretched one way or the other.
    let drawn = |[wide, high]: [f64; 2]| {
        let mut d = flange(&[]);
        d.sizes.pop();
        for [x, y, u, v] in &mut d.solid {
            for x in [x, u] {
                *x = 100.0 + (*x - 100.0) * wide;
            }
            for y in [y, v] {
                *y = M + (*y - M) * high;
            }
        }
        for a in &mut d.arcs {
            a[2] *= high;
        }
        let length = |mm, from: f64, to: f64| {
            let at = |x: f64| 100.0 + (x - 100.0) * wide;
            across(mm, at(from), at(to), 330.0)
        };
        d.sizes = vec![
            length(33.0, 100.0, 199.0),
            length(8.0, 100.0, 124.0),
            length(5.0, 184.0, 199.0),
            round("diameter", 60.0, [250.0, M], 90.0 * high, ALL),
            round("diameter", 30.0, [230.0, M], 45.0 * high, ALL),
        ];
        d
    };
    assert_eq!(measured(&drawn([1.0; 2])), Ok(vec![(Kind::Diameter, 20.0)]));
    // By 2 in 100 the finished part would still look like the drawing.
    for by in [[1.02, 1.0], [1.0, 1.3]] {
        let why = measured(&drawn(by)).unwrap_err();
        assert!(why.contains("are not drawn in one scale"), "{by:?}: {why}");
    }
    // Lengths alone prove nothing up and down: the diameters can be read in two ways.
    let mut file = drawn([1.0; 2]).file();
    for size in &mut file["dimensions"].as_array_mut().unwrap()[3..] {
        size["other_readings"] = json!(["88"]);
    }
    let mut file = read(file.to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    let why = measured_in(file).unwrap_err();
    assert!(
        why.contains("no size of the front view runs this way"),
        "{why}"
    );
}

#[test]
fn the_sizes_of_the_hole_have_names() {
    let rows = open(&sized(HOLE).file(), &[]).1;
    let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names[6..], ["hole_1_diameter", "hole_1_from_axis"]);
    let numbered = |n: &&str| n.starts_with("length_") && n.ends_with(|c: char| c.is_ascii_digit());
    assert!(!names.iter().any(numbered), "{names:?}");
}
