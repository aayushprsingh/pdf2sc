//! One note about a chamfer where more edges are drawn that large (#188, docs/decisions/201-assumed.md). All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down};
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::comment::mark;
use pdf2sc_plugin::file::{File, read};
use pdf2sc_plugin::kept::Kept;
use serde_json::{Value, json};

const X: [f64; 2] = [100.0, 370.0];
const Y: [f64; 2] = [140.0, 320.0];

/// A shelf of 90 x 60 x 12 mm, 3 points for a mm, whose corners are cut off by so many mm, in three views.
fn shelf(cut: [f64; 4], note: &'static str) -> Drawing {
    let mut d = Drawing::new();
    let ([left, right], [top, low]) = (X, Y);
    let [a, b, c, e] = cut.map(|mm| 3.0 * mm);
    d.solid.extend([
        [left + a, top, right - b, top],
        [right - b, top, right, top + b],
        [right, top + b, right, low - c],
        [right, low - c, right - c, low],
        [right - c, low, left + e, low],
        [left + e, low, left, low - e],
        [left, low - e, left, top + a],
        [left, top + a, left + a, top],
    ]);
    d.solid.extend(box_of(440.0, top, 476.0, low));
    d.solid
        .extend([top + b, low - c].map(|y| [440.0, y, 476.0, y]));
    d.solid.extend(box_of(left, 60.0, right, 96.0));
    d.solid
        .extend([left + a, right - b].map(|x| [x, 60.0, x, 96.0]));
    d.sizes.extend([
        across(90.0, left, right, 350.0),
        down(60.0, top, low, 60.0),
        across(12.0, 440.0, 476.0, 350.0),
    ]);
    d.notes.push((note, "other", [left + 8.0, top + 8.0]));
    d
}

/// The file as the importer has it: it has seen all of the sheet.
fn seen(json: &Value) -> File {
    let mut file = read(json.to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

fn even(note: &'static str) -> Value {
    shelf([4.0; 4], note).file()
}

/// Why it was not taken. The file is as it was then.
fn question(mut file: File) -> String {
    let before: Vec<f64> = file.dimensions.iter().map(|d| d.count).collect();
    let why = assume(&mut file, true).err().expect("a question");
    let after: Vec<f64> = file.dimensions.iter().map(|d| d.count).collect();
    assert_eq!(before, after);
    format!("{}: {}", why.rule, why.about)
}

#[test]
fn one_note_is_taken_for_all_edges_drawn_that_large() {
    for note in ["4 X 45°", "4 X 45° CHAMFER", "C4"] {
        let mut file = seen(&even(note));
        assert!(plan_with(&file, Which::None).is_err());
        let all = assume(&mut file, true).unwrap();
        assert_eq!((all.len(), all[0].size), (1, 3), "{note}");
        assert_eq!(
            all[0].ask,
            "is it for all 4 chamfers that are drawn this large?"
        );
        assert!(!all[0].is_new());
        let plan = plan_with(&file, Which::None).unwrap();
        assert!(plan.sizes.contains(&3));
        let kept = Kept::new(file, None);
        let comment = mark(&kept.sizes[3], &kept);
        assert!(
            comment.contains("on the drawing \"4\", 4 times"),
            "{comment}"
        );
    }
}

#[test]
fn an_edge_drawn_in_another_size_is_no_such_chamfer() {
    // Three edges have it, and the fourth has no size.
    let mut file = seen(&shelf([4.0, 4.0, 4.0, 8.0], "4 X 45°").file());
    let (all, _) = pdf2sc_plugin::assume::take_all(&mut file, true);
    assert_eq!(
        all[0].ask,
        "is it for all 3 chamfers that are drawn this large?"
    );
}

#[test]
fn a_count_on_the_sheet_is_never_changed() {
    for note in ["1X 4 X 45°", "2X 4 X 45°", "4 X 45° 3 PLACES"] {
        let why = question(seen(&even(note)));
        assert!(why.contains("and the views show 4"), "{note}: {why}");
    }
    // The reader saw it in a text beside the note.
    let mut file = seen(&even("4 X 45°"));
    file.counted.insert(3);
    let why = question(file);
    assert!(why.contains("stands how often it is there"), "{why}");
    // The person has said it.
    let mut json = even("4 X 45°");
    json["dimensions"][3]["count"] = json!(3);
    let why = question(seen(&json));
    assert!(why.contains("and the views show 4"), "{why}");
}

#[test]
fn what_speaks_against_the_lines_speaks_against_this() {
    let mut file = seen(&even("4 X 45°"));
    file.texts.push("NOT TO SCALE".into());
    let why = question(file);
    assert!(why.contains("\"NOT TO SCALE\""), "{why}");

    let mut file = seen(&even("4 X 45°"));
    file.unread = None;
    let why = question(file);
    assert!(why.contains("the file lacks the notes"), "{why}");

    // A view that is stretched along its height.
    let mut d = shelf([4.0; 4], "4 X 45°");
    d.sizes[1].value = 65.0;
    let why = question(seen(&d.file()));
    assert!(why.contains("are not drawn in one scale"), "{why}");
}

#[test]
fn a_text_about_the_same_angle_that_nobody_understood_speaks_against_it() {
    for text in ["2 x 45° both ends", "45 deg this side only"] {
        let mut file = seen(&even("4 X 45°"));
        file.texts.push(text.into());
        let why = question(file);
        assert!(why.contains("was not understood"), "{why}");
    }
    let mut d = shelf([4.0; 4], "4 X 45°");
    d.notes.push(("4 X 45° BOTTOM", "other", [200.0, 200.0]));
    let why = question(seen(&d.file()));
    assert!(why.contains("\"4 X 45° BOTTOM\""), "{why}");
    // The note itself is among the texts of the sheet, and an angle with its own lines says nothing about it.
    let mut file = seen(&even("4 X 45°"));
    file.texts.push("4 X 45°".into());
    assert_eq!(assume(&mut file, true).unwrap().len(), 1);
}

/// The shelf with a second note, whatever that one says.
fn two_notes(cut: [f64; 4], second: &'static str) -> Value {
    let mut d = shelf(cut, "4 X 45°");
    d.notes.push((second, "other", [340.0, 300.0]));
    d.file()
}

#[test]
fn two_notes_with_one_size_are_for_both_edges() {
    // The other two corners are drawn larger, and have a size of their own.
    let mut json = two_notes([4.0, 7.0, 4.0, 7.0], "4 X 45° CHAMFER");
    common::size(&mut json, "note", 0.0, &[[350.0, 150.0]], None);
    let more = json!({"text": "2X 7 X 45°", "about": "other", "value": null, "unit": null, "tolerance": null});
    common::set(&mut json["dimensions"][5], more);
    let plan = plan_with(&seen(&json), Which::None).unwrap();
    let has = |words: &str| plan.assumed.iter().any(|t| t.contains(words));
    assert!(
        has("{3} counts for the 2 slanted edges"),
        "{:?}",
        plan.assumed
    );
    assert!(has("{4} says the same as {3}"), "{:?}", plan.assumed);
    // A change of the second one changes nothing, and that is said.
    assert!(
        plan.not.iter().any(|t| t.contains("a change of {4}")),
        "{:?}",
        plan.not
    );
}

#[test]
fn two_notes_with_one_size_for_more_edges_are_a_guess() {
    let mut file = seen(&two_notes([4.0; 4], "4 X 45°"));
    let why = plan_with(&file, Which::None).err().expect("a question");
    assert!(
        why.about.contains("{3}: 2, and the views show 4"),
        "{}",
        why.about
    );
    let all = assume(&mut file, true).unwrap();
    assert_eq!((all.len(), all[0].size), (1, 3));
}

#[test]
fn a_second_note_that_counts_or_was_counted_is_a_question() {
    let why = question(seen(&two_notes([4.0; 4], "2X 4 X 45°")));
    assert!(why.contains("two notes about one chamfer"), "{why}");
    let mut json = two_notes([4.0; 4], "4 X 45°");
    json["dimensions"][3]["count"] = json!(4);
    json["dimensions"][4]["count"] = json!(2);
    let why = question(seen(&json));
    assert!(why.contains("two notes about one chamfer"), "{why}");
    // Two notes, and the person says that the first is for three.
    let mut json = two_notes([4.0, 7.0, 4.0, 7.0], "4 X 45°");
    json["dimensions"][3]["count"] = json!(3);
    let why = question(seen(&json));
    assert!(why.contains("{3}: 3, and the views show 2"), "{why}");
}
