//! Sheets that draw everything in one width of line (#109): the same part as with the widths, or a refusal that names them.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, Said, across, box_of, down, ring, round};
use common::shop::shop;
use common::{after, asked, built, draw, lines_of, plate_with_lines, set, size, told};
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

fn in_one_width(mut file: Value, width: f64) -> Value {
    for group in file["drawing"]["lines"].as_array_mut().unwrap() {
        group["width"] = json!(width);
    }
    file
}

fn will(file: &Value) -> String {
    let text = told(file);
    let will = after(&text, "Will be built: ");
    assert!(!will.is_empty(), "{text}");
    will.into()
}

/// The ring with the lines of its three sizes, each arrow as two strokes. The extension lines begin at the edges.
fn ring_with_sizes() -> Drawing {
    let mut d = ring(Some("THRU"));
    let lines: [L; 13] = [
        [100.0, 300.0, 100.0, 336.0],
        [124.0, 300.0, 124.0, 336.0],
        [80.0, 330.0, 100.0, 330.0],
        [124.0, 330.0, 144.0, 330.0],
        [350.0, 210.0, 350.0, 94.0],
        [530.0, 210.0, 530.0, 94.0],
        [350.0, 100.0, 530.0, 100.0],
        [350.0, 100.0, 358.0, 97.0],
        [350.0, 100.0, 358.0, 103.0],
        [440.0, 150.0, 566.0, 150.0],
        [440.0, 270.0, 566.0, 270.0],
        [560.0, 150.0, 560.0, 270.0],
        // A leader without a mark, with its text behind it.
        [470.0, 262.0, 520.0, 330.0],
    ];
    d.thin.extend(lines);
    d
}

/// A plate with one view and no middle lines, whose thickness the person has typed. The round line of its angle runs from edge
/// to edge.
fn one_view_with_sizes() -> Value {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 500.0, 340.0));
    let hole = [200.0, 220.0, 20.0, 0.0, TAU];
    d.arcs.push(hole);
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
        across(25.0, 100.0, 200.0, 70.0),
        down(30.0, 100.0, 220.0, 540.0),
        round("diameter", 10.0, [200.0, 220.0], 20.0, [0.3, 2.4, 4.5]),
    ]);
    let lines: [L; 6] = [
        [100.0, 344.0, 100.0, 386.0],
        [500.0, 344.0, 500.0, 386.0],
        [100.0, 380.0, 500.0, 380.0],
        [96.0, 100.0, 54.0, 100.0],
        [96.0, 340.0, 54.0, 340.0],
        [60.0, 100.0, 60.0, 340.0],
    ];
    d.thin.extend(lines);
    let mut file = d.file();
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    let corner = [[100.0, 340.0], [100.0, 310.0], [130.0, 340.0]];
    let n = size(&mut file, "angle", 90.0, &corner, Some("for reference"));
    let angle = json!({"unit": "degree", "role": "reference"});
    set(&mut file["dimensions"][n], angle);
    draw(
        &mut file,
        0.5,
        "none",
        &[],
        &[[100.0, 340.0, 30.0, -FRAC_PI_2, FRAC_PI_2]],
    );
    file
}

#[test]
fn the_part_is_the_same_without_the_widths() {
    let ring = ring_with_sizes().file();
    for file in [plate_with_lines(), ring, one_view_with_sizes()] {
        let same = will(&file);
        for width in [0.0, 0.5, 1.42] {
            assert_eq!(will(&in_one_width(file.clone(), width)), same, "{width}");
        }
    }
}

/// Its frame and its title block are drawn in widths of their own: all that has to do with the part has one width.
#[test]
fn a_frame_and_a_title_block_in_other_widths_change_nothing() {
    let ring = ring_with_sizes().file();
    let mut file = in_one_width(ring.clone(), 0.5);
    let page = &file["drawing"]["page"];
    let [w, h] = ["width", "height"].map(|k| page[k].as_f64().unwrap());
    draw(
        &mut file,
        2.0,
        "none",
        &box_of(15.0, 15.0, w - 15.0, h - 15.0),
        &[],
    );
    let title = box_of(w - 200.0, h - 60.0, w - 15.0, h - 15.0);
    draw(&mut file, 0.25, "none", &title, &[]);
    assert_eq!(will(&file), will(&ring));
}

#[test]
fn a_line_that_may_be_an_edge_is_named() {
    let mut d = ring_with_sizes();
    d.thin.push([105.0, 200.0, 118.0, 200.0]);
    let file = in_one_width(d.file(), 0.0);
    built(
        &file,
        "apart from its closed outlines (if it is an edge, this is not the whole part)",
    );
}

/// A plate of 100 x 60 with this outline, a hole, one view and these lines more, all in one width. Its thickness is typed.
/// `sizes`: also those that say where the hole is.
fn plate_with(outline: &[[f64; 2]], sizes: &[Said], lines: &[L]) -> Value {
    let mut d = Drawing::new();
    d.solid.extend(lines_of(outline));
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
    ]);
    d.arcs.push([200.0, 220.0, 20.0, 0.0, TAU]);
    let at = [FRAC_PI_4, 2.4, 4.5];
    d.sizes
        .push(round("diameter", 10.0, [200.0, 220.0], 20.0, at));
    d.sizes.extend_from_slice(sizes);
    d.thin.extend([
        [100.0, 344.0, 100.0, 386.0],
        [500.0, 344.0, 500.0, 386.0],
        [100.0, 380.0, 500.0, 380.0],
        [96.0, 100.0, 54.0, 100.0],
        [96.0, 340.0, 54.0, 340.0],
        [60.0, 100.0, 60.0, 340.0],
    ]);
    d.thin.extend(lines);
    let mut file = d.file();
    let n = size(&mut file, "length", 8.0, &[], None);
    set(&mut file["dimensions"][n], json!({"name": "thickness"}));
    in_one_width(file, 0.0)
}

const NAMED: &str = "1 line inside of the front view, apart from its closed outlines (if it is an edge, this is not the whole part)";
const PLAIN: [[f64; 2]; 4] = [
    [100.0, 100.0],
    [500.0, 100.0],
    [500.0, 340.0],
    [100.0, 340.0],
];

/// The edge of a step begins at the inner corner of the outline, and the person has marked a length at that corner. A mark
/// at an edge needs no extension line.
#[test]
fn an_edge_with_a_gap_is_named_also_when_a_size_is_marked_at_its_end() {
    let outline = [
        [100.0, 100.0],
        [300.0, 100.0],
        [300.0, 180.0],
        [500.0, 180.0],
        [500.0, 340.0],
        [100.0, 340.0],
    ];
    let sizes = [
        across(25.0, 100.0, 200.0, 70.0),
        down(30.0, 100.0, 220.0, 570.0),
        across(50.0, 300.0, 500.0, 180.0),
        down(40.0, 180.0, 340.0, 540.0),
    ];
    built(&plate_with(&outline, &sizes, &[]), "");
    for edge in [
        [300.0, 180.0, 300.0, 336.0],
        [300.0, 184.0, 300.0, 340.0],
        // It goes on a little beyond the plate.
        [300.0, 180.0, 300.0, 342.0],
        // It goes on in line with the length that is marked at its end, and with a gap there.
        [300.0, 180.0, 104.0, 180.0],
        [295.0, 180.0, 100.0, 180.0],
    ] {
        built(&plate_with(&outline, &sizes, &[edge]), NAMED);
    }
    // The same behind a mark of an upright length.
    let mut upright = sizes.clone();
    upright[3] = down(20.0, 100.0, 180.0, 300.0);
    built(&plate_with(&outline, &upright, &[]), "");
    for edge in [[300.0, 180.0, 300.0, 336.0], [300.0, 185.0, 300.0, 340.0]] {
        built(&plate_with(&outline, &upright, &[edge]), NAMED);
    }
}

#[test]
fn an_edge_that_goes_a_little_beyond_the_outline_is_named() {
    let sizes = [
        across(25.0, 100.0, 200.0, 70.0),
        down(30.0, 100.0, 220.0, 540.0),
    ];
    built(&plate_with(&PLAIN, &sizes, &[]), "");
    for edge in [
        [300.0, 100.0, 300.0, 342.0],
        [300.0, 97.0, 300.0, 340.0],
        [300.0, 97.0, 300.0, 349.0],
        [98.0, 300.0, 502.0, 300.0],
        [150.0, 98.0, 502.0, 300.0],
    ] {
        built(&plate_with(&PLAIN, &sizes, &[edge]), NAMED);
    }
}

/// The lines of a size stay without a word also inside of the view: the extension line of a mark that is at no edge, its
/// dimension line in one piece or two, and a leader that points at the middle of its round. So does what is beside the view.
#[test]
fn the_lines_of_a_size_inside_of_a_view_are_not_named() {
    let sizes = [
        across(25.0, 100.0, 200.0, 280.0),
        down(30.0, 100.0, 220.0, 300.0),
    ];
    let lines: [L; 7] = [
        [200.0, 244.0, 200.0, 286.0],
        [100.0, 280.0, 140.0, 280.0],
        [160.0, 280.0, 200.0, 280.0],
        [224.0, 220.0, 306.0, 220.0],
        [300.0, 100.0, 300.0, 220.0],
        [214.142, 234.142, 250.0, 270.0],
        // A line of another size, along the side of the plate.
        [504.0, 110.0, 504.0, 330.0],
    ];
    let text = told(&plate_with(&PLAIN, &sizes, &lines));
    assert!(text.starts_with("Will be built: "), "{text}");
    assert!(!text.contains("inside of the front view"), "{text}");
}

/// The extension lines end at the dimension line: the four of them go around something, as a view does.
#[test]
fn a_size_that_looks_like_a_view_is_no_part_and_the_reason_is_named() {
    let mut d = ring_with_sizes();
    d.thin.splice(
        0..4,
        [
            [100.0, 300.0, 100.0, 330.0],
            [124.0, 300.0, 124.0, 330.0],
            [100.0, 330.0, 124.0, 330.0],
        ],
    );
    built(&d.file(), "");
    let file = in_one_width(d.file(), 0.0);
    asked(&file, "all lines of this sheet are equally wide");
}

/// The hatching of its section runs from edge to edge, so nothing tells it from edges.
#[test]
fn a_hatched_section_is_no_part_and_the_reason_is_named() {
    built(&shop(), "");
    let file = in_one_width(shop(), 0.0);
    asked(&file, "all lines of this sheet are equally wide");
}
