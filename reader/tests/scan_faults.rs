//! What real scans have and clean drawings have not: a made-up sheet for each fault that was found on them (#163). What is on the
//! sheets stands in common/faulty.rs. Original code.
#![cfg(feature = "picture")]

mod common;
#[path = "common/faulty.rs"]
mod faulty;
#[path = "common/worn.rs"]
mod worn;

use faulty::{Made, made};
use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{Doubt, Size, Sizes, Unit};
use worn::{painted, worn};

/// The sheet, painted and worn, as it is read.
fn read(of: &Made, dpi: f64, look: &str) -> Sizes {
    let clean = painted(of.sheet().bytes(), dpi);
    let page = Shot::open(&worn(&clean, look, dpi, 7).png()).and_then(|s| s.read());
    page.and_then(|p| p.sizes_in(Some(Unit::Mm))).unwrap()
}

/// How many of its ten numbers are read right. A wrong one always has a doubt of its own.
fn right(of: &Made, got: &Sizes) -> usize {
    let mut left = of.values();
    for s in &got.sizes {
        match left.iter().position(|v| s.value == Some(*v)) {
            Some(at) => drop(left.remove(at)),
            None => assert!(is_asked(s), "{} {s:?}", of.name),
        }
    }
    10 - left.len()
}

fn is_asked(s: &Size) -> bool {
    s.value.is_none() || s.doubts.iter().any(|d| *d != Doubt::Picture)
}

/// Ten lines of small print stand below ten sizes, whose letters are more than twice as high.
#[test]
fn sizes_are_read_beside_much_small_print() {
    for (name, look) in [("small print", "clean"), ("small print and points", "gray")] {
        let sheet = made(name);
        assert_eq!(right(sheet, &read(sheet, 150.0, look)), 10, "{name}");
    }
}

/// At 100 dpi the point of small letters has a pixel or two. It is read, or the size asks: 95.6 is never a plain 956.
#[test]
fn a_small_decimal_point_is_read_or_asked_about() {
    let sheet = made("points without a scale");
    for (look, least) in [("clean", 7), ("tilt", 4)] {
        assert!(right(sheet, &read(sheet, 100.0, look)) >= least, "{look}");
    }
}
