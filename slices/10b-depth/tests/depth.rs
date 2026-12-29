//! Slice 10b on the made-up sheets of slice 10 (its tests/keys), whole and damaged on purpose: the two witnesses of a depth,
//! and what happens when they agree, differ or are both silent. Provenance: original code.

#[allow(dead_code)]
#[path = "../../10-features/examples/key/mod.rs"]
mod key;

use key::Any;
use pdf2sc_depth::{Depths, Doubt, depths};
use pdf2sc_features::{Role, features};
use pdf2sc_sheet::{Deep, lost, open};
use serde_json::{Value, json};

impl From<Doubt> for Any {
    fn from(doubt: Doubt) -> Self {
        Self::Depth(format!("{doubt:?}"))
    }
}

fn given(name: &str) -> Value {
    let path = format!(
        "{}/../10-features/tests/keys/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).expect("the key is there");
    serde_json::from_str(&text).expect("the key is JSON")
}

/// The depths, and how many doubts of the input are in neither answer.
fn found(key: &Value) -> (Depths<Any>, usize) {
    let owned = key::read(key).expect("the key can be read");
    let sheet = owned.sheet();
    let before = features(&sheet);
    let out = depths(&sheet, &before);
    let after = [open(&before), open(&out)].concat();
    let gone = lost(&open(&sheet), &after, &[]).len();
    (out, gone)
}

fn has(out: &Depths<Any>, feature: usize, doubt: &Doubt) -> bool {
    let what = Any::from(doubt.clone());
    out.depths[feature]
        .doubts()
        .iter()
        .any(|d| d.what == pdf2sc_sheet::What::Doubt(what.clone()))
}

fn close(a: Option<f64>, b: f64) -> bool {
    a.is_some_and(|a| (a - b).abs() < 1e-6)
}

/// The key without the dashed lines: no view shows what is inside.
fn without_dashes(mut key: Value) -> Value {
    let lines = key["drawn"]["lines"].as_array_mut().expect("lines");
    lines.retain(|l| l["dash"] != "dash");
    key
}

#[test]
fn words_and_view_agree() {
    let (out, gone) = found(&given("block"));
    assert_eq!(gone, 0);
    let (hole, mouth) = (out.depths[0].value(), out.depths[1].value());
    assert_eq!(hole.depth.deep, Some(Deep::Through));
    assert!(hole.depth.by_view && hole.depth.by_words);
    assert!(matches!(mouth.depth.deep, Some(Deep::To(d)) if (d - 9.525).abs() < 1e-6));
    assert!(mouth.depth.by_view && mouth.depth.by_words);
    assert!(close(mouth.from, 22.225) && close(mouth.to, 31.75));
    assert!(out.depths.iter().all(|d| d.is_sure()));
}

#[test]
fn words_alone_are_taken() {
    let (out, _) = found(&without_dashes(given("block")));
    let mouth = out.depths[1].value();
    assert!(matches!(mouth.depth.deep, Some(Deep::To(d)) if (d - 9.525).abs() < 1e-6));
    assert!(mouth.depth.by_words && !mouth.depth.by_view);
}

#[test]
fn words_and_view_that_differ_leave_it_open() {
    let mut key = given("block");
    key["readings"][7]["value"] = json!(0.5);
    key["readings"][7]["text"] = json!("↧ 0.500");
    let (out, gone) = found(&key);
    assert_eq!(gone, 0);
    assert_eq!(out.depths[1].value().depth.deep, None);
    let differ = out.depths[1]
        .doubts()
        .iter()
        .any(|d| matches!(&d.what, pdf2sc_sheet::What::Doubt(Any::Depth(what)) if what.starts_with("WordsAndView")));
    assert!(differ, "{:?}", out.depths[1].doubts());
}

#[test]
fn a_hole_that_nothing_gives_a_depth_goes_through_and_says_so() {
    let mut key = without_dashes(given("plate"));
    key["readings"][9]["text"] = json!("Ø0.875");
    let (out, _) = found(&key);
    let hole = out.depths[4].value();
    assert_eq!(hole.depth.deep, Some(Deep::Through));
    assert!(!hole.depth.by_view && !hole.depth.by_words);
    assert!(has(&out, 4, &Doubt::ThroughAssumed));
    // The holes whose note says THRU have their word, and no doubt.
    assert!(out.depths[0].is_sure());
}

#[test]
fn a_mouth_without_a_depth_is_open() {
    let mut key = without_dashes(given("block"));
    key["readings"][7]["sort"] = json!("nothing");
    key["readings"][7]["text"] = json!("");
    key["readings"][7]["value"] = Value::Null;
    let (out, _) = found(&key);
    assert_eq!(out.depths[1].value().depth.deep, None);
    assert!(has(&out, 1, &Doubt::MouthWithoutDepth));
}

#[test]
fn a_depth_is_no_surer_than_its_feature() {
    let mut key = given("block");
    key["readings"][5]["doubts"] = json!([{"by": "letters", "what": "a 3 or an 8"}]);
    let (out, gone) = found(&key);
    assert_eq!(gone, 0);
    let came = Any::Before("a 3 or an 8".into());
    assert!(
        out.depths[0]
            .doubts()
            .iter()
            .any(|d| d.what == pdf2sc_sheet::What::Doubt(came.clone()))
    );
}

#[test]
fn a_hole_in_the_low_part_of_a_step_goes_through_where_the_material_ends() {
    let (out, _) = found(&given("bracket"));
    let hole = out.depths[2].value();
    assert_eq!(hole.depth.deep, Some(Deep::Through));
    assert!(close(hole.from, 0.0) && close(hole.to, 8.0));
}

#[test]
fn nothing_to_read_gives_no_depth_and_no_panic() {
    let mut key = given("block");
    key["drawn"] = json!({"lines": [], "arcs": []});
    let (out, gone) = found(&key);
    assert_eq!(gone, 0);
    assert!(out.depths.is_empty());
}

#[test]
fn numbers_that_point_nowhere_end_without_a_panic() {
    for name in ["block", "bracket", "plate"] {
        let mut key = given(name);
        key["ties"][0]["reading"] = json!(999);
        key["ties"][1]["span"] = json!(999);
        key["spans"][2]["view"] = json!(99);
        key["views"][0]["in_line"] = json!([99, 0, 1]);
        key["body"]["long"] = json!([1e300, 0.0, null]);
        let (_, gone) = found(&key);
        assert_eq!(gone, 0);
    }
}

#[test]
fn a_countersink_is_as_deep_as_its_angle_says() {
    let mut key = without_dashes(given("block"));
    key["readings"][6]["text"] = json!("⌵ Ø0.688 X 90°");
    key["readings"][7]["sort"] = json!("nothing");
    key["readings"][7]["text"] = json!("");
    key["readings"][7]["value"] = Value::Null;
    let (out, _) = found(&key);
    // Half of what the cone is wider than the hole, at 45 degrees a side: (17.4752 - 10.3124) / 2.
    let cone = out.depths[1].value();
    assert!(matches!(cone.depth.deep, Some(Deep::To(d)) if (d - 3.5814).abs() < 1e-6));
    assert!(cone.depth.by_words && !cone.depth.by_view);
    key["readings"][6]["text"] = json!("⌵ Ø0.688");
    let (out, _) = found(&key);
    assert_eq!(out.depths[1].value().depth.deep, None);
    assert!(has(&out, 1, &Doubt::ConeWithoutAngle));
}

#[test]
fn a_thread_keeps_its_name_and_a_depth_that_the_view_does_not_show_is_open() {
    let mut key = given("plate");
    key["readings"][9]["text"] = json!("M24x3 - 6H ↧0.3");
    key["readings"][9]["sort"] = json!("thread");
    let owned = key::read(&key).expect("the key can be read");
    let before = features(&owned.sheet());
    let Role::Tapped(thread) = &before.features[4].value().role else {
        panic!("no thread: {:?}", before.features[4].value().role);
    };
    // The sheet is in inches; a thread that is named M is in mm all the same.
    assert_eq!(
        (thread.name.as_str(), thread.nominal, thread.pitch),
        ("M24", Some(24.0), Some(3.0))
    );
    // The words say 0.3 inches deep, and the side view shows walls from face to face.
    let (out, _) = found(&key);
    assert_eq!(out.depths[4].value().depth.deep, None);
    assert!(!out.depths[4].is_sure());
}
