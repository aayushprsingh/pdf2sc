//! A clean picture of a drawing is measured in pixels, and a finer one has more of them (#163): a middle line goes on past its
//! round by as many more. On a page in points it may not. All drawings are made up. Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_plugin::build::look::unlike;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::read;
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// SolidCraft's answer for one view of the block: its box and what is in it, in mm.
fn shot(wide: f64, more: Vec<(&str, Value)>) -> Value {
    let line = |a: [f64; 2], b: [f64; 2]| json!({"type": "line", "a": a, "b": b});
    let at = [[0.0, 0.0], [wide, 0.0], [wide, 40.0], [0.0, 40.0]];
    let sides = (0..4).map(|i| ("visible", line(at[i], at[(i + 1) % 4])));
    let one = |(seen, step): (&str, Value)| json!({"source": {"tangent": false}, "pieces": [{"visibility": seen, "path": [step]}]});
    let lines: Vec<Value> = sides.chain(more).map(one).collect();
    json!({"boundary_mm": {"min": [0, 0], "max": [wide, 40]}, "lines": lines})
}

/// Whether the finished block is what its drawing shows.
fn looks(file: &Value) -> Result<(), String> {
    let file = read(file.to_string().as_bytes()).ok().unwrap();
    let plan = plan_with(&file, Which::None).ok().unwrap();
    let hole = json!({"type": "arc", "center": [20, 20], "radius": 3, "start": 0, "sweep": TAU});
    let wall = |y: f64| json!({"type": "line", "a": [0.0, y], "b": [30.0, y]});
    let front = shot(80.0, vec![("visible", hole)]);
    let right = shot(30.0, vec![("hidden", wall(17.0)), ("hidden", wall(23.0))]);
    // The sheet has the view from the side first.
    unlike(&plan.sheet, &[right, front])
}

fn times(value: &mut Value, by: f64, most: usize) {
    if let Some(list) = value.as_array_mut() {
        for v in list.iter_mut().take(most) {
            times(v, by, usize::MAX);
        }
    } else if let Some(n) = value.as_f64() {
        *value = json!(n * by);
    }
}

/// A block of 80 x 40 x 30 mm, 3 points for a mm, with a hole of 6 from the front, seen from the front and from the right.
fn block() -> Drawing {
    let (x, y) = (200.0, 250.0);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 240.0, y + 120.0));
    d.solid.extend(box_of(500.0, y, 590.0, y + 120.0));
    let hole = [x + 60.0, y + 60.0];
    d.arcs.push([hole[0], hole[1], 9.0, 0.0, TAU]);
    for off in [-9.0, 9.0] {
        d.dashed.push([500.0, hole[1] + off, 590.0, hole[1] + off]);
    }
    d.sizes.extend([
        across(80.0, x, x + 240.0, 400.0),
        down(40.0, y, y + 120.0, 170.0),
        round("diameter", 6.0, hole, 9.0, [0.3, 2.4, 4.5]),
        across(20.0, x, x + 60.0, 390.0),
        down(20.0, y, y + 60.0, 180.0),
        across(30.0, 500.0, 590.0, 400.0),
    ]);
    d
}

/// The block with a middle line that goes `past` its hole, on a page with so many times more units. At one side only: one that is
/// even about the hole can be an arm of a long cross, which may go farther (#188).
fn block_on(unit: &str, by: f64, past: f64) -> Value {
    let mut d = block();
    d.chain.push([251.0 - past, 310.0, 269.0, 310.0]);
    let mut file = d.file();
    let drawing = &mut file["drawing"];
    drawing["page"]["unit"] = json!(unit);
    for side in ["width", "height"] {
        times(&mut drawing["page"][side], by, 0);
    }
    for end in ["from", "to"] {
        times(&mut drawing["scale"][end], by, 2);
    }
    for kind in drawing["lines"].as_array_mut().unwrap() {
        times(&mut kind["lines"], by, usize::MAX);
        for arc in kind["arcs"].as_array_mut().unwrap() {
            times(arc, by, 3); // its angles stay
        }
    }
    for size in file["dimensions"].as_array_mut().unwrap() {
        times(&mut size["points"], by, usize::MAX);
    }
    file
}

#[test]
fn a_middle_line_goes_past_its_round_by_more_pixels_on_a_finer_picture() {
    for (unit, by, past, right) in [
        ("pt", 1.0, 6.0, true),
        ("pt", 1.0, 12.0, false),
        ("px", 3.0, 6.0, true),
        ("px", 3.0, 12.0, false),
        ("pt", 3.0, 6.0, false),
    ] {
        let said = looks(&block_on(unit, by, past));
        assert_eq!(said.is_ok(), right, "{unit} x {by}, {past} past: {said:?}");
    }
}
