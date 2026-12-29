//! The form that SolidCraft shows before it opens the drawing (#211): its order, its names, and answers under the names of before.
//! Provenance: original code; how SolidCraft sorts was read in its own source (plugin_menu.rs, v0.76.0).

use serde_json::{Map, Value};

const MANIFEST: &str = include_str!("../plugin.json");

/// The fields of each form, as plugin.json has them. Its order is only in the text: `Value` sorts by name.
fn forms() -> Vec<Map<String, Value>> {
    let manifest: Value = serde_json::from_str(MANIFEST).expect("JSON");
    let entries = manifest["runtime"]["entries"].as_array().expect("entries");
    let fields = |e: &Value| e["input_schema"]["properties"].as_object().cloned();
    entries.iter().filter_map(fields).collect()
}

/// With a file chosen, SolidCraft 0.76.0 sorts the fields by their names and forgets the declared order.
#[test]
fn the_declared_order_is_the_one_that_solidcraft_makes() {
    let forms = forms();
    assert_eq!(forms.len(), 2);
    let texts: Vec<&str> = MANIFEST.split("\"properties\": {").skip(1).collect();
    for (form, text) in forms.iter().zip(texts) {
        let mut names: Vec<&String> = form.keys().collect();
        names.sort();
        let at = |n: &&String| text.find(&format!("\"{n}\": {{")).expect("the field");
        assert!(names.is_sorted_by_key(at), "{names:?}");
        // The two answers about the drawing stand together.
        assert_eq!(names[..2], ["how_thick", "if_missing"]);
    }
    let then = |n: &String| forms[0].keys().filter(|k| *k < n).count();
    assert_eq!(then(&"then".into()), 2);
}

/// Nobody has to hover to know when a field is to be left alone.
#[test]
fn each_name_says_what_it_is_for() {
    for form in forms() {
        let title = |n: &str| form[n]["title"].as_str().expect("a title").to_string();
        assert_eq!(title("how_thick"), "Thickness, if the drawing lacks it");
        let one = "When something is missing or does not fit";
        assert_eq!(title("if_missing"), one);
        let section = form["how_thick"]["x-solidcraft-section"].as_str();
        assert!(section.is_some_and(|s| s.starts_with("Leave these as they are")));
        for field in form.values() {
            assert!(
                field["title"]
                    .as_str()
                    .is_some_and(|t| t.chars().count() <= 41)
            );
        }
    }
}

/// A report that names an answer names it as the form does, and nothing speaks of the four ticks of before.
#[test]
fn the_report_names_the_answers_of_the_form() {
    let choices: Vec<String> = forms()
        .iter()
        .flat_map(|f| f.values())
        .filter_map(|f| f["enum"].as_array().cloned())
        .flatten()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    let texts = [
        include_str!("reasons.txt"),
        include_str!("report.rs"),
        include_str!("answers.rs"),
        include_str!("measured.rs"),
        include_str!("one_plate.rs"),
        include_str!("guesses.rs"),
        MANIFEST,
    ];
    let mut found = 0;
    for text in texts {
        let text = text.replace("\\\"", "\"");
        let before = text.match_indices("choose \"").map(|(i, t)| i + t.len());
        for name in before.filter_map(|i| text[i..].split('"').next()) {
            assert!(choices.iter().any(|c| c == name), "{name}");
            found += 1;
        }
        for old in [" tick ", "is ticked"] {
            assert!(!text.contains(old), "{old}");
        }
    }
    assert!(found >= 7, "{found}");
}
