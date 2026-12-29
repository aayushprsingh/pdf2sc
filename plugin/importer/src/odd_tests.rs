//! One line that does not fit the others (#201, #188), on made-up angles whose view from above has one line that does not fit the front
//! view: with "Build it" there is a part that says so, with "Stop" a question.
//! Provenance: original code.

use crate::answers_tests::common::sheet::{Drawing, angle};
use crate::answers_tests::said;
use crate::part::{Built, ODD, Why};
use crate::sizes::Read;
use crate::tests::StandIn;
use crate::tried::{Answers, Doubt, tried};
use pdf2sc_plugin::file::read;

fn made(d: &Drawing, guess: bool) -> Result<Built, Why> {
    let mut file = d.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = true.into();
    }
    let mut file = read(file.to_string().as_bytes()).expect("a file");
    file.unread = Some(Vec::new());
    let read = Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let typed = Answers {
        doubt: if guess { Doubt::Build } else { Doubt::Stop },
        ..Answers::default()
    };
    tried(read, typed, &[]).1.map(|t| t.built)
}

const VOLUME: f64 = (60.0 * 6.0 + 34.0 * 6.0) * 30.0;

/// The sizes that say what does not fit, as the report calls them.
fn asked(built: &Built) -> Vec<String> {
    let all = built.params.checks.iter().map(|c| c.row());
    all.filter(|c| c.ends_with("one line does not fit it. Is it right?"))
        .collect()
}

#[test]
fn a_line_too_many_is_named_with_the_part_and_without() {
    let d = angle(false, &[6.0], &[]);
    let why = made(&d, false).err().expect("a question");
    assert_eq!(why.rule, ODD);
    // The number is that of the sketch in the browser.
    let is = "View 2 (from above) has a line that no other view shows. It is 30 mm long, and 6 mm from the left end of the view.";
    assert_eq!(why.about, is);
    let built = made(&d, true).map_err(|w| w.about).expect("a part");
    assert!((built.solid.volume() / VOLUME - 1.0).abs() < 1e-6);
    assert!(
        built.odd.as_ref().is_some_and(|n| is.starts_with(n)),
        "{:?}",
        built.odd
    );
    assert_eq!(asked(&built).len(), 1, "{:?}", built.params.checks);
    assert!(asked(&built)[0].starts_with("Check 6 mm"));
}

#[test]
fn no_part_is_built_when_more_is_wrong() {
    let two = made(&angle(false, &[6.0], &[6.0]), true);
    let why = two.err().expect("no part");
    assert_eq!(
        why.rule,
        "what its sizes make does not look like the drawing"
    );
    // A line of the part that the drawing lacks is no line that anybody could look at.
    let none = made(&angle(true, &[], &[34.0]), true)
        .err()
        .expect("no part");
    assert_ne!(none.rule, ODD);
    let good = made(&angle(true, &[6.0], &[34.0]), true);
    let good = good.map_err(|w| w.about).expect("a part");
    assert!(good.not.is_empty() && good.params.checks.is_empty());
}

/// The line is the first thing to read, and what is not the matter has no row.
#[test]
fn the_line_is_said_first_and_the_name_says_check() {
    let open = |d: &Drawing| {
        let mut file = d.file();
        for size in file["dimensions"].as_array_mut().expect("sizes") {
            size["confirmed"] = true.into();
        }
        let bytes = file.to_string().into_bytes();
        let solid = made(d, true).ok().map(|b| b.solid);
        let mut host = solid.as_ref().map(StandIn::new).unwrap_or_default();
        let out = crate::saved::open(&bytes, "{}", &mut host).expect("opened");
        let items = out.report["items"].as_array().expect("rows").clone();
        (items, said(&out.design, &out.report))
    };
    let (items, (design, summary, rows)) = open(&angle(false, &[6.0], &[]));
    let line = "Built although one line does not fit: View 2 (from above) has a line that no other view shows.";
    assert!(summary.starts_with(line), "{summary}");
    let name = design["name"].as_str().expect("a name");
    assert!(name.starts_with("CHECK: "), "{name}");
    let first = [
        "One line that does not fit the others",
        "View 2 (from above) has a line that no other view shows",
    ];
    assert_eq!(rows[..2], first, "{rows:#?}");
    let behind = items[0]["message"].as_str().expect("a text");
    let place = "It is 30 mm long, and 6 mm from the left end of the view.";
    assert!(behind.contains(place), "{behind}");
    assert_eq!(items[0]["severity"], "dropped");
    // All fits: nothing is said of it. More than one line is wrong: no part.
    let (_, (_, summary, rows)) = open(&angle(true, &[6.0], &[34.0]));
    assert!(rows.iter().all(|r| !r.contains("not fit")), "{rows:#?}");
    assert!(summary.starts_with("The part is built"), "{summary}");
    let (_, (_, _, rows)) = open(&angle(false, &[6.0], &[6.0]));
    assert!(rows[0].starts_with("No part: "), "{rows:#?}");
    assert!(rows.iter().all(|r| !r.contains("not used")), "{rows:#?}");
}
