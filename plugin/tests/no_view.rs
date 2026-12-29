//! What is no view does not stop a part, and is named (#188): the picture of a hinge pin, of which only the near end is a whole
//! ellipse, and a mark that is too small for a view. A small view that is one stays a question. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, P, across, box_of, down, round};
use pdf2sc_plugin::file::read;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::sketches::Sketches;
use pdf2sc_plugin::{part, table};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const PICTURE: &str = "a picture of the part, seen aslant";
const MARK: &str = "a mark that is too small for a view";

fn told(d: &Drawing) -> String {
    let file = read(d.file().to_string().as_bytes()).ok().unwrap();
    let mut kept = Kept::new(file, None);
    table::start(&mut kept, &[]);
    let rows = table::rows(&kept, &[]);
    part::lines(&kept, &rows).join("\n")
}

fn is_built(d: &Drawing) -> String {
    let text = told(d);
    assert!(text.starts_with("Will be built: "), "{text}");
    text
}

fn is_asked(d: &Drawing) {
    let text = told(d);
    assert!(text.starts_with("The part cannot be built: "), "{text}");
    assert!(!text.contains(PICTURE) && !text.contains(MARK), "{text}");
}

/// The question is about the small shape itself.
fn is_asked_about(d: &Drawing) {
    is_asked(d);
    let text = told(d);
    let why = "a small shape that lines up with no view";
    assert!(text.contains(why), "{text}");
}

fn sketches(d: &Drawing) -> usize {
    let file = read(d.file().to_string().as_bytes()).ok().unwrap();
    Sketches::new(&file, false).map_or(0, |s| s.count())
}

/// A hinge pin of 12 x 60 mm, 3 points for a mm: from its side, and its end beside it.
fn pin() -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 192.0, 280.0, 228.0));
    d.arcs.push([440.0, 210.0, 18.0, 0.0, TAU]);
    d.sizes.push(across(60.0, 100.0, 280.0, 260.0));
    let at = [0.3, 2.4, 4.5];
    d.sizes
        .push(round("diameter", 12.0, [440.0, 210.0], 18.0, at));
    d
}

/// Of a curve around `c`, `long` and `short` wide, that lies as `turn` says: the piece `from` .. `to`, in steps of 1/32 of it.
fn curve(c: P, [long, short]: [f64; 2], turn: f64, [from, to]: [f64; 2]) -> Vec<[f64; 4]> {
    let at = |t: f64| {
        let (a, b) = (long * t.cos(), short * t.sin());
        let (cos, sin) = (turn.cos(), turn.sin());
        [c[0] + a * cos - b * sin, c[1] + a * sin + b * cos]
    };
    let n = ((to - from) / TAU * 32.0).round() as u32;
    let step = |i: u32| {
        let t = |i: u32| from + (to - from) * f64::from(i) / f64::from(n);
        let (p, q) = (at(t(i)), at(t(i + 1)));
        [p[0], p[1], q[0], q[1]]
    };
    (0..n).map(step).collect()
}

const NEAR: P = [260.0, 560.0];
const FAR: P = [380.0, 490.0];
/// How flat a circle on the end of a pin is when three equal edges of a block meet at one angle: the root of a third.
const FLAT: [f64; 2] = [36.0, 20.785];

/// The long way of the ellipses stands square to the axis of the pin.
fn lies() -> f64 {
    (FAR[1] - NEAR[1]).atan2(FAR[0] - NEAR[0]) + FRAC_PI_2
}

/// The pin seen aslant: its near end, and the half of the far end that it does not hide itself, with the two lines between them.
fn aslant() -> Vec<[f64; 4]> {
    let turn = lies();
    let mut out = curve(NEAR, FLAT, turn, [0.0, TAU]);
    out.extend(curve(FAR, FLAT, turn, [PI, TAU]));
    for by in [-36.0, 36.0] {
        let (x, y) = (by * turn.cos(), by * turn.sin());
        out.push([NEAR[0] + x, NEAR[1] + y, FAR[0] + x, FAR[1] + y]);
    }
    out
}

fn with(more: Vec<[f64; 4]>) -> Drawing {
    let mut d = pin();
    d.solid.extend(more);
    d
}

#[test]
fn the_picture_of_a_pin_is_left_out_and_named() {
    assert!(!is_built(&pin()).contains(PICTURE));
    let d = with(aslant());
    assert!(is_built(&d).contains(PICTURE));
    assert_eq!(sketches(&d), 2);
}

#[test]
fn an_oval_with_a_round_that_is_no_far_end_is_no_picture() {
    let near = || curve(NEAR, FLAT, lies(), [0.0, TAU]);
    let half = [PI, TAU];
    let lines = |at: &[f64; 4]| [NEAR[0], NEAR[1] + 20.0, at[0], at[1]];
    for other in [
        // A round corner as on paper, one that lies another way, one around the same middle, and too little to tell.
        curve(FAR, [30.0, 30.0], 0.0, half),
        curve(FAR, FLAT, lies() + 1.0, half),
        curve(NEAR, [54.0, 31.177], lies(), half),
        curve(FAR, FLAT, lies(), [PI, PI + 0.8]),
    ] {
        let mut all = near();
        all.push(lines(&other[0]));
        all.extend(other);
        is_asked(&with(all));
    }
}

/// The corners of the plate lie on one round when it is stretched as the oval hole in it, and there on no curve.
#[test]
fn a_plate_with_an_oval_hole_is_no_picture() {
    let edges = |all: &[P]| -> Vec<[f64; 4]> {
        let next = all.iter().cycle().skip(1);
        let edge = |(p, q): (&P, &P)| [p[0], p[1], q[0], q[1]];
        all.iter().zip(next).map(edge).collect()
    };
    let at = |x: f64, y: f64| [NEAR[0] + x, NEAR[1] + y];
    let kite = [at(-40.0, 0.0), at(0.0, 36.0), at(90.0, 0.0), at(0.0, -36.0)];
    // Seven corners on the same round, more than half around it: enough of them, but too far apart for a curve.
    let on = |t: f64| at(25.0 + 65.0 * t.cos(), 39.0 * t.sin());
    let many: Vec<P> = (0..8).map(|i| on(f64::from(i) * 0.75 + 0.3)).collect();
    // Three short edges on it, and the others not: too few for a curve.
    let few = [
        on(0.0),
        on(0.51),
        on(1.02),
        on(1.53),
        at(-60.0, 45.0),
        at(-50.0, -30.0),
    ];
    for corners in [&kite[..], &many, &few] {
        let mut all = curve(NEAR, [20.0, 12.0], 0.0, [0.0, TAU]);
        all.extend(edges(corners));
        is_asked(&with(all));
    }
}

#[test]
fn a_size_at_the_picture_keeps_it() {
    let mut d = with(aslant());
    d.sizes.push(down(24.0, 540.0, 580.0, 200.0));
    is_asked(&d);
}

/// A closed dot of ink with eight sides.
fn dot(at: P, wide: f64) -> Vec<[f64; 4]> {
    let corner = |i: u32| {
        let t = TAU * f64::from(i) / 8.0;
        [
            at[0] + wide / 2.0 * t.cos(),
            at[1] + wide / 2.0 * t.sin() * 0.6,
        ]
    };
    let side = |i: u32| {
        let (p, q) = (corner(i), corner(i + 1));
        [p[0], p[1], q[0], q[1]]
    };
    (0..8).map(side).collect()
}

#[test]
fn a_mark_that_is_too_small_for_a_view_is_left_out_and_named() {
    let d = with(dot([400.0, 500.0], 2.2));
    assert!(is_built(&d).contains(MARK));
    assert_eq!(sketches(&d), 2);
    // A larger one can be a view.
    is_asked(&with(dot([400.0, 500.0], 6.0)));
}

#[test]
fn a_small_view_is_not_lost() {
    // A wire of 1 x 60 mm, 2 points for a mm: its end stands below it, and not in line.
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 200.0, 220.0, 202.0));
    d.sizes.push(across(60.0, 100.0, 220.0, 230.0));
    d.sizes.push(down(1.0, 200.0, 202.0, 80.0));
    d.arcs.push([400.0, 500.0, 1.0, 0.0, TAU]);
    is_asked_about(&d);
    // The same wire with a bend: its view is much wider and higher than the wire is thick.
    let mut d = Drawing::new();
    let corners = [
        [100.0, 200.0],
        [220.0, 200.0],
        [220.0, 280.0],
        [218.0, 280.0],
        [218.0, 202.0],
        [100.0, 202.0],
    ];
    let next = corners.iter().cycle().skip(1);
    let edges = corners.iter().zip(next);
    d.solid.extend(edges.map(|(p, q)| [p[0], p[1], q[0], q[1]]));
    d.sizes.push(across(60.0, 100.0, 220.0, 310.0));
    d.sizes.push(down(40.0, 200.0, 280.0, 250.0));
    d.arcs.push([400.0, 500.0, 1.0, 0.0, TAU]);
    is_asked_about(&d);
    // The mark of the sheet, when a size is at it.
    let mut d = with(dot([400.0, 500.0], 2.2));
    d.sizes.push(across(0.7, 398.9, 401.1, 520.0));
    is_asked_about(&d);
}
