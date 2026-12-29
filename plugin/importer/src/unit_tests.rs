//! The sheets of tests/unit all the way to the part (#187): which unit is taken, and that no part is 25.4 times too large or too
//! small. The volumes are those of tests/unit/make.py, by school arithmetic. Original code.

use crate::edges::Skin;
use crate::part::{Why, part};
use crate::points::ROW;
use crate::sizes::{Read, Source, read};
use crate::tests::{MODEL, StandIn, only_views};
use crate::tried::Doubt;
use crate::unit::Choice;
use crate::{Then, Want, open};
use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::Unit;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub fn sheet(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/unit/{name}.pdf", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("the drawing")
}

fn truth() -> BTreeMap<String, Value> {
    serde_json::from_str(include_str!("../../../tests/unit/truth.json")).expect("JSON")
}

pub fn read_in(name: &str, chosen: Option<Unit>) -> Result<Read, Why> {
    read_for(name, chosen, Doubt::Build)
}

pub fn read_for(name: &str, chosen: Option<Unit>, on_doubt: Doubt) -> Result<Read, Why> {
    let drawing = Drawing::open(sheet(name)).expect("a PDF");
    let page = drawing.read(0).expect("a page");
    let sizes = page.sizes_in(chosen).map_err(|e| e.to_string());
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
        kind: "pdf",
    };
    let choice = chosen.map(|unit| Choice::new(&page, unit).expect("its sizes"));
    read(
        &page,
        &sizes.expect("its sizes"),
        &source,
        choice.as_ref(),
        on_doubt,
    )
}

/// The volume and the box in mm, the box from the smallest side on.
fn made(name: &str, chosen: Option<Unit>) -> Result<(f64, [f64; 3]), String> {
    let built = part(read_in(name, chosen).map_err(|w| w.rule)?).map_err(|w| w.rule)?;
    let ends = Skin::new(&built.solid).ends().expect("a box");
    let mut sides = [0, 1, 2].map(|k| ends[1][k] - ends[0][k]);
    sides.sort_by(f64::total_cmp);
    Ok((built.solid.volume(), sides))
}

fn is(name: &str, got: &(f64, [f64; 3]), right: &Value, times: f64) {
    let number = |v: &Value| v.as_f64().expect("a number");
    let volume = number(&right["volume_mm3"]) * times.powi(3);
    assert!((got.0 / volume - 1.0).abs() < 1e-3, "{name}: {got:?}");
    let mut sides: Vec<f64> = right["box_mm"]
        .as_array()
        .expect("a box")
        .iter()
        .map(|v| number(v) * times)
        .collect();
    sides.sort_by(f64::total_cmp);
    for (a, b) in got.1.iter().zip(sides) {
        assert!((a - b).abs() < 1e-6 * b, "{name}: {got:?}");
    }
}

#[test]
fn each_sheet_gives_its_part_or_none() {
    let mut wrong = Vec::new();
    for (name, right) in truth() {
        match (made(&name, None), right.is_null()) {
            (Ok(got), false) => is(&name, &got, &right, 1.0),
            (Err(_), true) => {}
            (got, _) => wrong.push(format!("{name}: {got:?}")),
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The unit is not named: each number of the part says why it was taken. Named: none of them does.
#[test]
fn a_likely_unit_is_to_be_checked_at_each_size() {
    for (name, right) in truth() {
        if right.is_null() {
            continue;
        }
        let read = read_in(&name, None).unwrap_or_else(|w| panic!("{name}: {}", w.rule));
        let said = |n: usize| {
            let all = read.doubts.get(&n).into_iter().flatten();
            all.into_iter()
                .any(|d| d.of_all && d.whole.contains("does not name its unit"))
        };
        let sizes = read.file.dimensions.iter().enumerate();
        let sizes = sizes.filter(|(_, d)| d.value.is_some());
        let sizes: Vec<bool> = sizes.map(|(n, _)| said(n)).collect();
        assert!(sizes.len() > 6, "{name}");
        let likely = !name.starts_with("forms-");
        assert!(sizes.iter().all(|s| *s == likely), "{name}: {sizes:?}");
        // The report asks it in one row. The rows of the sizes are for what is asked about one of them.
        let row = read.unit.as_ref().map_or("", |u| u[0].as_str());
        let is_asked = ["Check the unit: ", "Guess: the unit is "]
            .iter()
            .any(|b| row.starts_with(b));
        assert_eq!(is_asked, likely, "{name}: {row}");
        assert!(row.chars().count() <= ROW, "{row}");
        let params = part(read).unwrap_or_else(|w| panic!("{}", w.rule)).params;
        if likely {
            assert_eq!(params.asked.len(), params.all.len(), "{name}");
        }
        let empty = params.checks.iter().any(|c| c.ask.is_empty());
        assert!(!empty, "{name}: {:?}", params.checks);
    }
}

/// The design names it before all sizes, with a part and without: one that nobody said is to be checked (#201).
#[test]
fn the_design_names_its_unit() {
    for (name, chosen, word, start) in [
        (
            "forms-fractions",
            None,
            "inches",
            "The drawing names this unit.",
        ),
        (
            "mm-by-title",
            None,
            "mm",
            "?? check this: The drawing does not name its unit.",
        ),
        (
            "one-sign",
            Some(Unit::Mm),
            "mm",
            "A person chose this unit.",
        ),
        (
            "one-sign",
            Some(Unit::Inch),
            "inches",
            "?? check this: You chose inches, but ",
        ),
        // Without a part: its signs do not agree.
        (
            "both-named",
            None,
            "",
            "?? check this: The drawing does not say for sure",
        ),
    ] {
        for then in [Then::Model, Then::Review] {
            let want = Want {
                then,
                unit: chosen,
                ..Want::default()
            };
            let solid = part(read_in("forms-fractions", None).expect("read"));
            let mut host = StandIn::new(&solid.expect("a part").solid);
            let opened = open(sheet(name), "x.pdf", want, &mut host).expect("opened");
            let design: Value = serde_json::from_str(&opened.design).expect("JSON");
            let its = &design["text_params"][0];
            let note = its["comment"].as_str().expect("a note");
            assert!(note.starts_with(start), "{name}: {note}");
            assert!(word.is_empty() || its["text"] == word, "{name}: {its}");
            assert_eq!(design["favorites"], json!([its["name"]]), "{name}");
        }
    }
}

/// The person's word goes, also where the drawing says nothing or too much. The same numbers in the other unit are another part.
#[test]
fn the_person_can_choose_the_unit() {
    let all = truth();
    let (metric, thin) = (&all["mm-by-title"], &all["inch-by-fractions"]);
    for name in ["one-sign", "both-named", "mm-numbers-inch-thread"] {
        let got = made(name, Some(Unit::Mm)).expect(name);
        is(name, &got, metric, 1.0);
        let got = made(name, Some(Unit::Inch)).expect(name);
        is(name, &got, metric, 25.4);
    }
    let got = made("inch-numbers-mm-lines", Some(Unit::Inch)).expect("a part");
    is("inch-numbers-mm-lines", &got, thin, 1.0);
    // Its thickness of 0.375 is written as 0.38.
    let got = made("no-sign", Some(Unit::Inch)).expect("a part");
    assert!((got.1[0] - 0.38 * 25.4).abs() < 1e-9, "{got:?}");
    // No choice makes a part of what is not read.
    for name in ["scan", "letters-as-lines", "sizes-by-letters"] {
        assert!(made(name, Some(Unit::Mm)).is_err(), "{name}");
    }
}

/// The first line, for a part and for a review. SolidCraft opens nothing when it has more than 240 letters.
pub fn summary(name: &str, unit: Unit) -> String {
    let built = part(read_in(name, Some(unit)).unwrap_or_else(|w| panic!("{}", w.rule)));
    let mut host = StandIn::new(&built.unwrap_or_else(|w| panic!("{}", w.rule)).solid);
    let [line, review] = [Then::Model, Then::Review].map(|then| {
        let unit = Some(unit);
        let opened = open(
            sheet(name),
            "x.pdf",
            Want {
                then,
                unit,
                ..MODEL
            },
            &mut host,
        )
        .expect("opened");
        let line = opened.report["summary"].as_str().expect("a line");
        assert!(line.len() < 240 && !line.ends_with("..."), "{line}");
        line.to_string()
    });
    assert_eq!(line.contains("You chose "), review.contains("You chose "));
    line
}

/// SolidCraft remembers the choice, so it can be left over from the drawing before.
#[test]
fn a_choice_against_the_drawing_stands_in_the_first_line() {
    let line = summary("forms-fractions", Unit::Mm);
    let said = "You chose mm, but the drawing says inches.";
    assert!(line.contains(said), "{line}");
    let line = summary("mm-by-lines", Unit::Inch);
    assert!(
        line.contains("You chose inches, but the sheet speaks for mm. "),
        "{line}"
    );
    let line = summary("both-named", Unit::Inch);
    assert!(line.contains("but the drawing names mm too."), "{line}");
    // Nothing on the sheet is against it, and still it is only a choice.
    for (name, is_told) in [("no-sign", true), ("forms-fractions", false)] {
        let read = read_in(name, Some(Unit::Inch)).unwrap_or_else(|w| panic!("{}", w.rule));
        let told = read
            .unit
            .iter()
            .any(|[row, more]| more.contains("You chose inches.") && row.chars().count() <= ROW);
        assert_eq!(told, is_told, "{name}: {:?}", read.unit);
    }
    for (name, unit) in [("forms-fractions", Unit::Inch), ("mm-by-lines", Unit::Mm)] {
        let line = summary(name, unit);
        assert!(
            line.starts_with("The part is built") && !line.contains("You chose"),
            "{line}"
        );
    }
}

/// The scale of the title block fits the lines in the other unit only. In the chosen one it fits nothing, and that is no fault of
/// the title block.
#[test]
fn a_choice_against_the_title_block_alone_is_told_at_each_size() {
    let all = truth();
    for (name, wrong, times, said) in [
        (
            "mm-by-title-alone",
            Unit::Inch,
            25.4,
            "You chose inches, but the sheet speaks for mm",
        ),
        (
            "inch-by-title-alone",
            Unit::Mm,
            1.0 / 25.4,
            "You chose mm, but the sheet speaks for inches",
        ),
    ] {
        is(
            name,
            &made(name, Some(wrong)).expect(name),
            &all[name],
            times,
        );
        let line = summary(name, wrong);
        assert!(
            line.contains(&format!("{said}. Check each size.")),
            "{line}"
        );
        let read = read_in(name, Some(wrong)).unwrap_or_else(|w| panic!("{}", w.rule));
        let sizes = read.file.dimensions.iter().enumerate();
        for (n, _) in sizes.filter(|(_, d)| d.value.is_some()) {
            let told = read.doubts.get(&n).into_iter().flatten();
            let is_told = told.into_iter().any(|d| d.whole.starts_with(said));
            assert!(is_told, "{name}: {n}");
        }
        let row = read.unit.expect("a row")[0].replace("you", "You");
        assert_eq!(row, format!("Check the unit: {said}"), "{name}");
        assert!(row.chars().count() <= ROW, "{row}");
        assert!(read.about.is_empty(), "{name}: {:?}", read.about);
    }
}

/// In a wrong unit a good sheet can give no part. The reason alone would send the person to the wrong place.
#[test]
fn a_choice_against_the_drawing_is_told_without_a_part_too() {
    for (name, wrong, said) in [
        (
            "../drawings/15-shop-sheet",
            Unit::Mm,
            "You chose mm, but the drawing says inches.",
        ),
        (
            "inch-one-size-in-mm",
            Unit::Inch,
            "You chose inches, but the sheet speaks for mm.",
        ),
    ] {
        for then in [Then::Model, Then::Review] {
            let built = part(read_in("mm-by-lines", None).unwrap_or_else(|w| panic!("{}", w.rule)));
            let mut host = StandIn::new(&built.unwrap_or_else(|w| panic!("{}", w.rule)).solid);
            let unit = Some(wrong);
            let opened = open(
                sheet(name),
                "x.pdf",
                Want {
                    then,
                    unit,
                    ..MODEL
                },
                &mut host,
            );
            let report = opened.expect("opened").report;
            let line = report["summary"].as_str().expect("a line");
            assert!(line.contains(said), "{name}: {line}");
            let items = report["items"].as_array().expect("items");
            let told = items.iter().filter(|i| i["code"] == "unit");
            let told: Vec<_> = told.filter_map(|i| i["title"].as_str()).collect();
            assert_eq!(told.len(), 1, "{name}: {items:#?}");
            assert!(told[0].starts_with("Check the unit: you chose "));
            if then == Then::Model {
                let end = format!("{said} Next: open this file again and check its Unit.");
                assert!(line.starts_with("There is no part yet, only sketches of "));
                assert!(line.ends_with(&end), "{line}");
                let first = items[0]["title"].as_str().expect("a row");
                assert!(first.starts_with("No part: "), "{first}");
            }
        }
    }
}

/// Without a part each sketch says that its size is to be checked, and the report asks for the unit in one row: when nothing says
/// the unit, when it is only likely by its signs, and when the person's choice is not what the drawing says.
#[test]
fn no_sketch_is_sure_while_the_unit_is_not_known() {
    let (inch, mm) = (Some(Unit::Inch), Some(Unit::Mm));
    let filled = "Check the unit: mm was taken for these sizes and sketches";
    let likely = "Check the unit: the drawing does not name it. It was taken as mm";
    let other = "Check the unit: you chose mm, but the drawing says inches";
    let chosen = "Check the unit: you chose inches, and the drawing names none";
    for (name, unit, row, sure) in [
        ("no-sign", None, Some(filled), false),
        ("mm-by-lines", None, Some(likely), false),
        ("forms-fractions", mm, Some(other), false),
        ("no-sign", inch, Some(chosen), true),
        ("forms-fractions", None, None, true),
    ] {
        // SolidCraft makes another part than the sizes say, so there is none.
        let built = part(read_in("mm-by-title", None).unwrap_or_else(|w| panic!("{}", w.rule)));
        let solid = built.unwrap_or_else(|w| panic!("{}", w.rule)).solid;
        let mut host = StandIn::new(&solid);
        host.is_another();
        let opened = open(sheet(name), "x.pdf", Want { unit, ..MODEL }, &mut host).expect("opened");
        let design: Value = serde_json::from_str(&opened.design).expect("JSON");
        assert_eq!(only_views(&design), 2, "{name}");
        let features = design["features"].as_array().expect("features");
        let views = features.iter().filter_map(|f| f["name"].as_str());
        for view in views.filter(|n| n.ends_with("(no part)")) {
            assert_eq!(!view.starts_with("?? check this: "), sure, "{name}: {view}");
        }
        let items = opened.report["items"].as_array().expect("items");
        let rows = items.iter().filter(|i| i["code"] == "unit");
        let rows: Vec<&str> = rows.filter_map(|i| i["title"].as_str()).collect();
        assert_eq!(rows, row.into_iter().collect::<Vec<_>>(), "{name}");
        assert!(rows.iter().all(|r| r.chars().count() <= ROW));
        let scale = "Check the sketches: their scale is not sure";
        assert_eq!(items.iter().any(|i| i["title"] == scale), !sure, "{name}");
    }
}

#[test]
fn the_units_are_those_of_the_manifest() {
    let manifest: Value = serde_json::from_str(include_str!("../plugin.json")).expect("JSON");
    let unit = &manifest["runtime"]["entries"][0]["input_schema"]["properties"]["unit"];
    let read = |v: &Value| Want::new(&json!({"unit": v}).to_string()).unit;
    assert_eq!(read(&unit["default"]), None);
    let all: Vec<_> = unit["enum"]
        .as_array()
        .expect("choices")
        .iter()
        .map(read)
        .collect();
    assert_eq!(all, [None, Some(Unit::Inch), Some(Unit::Mm)]);
}
