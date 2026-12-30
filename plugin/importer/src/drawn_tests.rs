//! Letters that nobody has read are told in the report (#50): in its first row beside a part, and right below the reason without one.
//! The sheets are those of tests/unit/make.py. Original code.

use crate::not_to_scale::part;
use crate::tests::{MODEL, StandIn};
use crate::unit_tests::{read_in, sheet, summary};
use crate::{Then, Want, open};
use pdf2sc_plugin::CHECK;
use pdf2sc_plugin::file::Kind;
use pdf2sc_reader::sizes::Unit;
use serde_json::Value;

const TOLD: &str = "Not read: letters drawn as lines, in ";
const SAID: &str = " Letters drawn as lines were not read. Next: ";

/// The first line of the report, and its rows.
fn report(name: &str, then: Then) -> (String, Vec<String>) {
    let plate = part(read_in("forms-note-as-lines", None).expect("read"));
    let mut host = StandIn::new(&plate.expect("a part").solid);
    let want = Want { then, ..MODEL };
    let opened = open(sheet(name), "x.pdf", want, &mut host).expect("opened");
    let items = opened.report["items"].as_array().expect("rows").clone();
    let title = |i: &Value| i["title"].as_str().expect("a row").to_string();
    let line = opened.report["summary"].as_str().expect("a line");
    assert!(line.chars().count() <= 240, "{line}");
    (line.into(), items.iter().map(title).collect())
}

#[test]
fn a_drawn_note_is_told_before_all_else() {
    for then in [Then::Model, Then::Review] {
        let (line, rows) = report("forms-note-as-lines", then);
        assert!(line.contains(SAID), "{line}");
        let there = rows.iter().filter(|r| r.starts_with(TOLD)).count();
        assert!(rows[0].starts_with(TOLD) && there == 1, "{rows:#?}");
        assert!(!rows.iter().any(|r| r.starts_with("No part")), "{rows:#?}");
    }
}

#[test]
fn drawn_numbers_are_told_below_the_reason() {
    let (line, rows) = report("one-size-among-lines", Then::Model);
    assert!(line.contains(SAID), "{line}");
    assert!(rows[0].starts_with("No part: "), "{rows:#?}");
    assert!(rows[1].starts_with(TOLD), "{rows:#?}");
}

/// The case that matters most: they can be the tolerance of a size of the part.
#[test]
fn a_size_beside_drawn_letters_asks_and_the_first_line_tells_them() {
    let plate = part(read_in("forms-tolerance-as-lines", None).expect("read")).expect("a part");
    let all = plate.params.all.iter();
    let marked = all.filter(|p| p["comment"].as_str().is_some_and(|c| c.starts_with(CHECK)));
    let marked: Vec<&Value> = marked.map(|p| &p["expr"]).collect();
    assert_eq!(marked, ["100 mm"]);
    let (line, rows) = report("forms-tolerance-as-lines", Then::Model);
    assert!(line.contains(" sizes is doubtful: "), "{line}");
    assert!(line.contains(SAID), "{line}");
    let asks = "Check 100 mm: what is drawn beside it was not read";
    assert!(rows.iter().any(|r| r == asks), "{rows:#?}");
}

/// A chosen unit that the drawing contradicts leaves less room: then it is told in fewer words.
#[test]
fn it_is_told_beside_a_chosen_unit_too() {
    let line = summary("forms-note-as-lines", Unit::Inch);
    assert!(line.contains("You chose inches, but "), "{line}");
    assert!(
        line.contains(" Drawn letters were not read. Next: "),
        "{line}"
    );
}

/// Its angle is compared all the same: the part would have another one than the sheet says.
#[test]
fn an_angle_beside_drawn_letters_still_contradicts_the_lengths() {
    let read = read_in("bevel-against-lines", None).expect("read");
    let angle = read
        .file
        .dimensions
        .iter()
        .position(|d| d.kind == Kind::Angle);
    let doubts = &read.doubts[&angle.expect("the angle is there")];
    assert!(
        doubts[0]
            .whole
            .starts_with("Letters that are drawn as lines")
    );
    let why = part(read).err().expect("no part");
    assert_eq!(why.rule, "sizes that do not add up");
}

/// Where the reason itself says it, and on a sheet without such letters, no row does.
#[test]
fn it_is_told_once_and_only_where_it_is_so() {
    for name in ["letters-as-lines", "letters-as-shapes", "mm-by-title"] {
        let (line, rows) = report(name, Then::Model);
        assert!(!line.contains(SAID), "{line}");
        assert!(!rows.iter().any(|r| r.starts_with(TOLD)), "{rows:#?}");
    }
}
