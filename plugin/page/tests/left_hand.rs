//! A left-hand thread in the file that the page saves (#301): nobody can try there whether SolidCraft makes it, so its hole is marked.
//! Provenance: original code.

use pdf2sc_page::make::{look, save};
use serde_json::{Value, json};

/// The shop sheet with this note at its four threads.
fn shop(note: &str) -> Vec<u8> {
    let text = include_str!("../../../format/examples/shop-sheet.pdf2sc.json");
    let file: Value = serde_json::from_str(&text.replace("4X #4-40 UNC-2B THRU", note)).unwrap();
    json!({ "file": file }).to_string().into_bytes()
}

#[test]
fn the_hole_of_a_left_hand_thread_is_marked() {
    for (note, is_left) in [
        ("4X #4-40 UNC-2B THRU", false),
        ("4X #4-40 UNC-2B LH THRU", true),
        ("4X #4-40 UNC-2B LEFT HAND THRU", true),
    ] {
        let asked = shop(note);
        let said = look(&asked);
        assert_eq!(said["state"], "can", "{note}: {said}");
        let check = said["check"].to_string();
        let words = "Left-hand thread #4-40: check this.";
        assert_eq!(check.contains(words), is_left, "{note}: {check}");
        let saved = save(&asked, &[]);
        let has = saved.windows(words.len()).any(|w| w == words.as_bytes());
        assert_eq!(has, is_left, "{note}");
    }
}
