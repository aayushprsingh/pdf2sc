//! Circles that a file draws as one ring of short strokes, with places that are rounded to a coarse grid (#201).
//! Provenance: original code.

mod common;

use common::with;
use pdf2sc_reader::Page;
use std::f64::consts::TAU;

const GRID: f64 = 0.12;

fn on(v: f64) -> f64 {
    (v / GRID).round() * GRID
}

/// A closed ring of strokes; `wide` and `high`: half of its size.
fn ring(at: [f64; 2], [wide, high]: [f64; 2], corners: u32) -> String {
    let mut out = String::new();
    for i in 0..corners {
        let t = TAU * f64::from(i) / f64::from(corners);
        let (x, y) = (at[0] + wide * t.cos(), at[1] + high * t.sin());
        let step = if i == 0 { "m" } else { "l" };
        out += &format!("{:.2} {:.2} {step} ", on(x), on(y));
    }
    out + "h S\n"
}

fn read(content: &str) -> Page {
    with(content).read().unwrap()
}

#[test]
fn a_ring_of_short_strokes_on_a_coarse_grid_is_one_circle() {
    for r in [3.54, 4.26, 5.66] {
        for corners in [20, 21, 24] {
            // The page has one line of its own. The same ring at places that the grid rounds in other ways.
            for i in 0..40 {
                let at = [200.0 + 0.017 * f64::from(i), 150.0 + 0.031 * f64::from(i)];
                let page = read(&ring(at, [r, r], corners));
                let what = format!("{r} {corners} {i}");
                assert_eq!((page.lines.len(), page.arcs.len()), (1, 1), "{what}");
                let arc = &page.arcs[0].0;
                assert!((arc.radius - r).abs() < 0.06, "{what}: {arc:?}");
                assert!((arc.sweep - TAU).abs() < 0.01, "{what}: {arc:?}");
            }
        }
    }
}

/// Strokes of a part of a round, which begin at 0.4.
fn open_ring(at: [f64; 2], r: f64, sweep: f64, strokes: u32) -> String {
    let place = |i: u32| {
        let t = 0.4 + sweep * f64::from(i) / f64::from(strokes);
        let step = if i == 0 { "m" } else { "l" };
        let (x, y) = (at[0] + r * t.cos(), at[1] + r * t.sin());
        format!("{:.2} {:.2} {step} ", on(x), on(y))
    };
    (0..=strokes).map(place).collect::<String>() + "S\n"
}

#[test]
fn more_than_half_of_a_ring_on_a_coarse_grid_is_one_arc() {
    let rings = [
        (3.54, 0.75, 18),
        (4.26, 0.75, 18),
        (5.66, 0.75, 18),
        (3.54, 0.6, 30),
    ];
    for (r, share, strokes) in rings {
        for i in 0..40 {
            let at = [200.0 + 0.017 * f64::from(i), 150.0 + 0.031 * f64::from(i)];
            let page = read(&open_ring(at, r, share * TAU, strokes));
            let what = format!("{r} {share} {i}");
            assert_eq!((page.lines.len(), page.arcs.len()), (1, 1), "{what}");
            let arc = &page.arcs[0].0;
            assert!((arc.radius - r).abs() < 0.08, "{what}: {arc:?}");
            assert!((arc.sweep - share * TAU).abs() < 0.1, "{what}: {arc:?}");
        }
    }
}

#[test]
fn a_ring_that_is_longer_than_wide_is_no_circle() {
    for i in 0..40 {
        let at = [200.0 + 0.017 * f64::from(i), 150.0];
        let page = read(&ring(at, [5.0, 4.4], 24));
        let whole = page.arcs.iter().any(|(a, _)| a.sweep > TAU - 0.02);
        assert!(!whole, "{i}");
    }
}
