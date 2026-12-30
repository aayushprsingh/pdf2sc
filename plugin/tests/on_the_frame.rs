//! Lines in another width that hang on a frame as wide as the outlines (#302): a title block is counted with the frame, and what
//! can be a view of the part is a question or is named.
//! Provenance: original code.

mod common;

use common::{asked, built, draw, rectangle, shaft, told};
use serde_json::Value;

type L = [f64; 4];

const BESIDE: &str = "in other kinds of lines beside the views";

/// How wide and high the page of the shaft is.
fn page() -> [f64; 2] {
    let page = &shaft()["drawing"]["page"];
    ["width", "height"].map(|k| page[k].as_f64().unwrap())
}

/// The shaft in a frame as wide as its edges, down to this place, and thin lines.
fn framed(low: f64, thin: &[L]) -> Value {
    let mut file = shaft();
    let frame = rectangle(20.0, 20.0, page()[0] - 20.0, low);
    draw(&mut file, 1.4, "none", &frame, &[]);
    draw(&mut file, 0.7, "none", thin, &[]);
    file
}

/// Three lines that stand on the lower side of the frame, or on the right one.
fn block() -> Vec<L> {
    let [wide, high] = page();
    vec![
        [wide - 220.0, high - 20.0, wide - 220.0, high - 90.0],
        [wide - 110.0, high - 20.0, wide - 110.0, high - 90.0],
        [wide - 220.0, high - 90.0, wide - 20.0, high - 90.0],
    ]
}

/// An end view of the shaft whose fourth side is the frame.
fn end() -> Vec<L> {
    let right = page()[0] - 20.0;
    vec![
        [600.0, 250.0, right, 250.0],
        [600.0, 250.0, 600.0, 350.0],
        [600.0, 350.0, right, 350.0],
    ]
}

#[test]
fn a_title_block_is_counted_with_the_frame() {
    let file = framed(page()[1] - 20.0, &block());
    built(&file, "7 lines of the sheet (its frame");
    assert!(!told(&file).contains("beside the views"));
}

#[test]
fn a_view_whose_side_is_the_frame_is_a_question() {
    let low = page()[1] - 20.0;
    let rule = "a view that touches the frame of the sheet";
    asked(&framed(low, &end()), rule);
    asked(&framed(low, &[end(), block()].concat()), rule);
    // With a gap in it, it closes nothing, and it is named.
    let mut open = end();
    open[1][3] = 290.0;
    built(&framed(low, &open), &format!("3 lines {BESIDE}"));
}

#[test]
fn what_stands_beside_a_wide_box_is_named() {
    let low = 0.7 * page()[1];
    let open = [
        [600.0, low + 40.0, 700.0, low + 40.0],
        [700.0, low + 40.0, 700.0, low + 90.0],
    ];
    built(&framed(low, &open), &format!("2 lines {BESIDE}"));
}

#[test]
fn a_middle_line_and_the_line_of_a_size_carry_nothing() {
    let low = page()[1] - 20.0;
    let open = [[500.0, 500.0, 600.0, 500.0], [600.0, 500.0, 600.0, 560.0]];
    // Down from the corner of the shaft, through the mark of its length, to the frame.
    let down = [500.0, 372.0, 500.0, low];
    let size = framed(low, &[&open[..], &[down]].concat());
    built(&size, BESIDE);
    let mut middle = framed(low, &open);
    draw(&mut middle, 0.5, "chain", &[down], &[]);
    built(&middle, BESIDE);
}

#[test]
fn more_lines_than_can_be_compared_stay_named() {
    // Each stands on the frame by itself.
    let low = page()[1] - 20.0;
    let comb = |n: usize| -> Vec<L> {
        let at = |i: usize| 30.0 + 0.7 * i as f64;
        (0..n).map(|i| [at(i), low, at(i), low - 9.0]).collect()
    };
    let few = framed(low, &comb(1500));
    built(&few, "1504 lines of the sheet (its frame");
    assert!(!told(&few).contains(BESIDE));
    built(&framed(low, &comb(1501)), &format!("1501 lines {BESIDE}"));
}
