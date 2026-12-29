//! A sheet that does not name its projection (#188): a part that is one outline drawn out straight is the same in both, so nobody is
//! asked. One that would come out mirrored in the wrong projection stays a question. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, angle, box_of, down, round, step_in_lines};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::{part, table};
use serde_json::{Value, json};
use std::f64::consts::TAU;

const ALL: [f64; 3] = [0.3, 2.4, 4.5];

fn told(d: &Drawing, projection: Value) -> String {
    let mut file = d.file();
    file["drawing"]["projection"] = projection;
    said(&file)
}

fn said(file: &Value) -> String {
    let mut kept = Kept::new(read(file.to_string().as_bytes()).ok().unwrap(), None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    part::lines(&kept, &rows).join("\n")
}

fn is_built(d: &Drawing) {
    for projection in [json!("third"), json!("first"), json!(null)] {
        let text = told(d, projection.clone());
        assert!(text.starts_with("Will be built: "), "{projection}: {text}");
    }
}

/// A hinge pin of 12 x 40 mm that stands, 3 points for a mm: its end above it.
fn pin() -> Drawing {
    let mut d = Drawing::new();
    d.arcs.push([200.0, 120.0, 18.0, 0.0, TAU]);
    d.solid.extend(box_of(182.0, 200.0, 218.0, 320.0));
    d.sizes.push(down(40.0, 200.0, 320.0, 150.0));
    d.sizes
        .push(round("diameter", 12.0, [200.0, 120.0], 18.0, ALL));
    d
}

/// A shelf plate of 80 x 40 x 10 mm, 3 points for a mm, with a hole of 6 that goes through.
fn plate() -> Drawing {
    let (x, y) = (100.0, 150.0);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 240.0, y + 120.0));
    let hole = [x + 60.0, y + 45.0];
    d.arcs.push([hole[0], hole[1], 9.0, 0.0, TAU]);
    d.solid.extend(box_of(440.0, y, 470.0, y + 120.0));
    for at in [36.0, 54.0] {
        d.dashed.push([440.0, y + at, 470.0, y + at]);
    }
    d.sizes.extend([
        across(80.0, x, x + 240.0, 300.0),
        down(40.0, y, y + 120.0, 60.0),
        round("diameter", 6.0, hole, 9.0, ALL),
        across(20.0, x, x + 60.0, 130.0),
        down(15.0, y, y + 45.0, 70.0),
        across(10.0, 440.0, 470.0, 300.0),
    ]);
    d
}

#[test]
fn a_straight_part_needs_no_projection() {
    is_built(&pin());
    is_built(&plate());
    is_built(&angle(true, &[6.0], &[34.0]));
}

/// A step that the other views show, and a plate with a step and a hole with a floor.
#[test]
fn a_part_that_can_come_out_mirrored_is_asked_about() {
    let asked = |text: String| assert!(text.contains("does not name its projection"), "{text}");
    asked(told(&step_in_lines(), json!(null)));
    let [third, first, open] = ["third", "first", ""].map(|way| {
        let mut file = common::plate_with_lines();
        file["drawing"]["projection"] = if way.is_empty() {
            json!(null)
        } else {
            json!(way)
        };
        said(&file)
    });
    assert!(third.starts_with("Will be built: "), "{third}");
    assert_ne!(third, first);
    asked(open);
}
