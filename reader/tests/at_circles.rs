//! A plain number across a whole circle, and a count alone at a leader (#301). All sheets are made here. Original code.

mod common;

use common::drawn::{arm, leader, length, one, others_are_sure, read, round};
use common::text;
use pdf2sc_reader::sizes::{Doubt, Kind, Size};

/// 40 points are 20 mm. The lines at the ends of the length go down to y = 170, and the circle has its middle at 166.
fn across(number: &str, wide: f64, more: &str) -> Size {
    let line = length(number, 60.0, 200.0, 40.0);
    let all = read(&(line + &round(80.0, 166.0, wide / 2.0) + more));
    others_are_sure(&all);
    let size = all
        .sizes
        .iter()
        .find(|s| s.at[0] < 120.0 && s.value == Some(20.0));
    size.expect("the size").clone()
}

#[test]
fn a_plain_number_across_a_circle_is_its_diameter_and_asks_for_the_sign() {
    let size = across("20", 40.0, "");
    assert_eq!((size.kind, size.text.as_str()), (Kind::Diameter, "Ø20"));
    assert_eq!(size.doubts, [Doubt::NoSign]);
    assert_eq!(size.points.len(), 3, "on the circle: {:?}", size.points);
}

#[test]
fn a_length_beside_a_circle_stays_one() {
    // The circle is smaller than the length, or a square as wide as it stands around it.
    let small = across("20", 30.0, "");
    let square = across("20", 40.0, "60 146 40 40 re S\n");
    for size in [small, square] {
        assert_eq!(size.kind, Kind::Length, "{size:?}");
        assert!(size.doubts.is_empty(), "{size:?}");
    }
    // Its sign is there.
    assert!(across("\\33020", 40.0, "").doubts.is_empty());
}

/// So many equal rounds from x = 60 on: the size at the first one, and this text at a leader to the second one.
fn counted(said: &str, many: u32, more: &str) -> Size {
    let first = leader("\\33010", 60.0, 250.0, 10.0);
    let second = arm(60.0, 200.0, 10.0) + &text(said, 113.0, 196.5);
    let others = (2..many).map(|i| round(60.0 + 40.0 * f64::from(i), 120.0, 10.0));
    let all = read(&(first + &second + &others.collect::<String>() + more));
    others_are_sure(&all);
    one(&all, "Ø10").clone()
}

#[test]
fn a_count_alone_at_a_leader_counts_the_holes_of_that_size() {
    for said in ["5X", "5x", "\\(5X\\)", "5 PLACES", "5 HOLES"] {
        let size = counted(said, 5, "");
        assert_eq!((size.count, size.counted), (5, true), "{said}: {size:?}");
        assert!(size.doubts.is_empty(), "{said}: {:?}", size.doubts);
    }
}

#[test]
fn it_asks_where_the_count_does_not_fit() {
    let few = counted("5X", 4, "");
    let circles = Doubt::Circles { said: 5, found: 4 };
    assert_eq!(few.doubts, [circles], "four are drawn");
    // Another size says that it is as large.
    let two = counted("5X", 5, &leader("\\33010.0", 200.0, 250.0, 10.0));
    assert!(
        two.doubts.contains(&Doubt::CountElsewhere("5X".into())),
        "{two:?}"
    );
}
