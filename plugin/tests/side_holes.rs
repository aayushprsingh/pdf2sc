//! A threaded or round hole seen only from the side (#105): two dashed lines in each of two views, evenly about one
//! middle, with a thread note or diameter at it, and its place from sizes or as a question. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use common::{after, asked, built, set, told};
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::look::unlike;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::build::rounded::rounded;
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::{part, table};
use serde_json::{Value, json};
use std::f64::consts::TAU;

fn slanted(radii: &[f64], note: Option<&str>, placed: bool) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend([
        [130.0, 150.0, 220.0, 150.0],
        [220.0, 150.0, 220.0, 210.0],
        [220.0, 210.0, 100.0, 210.0],
        [100.0, 210.0, 130.0, 150.0],
    ]);
    d.solid.extend(box_of(440.0, 150.0, 470.0, 210.0));
    for &r in radii {
        d.dashed
            .extend([-r, r].map(|o| [175.0 + o, 150.0, 175.0 + o, 210.0]));
        d.dashed
            .extend([-r, r].map(|o| [455.0 + o, 150.0, 455.0 + o, 210.0]));
    }
    d.sizes.extend([
        across(40.0, 100.0, 220.0, 300.0),
        across(30.0, 130.0, 220.0, 280.0),
        down(20.0, 150.0, 210.0, 80.0),
        across(10.0, 440.0, 470.0, 300.0),
    ]);
    if placed {
        d.sizes.extend([
            across(25.0, 100.0, 175.0, 130.0),
            across(5.0, 440.0, 455.0, 130.0),
        ]);
    }
    if let Some(text) = note {
        d.notes.push((
            Box::leak(text.to_string().into_boxed_str()),
            "thread",
            [175.0, 150.0],
        ));
    }
    d
}

#[test]
fn a_threaded_hole_seen_only_from_the_side_is_built_when_placed() {
    for radii in [&[7.5][..], &[9.0][..], &[7.5, 9.0][..]] {
        let file = slanted(radii, Some("M6 THRU"), true).file();
        built(
            &file,
            "hole 1 for the thread M6x1, drilled: thread_m6x1_drill (Ø5.00 mm), through",
        );
        assert!(
            after(&told(&file), "Assumed: ").contains("the drill of the thread M6x1"),
            "{radii:?}"
        );
    }
}

#[test]
fn a_thread_note_with_a_leader_belongs_to_the_side_hole() {
    let mut d = slanted(&[7.5], None, true);
    d.thin
        .extend([[175.0, 150.0, 195.0, 120.0], [195.0, 120.0, 225.0, 120.0]]);
    d.notes.push(("M6 THRU", "thread", [210.0, 118.0]));
    built(&d.file(), "hole 1 for the thread M6x1, drilled");
}

#[test]
fn a_thread_note_without_thru_goes_through_when_both_views_show_its_walls() {
    let file = slanted(&[7.5], Some("M6"), true).file();
    built(
        &file,
        "hole 1 for the thread M6x1, drilled: thread_m6x1_drill (Ø5.00 mm), through",
    );
    assert!(
        after(&told(&file), "Assumed: ").contains("show its walls from face to face"),
        "{}",
        told(&file)
    );
}

#[test]
fn without_place_sizes_it_is_a_question_and_assume_marks_both() {
    let raw = slanted(&[7.5], Some("M6 THRU"), false).file();
    asked(&raw, "a place without a size");
    let mut parsed = read(raw.to_string().as_bytes()).ok().unwrap();
    parsed.unread = Some(Vec::new());
    assert_eq!(assume(&mut parsed, true).expect("assumed places").len(), 2);
    let mut kept = Kept::new(parsed, None);
    table::start(&mut kept, &[]);
    let text = part::lines(&kept, &table::rows(&kept, &[])).join("\n");
    assert!(
        text.starts_with("Will be built: ") && text.contains("hole 1 for the thread M6x1, drilled"),
        "{text}"
    );
}

#[test]
fn a_side_thread_works_even_with_a_circle_hole_on_the_sheet() {
    let mut d = slanted(&[7.5], Some("M6 THRU"), true);
    d.arcs.push([195.0, 180.0, 12.0, 0.0, TAU]);
    d.dashed
        .extend([168.0, 192.0].map(|y| [440.0, y, 470.0, y]));
    d.sizes.extend([
        across(31.6667, 100.0, 195.0, 115.0),
        down(10.0, 150.0, 180.0, 355.0),
        round("diameter", 8.0, [195.0, 180.0], 12.0, [0.3, 2.4, 4.5]).words("THRU"),
    ]);
    let file = d.file();
    built(&file, "hole 1: hole_1_diameter (Ø8 mm), through");
    built(&file, "hole 2 for the thread M6x1, drilled");
}

#[test]
fn a_side_hole_nearly_in_line_with_a_circle_has_a_place_of_its_own() {
    // One size leads to the side hole, and the circle stands so many points beside it (#78).
    let beside = |off: f64| {
        let (mut d, x) = (slanted(&[7.5], Some("M6 THRU"), true), 175.0 + off);
        d.arcs.push([x, 180.0, 12.0, 0.0, TAU]);
        let walls = [168.0, 192.0].map(|y| [440.0, y, 470.0, y]);
        d.dashed.extend(walls);
        let own = round("diameter", 8.0, [x, 180.0], 12.0, [0.3, 2.4, 4.5]);
        d.sizes
            .extend([down(10.0, 150.0, 180.0, 355.0), own.words("THRU")]);
        d.file()
    };
    built(&beside(0.0), "hole 2 for the thread M6x1, drilled");
    asked(&beside(0.3), "two places that are drawn too close");
}

#[test]
fn equal_side_holes_require_a_count_or_separate_notes() {
    let mut d = slanted(&[7.5], Some("M6 THRU"), true);
    d.dashed
        .extend([-7.5, 7.5].map(|o| [145.0 + o, 150.0, 145.0 + o, 210.0]));
    d.sizes.push(across(15.0, 100.0, 145.0, 115.0));
    asked(&d.file(), "a size at one of several equal rounds");

    let mut counted = d.clone();
    counted.notes[0].0 = "2X M6 THRU";
    built(&counted.file(), "hole 1 (2 times) for the thread M6x1");

    d.notes.push(("M6 THRU", "thread", [145.0, 150.0]));
    let file = d.file();
    built(&file, "hole 1 for the thread M6x1, drilled");
    built(&file, "hole 2 for the thread M6x1, drilled");
}

#[test]
fn a_two_by_two_grid_of_side_holes_is_ambiguous_for_two_but_clear_for_four() {
    let mut d = slanted(&[7.5], Some("2X M6 THRU"), true);
    d.solid.splice(4..8, box_of(440.0, 150.0, 500.0, 210.0));
    d.sizes[3] = across(20.0, 440.0, 500.0, 300.0);
    d.dashed
        .extend([-7.5, 7.5].map(|o| [145.0 + o, 150.0, 145.0 + o, 210.0]));
    d.dashed
        .extend([-7.5, 7.5].map(|o| [485.0 + o, 150.0, 485.0 + o, 210.0]));
    d.sizes.extend([
        across(15.0, 100.0, 145.0, 115.0),
        across(15.0, 440.0, 485.0, 115.0),
    ]);
    asked(&d.file(), "a size that fits more than one group");
    d.notes[0].0 = "4X M6 THRU";
    built(&d.file(), "hole 1 (4 times) for the thread M6x1");
}

#[test]
fn a_diameter_without_a_thread_also_builds_a_side_hole() {
    let mut d = slanted(&[7.5], None, true);
    d.sizes
        .push(round("diameter", 5.0, [175.0, 180.0], 7.5, [0.3, 2.4, 4.5]).words("THRU"));
    built(&d.file(), "hole 1: hole_1_diameter (Ø5 mm), through");
}

#[test]
fn a_horizontal_side_hole_in_front_and_above_is_built() {
    let mut d = Drawing::new();
    d.solid.extend([
        [120.0, 150.0, 220.0, 150.0],
        [220.0, 150.0, 220.0, 210.0],
        [220.0, 210.0, 100.0, 210.0],
        [100.0, 210.0, 120.0, 150.0],
    ]);
    d.solid.extend(box_of(100.0, 60.0, 220.0, 90.0));
    d.solid.push([120.0, 60.0, 120.0, 90.0]);
    d.dashed.extend([
        [110.0, 172.5, 220.0, 172.5],
        [105.0, 187.5, 220.0, 187.5],
        [100.0, 67.5, 220.0, 67.5],
        [100.0, 82.5, 220.0, 82.5],
    ]);
    d.sizes.extend([
        across(40.0, 100.0, 220.0, 300.0),
        across(33.3333, 120.0, 220.0, 280.0),
        down(20.0, 150.0, 210.0, 80.0),
        down(10.0, 60.0, 90.0, 80.0),
        down(10.0, 150.0, 180.0, 250.0),
        down(5.0, 60.0, 75.0, 250.0),
    ]);
    d.notes.push(("M6 THRU", "thread", [220.0, 180.0]));
    built(&d.file(), "hole 1 for the thread M6x1, drilled");
}

#[test]
fn side_only_errors_are_clear() {
    let mut one_view = slanted(&[7.5], Some("M6 THRU"), true);
    one_view.dashed.truncate(2);
    asked(&one_view.file(), "a hole that is seen only from the side");
    // Its walls go from face to face, also when the hole has a size of its own.
    for (note, sized) in [
        ("M6 12 DEEP", false),
        ("M6 12 DEEP", true),
        ("M6 12 DEEP, DRILL 15 DEEP", true),
    ] {
        let mut d = slanted(&[7.5], Some(note), true);
        let size = round("diameter", 5.0, [175.0, 180.0], 7.5, [0.3, 2.4, 4.5]);
        d.sizes.extend(sized.then(|| size.words("THRU")));
        asked(&d.file(), "a thread with a depth that is not clear");
    }
    let through = slanted(&[7.5], Some("M6 12 DEEP, DRILL THRU"), true);
    built(&through.file(), "thread_m6x1_drill (Ø5.00 mm), through");
    let mut unconfirmed = slanted(&[7.5], Some("M6 THRU"), true).file();
    let last = unconfirmed["dimensions"].as_array().unwrap().len() - 1;
    set(
        &mut unconfirmed["dimensions"][last],
        json!({"confirmed": false}),
    );
    asked(&unconfirmed, "a size that nobody has confirmed");
}

/// The part with a side hole that is drawn 5.5 mm wide, and a hole of 5 mm that the front view shows, with its size.
fn beside_a_sized_hole() -> Drawing {
    let mut d = slanted(&[8.25], None, true);
    d.arcs.push([200.0, 180.0, 7.5, 0.0, TAU]);
    d.dashed
        .extend([172.5, 187.5].map(|y| [440.0, y, 470.0, y]));
    d.sizes.extend([
        across(33.3333, 100.0, 200.0, 115.0),
        down(10.0, 150.0, 180.0, 355.0),
        round("diameter", 5.0, [200.0, 180.0], 7.5, [0.3, 2.4, 4.5]).words("THRU"),
    ]);
    d
}

#[test]
fn a_note_that_can_be_the_one_of_a_hole_with_its_size_is_a_question() {
    let either = "a thread that fits a hole with its size and another one that has none";
    let mut led = beside_a_sized_hole();
    led.thin.push([200.0, 187.5, 230.0, 235.0]);
    led.notes.push(("M6 THRU", "thread", [240.0, 237.0]));
    asked(&led.file(), either);
    let mut alone = beside_a_sized_hole();
    alone.notes.push(("M6 THRU", "thread", [330.0, 100.0]));
    asked(&alone.file(), either);
    // At the side hole it is clear.
    let mut there = beside_a_sized_hole();
    there.notes.push(("M6 THRU", "thread", [175.0, 150.0]));
    built(&there.file(), "for the thread M6x1, drilled");
}

#[test]
fn a_note_at_the_walls_of_a_circle_does_not_drill_a_side_hole() {
    // Ø5 counts for two circles and the note for one, so it is not the one of their size. It is none of the side hole either.
    let mut d = beside_a_sized_hole();
    d.arcs.push([140.0, 180.0, 7.5, 0.0, TAU]);
    d.sizes.push(across(13.3333, 100.0, 140.0, 100.0));
    let size = d.sizes.iter().position(|s| s.kind == "diameter").unwrap();
    d.sizes[size] = d.sizes[size].clone().times(2);
    d.notes.push(("M6 THRU", "thread", [470.0, 180.0]));
    asked(
        &d.file(),
        "dashed lines that no round and no outline explains",
    );
}

#[test]
fn what_only_its_size_gives_to_a_side_hole_is_said() {
    let words = "belongs to the only hole without a size that it fits, seen only from the side";
    let said = |d: &Drawing| after(&told(&d.file()), "Assumed: ").to_string();
    let mut note = slanted(&[7.5], None, true);
    note.notes.push(("M6 THRU", "thread", [330.0, 100.0]));
    built(&note.file(), "hole 1 for the thread M6x1, drilled");
    assert!(said(&note).contains(words), "{}", said(&note));
    note.notes[0].2 = [175.0, 150.0];
    assert!(!said(&note).contains(words), "{}", said(&note));

    let mut size = slanted(&[7.5], None, true);
    size.sizes
        .push(round("diameter", 5.0, [0.0, 0.0], 0.0, [0.0; 3]).words("THRU"));
    let last = size.sizes.len() - 1;
    size.sizes[last].points.clear();
    built(&size.file(), "hole 1: hole_1_diameter (Ø5 mm), through");
    assert!(said(&size).contains(words), "{}", said(&size));
}

#[test]
fn typ_for_several_side_holes_is_said() {
    let mut d = slanted(&[7.5], Some("M6 THRU TYP"), true);
    d.dashed
        .extend([-7.5, 7.5].map(|o| [145.0 + o, 150.0, 145.0 + o, 210.0]));
    d.sizes.push(across(15.0, 100.0, 145.0, 115.0));
    let by_typ = "counts for 2 equal rounds of its view, because TYP stands beside it";
    built(&d.file(), "hole 1 (2 times) for the thread M6x1");
    let text = told(&d.file());
    assert!(after(&text, "Assumed: ").contains(by_typ), "{text}");

    d.notes.clear();
    d.sizes
        .push(round("diameter", 5.0, [175.0, 180.0], 7.5, [0.3, 2.4, 4.5]).words("THRU TYP"));
    built(&d.file(), "hole 1 (2 times): ");
    let text = told(&d.file());
    assert!(after(&text, "Assumed: ").contains(by_typ), "{text}");
}

#[test]
fn a_thread_note_at_one_of_two_side_holes_with_sizes_drills_nothing_more() {
    let mut d = slanted(&[7.5], Some("M6 THRU"), true);
    d.dashed
        .extend([-12.0, 12.0].map(|o| [145.0 + o, 150.0, 145.0 + o, 210.0]));
    d.dashed
        .extend([-12.0, 12.0].map(|o| [455.0 + o, 150.0, 455.0 + o, 210.0]));
    let at = [0.3, 2.4, 4.5];
    d.sizes.extend([
        across(15.0, 100.0, 145.0, 115.0),
        round("diameter", 5.0, [175.0, 180.0], 7.5, at).words("THRU"),
        round("diameter", 8.0, [145.0, 180.0], 12.0, at).words("THRU"),
    ]);
    built(&d.file(), "hole 2: ");
    let text = told(&d.file());
    assert!(!text.contains("hole 3"), "{text}");
}

/// SolidCraft's answer for one view: its box, and its lines with whether they are seen and whether they are smooth.
fn shot(max: [f64; 2], lines: &[([f64; 4], bool, bool)]) -> Value {
    let one = |([x, y, u, v], seen, smooth): &([f64; 4], bool, bool)| {
        let kind = if *seen { "visible" } else { "hidden" };
        let path = json!([{"type": "line", "a": [x, y], "b": [u, v]}]);
        json!({"source": {"tangent": smooth}, "pieces": [{"visibility": kind, "path": path}]})
    };
    let lines: Vec<Value> = lines.iter().map(one).collect();
    json!({"boundary_mm": {"min": [0, 0], "max": max}, "lines": lines})
}

/// A length to the middle of a hole that is seen only from the side is not compared with an edge beside that middle (#188).
#[test]
fn a_length_to_the_middle_of_a_side_hole_is_not_called_rounded() {
    let mut d = slanted(&[7.5], Some("M6 THRU"), true);
    for wall in &mut d.dashed[..2] {
        wall[0] -= 1.5;
        wall[2] -= 1.5;
    }
    d.sizes[4] = across(24.5, 100.0, 173.5, 130.0);
    let file = read(d.file().to_string().as_bytes()).ok().unwrap();
    let plan = plan_with(&file, Which::None).ok().unwrap();
    // `middle`: that of the built hole. A smooth edge, which no sheet has to show, is 0.2 mm beside it.
    let shots = |middle: f64| {
        let front = [
            ([0.0, 0.0, 40.0, 0.0], true, false),
            ([40.0, 0.0, 40.0, 20.0], true, false),
            ([40.0, 20.0, 10.0, 20.0], true, false),
            ([10.0, 20.0, 0.0, 0.0], true, false),
            ([middle - 2.5, 0.0, middle - 2.5, 20.0], false, false),
            ([middle + 2.5, 0.0, middle + 2.5, 20.0], false, false),
            ([24.7, 0.0, 24.7, 20.0], false, true),
        ];
        let side = [
            ([0.0, 0.0, 10.0, 0.0], true, false),
            ([10.0, 0.0, 10.0, 20.0], true, false),
            ([10.0, 20.0, 0.0, 20.0], true, false),
            ([0.0, 20.0, 0.0, 0.0], true, false),
            ([2.5, 0.0, 2.5, 20.0], false, false),
            ([7.5, 0.0, 7.5, 20.0], false, false),
        ];
        [shot([40.0, 20.0], &front), shot([10.0, 20.0], &side)]
    };
    assert_eq!(unlike(&plan.sheet, &shots(24.5)), Ok(()));
    assert_eq!(rounded(&plan.sheet, &shots(24.5)), []);
    // 0.03 mm beside it the number can be rounded, and the length on the part is that to the middle.
    let off = rounded(&plan.sheet, &shots(24.47));
    assert!(
        matches!(off[..], [(4, its)] if (its - 24.47).abs() < 1e-9),
        "{off:?}"
    );
}
