//! Letters that are drawn as lines on a sheet whose other texts are read (#50): they are told, and a size beside them asks. What only
//! looks a little like letters is not. Original code.

mod common;

use common::drawn::{length, one, others_are_sure, round, sizes_of, strokes, two};
use common::{Sheet, text, with};
use pdf2sc_reader::sizes::{Doubt, NoSizes, Topic};

/// How many drawn words the sheet with this on it tells.
fn told(more: &str) -> usize {
    let page = with(&(two() + more)).read().unwrap();
    let sizes = page.sizes().unwrap();
    let all = page.asides(&sizes);
    let drawn = all.iter().find(|a| a.topic == Topic::Drawn);
    let count = drawn.map_or(0, |a| a.each[0][0].parse().unwrap());
    assert_eq!(count, sizes.drawn.len());
    count
}

#[test]
fn a_drawn_word_is_told_beside_sizes_that_are_read() {
    let word = strokes("2053", 300.0, 200.0);
    assert_eq!(told(&word), 1);
    // Upright, from below.
    let upright = format!("q 0 1 -1 0 600 -100 cm\n{word}Q\n");
    assert_eq!(told(&(word.clone() + &upright)), 2);
    others_are_sure(&sizes_of(&with(&(two() + &word))));
}

/// The strokes behind the 50 can be its tolerance.
#[test]
fn a_size_beside_drawn_letters_asks() {
    let sizes = sizes_of(&with(&(two() + &strokes("205", 402.0, 343.0))));
    assert!(one(&sizes, "50").doubts.contains(&Doubt::DrawnText));
    assert!(one(&sizes, "100").sure());
}

#[test]
fn what_only_looks_like_letters_is_not_told() {
    let row = |one: &dyn Fn(f64) -> String| (0..8).map(|i| one(f64::from(i))).collect::<String>();
    let holes = row(&|i| round(300.0 + 12.0 * i, 200.0, 4.0));
    let hatch = row(&|i| format!("{} 200 m {} 210 l S\n", 300.0 + 5.0 * i, 310.0 + 5.0 * i));
    let teeth = row(&|i| {
        let x = 300.0 + 10.0 * i;
        format!("{x} 200 m {} 208 l {} 200 l S\n", x + 4.0, x + 8.0)
    });
    for (name, more) in [("holes", holes), ("hatch", hatch), ("teeth", teeth)] {
        assert_eq!(told(&more), 0, "{name}");
    }
    // The same letters as a text too: nothing is lost.
    let both = strokes("2053", 300.0, 200.0) + &text("2053", 300.0, 200.0);
    assert_eq!(told(&both), 0);
}

fn no_sizes(sheet: &Sheet) -> Option<NoSizes> {
    let page = sheet.read().unwrap();
    page.no_sizes(&page.sizes().unwrap())
}

const PICTURE: &str = "q 240 0 0 180 150 150 cm BI /W 1 /H 1 /CS /G /BPC 8 /F /AHx ID 80> EI Q\n";

#[test]
fn a_page_number_is_no_size() {
    let number = text("17", 295.0, 20.0);
    let rule = "200 34 m 400 34 l S\n";
    let caption = text("FIG. 4. A PLATE", 250.0, 130.0);
    let alone = Some(NoSizes::Alone {
        texts: vec!["17".into()],
    });
    assert_eq!(no_sizes(&with(&number)), alone);
    assert_eq!(no_sizes(&with(&(number.clone() + rule))), alone);
    let book = number.clone() + rule + &caption + PICTURE;
    assert_eq!(no_sizes(&with(&book)), Some(NoSizes::PartPicture));
    // With a size at its line, or with a dimension line that has none, the sheet has a drawing of its own.
    for own in [
        length("50", 60.0, 100.0, 80.0),
        length("", 60.0, 100.0, 80.0),
    ] {
        assert_eq!(no_sizes(&with(&(book.clone() + &own))), None);
        assert_eq!(no_sizes(&with(&(number.clone() + &own))), None);
    }
    // Lines end at the ends of this one: a size whose arrows are not known.
    let odd = "270 10 m 270 40 l S 330 10 m 330 40 l S 270 32 m 330 32 l S\n";
    assert_eq!(no_sizes(&with(&(number + odd))), None);
}
