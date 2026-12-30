//! A broken view is one view (#301): the piece that is not drawn is put in again, as long as the sizes across the break say. All
//! drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, across, box_of, down, round};
use pdf2sc_plugin::build::broken::close_up;
use pdf2sc_plugin::file::{File, read};
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::{part, table};
use std::f64::consts::TAU;

/// The two ends at the break, and how much is not drawn, in points: 3 for a mm.
const LEFT: f64 = 170.0;
const RIGHT: f64 = 177.0;
const GONE: f64 = 153.0;

fn file(d: &Drawing) -> File {
    read(d.file().to_string().as_bytes()).ok().unwrap()
}

fn built(file: File) -> String {
    let mut kept = Kept::new(file, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    part::lines(&kept, &rows).join("\n")
}

/// A bar of 100 x 40 x 10 mm with a hole of 12 mm at its left end, and the view from the right. `by`: how far all beyond the break
/// stands to the right.
fn sizes(d: &mut Drawing, by: f64) {
    let c = [136.0, 160.0];
    d.arcs.push([c[0], c[1], 18.0, 0.0, TAU]);
    let side = 320.0 + by;
    d.solid.extend(box_of(side, 100.0, side + 30.0, 220.0));
    for y in [142.0, 178.0] {
        d.dashed.push([side, y, side + 30.0, y]);
    }
    d.sizes.extend([
        down(40.0, 100.0, 220.0, 60.0),
        across(100.0, 100.0, 247.0 + by, 300.0),
        across(12.0, 100.0, 136.0, 280.0),
        down(20.0, 100.0, 160.0, 80.0),
        round("diameter", 12.0, c, 18.0, [0.3, 2.4, 4.5]).words("THRU"),
        across(10.0, side, side + 30.0, 300.0),
    ]);
}

fn whole() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 247.0 + GONE, 220.0));
    sizes(&mut d, GONE);
    d
}

fn broken() -> Drawing {
    let mut d = Drawing::new();
    for y in [100.0, 220.0] {
        d.solid.extend([[100.0, y, LEFT, y], [RIGHT, y, 247.0, y]]);
    }
    d.solid.extend([100.0, 247.0].map(|x| [x, 100.0, x, 220.0]));
    // A break line with a zigzag in its middle.
    for x in [LEFT, RIGHT] {
        d.thin.extend([
            [x, 96.0, x, 150.0],
            [x, 150.0, x - 3.0, 157.0],
            [x - 3.0, 157.0, x + 3.0, 164.0],
            [x + 3.0, 164.0, x, 170.0],
            [x, 170.0, x, 224.0],
        ]);
    }
    sizes(&mut d, 0.0);
    d
}

fn stays(d: &Drawing) {
    let mut file = file(d);
    assert!(close_up(&mut file).is_empty());
    let text = built(file);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
}

#[test]
fn the_part_is_as_long_as_the_size_across_the_break() {
    let right = built(file(&whole()));
    assert!(right.starts_with("Will be built: "), "{right}");
    let as_it_is = built(file(&broken()));
    assert!(as_it_is.starts_with("The part cannot"), "{as_it_is}");
    let mut file = file(&broken());
    let told = close_up(&mut file);
    assert_eq!(told.len(), 1);
    assert!(told[0].contains("51 mm"), "{}", told[0]);
    assert_eq!(built(file), right);
}

#[test]
fn hidden_lines_go_on_across_the_break_too() {
    let slit = |d: &mut Drawing, pieces: &[[f64; 2]]| {
        for y in [205.0, 211.0] {
            d.dashed.extend(pieces.iter().map(|[a, b]| [*a, y, *b, y]));
        }
    };
    let (mut one, mut two) = (whole(), broken());
    slit(&mut one, &[[100.0, 247.0 + GONE]]);
    // The last dash ends a little before the break.
    slit(&mut two, &[[100.0, LEFT - 5.0], [RIGHT, 247.0]]);
    let mut file_of_two = file(&two);
    assert_eq!(close_up(&mut file_of_two).len(), 1);
    let dashed = |f: &File| {
        let kinds = f.drawing.lines.iter().flatten();
        let mut all: Vec<String> = kinds
            .filter(|g| g.dash == pdf2sc_plugin::file::Dash::Dash)
            .flat_map(|g| g.lines.iter().map(|l| format!("{l:.1?}")))
            .collect();
        all.sort();
        all
    };
    assert_eq!(dashed(&file_of_two), dashed(&file(&one)));
}

#[test]
fn two_pieces_without_a_break_line_are_two_views() {
    let mut d = broken();
    d.thin.clear();
    stays(&d);
    let mut one = broken();
    one.thin.truncate(5);
    stays(&one);
}

#[test]
fn pieces_that_do_not_go_on_are_two_views() {
    // Their lines end at other heights, or one of them is closed.
    let mut d = broken();
    d.solid[1] = [RIGHT, 110.0, 247.0, 110.0];
    stays(&d);
    let mut closed = broken();
    closed.solid.push([RIGHT, 100.0, RIGHT, 220.0]);
    stays(&closed);
}

#[test]
fn how_long_the_piece_is_has_to_be_clear() {
    // No size runs across the break.
    let mut d = broken();
    d.sizes.remove(1);
    stays(&d);
    // Two of them say different things.
    let mut two = broken();
    two.sizes.push(across(90.0, 100.0, 247.0, 320.0));
    stays(&two);
    // It is shorter than what is drawn.
    let mut short = broken();
    short.sizes[1].value = 40.0;
    stays(&short);
}

#[test]
fn a_view_that_goes_on_beside_the_break_speaks_against_it() {
    let mut d = broken();
    d.solid.extend(box_of(100.0, 350.0, 247.0, 380.0));
    stays(&d);
}

#[test]
fn views_that_the_person_chose_stay() {
    let mut file = file(&broken());
    file.picked = vec![1, 2, 3];
    assert!(close_up(&mut file).is_empty());
}
