//! Slice 10 on three made-up sheets (tests/keys: the true answers of the slices before, written by
//! `slices/10b-depth/sheets/score.py --one PART tidy 0 --key`), whole and damaged on purpose. Provenance: original code.

#[allow(dead_code)]
#[path = "../examples/key/mod.rs"]
mod key;

use key::Any;
use pdf2sc_features::{Doubt, Features, Mouth, Role, Shape, features};
use pdf2sc_sheet::{Raised, lost, open};
use serde_json::{Value, json};

fn given(name: &str) -> Value {
    let path = format!("{}/tests/keys/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).expect("the key is there");
    serde_json::from_str(&text).expect("the key is JSON")
}

fn found(key: &Value) -> Features<Any> {
    features(&key::read(key).expect("the key can be read").sheet())
}

fn all(found: &Features<Any>) -> Vec<&Raised<Any>> {
    open(found)
}

fn has(found: &Features<Any>, doubt: &Doubt) -> bool {
    all(found)
        .iter()
        .any(|d| d.what == pdf2sc_sheet::What::Doubt(Any::Features(doubt.clone())))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn a_counterbore_is_the_mouth_of_its_hole_and_keeps_its_numbers() {
    let out = found(&given("block"));
    assert!(all(&out).is_empty(), "{:?}", all(&out));
    let (hole, mouth) = (out.features[0].value(), out.features[1].value());
    assert_eq!(hole.role, Role::Hole);
    assert!(matches!(hole.shape, Shape::Round { diameter } if close(diameter, 10.3124)));
    assert!(close(hole.at[0], 25.4) && close(hole.at[1], 19.05));
    assert_eq!(hole.axis, 2);
    let kind = Mouth::Counterbore;
    assert!(matches!(mouth.role, Role::Mouth { kind: k, of: Some(0), .. } if k == kind));
    assert!(matches!(mouth.shape, Shape::Round { diameter } if close(diameter, 17.4752)));
    // The other views show the floor of the counterbore: a line closes it at 22.225 mm.
    assert!(
        mouth
            .seen
            .iter()
            .all(|s| s.closed[0] && close(s.from, 22.225))
    );
    assert_eq!(out.rest.value().lines, []);
}

#[test]
fn four_holes_by_one_note_are_one_pattern() {
    let out = found(&given("plate"));
    assert!(all(&out).is_empty(), "{:?}", all(&out));
    assert_eq!(out.features.len(), 5);
    assert_eq!(out.patterns.len(), 1);
    assert_eq!(out.patterns[0].members, [0, 1, 2, 3]);
    assert_eq!(out.patterns[0].reading, Some(8));
    assert!(
        out.features[..4]
            .iter()
            .all(|f| f.value().pattern == Some(0))
    );
    assert_eq!(out.features[4].value().pattern, None);
}

#[test]
fn a_count_that_is_not_the_number_of_shapes_is_a_doubt() {
    let mut key = given("plate");
    key["readings"][8]["count"] = json!(6);
    let doubt = Doubt::Count {
        reading: 8,
        said: 6,
        drawn: 4,
    };
    assert!(has(&found(&key), &doubt));
}

#[test]
fn a_step_and_holes_along_three_edges() {
    let out = found(&given("bracket"));
    assert!(all(&out).is_empty(), "{:?}", all(&out));
    let roles: Vec<_> = out.features.iter().map(|f| &f.value().role).collect();
    assert_eq!(roles, [&Role::Step, &Role::Hole, &Role::Hole, &Role::Hole]);
    let axes: Vec<_> = out.features.iter().map(|f| f.value().axis).collect();
    assert_eq!(axes, [1, 0, 2, 2]);
    assert!(out.rest.value().lines.is_empty());
}

#[test]
fn a_doubt_that_comes_in_goes_out_at_the_feature_that_was_made_of_it() {
    let mut key = given("block");
    key["readings"][5]["doubts"] = json!([{"by": "letters", "what": "a 3 or an 8"}]);
    let owned = key::read(&key).expect("the key can be read");
    let out = features(&owned.sheet());
    assert!(lost(&open(&owned.sheet()), &open(&out), &[]).is_empty());
    let came = Any::Before("a 3 or an 8".into());
    assert!(
        out.features[0]
            .doubts()
            .iter()
            .any(|d| d.what == pdf2sc_sheet::What::Doubt(came.clone()))
    );
}

#[test]
fn no_doubt_is_lost_when_nothing_can_be_read() {
    let mut key = given("block");
    key["views"][0]["doubts"] = json!([{"by": "views", "what": "two views or one"}]);
    key["drawn"] = json!({"lines": [], "arcs": []});
    let owned = key::read(&key).expect("the key can be read");
    let out = features(&owned.sheet());
    assert!(lost(&open(&owned.sheet()), &open(&out), &[]).is_empty());
    assert!(out.features.is_empty());
    assert!(!out.rest.is_sure());
}

#[test]
fn a_size_that_is_not_as_long_as_its_line_is_a_doubt() {
    let mut key = given("block");
    let value = key["readings"][5]["value"].as_f64().expect("a value");
    key["readings"][5]["value"] = json!(value * 1.25);
    assert!(has(&found(&key), &Doubt::NumberAndLine { reading: 5 }));
}

#[test]
fn a_size_without_a_tie_is_named() {
    let mut key = given("plate");
    key["ties"].as_array_mut().expect("ties").remove(2);
    let out = found(&key);
    assert!(has(&out, &Doubt::NotUsed { reading: 2 }));
    assert!(out.rest.value().readings.contains(&2));
}

#[test]
fn a_view_that_does_not_fit_the_body_leaves_the_features_open() {
    let mut key = given("block");
    let first = key["views"][0]["area"].clone();
    let (left, top) = (
        first[2].as_f64().expect("a number") + 300.0,
        first[1].clone(),
    );
    let n = key["views"].as_array().expect("views").len();
    key["views"].as_array_mut().expect("views").push(
        json!({"area": [left, top, left + 33.0, first[3]], "part": 0, "in_line": [0], "doubts": []}),
    );
    key["views"][0]["in_line"]
        .as_array_mut()
        .expect("in line")
        .push(json!(n));
    let scale = key["settled"]["scales"][0].clone();
    key["settled"]["scales"]
        .as_array_mut()
        .expect("scales")
        .push(scale);
    key["settled"]["doubts"]["scales"]
        .as_array_mut()
        .expect("doubts")
        .push(json!([]));
    let out = found(&key);
    assert!(has(&out, &Doubt::ViewAndBody { view: n }));
    assert_eq!(out.rest.value().unread, [n]);
}

#[test]
fn numbers_that_are_no_numbers_end_without_a_panic() {
    let mut key = given("bracket");
    key["views"][1]["area"] = json!([1e308, -1e308, 1e308, 1e308]);
    key["readings"][0]["value"] = json!(1e300);
    key["settled"]["scales"][0] = json!(0.0);
    let out = found(&key);
    assert!(!all(&out).is_empty());
}

#[test]
fn numbers_that_point_nowhere_end_without_a_panic() {
    for name in ["block", "bracket", "plate"] {
        let mut key = given(name);
        key["ties"][0]["reading"] = json!(999);
        key["ties"][1]["span"] = json!(999);
        key["spans"][2]["view"] = json!(99);
        key["views"][0]["in_line"] = json!([99, 0, 1]);
        key["readings"][3]["count"] = json!(4_000_000_000_u32);
        key["settled"]["scales"] = json!([key["settled"]["scales"][0]]);
        key["settled"]["doubts"]["scales"] = json!([[]]);
        let _ = found(&key);
        let mut key = given(name);
        key["body"]["long"] = json!([-5.0, 0.0, null]);
        key["views"][0]["area"] = json!([500.0, 500.0, 100.0, 100.0]);
        key["spans"][0]["from"] = json!([-1e12, 1e12]);
        let _ = found(&key);
        // Each line twice, and a round of no size.
        let mut key = given(name);
        let lines = key["drawn"]["lines"].as_array().expect("lines").clone();
        key["drawn"]["lines"]
            .as_array_mut()
            .expect("lines")
            .extend(lines);
        key["drawn"]["arcs"][0]["radius"] = json!(0.0);
        let _ = found(&key);
    }
}
