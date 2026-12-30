//! What belongs to a size and what is a size of its own, where texts stand close to each other (#201). All sheets are made here.
//! Original code.

mod common;

use common::drawn::{leader, one, read, two};
use common::{text, with};
use pdf2sc_reader::sizes::{About, Doubt, Kind, Note, Sizes};

fn notes(all: &Sizes) -> Vec<&str> {
    all.notes.iter().map(|n| n.text.as_str()).collect()
}

/// A level line below the first row, with a slash at each end.
const DIMENSION: &str =
    "95 196.5 m 170 196.5 l S 93 194.5 m 97 198.5 l S 168 194.5 m 172 198.5 l S\n";

/// TYP below or behind a chamfer counts for it. Near two of them nobody knows for which.
#[test]
fn typ_belongs_to_the_one_chamfer_beside_it() {
    let note = |x: f64| text("1.25 X 45\\260", x, 200.0);
    for typ in ["\\(TYP\\)", "TYP", "TYP.", "TYPICAL"] {
        let below = read(&(note(100.0) + &text(typ, 105.0, 187.0)));
        assert_eq!(notes(&below), ["1.25 X 45° TYP"], "{typ}");
    }
    // The landing of its leader ends beside the note and runs through no letter.
    let landing = "60 195 m 98 195 l S\n";
    let led = read(&(note(100.0) + landing + &text("\\(TYP\\)", 105.0, 187.0)));
    assert_eq!(notes(&led), ["1.25 X 45° TYP"]);
    for more in [
        // A dimension line between the two rows, a second note, another kind of note.
        note(100.0) + DIMENSION + &text("TYP", 105.0, 187.0),
        note(100.0) + &text("1.00 X 45\\260", 100.0, 174.0) + &text("TYP", 105.0, 187.0),
        text("SEE NOTE 5", 100.0, 200.0) + &text("TYP", 105.0, 187.0),
        // It stands above.
        note(100.0) + &text("TYP", 105.0, 213.0),
    ] {
        let all = read(&more);
        let joined = notes(&all).iter().any(|n| n.ends_with(" TYP"));
        assert!(!joined, "{more}: {:?}", notes(&all));
    }
}

/// `4 PLCS` right below a thread or a chamfer says how many there are. Where it can be for something else it only asks.
#[test]
fn a_count_below_a_thread_belongs_to_it() {
    for (note, count, said) in [
        ("M6 X 1 - 6H", "4 PLCS", "M6 X 1 - 6H 4 PLCS"),
        ("M6 X 1", "\\(4 PLACES\\)", "M6 X 1 (4 PLACES)"),
        ("1/4-20 UNC", "4 HOLES", "1/4-20 UNC 4 HOLES"),
    ] {
        let all = read(&(text(note, 100.0, 200.0) + &text(count, 104.0, 187.0)));
        let [thread] = &all.notes[..] else {
            panic!("{note}: {:?}", all.notes);
        };
        assert_eq!((thread.text.as_str(), thread.count), (said, 4));
        assert!(thread.doubts.is_empty(), "{note}: {:?}", thread.doubts);
    }
    let chamfer = text("2 X 45\\260", 100.0, 200.0) + &text("4 PLCS", 104.0, 187.0);
    assert_eq!(notes(&read(&chamfer)), ["2 X 45° 4 PLCS"]);

    let thread = text("M6 X 1", 100.0, 200.0);
    let count = text("4 PLCS", 104.0, 187.0);
    for more in [
        // A dimension line between the two rows, and another note as near.
        thread.clone() + DIMENSION + &count,
        thread.clone() + &count + &text("M8 X 1", 100.0, 174.0),
        // It says its own count, or stands below the count, or far above it.
        text("2X M6 X 1", 100.0, 200.0) + &count,
        text("1X M6 X 1", 100.0, 200.0) + &count,
        text("M6 X 1", 100.0, 174.0) + &count,
        text("M6 X 1", 100.0, 212.0) + &count,
        // Letters of another size are another note.
        thread.clone() + &count.replace("/F1 10", "/F1 7"),
        // More than a count.
        thread + &text("4 PLCS DRILLED", 104.0, 187.0),
    ] {
        let all = read(&more);
        let joined = notes(&all)
            .iter()
            .any(|n| n.contains("M6") && n.contains("PLCS"));
        assert!(!joined, "{more}: {:?}", notes(&all));
    }
}

/// A Ø as lines, before a number that begins at x: a round of short strokes, and a line through it.
fn sign(x: f64, y: f64) -> String {
    let (x, y) = (x - 6.0, y + 3.5);
    let at = |i: i32| {
        let turn = f64::from(i) * std::f64::consts::TAU / 24.0;
        format!("{:.3} {:.3}", x + 3.1 * turn.cos(), y + 3.1 * turn.sin())
    };
    let round: String = (1..=24).map(|i| format!("{} l ", at(i))).collect();
    let line = format!("{} {} m {} {} l S\n", x - 2.0, y - 4.8, x + 2.0, y + 4.8);
    format!("{} m {round}S\n{line}", at(0))
}

/// Two diameters on one line, each at its own dimension line: the second sign is that of the second number.
#[test]
fn two_drawn_signs_are_two_sizes() {
    let number = |said: &str, x: f64| sign(x, 200.0) + &text(said, x, 200.0);
    let page = with(&(two() + &number("6.20", 100.0) + &number("8.40", 136.0)));
    let all = page.read().unwrap().sizes().unwrap();
    for (said, value) in [("Ø6.20", 6.2), ("Ø8.40", 8.4)] {
        let size = one(&all, said);
        assert_eq!((size.kind, size.value), (Kind::Diameter, Some(value)));
    }
}

/// No sign is put before a text at a hole that was not read (#206).
#[test]
fn what_cannot_be_read_at_a_hole_stays_as_it_stands() {
    let said = "M12 / 1.75 X 20 DEEP";
    let all = read(&leader(said, 100.0, 200.0, 12.0));
    let hole = one(&all, said);
    assert_eq!((hole.kind, hole.value), (Kind::Diameter, None));
    assert!(hole.others.is_empty() && !hole.sure(), "{hole:?}");
    // A thread with a last number that no word explains: the thread is read, and the number asks.
    let said = "M12 X 1.75 X 20";
    let all = read(&leader(said, 100.0, 200.0, 12.0));
    let note = all.notes.iter().find(|n| n.text == said).unwrap();
    assert_eq!(note.about, About::Thread);
    assert_eq!(note.doubts, [Doubt::Count("20".into())]);
}

/// Each number of a counterbore and of a thread with its depth has its place (#311).
#[test]
fn a_counterbore_in_words_and_a_metric_thread_have_their_depth() {
    let all = read(&leader("\\33012 C'BORE X 15 DEEP", 100.0, 200.0, 12.0));
    let hole = one(&all, "Ø12");
    assert_eq!((hole.kind, hole.value), (Kind::Diameter, Some(12.0)));
    assert_eq!(hole.words, ["counterbore"]);
    let depth = |n: &&Note| n.about == About::Depth && n.text.contains("15");
    assert_eq!(all.notes.iter().filter(depth).count(), 1);
    let said = "M12 X 1.75 X 20 DEEP";
    let all = read(&leader(said, 100.0, 200.0, 12.0));
    let notes: Vec<_> = all
        .notes
        .iter()
        .map(|n| (n.about, &n.text[..], n.count))
        .collect();
    assert_eq!(notes, [(About::Thread, said, 1)]);
}

/// The builder takes the depth from the text of the note (#74).
#[test]
fn a_thread_with_its_depth_is_one_note() {
    for said in [
        "#4-40 UNC-2B .50 DEEP",
        "1/4-20 UNC .50 DEEP, DRILL THRU",
        "M12 X 1.75 X 20 DEEP",
    ] {
        let all = read(&leader(said, 100.0, 200.0, 12.0));
        let notes: Vec<_> = all.notes.iter().map(|n| (n.about, &n.text[..])).collect();
        assert_eq!(notes, [(About::Thread, said)]);
    }
}
