//! What the report of a home drawing says (#301): only what helps. The filled heads of the arrows are no closed shapes that may
//! be a view of the part, and a size is written as the sheet writes it: `6 mm` on a sheet in inches, never the number that the
//! file has for it, with all its digits. On the nine sheets of tests/plain/seven, in the text of the report and of the design.
//! Provenance: original code.

use crate::plain_tests::{ELSEWHERE, IN_THE_MIDDLE, made, sheet};
use crate::tests::StandIn;
use crate::{Want, open};
use serde_json::Value;

/// The rows of the report with what stands behind each, and the parameters of the design with their comments.
fn said(name: &str) -> (Vec<[String; 2]>, Vec<[String; 3]>) {
    let tried = made(sheet(name)).unwrap_or_else(|why| panic!("{name}: {}", why.rule));
    let mut host = StandIn::new(&tried.built.solid);
    let file = format!("{name}.pdf");
    let opened = open(sheet(name), &file, Want::default(), &mut host).expect("opened");
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let items = opened.report["items"].as_array().expect("items");
    let rows = items
        .iter()
        .map(|i| [text(&i["title"]), text(&i["message"])]);
    let design: Value = serde_json::from_str(&opened.design).expect("JSON");
    let params = design["params"].as_array().expect("params");
    let params = params
        .iter()
        .map(|p| [text(&p["name"]), text(&p["expr"]), text(&p["comment"])]);
    (rows.collect(), params.collect())
}

/// The longest run of digits behind a point in a text.
fn decimals(text: &str) -> usize {
    let mut most = 0;
    for (i, _) in text.match_indices('.') {
        let digits = text[i + 1..].chars().take_while(char::is_ascii_digit);
        most = most.max(digits.count());
    }
    most
}

fn all() -> impl Iterator<Item = &'static str> {
    IN_THE_MIDDLE.into_iter().chain(ELSEWHERE)
}

#[test]
fn the_heads_of_the_arrows_are_no_shapes_that_may_be_a_view() {
    for name in all() {
        let (rows, _) = said(name);
        for [row, more] in &rows {
            let both = format!("{row} {more}");
            assert!(!both.contains("closed shape"), "{name}: {both}");
        }
    }
}

#[test]
fn a_size_is_written_as_the_sheet_writes_it() {
    for name in all() {
        let (rows, params) = said(name);
        for [row, more] in &rows {
            assert!(
                decimals(row) <= 4 && decimals(more) <= 4,
                "{name}: {row}: {more}"
            );
            assert!(
                !row.contains("0.2362") && !more.contains("0.2362"),
                "{name}: {row}: {more}"
            );
        }
        let hole = params.iter().find(|p| p[0] == "hole_1_diameter");
        let [_, expr, comment] = hole.unwrap_or_else(|| panic!("{name}: {params:#?}"));
        assert_eq!(expr, "6 mm", "{name}");
        assert!(decimals(comment) <= 4, "{name}: {comment}");
        // Wherever the hole is named, it is the 6 mm of the sheet; a hole in the middle is asked about by that name.
        let about_hole = rows.iter().map(|r| &r[0]).filter(|t| t.contains("Ø"));
        for text in about_hole {
            assert!(text.contains("Ø6 mm"), "{name}: {text}");
        }
        let asks = |r: &[String; 2]| r[0].starts_with("Check Ø6 mm: ");
        assert!(
            !IN_THE_MIDDLE.contains(&name) || rows.iter().any(asks),
            "{name}: {rows:#?}"
        );
    }
}
