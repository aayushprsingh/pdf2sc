//! Left-hand threads (#301): the shop sheet with its four threads `#4-40 UNC` made left-hand. That SolidCraft itself makes them is
//! seen in tests/charts/whole. Original code.

use crate::open;
use crate::tests::{MODEL, StandIn, built_from, sheet};
use serde_json::Value;

/// The sheet with another note of the same length at its four holes.
fn noted(note: &str) -> Vec<u8> {
    let old = b"4X #4-40 UNC-2B THRU";
    assert_eq!(note.len(), old.len());
    let mut bytes = sheet();
    let at = bytes.windows(old.len()).position(|w| w == old);
    let at = at.expect("the note");
    bytes[at..at + old.len()].copy_from_slice(note.as_bytes());
    bytes
}

/// The threads of the design, the comment of the drill, and the rows of the report.
fn opened(note: &str, no_threads: bool) -> (Vec<Value>, String, Vec<String>) {
    let bytes = noted(note);
    let mut host = StandIn::new(&built_from(bytes.clone()).solid);
    host.no_threads = no_threads;
    let opened = open(bytes, "x.pdf", MODEL, &mut host).expect("opened");
    let design: Value = serde_json::from_str(&opened.design).expect("JSON");
    let list = |v: &Value| v.as_array().expect("a list").clone();
    let mut threads = list(&design["features"]);
    threads.retain(|f| f["type"] == "thread");
    let params = list(&design["params"]);
    let drill = params.iter().find(|p| p["name"] == "thread_4_40_drill");
    let drill = drill.expect("the drill")["comment"].to_string();
    let rows = list(&opened.report["items"]);
    let rows = rows
        .iter()
        .map(|i| format!("{}: {}", i["title"], i["message"]));
    (threads, drill, rows.collect())
}

#[test]
fn it_is_left_hand_in_the_design_at_each_of_its_holes() {
    let (threads, drill, rows) = opened("4X #4-40 UNC-LH THRU", false);
    assert_eq!(threads.len(), 4, "{threads:?}");
    for t in &threads {
        let words = ["hand", "designation", "series"].map(|k| t[k].as_str());
        let right = [Some("left"), Some("#4-40 UNC"), Some("unc")];
        assert_eq!(words, right);
    }
    assert!(!drill.contains("eft-hand thread: check"), "{drill}");
    assert!(drill.contains("the hole of the left-hand thread #4-40"));
    let row = "The thread #4-40 is left-hand, in the design too";
    let its = rows.iter().filter(|r| r.contains(row));
    assert_eq!(its.count(), 1, "{rows:#?}");
}

#[test]
fn it_is_marked_at_its_hole_when_solidcraft_does_not_make_it() {
    let (threads, drill, rows) = opened("4X #4-40 UNC-LH THRU", true);
    assert!(threads.is_empty(), "{threads:?}");
    assert!(
        drill.starts_with("\"?? check this: Left-hand thread #4-40: check this."),
        "{drill}"
    );
    let is = |r: &&String| r.contains("left-hand thread: check this");
    assert_eq!(rows.iter().filter(is).count(), 1, "{rows:#?}");
}

/// SolidCraft takes no inch thread without its series, and nobody guesses which one is meant.
#[test]
fn without_its_series_it_is_marked() {
    let (threads, drill, _) = opened("4X #4-40 L.H.   THRU", false);
    assert!(threads.is_empty(), "{threads:?}");
    assert!(drill.contains("Left-hand thread #4-40: check this."));
}

#[test]
fn a_right_hand_thread_changes_nothing() {
    for note in ["4X #4-40 UNC-2B THRU", "4X #4-40 UNC-RH THRU"] {
        let (threads, drill, rows) = opened(note, false);
        assert!(threads.is_empty(), "{threads:?}");
        assert!(!drill.contains("eft-hand"), "{drill}");
        assert!(!rows.iter().any(|r| r.contains("eft-hand")), "{rows:#?}");
    }
}
