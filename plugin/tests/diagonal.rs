//! A square pattern of holes that is given by its diagonal (#201, docs/decisions/201-assumed.md). All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, Said, across, box_of, down, round};
use pdf2sc_plugin::assume::{assume, undo};
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::{File, read};

const X: f64 = 100.0;
const Y: f64 = 150.0;
const ALL: [f64; 3] = [0.3, 2.4, 4.5];
const WHOLE: f64 = std::f64::consts::TAU;
const ASLANT: &str = "a length that lies aslant";

/// A plate of 80 x 40 x 10 mm, 3 points for a mm, with a bore of 10 in its middle and four holes of 6 about it, `wide` and `high`
/// points from its middle. Their places are given only by the length from the first one to the last.
fn plate(wide: f64, high: f64) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.solid.extend(box_of(440.0, Y, 470.0, Y + 120.0));
    let bore = [X + 120.0, Y + 60.0];
    d.arcs.push([bore[0], bore[1], 15.0, 0.0, WHOLE]);
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        d.arcs
            .push([bore[0] + x * wide, bore[1] + y * high, 9.0, 0.0, WHOLE]);
    }
    for wall in [
        51.0 - high,
        69.0 - high,
        45.0,
        75.0,
        51.0 + high,
        69.0 + high,
    ] {
        d.dashed.push([440.0, Y + wall, 470.0, Y + wall]);
    }
    let first = [bore[0] - wide, bore[1] - high];
    let long = wide.hypot(high);
    // Its line runs beside the plate.
    let mark = |s: f64| {
        let [x, y] = [bore[0] + s * wide, bore[1] + s * high];
        [x + 130.0 * high / long, y - 130.0 * wide / long]
    };
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("diameter", 10.0, bore, 15.0, ALL).words("THRU"),
        round("diameter", 6.0, first, 9.0, ALL)
            .words("THRU")
            .times(4),
        across(40.0, X, bore[0], 290.0),
        down(20.0, Y, bore[1], 70.0),
        Said {
            points: vec![mark(-1.0), mark(1.0)],
            ..across((2.0 * long / 3.0 * 100.0).round() / 100.0, 0.0, 0.0, 0.0)
        },
    ]);
    d
}

fn seen(d: &Drawing) -> File {
    let mut file = read(d.file().to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

fn stop(file: &File) -> Stop {
    plan_with(file, Which::None).err().expect("a question")
}

#[test]
fn a_diagonal_gives_the_places_of_a_square_pattern_with_a_mark() {
    let mut file = seen(&plate(27.0, 27.0));
    assert_eq!(stop(&file).rule, ASLANT);
    let taken =
        assume(&mut file, true).unwrap_or_else(|stop| panic!("{} {}", stop.rule, stop.about));
    let asks: Vec<&str> = taken.iter().map(|t| t.ask.as_str()).collect();
    assert_eq!(asks, ["is it at 45 degrees?"]);
    let plan = plan_with(&file, Which::None).unwrap_or_else(|stop| panic!("{}", stop.rule));
    let told = plan.assumed.join("; ");
    assert!(
        told.contains("is drawn at 45 degrees and evenly about the round"),
        "{told}"
    );
    // 25.46 x sin 45 / 2 = 9 mm to each side of the bore, by the size itself, so that a new value moves the holes.
    let steps = serde_json::to_string(&plan.steps).unwrap();
    assert!(steps.contains("0.353553"), "{steps}");
    undo(&mut file, taken);
    assert_eq!(stop(&file).rule, ASLANT);
}

#[test]
fn without_a_yes_or_at_another_angle_it_stays_a_question() {
    let mut file = seen(&plate(27.0, 27.0));
    assert_eq!(assume(&mut file, false).err().unwrap().rule, ASLANT);
    let mut file = seen(&plate(36.0, 27.0));
    assert_eq!(assume(&mut file, true).err().unwrap().rule, ASLANT);
}

#[test]
fn a_sheet_that_is_not_to_scale_leaves_it_a_question() {
    let mut note = seen(&plate(27.0, 27.0));
    note.texts.push("DO NOT SCALE DRAWING".into());
    let why = assume(&mut note, true).err().expect("a question");
    assert_eq!(why.rule, ASLANT);
    assert!(why.about.contains("DO NOT SCALE DRAWING"), "{}", why.about);
}
