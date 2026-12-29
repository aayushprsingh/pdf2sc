//! A unit that nothing but the way of writing numbers says (#188): a part with that guess marked, or none for who wants to be told. What
//! can mislead stays a question. The sheets are those of tests/unit. Original code.

use crate::part::part;
use crate::points::ROW;
use crate::said_tests::{onto, text};
use crate::sizes::{Source, read};
use crate::tests::{MODEL, StandIn};
use crate::tried::{Answers, Doubt};
use crate::unit_tests::{read_in, sheet};
use crate::{Want, open};
use pdf2sc_reader::Drawing;
use serde_json::Value;

/// The design and the report, when the person wants this on a doubt.
fn opened(name: &str, doubt: Doubt) -> (Value, Value) {
    let like = read_in("one-sign", None).unwrap_or_else(|w| panic!("{}", w.rule));
    let like = read_in(name, None).unwrap_or(like);
    let mut host = StandIn::new(&part(like).unwrap_or_else(|w| panic!("{}", w.rule)).solid);
    let answers = Answers {
        doubt,
        ..Answers::default()
    };
    let want = Want { answers, ..MODEL };
    let all = open(sheet(name), "x.pdf", want, &mut host).expect("opened");
    let design = serde_json::from_str(&all.design).expect("JSON");
    (design, all.report)
}

fn rows(report: &Value) -> Vec<&str> {
    let items = report["items"].as_array().expect("items");
    items.iter().filter_map(|i| i["title"].as_str()).collect()
}

#[test]
fn numbers_that_show_their_unit_give_a_part_that_says_it_is_a_guess() {
    for (name, unit) in [
        ("one-sign", "mm"),
        ("inch-one-text-twice", "inches"),
        ("inch-weak-sign-at-its-scale", "inches"),
    ] {
        let (design, report) = opened(name, Doubt::Build);
        let title = design["name"].as_str().expect("a title");
        assert!(title.starts_with("CHECK: "), "{name}: {title}");
        let line = report["summary"].as_str().expect("a line");
        let said = format!("Built, but its unit is not named: it is taken as {unit}. Next: ");
        assert!(line.starts_with(&said), "{name}: {line}");
        let row = format!("Guess: the unit is {unit}, by the way its numbers are written");
        assert!(row.chars().count() <= ROW, "{row}");
        assert!(rows(&report).contains(&row.as_str()), "{name}: {report}");
        assert_eq!(design["text_params"][0]["text"], unit, "{name}");
    }
}

#[test]
fn who_wants_to_be_told_gets_no_part_from_one_sign() {
    for name in [
        "one-sign",
        "inch-one-text-twice",
        "inch-weak-sign-at-its-scale",
    ] {
        let (_, report) = opened(name, Doubt::Stop);
        let first = rows(&report)[0].to_string();
        let said = "No part: it does not say if it is in mm or in inches.";
        assert_eq!(first, said, "{name}");
    }
}

/// Each of these has one sign, and some point to the wrong unit.
#[test]
fn what_can_mislead_is_still_asked() {
    for name in [
        "no-sign",
        "inch-weak-sign",
        "inch-one-size-in-mm",
        "mm-one-text-of-inches",
        "mm-three-decimals-inch-thread",
        "mm-numbers-inch-lines",
        "mm-numbers-usual-inch-lines",
        "inch-numbers-mm-lines",
    ] {
        let (_, report) = opened(name, Doubt::Build);
        let first = rows(&report)[0].to_string();
        assert!(first.starts_with("No part: it"), "{name}: {first}");
        assert!(first.contains("mm"), "{name}: {first}");
    }
}

/// A size that names the other unit speaks against the guess: there is no part that is 25.4 times wrong in one place (#301).
#[test]
fn a_size_in_the_other_unit_gives_no_part() {
    let bytes = onto(sheet("one-sign"), &text("1.375 IN", 0));
    let drawing = Drawing::open(bytes).expect("a PDF");
    let page = drawing.read(0).expect("a page");
    let sizes = page.sizes().expect("its sizes");
    let asks = sizes.sizes.iter().filter(|s| !s.doubts.is_empty());
    let asks: Vec<_> = asks.map(|s| s.text.as_str()).collect();
    assert_eq!(asks, ["1.375 in"]);
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
    };
    let why = read(&page, &sizes, &source, None, Doubt::Build).err();
    let why = why.expect("no part").rule;
    assert_eq!(why, "its signs for mm and for inches do not agree");
}
