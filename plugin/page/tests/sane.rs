//! The page names the size that is probably the wrong one, and lights it first (#301).
//! Provenance: original code.

use pdf2sc_page::make::look;
use serde_json::{Value, json};

#[test]
fn the_size_that_is_probably_wrong_is_named_and_lit_first() {
    let text = include_str!("../../../format/examples/plate-with-lines.pdf2sc.json");
    let mut file: Value = serde_json::from_str(text).unwrap();
    // 14 mm thick, and its point is lost.
    let thick = &mut file["dimensions"][0];
    (thick["text"], thick["value"]) = (json!("140"), json!(140.0));
    let said = look(json!({"file": file}).to_string().as_bytes());
    assert_eq!(said["state"], "cannot", "{said}");
    let about = said["about"].as_str().unwrap();
    assert!(about.contains("140 does not fit: "), "{about}");
    let end = " its line says 14 mm (the decimal point may be missing).";
    assert!(about.ends_with(end), "{about}");
    assert_eq!(said["sizes"][0], 0, "{said}");
}
