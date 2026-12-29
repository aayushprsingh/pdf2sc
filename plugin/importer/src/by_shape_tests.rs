//! A depth whose sign ↧ only its shape in the font tells (#188): the part that is built with it says so in the report and at the
//! parameter. The sheet and its font are made here: a plate with one blind hole. Original code.

use crate::both_tests::common::drawn::{arm, length};
use crate::both_tests::common::font::{Table, depth, font, objects};
use crate::both_tests::common::{Sheet, text};
use crate::open;
use crate::tests::{MODEL, StandIn, built_from};
use std::f64::consts::PI;

/// An upright dimension with its number on the left.
fn upright(number: &str, x: f64, y: f64, long: f64) -> String {
    format!(
        "q 0 1 -1 0 {x} {y} cm\n{}Q\n",
        length(number, 0.0, 0.0, long)
    )
}

/// 120 x 60 x 20 mm, two points for each mm; the hole of 12 mm is 9 mm deep. The file names the letter of the sign as `named`.
fn plate(named: char) -> Vec<u8> {
    let arm = arm(180.0, 240.0, 12.0);
    let (hole, leader) = arm.split_once('\n').expect("a round and its leader");
    let views = "1.5 w 60 180 240 120 re S 60 80 240 40 re S 330 180 40 120 re S\n";
    let hidden = "0.5 w [4 2] 0 d 168 120 m 168 102 l S 192 120 m 192 102 l S 168 102 m 192 102 l S 330 228 m 348 228 l S 330 252 m 348 252 l S 348 228 m 348 252 l S [] 0 d\n";
    let sign = "BT /F2 10 Tf 1 0 0 1 260 236.5 Tm <0001> Tj ET\n";
    let callout = text("\\33012", 240.0, 236.5) + sign + &text("9", 267.0, 236.5);
    let lengths = length("120", 60.0, 330.0, 240.0)
        + &length("60", 60.0, 312.0, 120.0)
        + &upright("60", 26.0, 180.0, 120.0)
        + &upright("30", 46.0, 180.0, 60.0)
        + &upright("20", 30.0, 80.0, 40.0);
    let mut sheet = Sheet {
        content: format!(
            "{views}{hole}\n{hidden}{leader}{callout}{lengths}{}",
            text("ALL DIMENSIONS IN MM", 400.0, 60.0)
                + &text("THIRD ANGLE PROJECTION", 400.0, 30.0)
        ),
        fonts: "/F2 7 0 R",
        ..Sheet::default()
    };
    sheet
        .more
        .extend(objects(7, &font(&[(named, depth())], Table::Unicode)));
    sheet.bytes()
}

#[test]
fn a_depth_by_its_shape_is_marked_in_the_part() {
    for (named, asks) in [('x', true), ('↧', false)] {
        let built = built_from(plate(named));
        let volume = 120.0 * 60.0 * 20.0 - PI * 36.0 * 9.0;
        assert!((built.solid.volume() / volume - 1.0).abs() < 1e-3);
        let mut host = StandIn::new(&built.solid);
        let opened = open(plate(named), "x.pdf", MODEL, &mut host).expect("opened");
        let report = opened.report.to_string();
        assert_eq!(report.contains("is the sign ↧ right?"), asks, "{report}");
        let mark = "It is read by its shape";
        assert_eq!(opened.design.contains(mark), asks);
    }
}
