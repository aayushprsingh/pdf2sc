//! Edges and the lines of sizes in one pen and one color (#312): those of the sizes get a thinner pen. Original code.

mod common;

use common::drawn::{length, two};
use common::{Sheet, with};

/// Two views with a gap below the lines that lead to the sizes.
const VIEWS: &str = "60 200 200 100 re S 340 200 100 100 re S\n";

/// How many lines keep the widest pen, and how many were taken.
fn edges(sheet: &Sheet) -> (usize, usize) {
    let mut page = sheet.read().unwrap();
    let taken = page.thin_by_one_pen();
    assert_eq!(taken, page.one_pen);
    let pens = page.lines.iter().filter_map(|(_, pen)| pen.as_ref());
    let widest = pens.clone().map(|p| p.width).fold(0.0, f64::max);
    (pens.filter(|p| p.width > 0.8 * widest).count(), taken)
}

/// The eight edges of the views stay, and the line that each sheet of these tests has. A dimension line and the two lines that
/// lead to it are taken by the arrows, three for each size.
#[test]
fn lines_with_arrows_and_what_hangs_on_them_are_no_edges() {
    let (kept, taken) = edges(&with(&format!("{}{VIEWS}", two())));
    assert_eq!((kept, taken), (9, 6));
}

/// An edge that an arrow points at stays: the line behind the arrow is taken, and not the one before it.
#[test]
fn an_edge_at_the_point_of_an_arrow_stays() {
    let step = "60 250 m 260 250 l S\n";
    let inside = length("60", 100.0, 280.0, 120.0);
    let (kept, taken) = edges(&with(&format!("{}{VIEWS}{step}{inside}", two())));
    assert_eq!(kept, 10);
    assert!(taken >= 7, "{taken}");
}

/// A sheet whose sizes have a thinner pen already says it by that, and nothing is taken.
#[test]
fn a_sheet_with_two_pens_is_left_alone() {
    let sizes = two();
    let (_, taken) = edges(&with(&format!("0.3 w {sizes}1 w {VIEWS}")));
    assert_eq!(taken, 0);
}

/// Views alone have nothing that tells of a size.
#[test]
fn a_sheet_without_arrows_is_left_alone() {
    assert_eq!(edges(&with(VIEWS)), (9, 0));
}

/// A frame, and the sign in a title block, can have a wider pen than the part. No arrow is near them, so the part's own pen is asked.
#[test]
fn a_wider_sign_far_from_all_arrows_is_not_the_pen_of_the_edges() {
    let count = |sign: &str| {
        let page = with(&format!("{sign}{}{VIEWS}", two())).read().unwrap();
        page.of_sizes().lines.iter().filter(|l| l.1).count()
    };
    assert_eq!(count(""), 6);
    assert_eq!(count("3 w 560 10 20 14 re S 1 w "), 6);
}
