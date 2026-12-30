//! Signs before a number that are filled shapes and no text (#301): known by their shape when the sheet confirms them, else the size
//! asks. The shapes and the sheets are made here. Original code.

mod common;

use common::drawn::{arm, length, others_are_sure, read, round, sizes_of};
use common::{text, with};
use pdf2sc_reader::sizes::{Doubt, Kind, Size, Sizes};

type Way = &'static [[f64; 2]];

/// Letters and signs 7 high, from 0 on, as a font paints them: a hole goes around the other way.
const R: &[Way] = &[
    &[
        [0.0, 0.0],
        [0.0, 7.0],
        [4.0, 7.0],
        [5.0, 6.0],
        [5.0, 4.2],
        [4.0, 3.4],
        [5.2, 0.0],
        [4.1, 0.0],
        [3.0, 3.0],
        [1.0, 3.0],
        [1.0, 0.0],
    ],
    &[
        [1.0, 4.0],
        [3.6, 4.0],
        [4.0, 4.4],
        [4.0, 5.6],
        [3.6, 6.0],
        [1.0, 6.0],
    ],
];
const P: &[Way] = &[
    &[
        [0.0, 0.0],
        [0.0, 7.0],
        [4.0, 7.0],
        [5.0, 6.0],
        [5.0, 4.0],
        [4.0, 3.0],
        [1.0, 3.0],
        [1.0, 0.0],
    ],
    &[
        [1.0, 4.0],
        [3.6, 4.0],
        [4.0, 4.4],
        [4.0, 5.6],
        [3.6, 6.0],
        [1.0, 6.0],
    ],
];
const SQUARE: &[Way] = &[
    &[[0.0, 0.0], [0.0, 6.0], [6.0, 6.0], [6.0, 0.0]],
    &[[0.7, 0.7], [5.3, 0.7], [5.3, 5.3], [0.7, 5.3]],
];
const BORE: &[Way] = &[&[
    [0.0, 0.0],
    [0.0, 4.0],
    [0.7, 4.0],
    [0.7, 0.7],
    [6.8, 0.7],
    [6.8, 4.0],
    [7.5, 4.0],
    [7.5, 0.0],
]];
const DEPTH: &[Way] = &[&[
    [2.6, 0.0],
    [0.4, 3.0],
    [2.2, 3.0],
    [2.2, 6.2],
    [0.0, 6.2],
    [0.0, 7.0],
    [5.2, 7.0],
    [5.2, 6.2],
    [3.0, 6.2],
    [3.0, 3.0],
    [4.8, 3.0],
]];

fn painted(sign: &[Way], x: f64, y: f64) -> String {
    let mut out = String::new();
    for way in sign {
        for (i, [u, v]) in way.iter().enumerate() {
            let step = if i == 0 { 'm' } else { 'l' };
            out += &format!("{} {} {step} ", x + u, y + v);
        }
        out += "h ";
    }
    out + "f\n"
}

fn with_number<'a>(all: &'a Sizes, number: &str) -> &'a Size {
    let found = all.sizes.iter().find(|s| s.text.ends_with(number));
    found.unwrap_or_else(|| panic!("no {number}: {all:#?}"))
}

/// A leader to a round of 40 points, which are 20 mm, with a sign before the number.
fn at_round(sign: &str, number: &str) -> String {
    arm(300.0, 200.0, 40.0) + sign + &text(number, 392.0, 196.5)
}

#[test]
fn a_radius_that_fits_the_scale_has_no_mark() {
    let all = read(&at_round(&painted(R, 384.5, 196.5), "20"));
    let size = with_number(&all, "20");
    assert_eq!((&size.text[..], size.kind), ("R20", Kind::Radius));
    assert!(size.sure(), "{size:?}");
    others_are_sure(&all);
}

#[test]
fn a_radius_that_nothing_confirms_asks() {
    let sign = painted(R, 384.5, 196.5);
    let all = sizes_of(&with(&at_round(&sign, "20")));
    let size = with_number(&all, "20");
    assert_eq!(size.kind, Kind::Radius);
    assert_eq!(size.doubts, [Doubt::ByShape('R')]);
    // It does not fit.
    let all = read(&at_round(&sign, "25"));
    let size = with_number(&all, "25");
    assert!(size.doubts.contains(&Doubt::DoesNotFit), "{size:?}");
}

#[test]
fn a_letter_like_it_is_none_and_asks() {
    let all = read(&at_round(&painted(P, 384.5, 196.5), "20"));
    let size = with_number(&all, "20");
    assert!(
        !size.text.starts_with('R') && size.doubts.contains(&Doubt::Beside),
        "{size:?}"
    );
}

/// The last letter of a word that is painted, as in FOR 20, is no sign for sure.
#[test]
fn the_end_of_a_painted_word_asks() {
    let word = painted(P, 377.5, 196.5) + &painted(R, 384.5, 196.5);
    let all = read(&at_round(&word, "20"));
    let size = with_number(&all, "20");
    assert!(size.doubts.contains(&Doubt::Beside), "{size:?}");
}

#[test]
fn a_square_is_said() {
    let sheet = length("40", 300.0, 200.0, 80.0) + &painted(SQUARE, 327.0, 203.0);
    let all = read(&sheet);
    let size = with_number(&all, "40");
    assert!(size.words.iter().any(|w| w == "square"), "{size:?}");
    assert!(!size.doubts.contains(&Doubt::Beside), "{size:?}");
}

/// The sign stands before a Ø that is text. The size fits its round, and that confirms it as in decision 188.
#[test]
fn a_counterbore_and_a_depth_are_read() {
    let hole = arm(100.0, 200.0, 12.0) + &text("\\33012", 165.0, 196.5);
    let all = read(&(hole.clone() + &painted(BORE, 155.0, 196.5)));
    let size = with_number(&all, "12");
    let said = "Of a counterbore.";
    assert!(size.told.iter().any(|t| t == said), "{size:?}");
    assert!(size.doubts.is_empty(), "{size:?}");
    // Nothing is compared with the depth, so it asks.
    let deep = painted(DEPTH, 165.0, 185.0) + &text("5", 172.0, 185.0);
    let all = read(&(hole + &deep));
    let depth = all.notes.iter().find(|n| n.text.contains('↧'));
    let depth = depth.unwrap_or_else(|| panic!("{all:#?}"));
    assert!(depth.doubts.contains(&Doubt::ByShape('↧')), "{depth:?}");
}

/// A shape of too many corners is not kept, so its form is not known.
#[test]
fn a_shape_of_too_many_corners_asks() {
    let mut blot = String::from("391 200 m\n");
    for i in 0..900 {
        let (up, right) = (f64::from(i) * 0.007).sin_cos();
        let r = if i % 2 == 0 { 3.0 } else { 2.5 };
        blot += &format!("{} {} l\n", 388.0 + r * right, 200.0 + r * up);
    }
    let all = read(&at_round(&(blot + "h f\n"), "20"));
    let size = with_number(&all, "20");
    assert!(size.doubts.contains(&Doubt::Beside), "{size:?}");
}

/// The sign of the number before is not taken for this one, and a triangle can be an arrow.
#[test]
fn what_belongs_to_others_is_no_sign() {
    let far = painted(R, 370.0, 196.5) + &text("7", 377.0, 196.5);
    let all = read(&at_round(&far, "20"));
    assert!(!with_number(&all, "20").text.starts_with('R'), "{all:#?}");
    let all = read(&(round(100.0, 100.0, 9.0) + &length("40", 300.0, 200.0, 80.0)));
    assert!(with_number(&all, "40").sure());
}
