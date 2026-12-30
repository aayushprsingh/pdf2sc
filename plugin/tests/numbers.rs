//! Every number that the plugin takes from a text, and its unit: depths, THRU, counts, words beside a number. What is
//! not clear is never taken, and the reason names what is in the way. And the lines that the builder passes over.
//! Provenance: original code.

mod common;

use common::{made, open, set};
use pdf2sc_plugin::part::{self, Part};
use serde_json::{Value, json};

const HOLE: usize = 1; // Ø22, 9 deep
const THROUGH: usize = 3; // Ø5.5 THRU
const DEPTH: usize = 9; // x 9 DEEP, of HOLE

fn with_lines() -> Value {
    serde_json::from_str(include_str!(
        "../../format/examples/plate-with-lines.pdf2sc.json"
    ))
    .unwrap()
}

/// The example, with these fields of one of its dimensions changed.
fn with(i: usize, fields: Value) -> Value {
    let mut file = with_lines();
    set(&mut file["dimensions"][i], fields);
    file
}

fn in_inches(mut file: Value) -> Value {
    file["drawing"]["unit"] = json!("inch");
    for d in file["dimensions"].as_array_mut().unwrap() {
        if d["unit"] == json!("mm") {
            d["unit"] = json!("inch");
        }
    }
    file
}

fn told(file: &Value) -> String {
    let (kept, rows) = open(file, &[]);
    part::lines(&kept, &rows).join("\n")
}

fn refused(file: &Value, words: &[&str]) {
    let text = told(file);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    for w in words {
        assert!(text.contains(w), "{w}: {text}");
    }
}

/// The unit stands at the number: the depth is built in it, and the design keeps the text (docs/decisions/301-unit-kinds.md).
#[test]
fn a_depth_that_names_its_own_unit_is_built_in_it() {
    let mm = [
        ("x .354 IN DEEP", ".354 in"),
        ("x .354 in. DEEP", ".354 in"),
        ("x .354\" DEEP", ".354 in"),
        ("x .354\u{201d} DEEP", ".354 in"),
        ("x .354IN DEEP", ".354 in"),
        (".354 INCHES DEEP", ".354 in"),
        ("\u{21a7} .354 INCH", ".354 in"),
    ];
    let mm = mm.map(|(t, own)| (with(DEPTH, json!({"text": t})), own, 8.9916));
    let inch = ["x 9 MM DEEP", "x 9mm DEEP", "DEPTH 9 mm"];
    let inch = inch.map(|t| {
        let file = in_inches(with(DEPTH, json!({"text": t})));
        (file, "9 mm", 9.0)
    });
    for (file, own, long) in mm.iter().chain(&inch) {
        let text = &file["dimensions"][DEPTH]["text"];
        let design = made(file);
        let depth = design.iter().find(|p| p.comment().contains(": a depth, "));
        let depth = depth.unwrap();
        assert_eq!(&depth.expression, own, "{text}");
        let value = depth.value.expect("a value");
        assert!((value - long).abs() < 1e-6, "{text}: {value}");
        // The views show the hole 9 mm deep; those of the sheet in inches are 25.4 times as large.
        let told = told(file);
        let fits = file["drawing"]["unit"] == json!("mm");
        assert_eq!(told.starts_with("Will be built"), fits, "{text}: {told}");
    }
}

/// In the unit that it names it is deeper than the part is thick.
#[test]
fn a_depth_that_cannot_be_right_in_its_own_unit_is_refused() {
    refused(
        &with(DEPTH, json!({"text": "x 9 IN DEEP"})),
        &["deeper than the views show the part", "9 in deep"],
    );
}

#[test]
fn a_depth_in_the_unit_of_the_drawing_keeps_it_in_sight() {
    for (file, expression, says) in [
        (
            with(DEPTH, json!({"text": "x 9 MM DEEP"})),
            "9 mm",
            "\"9 mm\"",
        ),
        (with(DEPTH, json!({"text": "x 9 DEEP"})), "9 mm", "\"9\""),
        (
            in_inches(with(DEPTH, json!({"text": "x .50\" DP."}))),
            ".50 in",
            "\".50 in\"",
        ),
    ] {
        let design = made(&file);
        let depth = design.iter().find(|p| p.comment().contains(": a depth, "));
        let depth = depth.unwrap();
        assert_eq!(depth.expression, expression);
        assert!(depth.comment().contains(says), "{}", depth.comment());
    }
}

#[test]
fn a_depth_that_can_mean_two_things_is_no_depth() {
    // The number behind the sign of a counterbore is its diameter; 1,250 can be 1.25 or 1250.
    for text in [
        "\u{2334} 14",
        "1,250 DEEP",
        "9 MM IN DEEP",
        "9 CM DEEP",
        "9' DEEP",
        "2X 9 DEEP",
        "\u{b1}9 DEEP",
    ] {
        let file = with(DEPTH, json!({"text": text}));
        refused(&file, &["a depth that is no plain number"]);
        let (_, rows) = open(&file, &[]);
        assert!(rows[DEPTH].call.is_none(), "{text}");
    }
    assert!(told(&with(DEPTH, json!({"text": "9,0 DEEP"}))).starts_with("Will be built"));
}

#[test]
fn a_depth_that_counts_other_holes_than_its_own_is_refused() {
    refused(
        &with(DEPTH, json!({"count": 4})),
        &["how many times", "4 times"],
    );
}

#[test]
fn a_drawing_without_a_unit_is_not_taken_for_millimeters() {
    let mut file = in_inches(with_lines());
    file["drawing"]["unit"] = json!(null);
    file["drawing"]["scale"] = json!(null);
    file["drawing"]
        .as_object_mut()
        .map(|d| d.remove("unit_from"));
    refused(&file, &["without a unit"]);
}

#[test]
fn another_unit_beside_a_number_is_asked_about() {
    for words in ["IN", "in.", "INCHES", "\"", "TYP, INCH", "cm", "0.5 in"] {
        let (_, rows) = open(&with(0, json!({"words": words})), &[]);
        assert!(!rows[0].ticked && rows[0].call.is_some(), "{words}");
        assert!(
            rows[0].remark.contains("another unit"),
            "{}",
            rows[0].remark
        );
    }
    for words in ["mm", "TYP", "REF", "MIN", "INSIDE"] {
        let (_, rows) = open(&with(0, json!({"words": words})), &[]);
        assert!(rows[0].ticked, "{words}: {}", rows[0].remark);
    }
}

#[test]
fn thru_is_known_in_each_way_that_a_person_types_it() {
    let right = told(&with_lines());
    for words in [
        "thru",
        "Thru",
        "THRU.",
        " THRU ",
        "through",
        "Thru  All",
        "THROUGH ALL",
    ] {
        let text = told(&with(THROUGH, json!({"words": words})));
        assert_eq!(text, right, "{words}");
    }
}

#[test]
fn a_hole_that_has_only_a_size_for_reference_is_made_with_it_and_that_is_told() {
    for words in ["THRU, for reference", "thru ref."] {
        let text = told(&with(THROUGH, json!({"words": words})));
        assert!(text.starts_with("Will be built: "), "{words}: {text}");
        assert!(
            text.contains("hole_1_diameter (Ø5.5 mm), through"),
            "{text}"
        );
        assert!(
            text.contains("is for reference only, and it is taken"),
            "{text}"
        );
    }
    // Nobody has looked at it: then it is asked about, as each other size.
    let doubt = json!({"words": "THRU, for reference", "confirmed": false});
    refused(&with(THROUGH, doubt), &["nobody has confirmed"]);
}

#[test]
fn a_word_that_is_in_the_way_is_named() {
    for (i, words, named) in [
        (THROUGH, "THRU, h7", "\"h7\""),
        (THROUGH, "M6 thru", "\"M6\""),
        (HOLE, "H7 H8", "\"H7 H8\""),
        (THROUGH, "THRU <5> {2}", "\"(5) (2)\""),
    ] {
        let text = told(&with(i, json!({"words": words})));
        assert!(text.starts_with("The part cannot be built: "), "{text}");
        assert!(text.contains(named), "{named}: {text}");
        assert!(!text.contains("neither THRU"), "{text}");
    }
    refused(
        &with(HOLE, json!({"words": "thru"})),
        &["THRU and has a depth"],
    );
}

/// The example with more lines, in another width than its edges.
fn with_thin(lines: Value, arcs: Value) -> Value {
    let mut file = with_lines();
    let more = json!({"width": 0.9, "dash": "none", "lines": lines, "arcs": arcs});
    file["drawing"]["lines"].as_array_mut().unwrap().push(more);
    file
}

#[test]
fn a_line_is_passed_over_with_a_word_also_in_line_with_a_mark_or_an_edge() {
    for (lines, many) in [
        // In line with the marks of two sizes that stand far below.
        (
            json!([[555.307, 420, 555.307, 470], [719.717, 420, 719.717, 470]]),
            "2 lines",
        ),
        (json!([[555.307, 420, 555.307, 470]]), "1 line "),
    ] {
        let text = told(&with_thin(lines, json!([])));
        assert!(text.starts_with("Will be built"), "{text}");
        assert!(
            text.contains(many) && text.contains("inside of the front view, in another width"),
            "{text}"
        );
    }
    // An arc in the view whose middle lies outside of it.
    let arc = json!([[595, 800, 400, 4.6, 0.2]]);
    assert!(told(&with_thin(json!([]), arc)).contains("1 line inside of the front view"));
    // The sizes' own lines, that a drawing has inside of a view too, are no news.
    assert!(!told(&with_lines()).contains("another width"));
}

#[test]
fn a_dimension_inside_of_a_view_is_not_told_as_an_edge() {
    let mut file = with_thin(
        json!([
            [555.307, 440, 555.307, 465],
            [413.6, 440, 413.6, 465],
            [422, 460, 546, 460]
        ]),
        json!([]),
    );
    file["dimensions"][6]["points"] = json!([[413.57, 460], [555.31, 460]]);
    let text = told(&file);
    assert!(text.starts_with("Will be built"), "{text}");
    assert!(!text.contains("another width"), "{text}");
}

#[test]
fn the_result_names_the_lines_that_were_passed_over() {
    let body = json!({"bbox": {"min": [0, 0, 0], "max": [64, 14, 48]}, "volume_mm3": 40000.0});
    let result = |file: &Value| {
        let (kept, rows) = open(file, &[]);
        let Part::Can(plan) = &kept.part else {
            panic!("a plan")
        };
        part::result(&kept, plan, &rows, "Part", &body, 0).unwrap()
    };
    let text = result(&with_lines());
    assert!(text.contains("each view looks like the drawing."), "{text}");
    // From left to right, up, from front to back: up is Z.
    assert!(text.contains("one body of 64 x 48 x 14 mm"), "{text}");
    let thin = json!([[555.307, 420, 555.307, 470], [719.717, 420, 719.717, 470]]);
    let text = result(&with_thin(thin, json!([])));
    assert!(
        text.contains("2 lines inside of the front view")
            && !text.contains("looks like the drawing."),
        "{text}"
    );
}

/// The example so much smaller on the paper, with its small hole marked as Ø5 and drawn so wide in mm (#82).
fn drawn_wide(by: f64, wide: f64, scaled: bool) -> Value {
    let mut file = with_lines();
    let [x, y, mm] = [719.717, 416.693, 362.84 / 64.0];
    let more = (wide - 5.5) / 2.0 * mm;
    let small = |v: &mut Value| {
        for n in v.as_array_mut().unwrap() {
            *n = json!(n.as_f64().unwrap() * by);
        }
    };
    set(
        &mut file["dimensions"][3],
        json!({"text": "Ø5", "value": 5, "points": [[x + 2.75 * mm + more, y], [x, y + 2.75 * mm + more], [x - 2.75 * mm - more, y]]}),
    );
    for group in file["drawing"]["lines"].as_array_mut().unwrap() {
        for arc in group["arcs"].as_array_mut().unwrap() {
            if arc[0] == json!(x) {
                arc[2] = json!(arc[2].as_f64().unwrap() + more);
            }
            let all = arc.as_array_mut().unwrap();
            for n in &mut all[..3] {
                *n = json!(n.as_f64().unwrap() * by);
            }
        }
        // Its walls in the other view.
        let is_dashed = group["dash"] == "dash";
        for line in group["lines"].as_array_mut().unwrap() {
            let at = line[0].as_f64().unwrap();
            if is_dashed && line[0] == line[2] && (at - x).abs() < 20.0 {
                line[0] = json!(at + more * (at - x).signum());
                line[2] = line[0].clone();
            }
        }
        group["lines"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .for_each(small);
    }
    for size in file["dimensions"].as_array_mut().unwrap() {
        size["points"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .for_each(small);
    }
    for side in ["width", "height"] {
        let page = &mut file["drawing"]["page"][side];
        *page = json!(page.as_f64().unwrap() * by);
    }
    if scaled {
        for end in ["from", "to"] {
            small(&mut file["drawing"]["scale"][end]);
        }
    } else {
        file["drawing"]["scale"] = json!(null);
    }
    file
}

#[test]
fn a_marked_round_that_is_drawn_in_another_size_is_told_before_and_after() {
    let body = json!({"bbox": {"min": [0, 0, 0], "max": [64, 14, 48]}, "volume_mm3": 40000.0});
    for (by, scaled) in [
        (1.0, true),
        (0.25, true),
        (0.25, false),
        (0.1, true),
        (0.1, false),
    ] {
        for wide in [5.0, 5.05, 5.5, 7.0] {
            let file = drawn_wide(by, wide, scaled);
            let (kept, rows) = open(&file, &[]);
            let Part::Can(plan) = &kept.part else {
                panic!("{}", told(&file))
            };
            let after = part::result(&kept, plan, &rows, "Part", &body, 0).unwrap();
            let words = format!("is drawn {wide} mm wide");
            for text in [told(&file), after.clone()] {
                assert_eq!(
                    text.contains(&words),
                    wide > 5.1,
                    "{by} {scaled} {wide}: {text}"
                );
            }
            assert_eq!(
                after.contains("each view looks like the drawing."),
                wide < 5.1,
                "{by} {scaled} {wide}: {after}"
            );
        }
    }
}
