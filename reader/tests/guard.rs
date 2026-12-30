//! What is drawn beside a number, in the place of a sign, and is not known makes its size ask (#301). What a drawing has there anyway
//! does not. The sheets are made here. Original code.

mod common;

use common::drawn::{leader, length, one, others_are_sure, read, round, two};
use common::{text, with};
use pdf2sc_reader::Refusal;
use pdf2sc_reader::sizes::{Doubt, Size};

/// A length of 40 with this drawn around it. Its number goes from 335 to 346.1 and is 7.2 points high, with its foot at 203.
fn size(drawn: &str) -> Size {
    let all = read(&(length("40", 300.0, 200.0, 80.0) + drawn));
    others_are_sure(&all);
    let found = all.sizes.iter().find(|s| s.text.ends_with("40"));
    found.unwrap_or_else(|| panic!("no 40: {all:#?}")).clone()
}

fn is_marked(drawn: &str) -> bool {
    let doubts = size(drawn).doubts;
    let ours = |d: &Doubt| matches!(d, Doubt::Beside | Doubt::OddSign);
    doubts.iter().any(ours)
}

/// A drawn Ø with its middle at this place.
fn diameter(x: f64, y: f64) -> String {
    let slash = format!("{} {} m {} {} l S\n", x - 2.5, y - 4.0, x + 2.5, y + 4.0);
    round(x, y, 3.0) + &slash
}

#[test]
fn a_length_with_nothing_beside_it_is_sure() {
    assert!(size("").sure());
}

#[test]
fn a_filled_shape_beside_a_number_asks() {
    // A Ø as a round with a hole, a bar with a cross as in ±, and an R of many corners.
    let ring = "329 206.5 m 329 210 l 325 210 l 323 206.5 l 325 203 l 329 203 l h 328 206.5 m 328 209 l 325 209 l 325 204 l 328 204 l h f\n";
    assert!(size(ring).doubts.contains(&Doubt::Beside));
    let cross = "326 203 m 331 203 l 331 204 l 326 204 l h f 328 205 m 329 205 l 329 207 l 331 207 l 331 208 l 329 208 l 329 210 l 328 210 l 328 208 l 326 208 l 326 207 l 328 207 l h f\n";
    assert!(is_marked(cross));
    let behind = "349 203 m 351 203 l 353 206 l 355 203 l 357 203 l 354 207 l 356 210 l 354 210 l 353 208 l 351 210 l 349 210 l 352 207 l h f\n";
    assert!(size(behind).doubts.contains(&Doubt::Beside));
}

/// SØ is a ball, and not a hole.
#[test]
fn a_letter_before_a_sign_that_is_known_asks() {
    assert!(size(&diameter(329.5, 206.5)).text.starts_with('Ø'));
    assert!(!is_marked(&diameter(329.5, 206.5)));
    let s =
        "324 209 m 322 210 l 320 209 l 320 207.5 l 324 205.5 l 324 204 l 322 203 l 320 204 l S\n";
    assert!(is_marked(&(diameter(329.5, 206.5) + s)));
}

#[test]
fn strokes_behind_a_number_ask() {
    for (name, drawn) in [
        ("feet", "349 210.2 m 348.5 207.7 l S\n"),
        (
            "inches",
            "349 210.2 m 348.5 207.7 l S 350.5 210.2 m 350 207.7 l S\n",
        ),
        ("times", "349 203 m 354 209 l S 349 209 m 354 203 l S\n"),
        (
            "a letter",
            "349 203 m 349 210 l 352 206 l 355 210 l 355 203 l S\n",
        ),
    ] {
        assert!(size(drawn).doubts.contains(&Doubt::Beside), "{name}");
    }
    let circled =
        round(353.0, 206.5, 5.0) + "351 204 m 351 209 l 353 206 l 355 209 l 355 204 l S\n";
    assert!(is_marked(&circled));
}

/// What stands beside numbers on each drawing.
#[test]
fn the_furniture_of_a_drawing_asks_nothing() {
    for (name, drawn) in [
        ("underline", "334 201.5 m 347 201.5 l S\n".to_string()),
        ("extension line", "350 180 m 350 230 l S\n".into()),
        ("corner of the part", "349 230 m 349 205 l 400 205 l S\n".into()),
        (
            "dashed edge",
            "350 215 m 350 211 l S 350 209 m 350 205 l S 350 203 m 350 199 l S\n".into(),
        ),
        (
            "hatching",
            "349 200 m 359 210 l S 352 200 m 362 210 l S 355 200 m 365 210 l S 349 203 m 356 210 l S\n"
                .into(),
        ),
        (
            "arrow of a neighbour",
            "349 206 m 356 207.2 l 356 204.8 l f 349 206 m 385 206 l S\n".into(),
        ),
        (
            "open arrow",
            "349 206 m 385 206 l S 349 206 m 355 208 l S 349 206 m 355 204 l S\n".into(),
        ),
        (
            "short arrow",
            "349 206 m 354 207 l 354 205 l f 349 206 m 361 206 l S\n".into(),
        ),
        (
            "arrows above and below",
            "340.5 226 m 340.5 217 l S 340.5 217 m 339.3 224 l 341.7 224 l f 340.5 186 m 340.5 195 l S 340.5 195 m 339.3 188 l 341.7 188 l f\n"
                .into(),
        ),
        (
            "balloon",
            round(361.0, 206.5, 8.0) + &text("7", 358.2, 203.0),
        ),
        ("a speck", "350 206 m 350.3 206 l 350.3 206.3 l f\n".into()),
        ("a frame around it", "332 200.5 17 12 re S\n".into()),
    ] {
        let doubts = size(&drawn).doubts;
        let ours = |d: &&Doubt| matches!(d, Doubt::Beside | Doubt::OddSign);
        assert_eq!(doubts.iter().find(ours), None, "{name}: {doubts:?}");
    }
}

/// The sign of the next number is not one behind this number.
#[test]
fn the_sign_of_a_neighbour_is_its_own() {
    let hole = leader("", 100.0, 200.0, 6.0);
    let said = text("50", 148.0, 196.5) + &diameter(165.0, 200.0) + &text("6", 170.0, 196.5);
    let all = read(&(hole + &said));
    for s in &all.sizes {
        assert!(!s.doubts.contains(&Doubt::Beside), "{s:?}");
    }
}

/// A depth has no line of its own to compare with: its note asks.
#[test]
fn a_note_asks_too() {
    let blot = "300 103 m 303 103 l 304 106 l 303 110 l 300 110 l h f\n";
    let note = |more: &str| {
        let all = read(&(text("M6X1", 307.0, 103.0) + more));
        let [note] = &all.notes[..] else {
            panic!("{:#?}", all.notes)
        };
        note.doubts.contains(&Doubt::Beside)
    };
    assert!(note(blot) && !note(""));
}

/// Hatching so dense that nobody can tell what belongs to the number.
#[test]
fn a_crowd_of_strokes_asks() {
    let stroke = |i: u32| {
        let x = 349.0 + 0.02 * f64::from(i);
        format!("{x} 204 m {} 209 l S\n", x + 1.0)
    };
    assert!(is_marked(&(0..400).map(stroke).collect::<String>()));
}

/// Thousands of rounds over each other at hundreds of numbers: the page has an end, a result or a clear refusal.
#[test]
fn a_hostile_page_has_an_end() {
    let mut content = two();
    for i in 0..400 {
        let (x, y) = (
            20.0 + 28.0 * f64::from(i % 20),
            20.0 + 14.0 * f64::from(i / 20),
        );
        content += &text("25", x, y);
        for k in 0..60 {
            content += &round(x + 16.0, y + 3.0, 1.0 + 0.03 * f64::from(k));
        }
    }
    match with(&content).read().and_then(|page| page.sizes()) {
        Ok(_) | Err(Refusal::Crowded | Refusal::TooMuch) => {}
        Err(why) => panic!("{why}"),
    }
}

#[test]
fn the_question_is_a_plain_sentence() {
    let said = Doubt::Beside.to_string();
    assert!(said.contains("beside this number") && said.contains("Compare"));
    let all = read(&leader("R20", 300.0, 200.0, 40.0));
    assert!(one(&all, "R20").sure());
}
