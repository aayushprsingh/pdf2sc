//! How far a middle line goes on past its round. Its dashes and the middle that it goes through say what it is, not its length
//! (#301), but for the one that can be the axis of the whole view: that one ends soon after its round. A clean picture of a drawing
//! is measured in pixels, and a finer one has more of them (#163), so there it is as many more. On a page in points it is not.
//! All drawings are made up. Provenance: original code.

mod common;

use common::depth;
use common::sheet::{Drawing, L, across, box_of, down, round};
use pdf2sc_plugin::build::look::unlike;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::read;
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// A hole from the front of a block of 80 x 40 x 30 mm, in mm: its middle from the left and from the top, how wide, how deep.
struct Hole {
    at: [f64; 2],
    wide: f64,
    deep: f64,
}

const fn hole(x: f64, y: f64, wide: f64, deep: f64) -> Hole {
    Hole {
        at: [x, y],
        wide,
        deep,
    }
}

const SMALL: [Hole; 1] = [hole(20.0, 20.0, 6.0, 30.0)];
const LARGE: [Hole; 1] = [hole(40.0, 20.0, 32.6, 30.0)];
/// The second one goes through, so that the view from the side is that of a block.
const BLIND: [Hole; 2] = [hole(20.0, 10.0, 6.0, 10.0), hole(60.0, 28.0, 8.0, 30.0)];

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
fn looks(file: &Value, holes: &[Hole]) -> Result<(), String> {
    let file = read(file.to_string().as_bytes()).ok().unwrap();
    let plan = plan_with(&file, Which::None).unwrap_or_else(|why| panic!("{why:?}"));
    let wall = |a: [f64; 2], b: [f64; 2]| ("hidden", json!({"type": "line", "a": a, "b": b}));
    let (mut rounds, mut walls) = (Vec::new(), Vec::new());
    for h in holes {
        let (r, up) = (h.wide / 2.0, 40.0 - h.at[1]);
        let arc =
            json!({"type": "arc", "center": [h.at[0], up], "radius": r, "start": 0, "sweep": TAU});
        rounds.push(("visible", arc));
        walls.extend([up - r, up + r].map(|y| wall([0.0, y], [h.deep, y])));
        if h.deep < 30.0 {
            walls.push(wall([h.deep, up - r], [h.deep, up + r]));
        }
    }
    // The sheet has the view from the side first.
    unlike(&plan.sheet, &[shot(30.0, walls), shot(80.0, rounds)])
}

/// It looks like its drawing, or a middle line has no round.
fn is_right(said: &Result<(), String>, right: bool) -> bool {
    match said {
        Ok(()) => right,
        Err(why) => !right && why.contains("a middle line where the part has no round"),
    }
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

/// The block, 3 points for a mm, seen from the front and from the right, with these middle lines.
fn block(holes: &[Hole], middles: &[L]) -> Drawing {
    let (x, y) = (200.0, 250.0);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 240.0, y + 120.0));
    d.solid.extend(box_of(500.0, y, 590.0, y + 120.0));
    d.sizes.extend([
        across(80.0, x, x + 240.0, 400.0),
        down(40.0, y, y + 120.0, 170.0),
        across(30.0, 500.0, 590.0, 400.0),
    ]);
    for h in holes {
        let (at, r) = ([x + 3.0 * h.at[0], y + 3.0 * h.at[1]], 1.5 * h.wide);
        d.arcs.push([at[0], at[1], r, 0.0, TAU]);
        let floor = 500.0 + 3.0 * h.deep;
        for off in [-r, r] {
            d.dashed.push([500.0, at[1] + off, floor, at[1] + off]);
        }
        if h.deep < 30.0 {
            d.dashed.push([floor, at[1] - r, floor, at[1] + r]);
        }
        d.sizes.extend([
            round("diameter", h.wide, at, r, [0.3, 2.4, 4.5]),
            across(h.at[0], x, at[0], 390.0),
            down(h.at[1], y, at[1], 180.0),
        ]);
    }
    d.chain.extend(middles);
    d
}

/// The block with a large hole, whose upright middle line goes `past` it, on a page with so many times more units. Farther at one
/// side: one that is even about the hole can be an arm of a long cross, which may go farther (#188).
fn block_on(unit: &str, by: f64, past: f64) -> Value {
    let middle = [320.0, 261.1 - past, 320.0, 363.3];
    let mut file = block(&LARGE, &[middle]).file();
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
fn an_axis_goes_past_its_round_by_more_pixels_on_a_finer_picture() {
    for (unit, by, past, right) in [
        ("pt", 1.0, 6.5, true),
        ("pt", 1.0, 11.0, false),
        ("px", 3.0, 6.5, true),
        ("px", 3.0, 11.0, false),
        ("pt", 3.0, 6.5, false),
    ] {
        let said = looks(&block_on(unit, by, past), &LARGE);
        assert!(
            is_right(&said, right),
            "{unit} x {by}, {past} past: {said:?}"
        );
    }
}

#[test]
fn a_long_middle_line_belongs_to_the_round_that_it_goes_through() {
    for (line, right) in [
        ([245.0, 310.0, 275.0, 310.0], true),
        ([230.0, 310.0, 290.0, 310.0], true),
        // Far to one side, as to the size at the edge.
        ([203.0, 310.0, 280.0, 310.0], true),
        ([240.0, 310.0, 420.0, 310.0], true),
        ([260.0, 253.0, 260.0, 367.0], true),
        // It ends before the middle, or runs beside it.
        ([266.0, 310.0, 330.0, 310.0], false),
        ([230.0, 313.0, 290.0, 313.0], false),
        // In the middle of the view and along all of it: that can be the axis of a round part.
        ([206.0, 310.0, 434.0, 310.0], false),
    ] {
        let said = looks(&block(&SMALL, &[line]).file(), &SMALL);
        assert!(is_right(&said, right), "{line:?}: {said:?}");
    }
}

#[test]
fn from_the_side_it_goes_on_past_the_floor_of_its_hole() {
    let (short, long) = ([501.0, 280.0, 535.0, 280.0], [501.0, 280.0, 570.0, 280.0]);
    for (line, right) in [
        (short, true),
        (long, true),
        // It touches no wall of the hole.
        ([540.0, 280.0, 580.0, 280.0], false),
    ] {
        let mut file = block(&BLIND, &[line]).file();
        depth(&mut file, "x 10 DEEP", 3);
        let said = looks(&file, &BLIND);
        assert!(is_right(&said, right), "{line:?}: {said:?}");
    }
}
