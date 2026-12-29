//! Where a round meets a slanted side with a bend, one place of the corner is enough: the other one follows from the round, and is
//! not measured beside it. And a bend so slight that SolidCraft's picture leaves its edge out is no reason to refuse the part (#201).
//! All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_plugin::assume::{Taken, assume};
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::look::unlike;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::{File, read};
use serde_json::{Value, json};
use std::f64::consts::{PI, TAU};

const X: f64 = 100.0;
const Y: f64 = 150.0;
const SIDE: f64 = 440.0;
const ALL: [f64; 3] = [0.3, 2.4, 4.5];
/// mm: how far the corners are from the middle of the round of 10 mm, along the paper's x and y.
const OFF: f64 = 7.071_067_811_865_476;

/// A plate of 76 x 40 x 8 mm, 3 points for a mm. Its foot is 76 wide, and its slanted sides end at a round of 10 mm in the middle of
/// its top, with a bend of 5 degrees. Nothing says where they end.
fn tongue() -> Drawing {
    let at = |x: f64, y: f64| [X + 3.0 * x, Y + 3.0 * y];
    let line = |a: [f64; 2], b: [f64; 2]| [a[0], a[1], b[0], b[1]];
    let (left, right) = (at(38.0 - OFF, 10.0 - OFF), at(38.0 + OFF, 10.0 - OFF));
    let mut d = Drawing::new();
    d.solid.extend([
        line(right, at(76.0, 40.0)),
        line(at(76.0, 40.0), at(0.0, 40.0)),
        line(at(0.0, 40.0), left),
    ]);
    let [x, y] = at(38.0, 10.0);
    d.arcs.push([x, y, 30.0, 1.25 * PI, 0.5 * PI]);
    d.solid.extend(box_of(SIDE, Y, SIDE + 24.0, Y + 120.0));
    d.solid.push([SIDE, left[1], SIDE + 24.0, left[1]]);
    d.sizes.extend([
        across(76.0, X, X + 228.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        across(8.0, SIDE, SIDE + 24.0, 300.0),
        round("radius", 10.0, [x, y], 30.0, [3.95, 4.7, 5.45]),
        across(38.0, X, X + 114.0, 290.0),
    ]);
    d
}

/// The same with a hole of 4 mm there, with its size and without a place.
fn hole(d: &mut Drawing, x: f64, y: f64) {
    let [x, y] = [X + 3.0 * x, Y + 3.0 * y];
    d.arcs.push([x, y, 6.0, 0.0, TAU]);
    for wall in [y - 6.0, y + 6.0] {
        d.dashed.push([SIDE, wall, SIDE + 24.0, wall]);
    }
    d.sizes.push(round("diameter", 4.0, [x, y], 6.0, ALL));
}

fn taken(d: &Drawing) -> Result<(File, Vec<Taken>), Stop> {
    let mut file = read(d.file().to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    let taken = assume(&mut file, true)?;
    assert!(plan_with(&file, Which::None).is_ok());
    Ok((file, taken))
}

fn values((file, taken): (File, Vec<Taken>)) -> Vec<f64> {
    let value = |t: &Taken| file.dimensions[t.size].value.unwrap();
    taken.iter().map(value).collect()
}

#[test]
fn one_measured_place_is_enough_for_a_corner_on_a_round() {
    // The lines measure 2.93 ± 0.09 mm from the top to both corners. How far they are apart follows; measured too, they would lie
    // beside the round.
    let all = values(taken(&tongue()).ok().unwrap());
    let [one] = all[..] else { panic!("{all:?}") };
    assert!((one - 2.93).abs() < 0.09, "{one}");
}

#[test]
fn a_corner_between_two_measured_places_lies_on_its_round() {
    // One hole is as high as the corners, and one as far to the right as the right one: both ways are measured for them.
    let mut d = tongue();
    hole(&mut d, 38.0, 10.0 - OFF + 0.05);
    hole(&mut d, 38.0 + OFF, 30.0);
    let all = values(taken(&d).ok().unwrap());
    assert_eq!(all.len(), 3, "{all:?}");
}

#[test]
fn a_corner_is_measured_the_way_that_moves_it_least() {
    // The round of 10 mm ends 1.4 mm below its middle. A slip along x would move that corner seven times as far along y, and x is
    // measured before it, for a notch in the upper edge that ends just above it.
    let at = |x: f64, y: f64| [X + 3.0 * x, Y + 3.0 * y];
    let turn = 8.0_f64.to_radians();
    let (x, y) = (38.0 + 10.0 * turn.cos(), 30.0 + 10.0 * turn.sin());
    let mut d = tongue();
    let corners = [
        [38.0, 40.0],
        [0.0, 40.0],
        [0.0, 0.0],
        [20.0, 0.0],
        [20.0, 5.0],
        [x, 5.0],
        [x, 0.0],
        [76.0, 0.0],
        [x, y],
    ];
    let ends = corners.map(|[x, y]| at(x, y));
    let step = |i: usize| [ends[i][0], ends[i][1], ends[i + 1][0], ends[i + 1][1]];
    d.solid = (0..8).map(step).collect();
    let [cx, cy] = at(38.0, 30.0);
    d.arcs = vec![[cx, cy, 30.0, turn, 0.5 * PI - turn]];
    d.solid.extend(box_of(SIDE, Y, SIDE + 24.0, Y + 120.0));
    for high in [at(x, y)[1], at(x, 5.0)[1]] {
        d.solid.push([SIDE, high, SIDE + 24.0, high]);
    }
    d.sizes[3] = round("radius", 10.0, [cx, cy], 30.0, [0.3, 0.8, 1.4]);
    let all = values(taken(&d).ok().unwrap());
    let low = 40.0 - y;
    assert!(
        all.iter().any(|v| (v - low).abs() < 0.1),
        "{all:?}, not {low}"
    );
}

#[test]
fn given_places_that_are_not_on_the_round_stay_a_question() {
    // Both places of the right corner have a size, and 8 mm beside the middle is not on the round at this height.
    let mut d = tongue();
    let (x, y) = (X + 3.0 * (38.0 + OFF), Y + 3.0 * (10.0 - OFF));
    d.sizes.push(across(8.0, X + 114.0, x, 130.0));
    d.sizes.push(down(2.929, Y, y, 70.0));
    let why = taken(&d).err().unwrap();
    assert_eq!(why.rule, "sizes that do not add up");
}

/// SolidCraft's answer for one view: its box and what is seen there, in mm.
fn shot(max: [f64; 2], seen: Vec<Value>) -> Value {
    let one = |step: Value| json!({"source": {"tangent": false}, "pieces": [{"visibility": "visible", "path": [step]}]});
    let lines: Vec<Value> = seen.into_iter().map(one).collect();
    json!({"boundary_mm": {"min": [0, 0], "max": max}, "lines": lines})
}

#[test]
fn an_edge_that_solidcraft_leaves_out_at_a_slight_bend_is_not_missed() {
    let (file, _) = taken(&tongue()).ok().unwrap();
    let plan = plan_with(&file, Which::None).ok().unwrap();
    // How high the corners are, and how far from the middle: 3 mm from the top were taken.
    let (high, off) = (37.0, 51.0_f64.sqrt());
    let line = |a: [f64; 2], b: [f64; 2]| json!({"type": "line", "a": a, "b": b});
    let from = 7.0_f64.atan2(off);
    let front = vec![
        line([0.0, 0.0], [76.0, 0.0]),
        line([76.0, 0.0], [38.0 + off, high]),
        json!({"type": "arc", "center": [38, 30], "radius": 10, "start": from, "sweep": PI - 2.0 * from}),
        line([38.0 - off, high], [0.0, 0.0]),
    ];
    // The walls are in two pieces, and nothing is said about the edge between them. `cut`: where.
    let side = |cut: f64| {
        let mut out = vec![line([0.0, 0.0], [8.0, 0.0]), line([0.0, 40.0], [8.0, 40.0])];
        for x in [0.0, 8.0] {
            out.extend([line([x, 0.0], [x, cut]), line([x, cut], [x, 40.0])]);
        }
        out
    };
    // The sheet has the view from the side first.
    let shots = |cut: f64| {
        [
            shot([8.0, 40.0], side(cut)),
            shot([76.0, 40.0], front.clone()),
        ]
    };
    assert_eq!(unlike(&plan.sheet, &shots(high)), Ok(()));
    // Without a corner of the part there the line of the drawing is one that the part does not have.
    let why = unlike(&plan.sheet, &shots(20.0)).unwrap_err();
    assert!(why.contains("has a line that the part lacks"), "{why}");
}
