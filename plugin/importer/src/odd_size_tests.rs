//! Sizes that contradict each other on a made-up sheet (#301): the one that its own lines speak against is left out, the part is
//! built from the others, and it says so. The volume is school arithmetic.
//! Provenance: original code.

use crate::answers_tests::common::sheet::{Drawing, across, angle};
use crate::answers_tests::said;
use crate::odd_size::{LEFT_OUT, without_odd};
use crate::part::Why;
use crate::sizes::Read;
use crate::tests::StandIn;
use crate::tried::{Answers, Doubt, STOP, Tried, tried};
use serde_json::{Value, json};

/// The angle of 60 x 40 x 30 mm, 6 mm thick, 3 points for a mm, in three views that fit each other.
fn good() -> Drawing {
    angle(true, &[6.0], &[34.0])
}

/// The same with one size more, from the leg to the right end: its lines are 54 mm long, and `says` stands there.
fn with_one_more(says: f64) -> Drawing {
    let mut d = good();
    d.sizes.push(across(says, 218.0, 380.0, 425.0));
    d
}

const VOLUME: f64 = (60.0 * 6.0 + 34.0 * 6.0) * 30.0;

fn bytes(d: &Drawing) -> Vec<u8> {
    let mut file = d.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
    }
    file.to_string().into_bytes()
}

fn read(d: &Drawing) -> Read {
    let mut file = pdf2sc_plugin::file::read(&bytes(d)).expect("a file");
    file.unread = Some(Vec::new());
    Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    }
}

fn made(d: &Drawing, doubt: Doubt) -> Result<Tried, Why> {
    let answers = Answers {
        thickness: None,
        doubt,
    };
    tried(read(d), answers, &[]).1
}

fn is_about(got: f64, right: f64) {
    assert!((got / right - 1.0).abs() < 1e-3, "{got}, not {right}");
}

#[test]
fn sizes_that_add_up_are_left_as_they_are() {
    assert!(without_odd(&read(&good())).is_none());
    assert!(without_odd(&read(&with_one_more(54.0))).is_none());
    let tried = made(&with_one_more(54.0), Doubt::Build).expect("a part");
    assert_eq!(tried.guesses.steps, 0);
    is_about(tried.built.solid.volume(), VOLUME);
}

#[test]
fn the_size_that_its_own_lines_speak_against_is_left_out_and_the_part_is_built() {
    let d = with_one_more(50.0);
    let tried = made(&d, Doubt::Build).expect("a part");
    is_about(tried.built.solid.volume(), VOLUME);
    assert_eq!(tried.guesses.steps, 1);
    assert!(tried.guesses.of_the_sheet);
    let read = without_odd(&read(&d)).expect("one size is off");
    let [row, more] = read.about.last().expect("a row");
    assert_eq!(row, &format!("{LEFT_OUT}: 50 mm"));
    assert!(more.contains("its own lines measure 54 mm"), "{more}");
    // The sizes that it contradicted say "check this": the whole length and the leg.
    let marked: Vec<usize> = read.doubts.keys().copied().collect();
    assert_eq!(marked, [0, 2]);
}

#[test]
fn the_report_and_the_name_of_the_design_say_it() {
    let d = with_one_more(50.0);
    let solid = made(&d, Doubt::Build).expect("a part").built.solid;
    let mut host = StandIn::new(&solid);
    let out = crate::saved::open(&bytes(&d), "{}", &mut host).expect("opened");
    let (design, _, rows): (Value, String, Vec<String>) = said(&out.design, &out.report);
    let name = design["name"].as_str().unwrap_or_default();
    assert!(name.starts_with("CHECK: "), "{name}");
    let row = format!("{LEFT_OUT}: 50 mm");
    assert!(rows.contains(&row), "{rows:?}");
}

#[test]
fn stop_and_tell_me_builds_nothing_and_names_the_sizes() {
    let why = made(&with_one_more(50.0), Doubt::Stop)
        .err()
        .expect("no part");
    assert_eq!(why.rule, "sizes that do not add up");
    let options = json!({"if_missing": STOP}).to_string();
    let out = crate::saved::open(
        &bytes(&with_one_more(50.0)),
        &options,
        &mut StandIn::default(),
    );
    let (design, _, _) = said(
        &out.as_ref().expect("opened").design,
        &out.as_ref().expect("opened").report,
    );
    assert!(
        design["features"]
            .as_array()
            .is_none_or(|all| all.iter().all(|f| f["type"] != "extrude"))
    );
}

#[test]
fn two_sizes_that_their_lines_speak_against_stay_a_question() {
    // The leg says 9 where 6 is drawn, and the rest says 50 where 54 is drawn: nothing says which one a person meant to change.
    let mut d = with_one_more(50.0);
    d.sizes[2].value = 9.0;
    assert!(without_odd(&read(&d)).is_none());
    assert!(made(&d, Doubt::Build).is_err());
}
