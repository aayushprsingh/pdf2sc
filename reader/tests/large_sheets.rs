//! The picture of a large sheet stays small enough for a plugin, which gets 128 MiB for everything (#301). Original code.
#![cfg(feature = "picture")]

mod common;

use common::{Sheet, with};
use pdf2sc_reader::{Drawing, Turn};

/// The most pixels of a picture.
const MOST: f64 = 16_777_216.0;

/// The pixels of the picture of a sheet of so many points.
fn pixels(box_: &'static str, turn: Option<Turn>) -> [f64; 2] {
    let sheet = Sheet { box_, ..with("") };
    let drawing = Drawing::open(sheet.bytes()).expect("a drawing");
    let picture = drawing.paint_turned(0, turn).expect("a page");
    picture.expect("a picture").pixels().map(f64::from)
}

#[test]
fn the_picture_of_a0_has_an_area_that_fits() {
    let [w, h] = pixels("0 0 3370 2384", None);
    assert!(w * h <= MOST && w * h > 0.99 * MOST, "{w} x {h}");
    assert!((w / h - 3370.0 / 2384.0).abs() < 0.002, "{w} x {h}");
}

/// While it is turned it is there twice.
#[test]
fn a_picture_that_is_turned_has_half_of_it() {
    let quarter = Turn {
        quarters: 1,
        askew: 0.0,
    };
    let [w, h] = pixels("0 0 2384 3370", Some(quarter));
    assert!(w * h <= MOST / 2.0 && w * h > 0.49 * MOST, "{w} x {h}");
}

/// Up to A1 there are two pixels for each point, as before.
#[test]
fn a1_keeps_all_its_pixels() {
    assert_eq!(pixels("0 0 2384 1684", None), [4768.0, 3368.0]);
}

/// The longer side has a limit of its own.
#[test]
fn a_long_roll() {
    assert_eq!(pixels("0 0 20000 200", None), [8000.0, 80.0]);
}
