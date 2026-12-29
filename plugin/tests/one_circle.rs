//! Two arcs of one circle in a file that rounds its places (#188): each gets a radius and a middle of its own, and the one size at
//! one of them is for both. Two rounds that are not one circle stay two. All drawings are made up.
//! Provenance: original code.

mod common;

use common::key::{key, over};
use common::sheet::{Drawing, round};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::{part, table};

fn told(d: &Drawing) -> String {
    let file = read(d.file().to_string().as_bytes()).ok().unwrap();
    let mut kept = Kept::new(file, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    part::lines(&kept, &rows).join("\n")
}

#[test]
fn two_arcs_of_one_circle_have_its_size() {
    let right = told(&key([0.0, 0.0], 0.0));
    assert!(right.starts_with("Will be built: "), "{right}");
    assert!(!right.contains("around one middle"), "{right}");
    for off in [[0.03, -0.03], [-0.03, 0.03], [0.0, 0.05]] {
        let [a, b] = [0, 1].map(|i| over(0.0, 8.04 + off[i], true)[2]);
        assert!((a - b).abs() > 0.3, "the two radii are not far apart");
        let told = told(&key(off, 0.0));
        assert!(told.contains(" is for arcs of about "), "{told}");
        assert!(told.contains("around one middle"), "{told}");
        let will = |text: &str| text.lines().next().map(String::from);
        assert_eq!(will(&told), will(&right), "{off:?}");
    }
}

#[test]
fn two_rounds_that_are_no_one_circle_stay_two() {
    // The lower one stands 1.5 mm farther down: as large, and no part of that circle. Or it is higher over the same chord.
    for d in [key([0.0, 0.0], 4.5), key([0.0, 0.8], 0.0)] {
        let told = told(&d);
        assert!(told.starts_with("The part cannot be built: "), "{told}");
        assert!(told.contains("round"), "{told}");
    }
}

/// Its printed sizes were enough before, and none may be lost: a size for two, or one at each arc.
#[test]
fn a_size_for_both_arcs_is_built_as_it_was() {
    let mut two = key([0.01, 0.05], 0.0);
    two.sizes[2].count = 2;
    let mut each = key([0.01, 0.05], 0.0);
    // The marks of each lie on its own arc, as the file draws it.
    let arcs = each.arcs.clone();
    each.sizes.remove(2);
    for [x, y, r, from, sweep] in arcs {
        let at = [0.3, 0.5, 0.7].map(|part| from + part * sweep);
        each.sizes.push(round("radius", 20.0, [x, y], r, at));
    }
    for (what, d) in [("two", two), ("each", each)] {
        let told = told(&d);
        assert!(told.starts_with("Will be built: "), "{what}: {told}");
        assert!(!told.contains("around one middle"), "{told}");
    }
}

/// It has no place, and only the second arc has no size: that is where it belongs, as before.
#[test]
fn a_radius_without_a_place_keeps_the_second_arc() {
    let mut d = key([0.01, 0.05], 0.0);
    let mut nowhere = d.sizes[2].clone();
    nowhere.points.clear();
    d.sizes.push(nowhere);
    let told = told(&d);
    assert!(told.starts_with("Will be built: "), "{told}");
    assert!(told.contains("the only round that it fits"), "{told}");
    assert!(!told.contains("around one middle"), "{told}");
}

/// Equal radii, and the lower arc stands 0.4 points farther down: that can be a longer part, so it is said.
#[test]
fn equal_arcs_with_two_middles_are_not_joined_without_a_word() {
    let told = told(&key([0.0, 0.0], 0.4));
    assert!(told.starts_with("Will be built: "), "{told}");
    assert!(told.contains("around one middle"), "{told}");
    assert!(told.contains("their middles are drawn "), "{told}");
}
