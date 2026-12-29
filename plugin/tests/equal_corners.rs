//! One size at one of two round corners that nobody counted, in a file that rounds its places and so draws them a hair apart
//! (#127): one question, or a mark, and then one named size for both. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, Said, across, box_of, down, round};
use common::{asked, open, told};
use pdf2sc_plugin::assume::{Taken, assume};
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::{File, read};
use serde_json::{Value, json};
use std::f64::consts::FRAC_PI_2;

const X: f64 = 100.0;
const Y: f64 = 150.0;
const RIGHT: f64 = X + 240.0;
const LOW: f64 = Y + 120.0;
const ONE_OF_MORE: &str = "a size at one of several equal rounds";
const ALIKE: &str = "holds for 2 rounds that the file draws almost alike";

/// R5 at the left one of the two corners.
fn r5() -> Said {
    round("radius", 5.0, [X + 15.0, Y + 15.0], 15.0, [3.3, 3.9, 4.5])
}

/// A radius at the right one, where it is drawn this large.
fn at_right(mm: f64, r: f64) -> Said {
    round("radius", mm, [RIGHT - 15.0, Y + 15.0], r, [4.8, 5.4, 6.1])
}

/// A plate of 80 x 40 x 10 mm in three views, 3 points for a mm, with two corners of 5 mm. `drawn`: how large each is on the paper.
fn plate(drawn: [f64; 2], sizes: &[Said]) -> Drawing {
    let r = 15.0;
    let mut d = Drawing::new();
    d.solid.extend([
        [X + r, Y, RIGHT - r, Y],
        [RIGHT, Y + r, RIGHT, LOW],
        [RIGHT, LOW, X, LOW],
        [X, LOW, X, Y + r],
    ]);
    let corner = |x: f64, r: f64, turn: f64| [x, Y + 15.0, r, turn * FRAC_PI_2, FRAC_PI_2];
    d.arcs.push(corner(X + r, drawn[0], 2.0));
    d.arcs.push(corner(RIGHT - r, drawn[1], 3.0));
    d.solid.extend(box_of(440.0, Y, 470.0, LOW));
    d.solid.extend(box_of(X, 60.0, RIGHT, 90.0));
    d.sizes.extend([
        across(80.0, X, RIGHT, 300.0),
        down(40.0, Y, LOW, 60.0),
        across(10.0, 440.0, 470.0, 300.0),
    ]);
    d.sizes.extend(sizes.iter().cloned());
    d
}

/// 5 and 5.05 mm.
const APART: [f64; 2] = [15.0, 15.15];

/// The file as the importer has it: it has seen all of the sheet.
fn seen(json: &Value) -> File {
    let mut file = read(json.to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

fn taken(json: &Value) -> (File, Vec<Taken>) {
    let mut file = seen(json);
    let all = assume(&mut file, true).map_err(|why| (why.rule, why.about));
    (file, all.unwrap())
}

/// The rule and the words of the question that is left.
fn question(mut file: File) -> (String, String) {
    let why = assume(&mut file, true).err().expect("a question");
    (why.rule, why.about)
}

#[test]
fn two_corners_a_hair_apart_are_one_question() {
    let text = told(&plate(APART, &[r5()]).file());
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    for words in [
        ONE_OF_MORE,
        "2 equal rounds in the front view",
        "Do all of them have this size?",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }
    // The answer builds the part, and says that they are not drawn exactly alike.
    let text = told(&plate(APART, &[r5().times(2)]).file());
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(text.contains(ALIKE), "{text}");
}

#[test]
fn the_importer_takes_the_size_for_both_and_marks_it() {
    let (file, all) = taken(&plate(APART, &[r5()]).file());
    assert_eq!((all.len(), all[0].size), (1, 3));
    assert_eq!(all[0].ask, "is it for all 2 equal rounds?");
    assert_eq!(file.dimensions[3].count, 2.0);
    let plan = plan_with(&file, Which::None).ok().unwrap();
    assert!(plan.assumed.iter().any(|a| a.contains(ALIKE)));
}

/// Both corners go by the same parameter: no other one is there, and the steps name no number of their own.
#[test]
fn both_corners_have_one_named_size() {
    for drawn in [[15.0; 2], APART] {
        let file = plate(drawn, &[r5().times(2)]).file();
        let (_, rows) = open(&file, &[]);
        assert_eq!(rows.len(), 4);
        let (file, _) = taken(&plate(drawn, &[r5()]).file());
        let plan = plan_with(&file, Which::None).ok().unwrap();
        assert_eq!(plan.sizes.len(), 4, "{:?}", plan.sizes);
        let outline = plan.steps.iter().map(|s| s.1.to_string());
        let outline = outline.max_by_key(|t| t.matches("{3}").count()).unwrap();
        assert!(outline.matches("{3}").count() >= 2, "{outline}");
    }
}

#[test]
fn a_corner_with_another_size_keeps_it() {
    // R5 and R5.2 can be told apart on the paper.
    let far = plate([15.0, 15.6], &[r5()]).file();
    asked(&far, "a round without a size");
    assert_eq!(question(seen(&far)).0, "a round without a size");
    // Each corner has its own.
    let mut file = plate(APART, &[r5(), at_right(5.05, 15.15)]).file();
    assert_ne!(question(seen(&file)).0, ONE_OF_MORE);
    // One for reference says another one.
    file["dimensions"][4]["role"] = json!("reference");
    assert_ne!(question(seen(&file)).0, ONE_OF_MORE);
}

/// `1X R5` is for one corner. The other one has no size, and that is what is asked.
#[test]
fn a_size_that_is_said_to_be_there_once_is_not_for_both() {
    let mut json = plate(APART, &[r5()]).file();
    let mut file = seen(&json);
    file.counted.insert(3);
    assert_eq!(question(file).0, "a round without a size");
    json["dimensions"][3]["text"] = json!("1X R5");
    assert_eq!(question(seen(&json)).0, "a round without a size");
}

#[test]
fn what_speaks_against_equal_rounds_speaks_against_these_too() {
    let json = plate(APART, &[r5()]).file();
    let mut note = seen(&json);
    note.texts.push("NOT TO SCALE".into());
    let (rule, about) = question(note);
    assert_eq!(rule, ONE_OF_MORE);
    assert!(about.contains("\"NOT TO SCALE\""), "{about}");
    // A dimension line across the other corner whose number was not read.
    let mut line = seen(&json);
    let c = RIGHT - 15.0;
    line.unread = Some(vec![[[c - 15.15, 140.0], [c + 15.15, 140.0]]]);
    let (_, about) = question(line);
    assert!(about.contains("could not be read"), "{about}");
}
