//! A round whose size is a plain length across it (#163): taken only where nothing else can be meant, and said. Else it is the
//! question about a round without a size, as before.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, round};
use common::spanned::{C, long, plate, two_small};
use common::{asked, built, told};

const TAKEN: &str = "is taken as the size of a round in the front view";
const BARE: &str = "a circle without a size";

#[test]
fn a_length_from_side_to_side_of_a_round_is_its_size_and_says_so() {
    let file = plate(30.0, long);
    built(&file, "a plate of");
    let text = told(&file);
    assert!(text.contains(TAKEN), "{text}");
}

#[test]
fn a_length_from_its_middle_to_its_side_is_its_radius() {
    let half = |d: &mut Drawing| d.sizes.push(across(10.0, C[0], C[0] + 30.0, 285.0));
    let file = plate(30.0, half);
    built(&file, "a plate of");
    let text = told(&file);
    assert!(text.contains(TAKEN), "{text}");
}

/// The distance of the two small holes is as long as the large hole is wide, or nearly: it is about them, and the hole is asked for.
#[test]
fn the_distance_of_two_holes_above_a_round_is_not_its_size() {
    for r in [30.0, 29.7] {
        asked(&plate(r, two_small), BARE);
    }
}

/// A middle line or a hidden line at an end of the length: it can be about that.
#[test]
fn a_length_that_ends_at_something_else_too_is_not_its_size() {
    let chain = |d: &mut Drawing| {
        d.chain.push([C[0] + 30.0, 160.0, C[0] + 30.0, 260.0]);
        long(d);
    };
    let dashed = |d: &mut Drawing| {
        d.dashed.push([C[0] - 30.0, 150.0, C[0] - 30.0, 270.0]);
        long(d);
    };
    // The tip of a diamond: two slanted lines meet there, and none stands across the length.
    let tip = |d: &mut Drawing| {
        let x = C[0] + 30.0;
        d.solid.push([x, 262.0, x + 6.0, 256.0]);
        d.solid.push([x, 262.0, x + 6.0, 268.0]);
        long(d);
    };
    asked(&plate(30.0, chain), BARE);
    asked(&plate(30.0, dashed), BARE);
    asked(&plate(30.0, tip), BARE);
}

/// A round with a size of its own keeps it, and a length across it that fits nothing else is not passed over.
#[test]
fn a_length_across_a_round_with_a_size_is_not_passed_over() {
    let both = |d: &mut Drawing| {
        let own = round("diameter", 20.0, C, 30.0, [0.3, 0.8, 1.3]);
        d.sizes.push(own);
        d.sizes.push(across(21.0, C[0] - 30.0, C[0] + 30.0, 285.0));
    };
    let file = plate(30.0, both);
    asked(&file, "a size that no place of the part goes by");
}
