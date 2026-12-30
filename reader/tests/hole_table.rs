//! The places of holes from a table of X, Y and a diameter, counted from a marked origin (#201), on a made-up sheet. Original code.

mod common;

use common::drawn::sizes_of;
use common::holes::{HEADS, ORIGIN, ROWS, Row, origin, plate, sheet, table};
use common::{text, with};
use pdf2sc_reader::sizes::{Holes, Kind, Sizes};

fn of(all: &Sizes, kind: Kind) -> Vec<(f64, &str)> {
    let its = all.sizes.iter().filter(|s| s.kind == kind);
    let its = its.filter_map(|s| Some((s.value?, s.told.first()?.as_str())));
    let mut its: Vec<_> = its.collect();
    its.sort_by(|a, b| a.partial_cmp(b).unwrap());
    its
}

fn holes_of(rows: &[Row]) -> Option<Holes> {
    sizes_of(&sheet(HEADS, rows)).holes
}

#[test]
fn each_row_is_a_hole_at_the_circle_that_it_fits() {
    let all = sizes_of(&sheet(HEADS, &ROWS));
    let holes = all.holes.as_ref().expect("a table");
    assert!(holes.off.is_empty(), "{holes:?}");
    assert_eq!(holes.origin.map(f64::round), [ORIGIN[0], 400.0 - ORIGIN[1]]);
    assert_eq!(holes.said, "REF (0,0)");
    let wide: Vec<f64> = of(&all, Kind::Diameter).iter().map(|d| d.0).collect();
    assert_eq!(wide, [8.0, 8.0, 10.0, 10.0]);
    // One length for all holes in one line, and none twice.
    let places = [
        (25.0, "From the table of holes: X of H1, H4"),
        (25.0, "From the table of holes: Y of H1, H2"),
        (25.0, "From the table of holes: Y of H3, H4"),
        (60.0, "From the table of holes: X of H2, H3"),
    ];
    assert_eq!(of(&all, Kind::Length), places);
    assert!(all.sizes.iter().all(|s| s.sure()), "{:#?}", all.sizes);
}

#[test]
fn a_row_that_fits_no_circle_is_named() {
    for (n, wrong, said) in [
        (1, ["H2", "58", "25", "\\33010"], "H2: X 58, Y 25, Ø10"),
        (1, ["H2", "60", "26", "\\33010"], "H2: X 60, Y 26, Ø10"),
        (2, ["H3", "60", "-25", "\\33010"], "H3: X 60, Y -25, Ø10"),
        // Its circle has a row already.
        (3, ["H4", "60", "-25", "\\3308"], "H4: X 60, Y -25, Ø8"),
    ] {
        let mut rows = ROWS;
        rows[n] = wrong;
        let off = holes_of(&rows).expect("a table").off;
        let texts: Vec<&str> = off.iter().map(|o| o.text.as_str()).collect();
        assert_eq!(texts, [said]);
    }
}

/// What can only be read in part, or says more of a hole than its place and its diameter, is left as it was.
#[test]
fn another_table_is_not_taken() {
    for row in [
        ["H2", "60", "", "\\33010"],
        ["H2", "60", "25", "M6"],
        ["H1", "60", "25", "\\33010"],
    ] {
        let mut rows = ROWS;
        rows[1] = row;
        assert_eq!(holes_of(&rows), None, "{row:?}");
    }
    assert_eq!(holes_of(&ROWS[..1]), None);
    let with_more = |more: &str| {
        let all = plate() + &origin() + &table(HEADS, &ROWS) + more;
        sizes_of(&with(&all)).holes
    };
    assert!(with_more("").is_some());
    assert_eq!(with_more(&text("DEPTH", 560.0, 280.0)), None);
    assert_eq!(with_more(&text("12", 560.0, 264.0)), None);
    // Two texts that say (0,0), or none.
    assert_eq!(with_more(&text("\\(0,0\\)", 20.0, 20.0)), None);
    let none = plate() + &table(HEADS, &ROWS);
    assert_eq!(sizes_of(&with(&none)).holes, None);
}
