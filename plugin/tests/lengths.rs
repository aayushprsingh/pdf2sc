//! The names of lengths that nobody has typed (#154): what each one measures on the part, and nothing that is not certain.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, Said, across, angle, box_of, down, round};
use common::shop::shop;
use common::{built, draw, open, plate_with_lines, set, shaft, size};
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// The names of the lengths, in the order of the sheet.
fn are(file: &Value, want: &[(&str, &str)]) {
    built(file, "");
    let rows = open(file, &[]).1;
    let is = |r: &&_| {
        let r: &pdf2sc_plugin::row::Row = r;
        !r.name.is_empty() && !r.size.starts_with(['Ø', 'R']) && !r.size.ends_with("deep")
    };
    let got: Vec<(&str, &str)> = rows
        .iter()
        .filter(is)
        .map(|r| (r.size.as_str(), r.name.as_str()))
        .collect();
    assert_eq!(got, want);
}

#[test]
fn a_length_is_called_after_what_it_measures() {
    are(
        &shop(),
        &[
            // For reference only, and an angle: the part does not go by them.
            ("1.750 in", "length_1"),
            ("70 deg", "angle_1"),
            ("4.00 in", "thread_4_40_width_apart"),
            (".50 in", "thread_4_40_from_left"),
            ("2.20 in", "thread_4_40_depth_apart"),
            ("1.50 in", "hole_2_from_front"),
            (".40 in", "thread_4_40_from_front"),
            ("1.50 in", "height_at_bottom"),
            (".50 in", "height_at_bottom_2"),
            (".62 in", "width_at_left"),
            ("2.00 in", "width_inside"),
            (".62 in", "width_at_right"),
            (".75 in", "depth_at_front"),
            (".50 in", "depth_inside"),
            (".50 in", "depth_inside_2"),
            (".50 in", "depth_inside_3"),
            ("1.50 in", "width_at_left_2"),
            ("3.000 in", "total_depth"),
            ("2.50 in", "hole_2_from_left"),
            ("5.000 in", "total_width"),
        ],
    );
    are(
        &angle(true, &[6.0], &[34.0]).file(),
        &[
            ("60 mm", "total_width"),
            ("40 mm", "total_height"),
            ("6 mm", "width_at_left"),
            ("6 mm", "height_at_bottom"),
            ("30 mm", "total_depth"),
        ],
    );
}

/// A plate of 100 x 60 with one view, 4 points for a mm: two holes of 10 on its middle, two of 6 above each other.
fn plate(more: impl FnOnce(&mut Drawing)) -> Value {
    let holes = [
        (200.0, 220.0, 20.0),
        (300.0, 160.0, 12.0),
        (300.0, 280.0, 12.0),
        (420.0, 220.0, 20.0),
    ];
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 500.0, 340.0));
    d.arcs.extend(holes.map(|(x, y, r)| [x, y, r, 0.0, TAU]));
    let hole = |value: f64, (x, y, r): (f64, f64, f64)| -> Said {
        round("diameter", value, [x, y], r, [0.3, 2.4, 4.5]).times(2)
    };
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
        hole(10.0, holes[0]),
        hole(6.0, holes[1]),
        across(25.0, 100.0, 200.0, 70.0),
        across(25.0, 200.0, 300.0, 70.0),
        across(20.0, 420.0, 500.0, 70.0),
        down(30.0, 220.0, 340.0, 540.0),
        down(30.0, 160.0, 280.0, 30.0),
        down(15.0, 280.0, 340.0, 30.0),
    ]);
    more(&mut d);
    let mut file = d.file();
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    file
}

const PLATE: [(&str, &str); 9] = [
    ("100 mm", "total_width"),
    ("60 mm", "total_height"),
    ("25 mm", "hole_1_from_left"),
    ("25 mm", "hole_1_to_hole_2"),
    ("20 mm", "hole_1_from_right"),
    ("30 mm", "hole_1_from_bottom"),
    ("30 mm", "hole_2_height_apart"),
    ("15 mm", "hole_2_from_bottom"),
    ("8 mm", "thickness"),
];

#[test]
fn a_plate_has_the_same_names_from_each_builder() {
    // One kind of line only: the builder of flat parts.
    let mut file = plate(|_| {});
    are(&file, &PLATE);
    // With a middle line it is the one of plates and blocks.
    draw(
        &mut file,
        0.5,
        "chain",
        &[[170.0, 220.0, 450.0, 220.0]],
        &[],
    );
    are(&file, &PLATE);
}

#[test]
fn what_is_not_certain_is_not_in_the_name() {
    // A notch has an edge where the first hole has its middle, so the length can belong to either.
    let mut file = plate(|d| {
        d.solid = common::lines_of(&[
            [100.0, 100.0],
            [200.0, 100.0],
            [200.0, 120.0],
            [240.0, 120.0],
            [240.0, 100.0],
            [500.0, 100.0],
            [500.0, 340.0],
            [100.0, 340.0],
        ]);
        d.sizes.extend([
            across(10.0, 200.0, 240.0, 90.0),
            down(5.0, 100.0, 120.0, 520.0),
        ]);
    });
    let mut want = PLATE.to_vec();
    want[2].1 = "width_at_left";
    want[3].1 = "width_inside";
    want.splice(
        8..8,
        [("10 mm", "width_inside_2"), ("5 mm", "height_at_top")],
    );
    are(&file, &want);
    draw(
        &mut file,
        0.5,
        "chain",
        &[[170.0, 220.0, 450.0, 220.0]],
        &[],
    );
    are(&file, &want);
}

#[test]
fn a_typed_name_wins() {
    let mut file = plate(|_| {});
    set(&mut file["dimensions"][4], json!({"name": "edge to hole"}));
    let mut want = PLATE;
    want[2].1 = "edge_to_hole";
    are(&file, &want);
}

#[test]
fn a_turned_part_has_lengths_along_it() {
    let mut file = shaft();
    are(&file, &[("60 mm", "total_length")]);
    // A neck of Ø12 x 20 at its right end.
    file["drawing"]["lines"] = json!([]);
    let outline = common::lines_of(&[
        [200.0, 250.0],
        [400.0, 250.0],
        [400.0, 270.0],
        [500.0, 270.0],
        [500.0, 330.0],
        [400.0, 330.0],
        [400.0, 350.0],
        [200.0, 350.0],
    ]);
    draw(&mut file, 1.4, "none", &outline, &[]);
    let edge = [[400.0, 270.0, 400.0, 330.0]];
    draw(&mut file, 1.4, "none", &edge, &[]);
    let neck = [[450.0, 270.0], [480.0, 300.0], [450.0, 330.0]];
    size(&mut file, "diameter", 12.0, &neck, None);
    let long = [[400.0, 390.0], [500.0, 390.0]];
    size(&mut file, "length", 20.0, &long, None);
    are(
        &file,
        &[("60 mm", "total_length"), ("20 mm", "length_at_right")],
    );
}

#[test]
fn a_parameter_that_is_in_the_design_keeps_its_name() {
    let file = plate(|_| {});
    let mut design = common::made(&file);
    let old = design.iter_mut().find(|p| p.name == "hole_1_from_left");
    old.unwrap().name = "length_3".into();
    let rows = open(&file, &design).1;
    assert!(rows[4].settled && rows[4].name == "length_3");
}

/// ci/builds.py goes by one of these names, in SolidCraft.
#[test]
fn the_example_plate_has_these_names() {
    are(
        &plate_with_lines(),
        &[
            ("14 mm", "total_depth"),
            ("48 mm", "total_height"),
            ("24 mm", "hole_2_from_bottom"),
            ("12 mm", "hole_1_from_bottom"),
            ("25 mm", "hole_2_from_left"),
            ("54 mm", "hole_1_from_left"),
            ("64 mm", "total_width"),
        ],
    );
}
