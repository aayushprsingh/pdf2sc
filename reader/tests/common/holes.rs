//! A made-up plate of 120 x 80 mm, two points for a mm: the places of its holes stand only in a table, counted from the crossing of
//! its two axes, and its holes are drawn thinner than its outline. For the tests of the reader and of the importer. Original code.

use super::drawn::{length, round};
use super::{Sheet, text, with};

/// The name, X, Y and the diameter as the table writes them.
pub type Row<'a> = [&'a str; 4];

pub const ROWS: [Row<'static>; 4] = [
    ["H1", "-25", "25", "\\33010"],
    ["H2", "60", "+25", "\\33010"],
    ["H3", "60", "-25", "\\3308"],
    ["H4", "-25", "-25", "\\3308"],
];
pub const HEADS: [&str; 4] = ["NO", "X", "Y", "\\330"];
const COLUMNS: [f64; 4] = [420.0, 455.0, 490.0, 530.0];
/// Where the axes cross.
pub const ORIGIN: [f64; 2] = [200.0, 160.0];

pub fn table(heads: [&str; 4], rows: &[Row]) -> String {
    let mut out = String::new();
    for (i, row) in std::iter::once(&heads).chain(rows).enumerate() {
        for (said, x) in row.iter().zip(COLUMNS) {
            out += &text(said, x, 280.0 - 16.0 * i as f64);
        }
    }
    out
}

/// A length from this height on upward, its line on the left of the part.
fn upward(number: &str, x: f64, y: f64, long: f64) -> String {
    let own = length(number, 0.0, 0.0, long);
    format!("q 0 1 -1 0 {x} {y} cm\n{own}Q\n")
}

/// The plate with its four holes, its sizes and the axes, without the table and the mark of the origin.
pub fn plate() -> String {
    let mut out = String::from("1.6 w 120 80 240 160 re S\n1.2 w\n");
    for [x, y, r] in [
        [150.0, 210.0, 10.0],
        [320.0, 210.0, 10.0],
        [320.0, 110.0, 8.0],
        [150.0, 110.0, 8.0],
    ] {
        out += &round(x, y, r);
    }
    out += "0.5 w [12 3 3 3] 0 d 112 160 m 368 160 l S 200 72 m 200 248 l S [] 0 d\n";
    out += &length("120", 120.0, 300.0, 240.0);
    out += &length("40", 120.0, 274.0, 80.0);
    out += &upward("80", 60.0, 80.0, 160.0);
    out += &upward("40", 88.0, 80.0, 80.0);
    out + &text("ALL DIMENSIONS IN MM", 400.0, 60.0)
}

/// The small circle at the origin, as wide as those of the holes, with its text.
pub fn origin() -> String {
    let mark = round(ORIGIN[0], ORIGIN[1], 2.0);
    format!("1.2 w {mark}0.5 w ") + &text("REF \\(0,0\\)", 206.0, 163.0)
}

pub fn sheet(heads: [&str; 4], rows: &[Row]) -> Sheet {
    with(&(plate() + &origin() + &table(heads, rows)))
}
