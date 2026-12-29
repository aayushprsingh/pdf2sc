//! Lines of one width that only their color tells apart (#188): those of the sizes get a thinner pen. Original code.

mod common;

use common::drawn::{length, two};
use common::{Sheet, with};
use pdf2sc_reader::{Page, Pen};

/// How wide the lines of this color are, before and after. All others stay as they are.
fn widths(sheet: &Sheet, color: [u8; 3]) -> Vec<f64> {
    let mut page = sheet.read().unwrap();
    let sizes = page.sizes().unwrap();
    page.thin_by_color(&sizes);
    of_color(&page, color)
}

fn of_color(page: &Page, color: [u8; 3]) -> Vec<f64> {
    let pens = page.lines.iter().filter_map(|(_, pen)| pen.as_ref());
    let its = |p: &&Pen| p.color == Some(color);
    let mut out: Vec<f64> = pens.filter(its).map(|p| p.width).collect();
    out.sort_by(f64::total_cmp);
    out.dedup();
    out
}

const BLACK: [u8; 3] = [0, 0, 0];
const RED: [u8; 3] = [153, 0, 0];

const BLUE: [u8; 3] = [0, 0, 255];

/// Two views, whose edges are in line with the marks of the sizes.
const VIEWS: &str = "60 150 200 80 re S 340 150 100 80 re S\n";

/// Three sizes in red, and a black part. `more` is drawn too.
fn sheet(more: &str) -> Sheet {
    let red = "0.6 0 0 RG 0.6 0 0 rg\n";
    let sizes = two() + &length("80", 60.0, 100.0, 160.0);
    with(&format!("{red}{sizes}0 0 0 RG {VIEWS}{more}"))
}

#[test]
fn the_lines_of_the_sizes_are_thinner_than_the_edges() {
    let all = sheet("");
    assert_eq!(widths(&all, RED), [0.5]);
    assert_eq!(widths(&all, BLACK), [1.0]);
}

#[test]
fn pale_and_dashed_lines_are_thinner_too() {
    let more = "0.88 G 400 150 m 450 150 l S 0 0 1 RG [6 3] 0 d 400 160 m 450 160 l S [] 0 d 0 1 0 RG 400 170 m 450 170 l S\n";
    let all = sheet(more);
    assert_eq!(widths(&all, [224, 224, 224]), [0.5]);
    assert_eq!(widths(&all, [0, 0, 255]), [0.5]);
    assert_eq!(widths(&all, [0, 255, 0]), [1.0]);
}

/// Then the width says what an edge is, and the color nothing.
#[test]
fn on_a_sheet_with_two_widths_nothing_changes() {
    let all = sheet("2 w 400 150 m 450 150 l S\n");
    assert_eq!(widths(&all, RED), [1.0]);
}

/// Two sizes are not enough, and a sheet all in red has no edges in another color.
#[test]
fn a_color_that_says_nothing_changes_nothing() {
    let red = "0.6 0 0 RG 0.6 0 0 rg\n";
    let part = format!("0 0 0 RG {VIEWS}");
    assert_eq!(widths(&with(&format!("{red}{}{part}", two())), RED), [1.0]);
    let sizes = two() + &length("80", 60.0, 100.0, 160.0);
    let mut all = with("");
    all.content = format!("{red}{sizes}{VIEWS}");
    assert_eq!(widths(&all, RED), [1.0]);
}

/// Middle lines that are drawn whole in the color of the sizes stand at marks too, but they are no edges.
#[test]
fn middle_lines_in_the_color_of_the_sizes_are_no_edges() {
    let cross = |x: u32| format!("{x} 190 m {x} 181 l S {x} 190 m {x} 199 l S\n");
    let red = "0.6 0 0 RG\n";
    let all = sheet(&format!("{red}{}{}{}", cross(60), cross(260), cross(340)));
    assert_eq!(widths(&all, RED), [0.5]);
    assert_eq!(widths(&all, BLACK), [1.0]);
}

/// The part and its sizes in black: the other color is that of the frame, or also of middle lines or a table in line with some marks.
#[test]
fn another_color_that_is_not_that_of_the_edges_changes_nothing() {
    let sizes = two() + &length("80", 60.0, 100.0, 160.0);
    let frame = "0 0 1 RG 10 10 580 380 re S\n";
    let middles = "60 240 m 60 300 l S 260 240 m 260 300 l S 340 240 m 340 300 l S\n";
    let table = "60 240 200 30 re S\n";
    for blue in [
        frame.to_string(),
        format!("{frame}{middles}"),
        format!("{frame}{table}"),
    ] {
        let all = with(&format!("{sizes}{VIEWS}{blue}"));
        assert_eq!(widths(&all, BLACK), [1.0], "{blue}");
        assert_eq!(widths(&all, BLUE), [1.0], "{blue}");
    }
}
