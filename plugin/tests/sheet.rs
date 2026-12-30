//! What an ordinary shop sheet has beside a plain part (#62): centering marks and a frame in the width of the outlines, sizes
//! for reference, a round without a place, threads without a drill, a section and ribs. The building of the sheet is
//! tested in SolidCraft: tools/roundtrip/test_sheet.py.
//! Provenance: original code.

mod common;

use common::{made, open};
use pdf2sc_plugin::build::sheet::Marked;
use pdf2sc_plugin::design::Parameter;
use pdf2sc_plugin::part::{self, Part};
use serde_json::{Value, json};

fn plate() -> Value {
    serde_json::from_str(include_str!(
        "../../format/examples/plate-with-lines.pdf2sc.json"
    ))
    .unwrap()
}

fn shop() -> Value {
    serde_json::from_str(include_str!("../../format/examples/shop-sheet.pdf2sc.json")).unwrap()
}

fn told(file: &Value) -> String {
    let (kept, rows) = open(file, &[]);
    part::lines(&kept, &rows).join("\n")
}

/// More lines in the width of the outlines of the plate.
fn with_edges(lines: &[[f64; 4]]) -> Value {
    let mut file = plate();
    let all = file["drawing"]["lines"].as_array_mut().unwrap();
    let edges = all.iter_mut().find(|g| g["width"] == 1.42).unwrap();
    let own = edges["lines"].as_array_mut().unwrap();
    own.extend(lines.iter().map(|l| json!(l)));
    file
}

const W: f64 = 1190.551;
const H: f64 = 841.89;

/// Four lines of 27 points that lie alone at the middles of the sides.
fn marks() -> [[f64; 4]; 4] {
    let (x, y) = (W / 2.0, H / 2.0);
    [
        [x, 14.0, x, 41.0],
        [x, H - 41.0, x, H - 14.0],
        [14.0, y, 41.0, y],
        [W - 41.0, y, W - 14.0, y],
    ]
}

/// The plate with a note about a thread at its hole of 5.5 instead of the size.
fn threaded(note: &str) -> Value {
    let mut file = plate();
    let d = &mut file["dimensions"][3];
    for (key, value) in [
        ("kind", json!("note")),
        ("about", json!("thread")),
        ("text", json!(note)),
        ("value", json!(null)),
        ("unit", json!(null)),
        ("words", json!(null)),
        ("points", json!([[829.0, 367.0]])),
    ] {
        d[key] = value;
    }
    file
}

#[test]
fn centering_marks_are_no_views_and_they_are_counted() {
    let plain = told(&plate());
    // The marks touch the frame of the example, as four thin ones of its own do, and lie alone when it is taken away.
    let mut file = with_edges(&marks());
    for (many, words, frame) in [
        (
            8,
            "of the sheet (its frame, what lies outside of it or touches it)",
            true,
        ),
        (4, "that enclose nothing, such as centering marks", false),
    ] {
        let all = file["drawing"]["lines"].as_array_mut().unwrap();
        all.retain(|g| frame || !(g["width"] == 1.98 || g["width"] == 0.99));
        let text = told(&file);
        let (first, rest) = text.split_once('\n').unwrap();
        assert!(plain.starts_with(first), "the same part: {text}");
        assert!(
            rest.starts_with(&format!("Not built: {many} lines {words}")),
            "{rest}"
        );
    }
}

#[test]
fn a_frame_with_its_marks_is_no_view() {
    let (l, t, r, b) = (28.0, 28.0, W - 28.0, H - 28.0);
    let frame = [[l, t, r, t], [r, t, r, b], [r, b, l, b], [l, b, l, t]];
    let text = told(&with_edges(&[frame, marks()].concat()));
    assert!(
        text.starts_with("Will be built: a plate of total_width"),
        "{text}"
    );
    // Its four sides, the four marks, and four thin ones of the example.
    assert!(text.contains("12 lines of the sheet (its frame"), "{text}");
}

#[test]
fn a_view_too_many_is_named_with_its_place() {
    let text = told(&with_edges(&[
        [900.0, 500.0, 1000.0, 500.0],
        [1000.0, 500.0, 1000.0, 560.0],
        [1000.0, 560.0, 900.0, 560.0],
        [900.0, 560.0, 900.0, 500.0],
    ]));
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(
        text.contains("on the sheet are 3") && text.contains("at the right"),
        "{text}"
    );
}

#[test]
fn a_size_for_reference_is_skipped_and_named() {
    let mut file = plate();
    let mut more = file["dimensions"][8].clone();
    (more["id"], more["key"]) = (json!("d11"), json!("00000000000000ff"));
    more["words"] = json!("for reference");
    // Wrong on purpose: it follows from the others, so it cannot be in the way.
    (more["text"], more["value"]) = (json!("65"), json!(65));
    file["dimensions"].as_array_mut().unwrap().push(more);
    // The words beside it say so, or a person by its role alone.
    let mut role = file.clone();
    let last = role["dimensions"]
        .as_array_mut()
        .unwrap()
        .last_mut()
        .unwrap();
    (last["words"], last["role"]) = (json!(null), json!("reference"));
    for text in [told(&file), told(&role)] {
        assert!(text.contains("total_width (64 mm)"), "{text}");
        assert!(
            text.contains("(65 mm), which the drawing has for reference only"),
            "{text}"
        );
    }
}

#[test]
fn a_length_for_reference_is_taken_only_where_no_other_size_gives_the_place() {
    let mut file = plate();
    file["dimensions"][8]["role"] = json!("reference");
    // One more that nothing goes by, and it stays aside.
    let mut more = file["dimensions"][0].clone();
    (more["id"], more["key"]) = (json!("d11"), json!("00000000000000ff"));
    more["words"] = json!("for reference");
    file["dimensions"].as_array_mut().unwrap().push(more);
    let text = told(&file);
    assert!(
        text.starts_with("Will be built")
            && text.contains("total_width (64 mm) is for reference only, and it is taken because no other size gives this place")
            && text.contains("(14 mm), which the drawing has for reference only"),
        "{text}"
    );
    // What stops the part then is said, and not the place that has its size now.
    let mut other = file.clone();
    other["dimensions"][3]["words"] = json!("THRU, M6");
    let text = told(&other);
    assert!(
        text.contains("a word beside a hole that the builder does not know"),
        "{text}"
    );
    // Nobody has confirmed it: then it is no size to build with.
    file["dimensions"][8]["confirmed"] = json!(false);
    let text = told(&file);
    assert!(text.contains("a place without a size"), "{text}");
}

#[test]
fn a_round_without_a_place_finds_the_only_one_that_it_fits() {
    let mut file = plate();
    file["dimensions"][3]["points"] = json!([]);
    let text = told(&file);
    assert!(
        text.contains("hole_1_diameter (Ø5.5 mm), through"),
        "{text}"
    );
    assert!(
        text.contains("Assumed: hole_1_diameter (Ø5.5 mm) has no place on the drawing"),
        "{text}"
    );
    // No round of the sheet is like it: a question.
    file["dimensions"][3]["text"] = json!("Ø12");
    file["dimensions"][3]["value"] = json!(12);
    let text = told(&file);
    assert!(
        text.contains("without a place on the drawing (") && text.contains("Ø12 mm"),
        "{text}"
    );
}

#[test]
fn a_thread_without_a_drill_is_a_hole_with_an_assumption_that_can_be_changed() {
    let file = threaded("M6 THRU");
    let text = told(&file);
    assert!(text.contains("for the thread M6x1, drilled: "), "{text}");
    assert!(
        text.contains("Assumed: the drill of the thread M6x1") && text.contains("5.00 mm"),
        "{text}"
    );
    let (_, rows) = open(&file, &[]);
    assert_eq!(rows[3].name, "thread_m6x1_drill");
    assert!(
        rows[3].ticked && rows[3].remark.contains("Assumed: the usual drill"),
        "{}",
        rows[3].remark
    );
    let mut design = made(&file);
    let i = design
        .iter()
        .position(|p| p.name == "thread_m6x1_drill")
        .unwrap();
    assert_eq!(design[i].expression, "5.00 mm");
    assert!(
        design[i].comment().contains("M6x1") && design[i].comment().contains("assumed"),
        "{}",
        design[i].comment()
    );
    // Another drill in the design stays, and the part is compared with it.
    let p = &design[i];
    design[i] = Parameter::new(&p.name, "5.1 mm", Some(5.1), &p.unit, p.comment(), true);
    let (kept, rows) = open(&file, &design);
    assert!(rows[3].settled && !rows[3].ticked, "{}", rows[3].remark);
    let Part::Can(plan) = &kept.part else {
        panic!("a plan")
    };
    assert_eq!(part::ready(plan, &rows), Ok(()));
    let sheet = part::sheet(&kept, plan, &design);
    let is_it = |m: &Marked| matches!(m, Marked::Round(3, r, ..) if (r - 2.55).abs() < 1e-9);
    assert!(sheet.sizes.iter().any(is_it));
}

#[test]
fn the_note_of_a_hole_with_a_size_takes_no_other_hole_in_silence() {
    // The hole of 5.5 has its size and its thread; a second one, drawn so large, has none.
    let with = |note: &str, radius: f64| {
        let mut file = threaded(note);
        let mut thread = file["dimensions"][3].clone();
        (thread["id"], thread["key"]) = (json!("d11"), json!("00000000000000ff"));
        file["dimensions"][3] = plate()["dimensions"][3].clone();
        file["dimensions"].as_array_mut().unwrap().push(thread);
        let all = file["drawing"]["lines"].as_array_mut().unwrap();
        let edges = all.iter_mut().find(|g| g["width"] == 1.42).unwrap();
        let arcs = edges["arcs"].as_array_mut().unwrap();
        arcs.push(json!([460.0, 260.0, radius, 0, std::f64::consts::TAU]));
        told(&file)
    };
    for note in ["M6 THRU", "M6 THRU TYP"] {
        let text = with(note, 14.2);
        assert!(
            text.contains("a thread that fits a hole with its size and another one that has none")
                && text.contains("hole has this thread?"),
            "{text}"
        );
    }
    // Far from M6: the note is the one of the hole with the size, and the other hole has none.
    let text = with("M6 THRU", 25.0);
    assert!(text.contains("a circle without a size"), "{text}");
}

#[test]
fn a_thread_counts_as_often_as_its_text_or_typ_says() {
    let mut file = shop();
    let all = file["dimensions"].as_array_mut().unwrap();
    let note = all.iter_mut().find(|d| d["about"] == "thread").unwrap();
    note["count"] = json!(1);
    assert!(told(&file).contains("counts for 4 holes, because the text of its note says so"));
    let mut typ = file.clone();
    for d in typ["dimensions"].as_array_mut().unwrap() {
        if d["about"] == "thread" {
            d["text"] = json!("#4-40 UNC-2B THRU TYP");
        }
    }
    let text = told(&typ);
    assert!(
        text.contains("thread_4_40_drill (Ø.0890 in) counts for 4 equal rounds"),
        "{text}"
    );
}

#[test]
fn a_hole_for_reference_keeps_its_depth() {
    let mut file = plate();
    file["dimensions"][1]["words"] = json!("for reference");
    let text = told(&file);
    assert!(
        text.starts_with("Will be built") && text.contains("(9 mm deep) deep"),
        "{text}"
    );
}

#[test]
fn a_length_for_reference_is_no_hint_for_a_hole() {
    let mut file = shop();
    let all = file["dimensions"].as_array_mut().unwrap();
    all.retain(|d| d["about"] != "thread");
    let text = told(&file);
    assert!(
        text.contains("a circle without a size") && !text.contains("only for reference"),
        "{text}"
    );
}

#[test]
fn a_drill_in_the_note_is_no_assumption_and_an_unknown_thread_is_one_question() {
    let text = told(&threaded("M6 THRU, 5.2 DRILL"));
    assert!(text.starts_with("Will be built"), "{text}");
    assert!(!text.contains("Assumed"), "{text}");
    for (note, words) in [
        ("M6x0.5 THRU", "not in the table of tap drills (\"M6x0.5\""),
        ("M6 THRU 12 DEEP", "a thread with a depth that is not clear"),
        ("M6 HELICOIL THRU", "\"HELICOIL\""),
    ] {
        let text = told(&threaded(note));
        assert!(
            text.starts_with("The part cannot be built: ") && text.contains(words),
            "{note}: {text}"
        );
    }
    let mut doubt = threaded("M6 THRU");
    doubt["dimensions"][3]["confirmed"] = json!(false);
    assert!(told(&doubt).contains("nobody has confirmed"));
}

#[test]
fn the_shop_sheet_is_a_part_with_all_that_was_taken_for_granted() {
    let text = told(&shop());
    for words in [
        "Will be built: a stepped block of total_width (5.000 in)",
        "cut to the outlines of the other views",
        "(4 times) for the thread #4-40, drilled: thread_4_40_drill (Ø.0890 in), through",
        "(Ø.406 in), through",
        "the wide end of a counterbore",
        "Assumed: ",
        "because TYP stands beside it",
        ".0890 in is the usual one for about 75 % of the thread, from public tables",
        "Not built: ",
        "which the drawing has for reference only",
        "17 lines of the sheet (its frame",
        "Press Build the part",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }
}

#[test]
fn a_gap_in_the_shop_sheet_is_one_question() {
    // The size of the slope's foot is not there: nobody knows where the ribs begin.
    let mut file = shop();
    let all = file["dimensions"].as_array_mut().unwrap();
    all.retain(|d| d["text"] != ".62");
    let text = told(&file);
    assert!(
        text.starts_with("The part cannot be built: a place without a size (the front view"),
        "{text}"
    );
    // Ø.750 without its word: two sizes in one place are not understood by themselves.
    let mut file = shop();
    let all = file["dimensions"].as_array_mut().unwrap();
    all.retain(|d| d["value"] != 0.406);
    let text = told(&file);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}
