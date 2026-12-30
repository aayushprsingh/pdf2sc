//! The unit that a person chose, where the drawing names none or the choice cannot matter, and why some signs are too few (#198).
//! The sheets are those of tests/unit. Original code.

use crate::not_to_scale::part;
use crate::tests::{MODEL, StandIn};
use crate::tried::Doubt;
use crate::unit_tests::{read_for, read_in, sheet, summary};
use crate::{Then, Want, open};
use pdf2sc_reader::sizes::Unit;
use serde_json::{Value, json};

/// A choice can be left over from the drawing before, so the first line has it as long as nothing on the sheet speaks for it.
#[test]
fn a_choice_that_nothing_speaks_for_stands_in_the_first_line() {
    for (name, unit, yes, is_told) in [
        ("no-sign", Unit::Inch, "inches", true),
        ("inch-weak-sign", Unit::Mm, "mm", true),
        ("inch-weak-sign", Unit::Inch, "inches", true),
        ("one-sign", Unit::Mm, "mm", false),
        ("inch-one-text-twice", Unit::Inch, "inches", false),
    ] {
        let line = summary(name, unit);
        let said = format!("You chose {yes}; the drawing does not say its unit. Check each size.");
        assert_eq!(line.contains(&said), is_told, "{name}: {line}");
    }
    let weak = |unit| {
        let read = read_in("inch-weak-sign", Some(unit)).unwrap_or_else(|w| panic!("{}", w.rule));
        read.unit.expect("a row")[1].contains("A weak sign for inches: numbers are written as")
    };
    assert!(weak(Unit::Mm) && !weak(Unit::Inch));
}

/// No text is understood as a size, in whichever unit: another Unit would be a round for nothing.
#[test]
fn a_wrong_unit_is_no_next_step_where_it_cannot_be_why() {
    for then in [Then::Model, Then::Review] {
        let built = part(read_in("mm-by-lines", None).unwrap_or_else(|w| panic!("{}", w.rule)));
        let mut host = StandIn::new(&built.unwrap_or_else(|w| panic!("{}", w.rule)).solid);
        let [wrong, plain] = [Some(Unit::Inch), None].map(|unit| {
            let want = Want {
                then,
                unit,
                ..MODEL
            };
            let report = open(sheet("sizes-by-letters"), "x.pdf", want, &mut host)
                .expect("opened")
                .report;
            let first = &report["items"][0];
            assert!(
                !first.to_string().contains("If the unit is right"),
                "{first}"
            );
            report["summary"].as_str().expect("a line").to_string()
        });
        let said = " You chose inches, but the drawing says mm.";
        assert!(wrong.contains(said), "{wrong}");
        assert_eq!(wrong.replace(said, ""), plain);
    }
}

/// The thickness is missing in either unit, and with it alone the part would come out in mm.
#[test]
fn who_opens_the_sheet_again_is_told_to_check_the_unit_too() {
    let built = part(read_in("mm-by-lines", None).unwrap_or_else(|w| panic!("{}", w.rule)));
    let mut host = StandIn::new(&built.unwrap_or_else(|w| panic!("{}", w.rule)).solid);
    let want = Want {
        unit: Some(Unit::Mm),
        ..MODEL
    };
    let of_inches = sheet("../drawings/07-printed-smaller");
    let report = open(of_inches, "x.pdf", want, &mut host)
        .expect("opened")
        .report;
    let line = report["summary"].as_str().expect("a line");
    assert!(line.contains(" You chose mm, but "), "{line}");
    let next = "Next: open this file again, check its Unit";
    assert!(line.contains(next), "{line}");
    assert!(line.contains("type its thickness"), "{line}");
}

#[test]
fn signs_that_are_too_few_say_why() {
    for (name, said) in [
        (
            "one-sign",
            "One sign is not enough: two different kinds are needed.",
        ),
        (
            "inch-one-text-twice",
            "two different kinds of signs are needed",
        ),
        ("no-sign", ""),
    ] {
        let Err(why) = read_for(name, None, Doubt::Stop) else {
            panic!("{name}: a part")
        };
        assert!(why.about.contains(said), "{name}: {}", why.about);
        assert_eq!(
            why.about.is_empty(),
            said.is_empty(),
            "{name}: {}",
            why.about
        );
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
