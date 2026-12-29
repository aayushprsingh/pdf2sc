//! One size for two arcs of one circle that the file draws with two radii (#188): the part is right, and the size is marked.
//! Provenance: original code, on the made-up key of the builder's tests.

use crate::answers_tests::common::key::key;
use crate::part::Built;
use crate::points::ROW;
use crate::rows::assumed;
use crate::sizes::Read;
use crate::tried::{Answers, tried};
use pdf2sc_plugin::file::read;

fn made(off: [f64; 2]) -> Built {
    let mut file = key(off, 0.0).file();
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
    let made = tried(read, Answers::default(), &[]).1.map(|t| t.built);
    made.map_err(|w| w.rule).expect("a part")
}

fn marked(built: &Built) -> Vec<String> {
    let all = built.params.all.iter();
    let marked = all.filter_map(|p| p["comment"].as_str());
    let is = |c: &&str| c.starts_with("?? check this:");
    marked.filter(is).map(String::from).collect()
}

#[test]
fn a_size_for_two_radii_is_marked() {
    let exact = made([0.0, 0.0]);
    assert_eq!(marked(&exact), [""; 0]);
    let built = made([0.03, -0.03]);
    assert!((built.solid.volume() / exact.solid.volume() - 1.0).abs() < 1e-3);
    let marks = marked(&built);
    assert_eq!(marks.len(), 1, "{marks:?}");
    assert!(
        marks[0].contains("two arcs of one circle with two radii"),
        "{marks:?}"
    );
    let checks = &built.params.checks;
    assert!(
        checks
            .iter()
            .any(|c| c.row().ends_with("is it for both arcs?")),
        "{checks:?}"
    );
    let rows = built.assumed.iter();
    let rows: Vec<String> = rows.filter_map(|t| assumed(t, &built.params)).collect();
    let row = rows.iter().find(|r| r.contains(" is for arcs of about "));
    let row = row.expect("a row");
    assert!(row.chars().count() <= ROW, "{row}");
    assert_eq!(row.matches("about ").count(), 2, "{row}");
}
