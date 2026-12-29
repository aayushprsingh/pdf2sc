//! A thread whose drill stands neither on the drawing nor in a table of ours (#201): its drawn hole is measured after a yes, like any
//! other round without a size, and the part says so. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down};
use common::{set, size};
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::plan::{Plan, Which, plan_with};
use pdf2sc_plugin::build::thread_depth::CAN_BE_DEEPER;
use pdf2sc_plugin::build::threads::NOT_LISTED;
use pdf2sc_plugin::file::{File, Kind, read};
use pdf2sc_plugin::measured::measure;
use serde_json::json;
use std::f64::consts::TAU;

const HOLES: [[f64; 2]; 4] = [
    [160.0, 160.0],
    [440.0, 160.0],
    [160.0, 280.0],
    [440.0, 280.0],
];

/// A plate of 100 x 60 x 8 mm in one view, 4 points for a mm, with the first `n` of these holes, so many mm wide.
fn plate(n: usize, wide: f64, note: &'static str) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 500.0, 340.0));
    let hole = |[x, y]: &[f64; 2]| [*x, *y, 2.0 * wide, 0.0, TAU];
    d.arcs.extend(HOLES[..n].iter().map(hole));
    d.thin.push([100.0, 380.0, 500.0, 380.0]);
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
        across(15.0, 100.0, 160.0, 400.0),
        down(15.0, 100.0, 160.0, 30.0),
    ]);
    d.notes.push((note, "thread", [240.0, 140.0]));
    d
}

/// The file as the importer has it: it has seen all of the sheet.
fn seen(d: &Drawing) -> File {
    let mut file = d.file();
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    let mut file = read(file.to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

/// The drill that a yes gives, and the plan with it.
fn drilled(d: &Drawing) -> (f64, Plan) {
    let mut file = seen(d);
    let why = assume(&mut file, true)
        .err()
        .expect("nothing without a yes");
    assert_eq!(why.rule, NOT_LISTED);
    let all = measure(&mut file, true).map_err(|why| (why.rule, why.about));
    let all: Vec<usize> = all.unwrap().iter().map(|t| t.size).collect();
    let mut all = all.into_iter().map(|i| &file.dimensions[i]);
    let drill = all.find(|d| d.kind == Kind::Diameter).unwrap();
    assert!(drill.doubtful && all.all(|d| d.kind == Kind::Length));
    let value = drill.value.unwrap();
    assert!(assume(&mut file, true).is_ok());
    (value, plan_with(&file, Which::None).ok().unwrap())
}

fn question(d: &Drawing) -> Stop {
    let why = measure(&mut seen(d), true).err().expect("a question");
    assert_eq!(why.rule, NOT_LISTED);
    why
}

#[test]
fn a_thread_that_no_table_has_gets_its_drawn_hole() {
    // The table has no M16, and nobody says its pitch, and no #3-48.
    for (wide, note, name) in [(14.0, "M16 THRU", "M16"), (2.1, "#3-48 UNC THRU", "#3-48")] {
        let (value, plan) = drilled(&plate(1, wide, note));
        assert_eq!(value, wide);
        let will = plan.will.join("; ");
        let says = format!("for the thread {name}, drilled: ");
        assert!(will.contains(&says) && will.contains("through"), "{will}");
        let told = plan.assumed.join("; ");
        let says = format!("the drill of the thread {name}, ");
        assert!(told.contains(&says), "{told}");
        assert!(told.contains("nor a table of ours says it"), "{told}");
        // The note is no size: the measured one is.
        assert!(plan.taps.is_empty());
    }
}

#[test]
fn a_measured_drill_gets_the_depth_of_the_note() {
    let (value, plan) = drilled(&plate(1, 14.0, "M16 x 5 DEEP"));
    assert_eq!(value, 14.0);
    let will = plan.will.join("; ");
    assert!(
        will.contains("for the thread M16") && !will.contains("through"),
        "{will}"
    );
    let told = plan.assumed.join("; ");
    assert!(told.contains(CAN_BE_DEEPER), "{told}");
}

#[test]
fn one_measured_drill_is_for_all_holes_of_the_note() {
    let (value, plan) = drilled(&plate(4, 14.0, "4X M16 THRU"));
    assert_eq!(value, 14.0);
    let will = plan.will.join("; ");
    assert!(will.contains("(4 times) for the thread M16"), "{will}");
}

#[test]
fn the_outside_of_a_thread_is_no_drill() {
    let why = question(&plate(1, 16.0, "M16 THRU"));
    let says = "drawn as wide as the outside of the thread";
    assert!(why.about.contains(says), "{}", why.about);
}

#[test]
fn what_speaks_against_measuring_is_heard() {
    let says = |d: &Drawing, words: &str| {
        let about = question(d).about;
        assert!(about.contains(words), "{about}");
    };
    let mut d = plate(1, 14.0, "M16 THRU");
    d.notes.push(("DO NOT SCALE", "other", [300.0, 420.0]));
    says(&d, "on the drawing stands \"DO NOT SCALE\"");
    let mut d = plate(1, 14.0, "M16 THRU");
    d.sizes[1].value = 65.0;
    says(&d, "are not drawn in one scale");
    // Two holes and a note for one, and a hole that is no hole of this thread.
    for d in [plate(2, 14.0, "M16 THRU"), plate(1, 9.0, "M16 THRU")] {
        assert!(!question(&d).about.contains("taken from the lines"));
    }
}
