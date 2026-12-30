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
    // Three holes and a note for two, and a hole that is no hole of this thread.
    for d in [plate(3, 14.0, "2X M16 THRU"), plate(1, 9.0, "M16 THRU")] {
        assert!(!question(&d).about.contains("taken from the lines"));
    }
}

/// What the part of these equal holes says and each question that was answered by itself, after a yes to all that is missing; or
/// the last question.
fn all_of(d: &Drawing) -> Result<(String, String), String> {
    let mut file = seen(d);
    let said = |why: Stop| format!("{} ({})", why.rule, why.about);
    let mut taken = assume(&mut file, true);
    if taken.is_err() {
        measure(&mut file, true).map_err(said)?;
        taken = assume(&mut file, true);
    }
    let asks: Vec<String> = taken.map_err(said)?.into_iter().map(|t| t.ask).collect();
    let plan = plan_with(&file, Which::None).map_err(said)?;
    Ok((plan.will.join("; "), asks.join("; ")))
}

#[test]
fn a_note_without_a_count_at_equal_holes_is_for_all_of_them_and_says_so() {
    // With a drill in our table, and without one.
    for (wide, note, name) in [(5.0, "M6 THRU", "M6x1"), (14.0, "M16 THRU", "M16")] {
        let (will, asks) = all_of(&plate(4, wide, note)).unwrap();
        let says = format!("(4 times) for the thread {name}");
        assert!(will.contains(&says), "{will}");
        assert!(asks.contains("is it for all 4 equal rounds?"), "{asks}");
        // At one hole nothing is assumed about how many.
        let (_, asks) = all_of(&plate(1, wide, note)).unwrap();
        assert!(!asks.contains("equal rounds"), "{asks}");
        // A wider hole is none of them.
        let mut d = plate(3, wide, note);
        d.arcs.push([440.0, 280.0, 3.0 * wide, 0.0, TAU]);
        let (will, asks) = all_of(&d).unwrap();
        let says = format!("(3 times) for the thread {name}");
        assert!(will.contains(&says), "{will}");
        assert!(asks.contains("is it for all 3 equal rounds?"), "{asks}");
    }
}

#[test]
fn a_count_that_the_note_says_is_kept() {
    for (wide, note) in [(5.0, "1X M6 THRU"), (14.0, "1X M16 THRU")] {
        let why = all_of(&plate(4, wide, note)).unwrap_err();
        assert!(why.contains("stands how often it is there"), "{why}");
    }
    for (wide, note) in [(5.0, "2X M6 THRU"), (14.0, "2X M16 THRU")] {
        assert!(all_of(&plate(4, wide, note)).is_err(), "{note}");
    }
}

/// So many equal holes and two notes about a thread, in this order in the file.
fn two_notes(n: usize, wide: f64, notes: [&'static str; 2]) -> Drawing {
    let mut d = plate(n, wide, notes[0]);
    d.notes.push((notes[1], "thread", [360.0, 140.0]));
    d
}

#[test]
fn two_notes_that_can_be_for_the_same_equal_holes_are_a_question() {
    // Nobody can say which hole goes through. The last note has a word that the builder does not know.
    let mut taken = Vec::new();
    for (wide, one, other) in [
        (14.0, "M16 THRU", "M16 x 5 DEEP"),
        (5.0, "M6 THRU", "M6 x 5 DEEP"),
        (14.0, "M16 THRU", "M14 x 5 DEEP"),
        (14.0, "M16 THRU", "2X M16 x 5 DEEP"),
        (5.0, "M6 THRU", "M6 HELICOIL"),
        (14.0, "M16 THRU", "M16 HELICOIL"),
    ] {
        for notes in [[one, other], [other, one]] {
            if let Ok(got) = all_of(&two_notes(2, wide, notes)) {
                taken.push((notes, got));
            }
        }
    }
    assert!(taken.is_empty(), "{taken:#?}");
}

#[test]
fn a_note_with_a_hole_of_its_own_leaves_the_equal_ones_to_the_other() {
    // A hole of 5 mm can be the drill of M6 and the outside of M5. The one of 4.2 mm is only for M5.
    for notes in [["M6 THRU", "M5 THRU"], ["M5 THRU", "M6 THRU"]] {
        let mut d = two_notes(3, 5.0, notes);
        d.arcs.push([440.0, 280.0, 2.0 * 4.2, 0.0, TAU]);
        let (will, asks) = all_of(&d).unwrap();
        for says in ["(3 times) for the thread M6x1", "for the thread M5x0.8"] {
            assert!(will.contains(says), "{will}");
        }
        assert!(asks.contains("is it for all 3 equal rounds?"), "{asks}");
    }
}

#[test]
fn two_notes_for_one_hole_leave_no_equal_ones_to_a_third() {
    // The two of 14.5 mm can be for M18 and for M16, the one of 12.5 mm only for M16: one note of M16 is for the others.
    let (one, two, three) = ("M18 THRU", "M16 THRU", "M16 x 5 DEEP");
    for notes in [[one, two, three], [two, three, one], [two, one, three]] {
        let mut d = two_notes(2, 14.5, [notes[0], notes[1]]);
        d.notes.push((notes[2], "thread", [300.0, 420.0]));
        d.arcs.push([440.0, 280.0, 2.0 * 12.5, 0.0, TAU]);
        let got = all_of(&d);
        assert!(got.is_err(), "{notes:?}: {got:?}");
    }
}
