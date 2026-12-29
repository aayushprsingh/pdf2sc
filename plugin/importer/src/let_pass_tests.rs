//! What the look at a finished part lets pass, and says (#188): a length that is printed rounded, one view without its hidden lines,
//! and a long cross in the middle of a hole. Beside each one that stays a refusal. The part is a made-up saddle for a pipe.
//! Original code.

use crate::answers_tests::common::sheet::{Drawing, across, box_of, down, round};
use crate::part::{Built, part};
use crate::sizes::Read;
use pdf2sc_plugin::file;
use serde_json::{Value, json};
use std::f64::consts::PI;

/// Points for a mm.
const BY: f64 = 4.0;
/// The middle of both rounds on the page: the upper edge of the front view.
const MIDDLE: [f64; 2] = [220.0, 150.0];
/// Half of the width of 60 mm, on the page.
const HALF: f64 = 30.0 * BY;
/// Where the outer round of R20 meets the flange, 10 mm below: 17.32 mm from the middle, and 12.68 from the end.
const CORNER: f64 = 17.320_508 * BY;

/// A cross about a hole, each line in three pieces, whose arms end so many points from the middle.
fn cross([x, y]: [f64; 2], arms: [f64; 2]) -> Vec<[f64; 4]> {
    let ends = [[-arms[0], -10.0], [-5.0, 5.0], [10.0, arms[1]]];
    let level = ends.map(|[a, b]| [x + a, y, x + b, y]);
    let upright = ends.map(|[a, b]| [x, y + a, x, y + b]);
    [level, upright].concat()
}

/// 60 x 20 x 16 mm. `corner`: the length to the corner that follows from R20, as it is printed. `arms`: of the crosses.
fn saddle(corner: f64, arms: [f64; 2]) -> Drawing {
    let [x, y] = MIDDLE;
    let (low, inner, thirty) = (y + 10.0 * BY, 14.0 * BY, PI / 6.0);
    let mut d = Drawing::new();
    for side in [-1.0, 1.0] {
        let at = |off: f64| x + side * off;
        d.solid.extend([
            [at(inner), y, at(HALF), y],
            [at(HALF), y, at(HALF), low],
            [at(HALF), low, at(CORNER), low],
            [at(CORNER), 300.0, at(CORNER), 364.0],
        ]);
        let hole = [at(22.0 * BY), 332.0];
        for wall in [-6.0, 6.0] {
            d.dashed.push([hole[0] + wall, y, hole[0] + wall, low]);
        }
        d.arcs.push([hole[0], hole[1], 6.0, 0.0, 2.0 * PI]);
        d.chain.extend(cross(hole, arms));
        d.sizes.push(across(
            8.0,
            hole[0].min(at(HALF)),
            hole[0].max(at(HALF)),
            375.0,
        ));
    }
    d.solid.extend(box_of(x - HALF, 300.0, x + HALF, 364.0));
    d.arcs.push([x, y, inner, 0.0, PI]);
    d.arcs.push([x, y, 20.0 * BY, thirty, PI - 2.0 * thirty]);
    d.sizes.extend([
        across(60.0, x - HALF, x + HALF, 390.0),
        across(30.0, x - HALF, x, 110.0),
        across(16.0, x - HALF, x - inner, 120.0),
        across(corner, x - HALF, x - CORNER, 130.0),
        down(10.0, y, low, 80.0),
        down(16.0, 300.0, 364.0, 60.0),
        down(8.0, 300.0, 332.0, 70.0),
        round("radius", 14.0, MIDDLE, inner, [0.5, 1.5, 2.5]),
        round("radius", 20.0, MIDDLE, 20.0 * BY, [1.0, 1.5, 2.0]),
        round(
            "diameter",
            3.0,
            [x - 22.0 * BY, 332.0],
            6.0,
            [0.3, 2.4, 4.5],
        )
        .times(2),
    ]);
    d
}

fn built(file: &Value) -> Result<Built, String> {
    let read = Read {
        file: file::read(file.to_string().as_bytes()).expect("a file"),
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
    };
    part(read).map_err(|why| format!("{}: {}", why.rule, why.about))
}

fn file_of(d: &Drawing) -> Value {
    let mut file = d.file();
    file["drawing"]["projection"] = json!("third");
    file
}

fn asked(built: &Built) -> Vec<String> {
    built.params.checks.iter().map(|c| c.row()).collect()
}

const ARMS: [f64; 2] = [24.0, 24.0];
const HIDDEN: &str = "the front view is drawn without its hidden lines";

#[test]
fn a_rounded_length_is_built_and_asked_about() {
    let right = built(&file_of(&saddle(12.7, ARMS))).expect("a part");
    let row = "Check 12.7 mm: rounded? it is 12.679 mm on the part";
    assert_eq!(asked(&right), [row]);
    let exact = built(&file_of(&saddle(12.68, ARMS))).expect("a part");
    assert_eq!(asked(&exact), [""; 0]);
    // School arithmetic: the flanges and the round below them, without the pipe and the holes.
    let area = 60.0 * 10.0 + 400.0 * PI / 3.0 - 10.0 * 300.0_f64.sqrt() - 98.0 * PI;
    let volume = 16.0 * area - 2.0 * 2.25 * PI * 10.0;
    let its = right.solid.volume();
    assert!((its / volume - 1.0).abs() < 2e-3, "{its} {volume}");
}

/// A wrong number, one with more decimals than it is right in, and one with a tolerance.
#[test]
fn a_length_that_is_more_than_rounded_is_refused() {
    let refused = |change: &dyn Fn(&mut Value), corner: f64| {
        let mut file = file_of(&saddle(corner, ARMS));
        let all = file["dimensions"].as_array_mut().expect("sizes");
        let one = all.iter_mut().find(|d| d["value"] == corner);
        change(one.expect("the size"));
        let why = built(&file).err().expect("no part");
        assert!(why.contains("does not fit the place"), "{why}");
    };
    refused(&|_| (), 12.6);
    refused(&|d| d["text"] = json!("12.70"), 12.7);
    let tight = json!({"upper": 0.01, "lower": -0.01});
    refused(&|d| d["tolerance"] = tight.clone(), 12.7);
}

#[test]
fn one_view_without_its_hidden_lines_is_named() {
    let all = saddle(12.68, ARMS);
    let out = built(&file_of(&all)).expect("a part");
    assert!(out.assumed.iter().any(|a| a == HIDDEN), "{:?}", out.assumed);
    // Both edges of the pipe are there: nothing is left out.
    let mut whole = all.clone();
    let edges = [-1.0, 1.0].map(|s| MIDDLE[0] + s * 14.0 * BY);
    whole.dashed.extend(edges.map(|x| [x, 300.0, x, 364.0]));
    let out = built(&file_of(&whole)).expect("a part");
    assert!(
        !out.assumed.iter().any(|a| a == HIDDEN),
        "{:?}",
        out.assumed
    );
    // One of two is missing: the view has hidden lines, so it has to have them all.
    let mut half = all;
    half.dashed.push([edges[0], 300.0, edges[0], 364.0]);
    let why = built(&file_of(&half)).err().expect("no part");
    assert!(why.contains("lacks a hidden line of the part"), "{why}");
}

/// Its arms go beyond what a middle line may, and have to be even.
#[test]
fn a_long_cross_belongs_to_its_hole_when_it_is_even() {
    assert!(built(&file_of(&saddle(12.68, ARMS))).is_ok());
    for arms in [[24.0, 20.0], [28.0, 28.0]] {
        let why = built(&file_of(&saddle(12.68, arms)))
            .err()
            .expect("no part");
        assert!(
            why.contains("a middle line where the part has no round"),
            "{why}"
        );
    }
}
