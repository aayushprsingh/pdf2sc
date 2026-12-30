//! A part that the design has already uses the same parameters (#54): it is named before a click changes it, and after.
//! The same in SolidCraft is in ci/builds.py. Provenance: original code.

mod common;

use common::{made, make, open, plate_with_lines, set};
use pdf2sc_plugin::design::Parameter;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::table::{self, Row};
use pdf2sc_plugin::{older, panel, part};
use serde_json::{Value, json};

/// The plate, whose first size is another one now.
fn thicker() -> Value {
    let mut file = plate_with_lines();
    set(
        &mut file["dimensions"][0],
        json!({"text": "15", "value": 15}),
    );
    file
}

/// The names that the plugin gives to the first and the second part from this file.
fn names(file: &Value) -> [String; 2] {
    let (kept, _) = open(file, &[]);
    let first = part::body_name(&kept, &[]);
    let second = part::body_name(&kept, std::slice::from_ref(&first));
    [first, second]
}

/// The changed file on the design of the first one, with its first size ticked.
fn ticked(design: &[Parameter]) -> (Kept, Vec<Row>) {
    let (mut kept, _) = open(&thicker(), design);
    table::tick(&mut kept, design, "d1").unwrap();
    let rows = table::rows(&kept, design);
    (kept, rows)
}

fn body(name: &str, volume: f64, middle: f64) -> Value {
    json!({"name": name, "volume_mm3": volume, "area_mm2": 600.0, "center_of_mass": [middle, 0.0, 0.0],
           "bbox": {"min": [0.0, 0.0, 0.0], "max": [10.0, 10.0, 10.0]}})
}

fn all(bodies: &[Value]) -> Value {
    json!({ "bodies": bodies })
}

#[test]
fn a_tick_that_changes_an_older_part_names_it_before() {
    let design = made(&plate_with_lines());
    let [first, second] = names(&plate_with_lines());
    let (kept, rows) = ticked(&design);
    let name = &rows[0].name;
    for old in [&first, &second] {
        let said = older::before(&kept, &rows, &design, std::slice::from_ref(old));
        assert!(said.contains(&format!("\"{old}\"")), "{said}");
        let change = format!("{name} (14 mm, then 15 mm)");
        assert!(
            said.contains(&change) && said.contains("new design"),
            "{said}"
        );
    }
    // Without the tick nothing is changed, and nothing of the kind is said.
    let (kept, rows) = open(&thicker(), &design);
    let said = older::before(&kept, &rows, &design, &[first]);
    assert!(!said.contains("then 15 mm"), "{said}");
}

#[test]
fn a_part_with_another_name_is_not_forgotten() {
    let design = made(&plate_with_lines());
    let (kept, rows) = ticked(&design);
    let said = older::before(&kept, &rows, &design, &["Lid".into()]);
    assert!(
        said.contains("every part of the design that uses") && !said.contains("Lid"),
        "{said}"
    );
    assert_eq!(older::before(&kept, &rows, &design, &[]), "");
}

#[test]
fn two_parts_with_the_same_sizes_are_said_before_and_after() {
    let file = plate_with_lines();
    let design = made(&file);
    let [first, second] = names(&file);
    let (mut kept, rows) = open(&file, &design);
    let old = [first.clone(), "Lid".into()];
    let said = older::before(&kept, &rows, &design, &old);
    let both = "change one later, and both parts change";
    assert!(
        said.contains(&format!("\"{first}\"")) && said.contains(both),
        "{said}"
    );
    assert!(!said.contains("Lid"), "{said}");
    let said = older::after(&[], &design, &old, &Value::Null, &Value::Null)
        + &older::sharing(&kept, &rows, &design, &old);
    assert!(
        said.contains(&format!("\"{first}\"")) && said.contains(both),
        "{said}"
    );
    // The part of this very table is no older one.
    kept.built = Some(second.clone());
    assert_eq!(older::before(&kept, &rows, &design, &[second]), "");
}

#[test]
fn it_is_quiet_where_nothing_is_shared() {
    // An empty design, and one with a part from another drawing.
    let file = plate_with_lines();
    let (kept, rows) = open(&file, &[]);
    assert_eq!(older::before(&kept, &rows, &[], &[]), "");
    assert_eq!(older::before(&kept, &rows, &[], &["Lid".into()]), "");
    let design = made(&file);
    let (kept, rows) = open(&file, &design);
    let other = ["Lid, from another.pdf".to_string(), "Lid".into()];
    assert_eq!(older::before(&kept, &rows, &design, &other), "");
}

#[test]
fn afterwards_what_was_measured_says_which_part_changed() {
    let design = made(&plate_with_lines());
    let [first, _] = names(&plate_with_lines());
    let (mut kept, _) = ticked(&design);
    let calls = table::calls(&mut kept, &design).unwrap();
    let was = all(&[body("Lid", 100.0, 5.0), body("Pin", 50.0, 5.0)]);
    let old = ["Lid".to_string(), "Pin".into()];
    let after = |now: &Value| older::after(&calls, &design, &old, &was, now);
    // The new part is no older one, and what is as it was is not named.
    let now = all(&[
        body("Lid", 107.0, 5.0),
        body("Pin", 50.0, 5.0),
        body("New", 9.0, 1.0),
    ]);
    let said = after(&now);
    assert!(
        said.contains("\"Lid\"") && !said.contains("Pin") && !said.contains("New"),
        "{said}"
    );
    // Something in it only moved.
    let said = after(&all(&[body("Lid", 100.0, 5.0), body("Pin", 50.0, 5.1)]));
    assert!(said.contains("\"Pin\"") && !said.contains("Lid"), "{said}");
    // A part that is gone has changed too.
    assert!(after(&all(&[body("Lid", 100.0, 5.0)])).contains("\"Pin\""));
    // Not each change is seen by its measures, so nothing more than that is claimed.
    let said = after(&was);
    assert!(said.contains("measured as before"), "{said}");
    // A part from this drawing is named also when it measures the same: holes can have moved apart.
    let same = all(&[body(&first, 100.0, 5.0)]);
    let said = older::after(
        &calls,
        &design,
        std::slice::from_ref(&first),
        &same,
        &same.clone(),
    );
    assert!(
        said.contains(&format!("\"{first}\"")) && said.contains("Look"),
        "{said}"
    );
    // Too many to be measured.
    let said = older::after(&calls, &design, &old, &Value::Null, &Value::Null);
    assert!(said.contains("too many"), "{said}");
}

#[test]
fn new_sizes_and_new_comments_change_no_part() {
    let file = plate_with_lines();
    let (mut kept, _) = open(&file, &[]);
    let calls = table::calls(&mut kept, &[]).unwrap();
    assert!(!older::changes(&calls));
    assert_eq!(
        older::after(&calls, &[], &["Lid".into()], &Value::Null, &Value::Null),
        ""
    );
    let design = made(&file);
    let (mut kept, _) = ticked(&design);
    let calls = table::calls(&mut kept, &design).unwrap();
    assert!(older::changes(&calls));
    // Once it is made, nothing waits any more.
    let (mut kept, _) = ticked(&design);
    let design = make(&mut kept, &design);
    table::finish(&mut kept, &design);
    let rows = table::rows(&kept, &design);
    let said = older::before(&kept, &rows, &design, &["Lid".into()]);
    assert_eq!(said, "");
}

#[test]
fn the_panel_shows_it_above_what_is_built() {
    let (kept, rows) = open(&plate_with_lines(), &[]);
    let cells = panel::cells(&rows, "Opened.", &kept, "Look first.");
    let text = |path: &str| {
        cells
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, t)| t.clone())
    };
    assert_eq!(text("/status/1/text").unwrap(), "Look first.");
    assert!(text("/status/2/text").unwrap().starts_with("Will be built"));
    let cells = panel::cells(&rows, "Opened.", &kept, "");
    assert!(cells.iter().all(|(_, t)| t != "older"));
    let reply = panel::reply(&rows, "Opened.", &kept, "Look first.");
    assert_eq!(reply["older"], "Look first.");
}
