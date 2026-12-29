//! Slice 6, first half: the marks at the ends of a dimension line or a leader. An arrow is a small triangle, filled or of
//! two strokes; a slash is one short stroke; a dot is a small round. Found from their shapes alone.
//! Provenance: original code. The forms are those that drawings use everywhere; no number is looked at.

use crate::drawn::{Drawn, Pen, Shape};
use crate::geometry::{distance, middle, minus, unit};
use pdf2sc_sheet::Point;

/// No slash and no dot is larger than this, in points.
const LARGEST: f64 = 16.0;
/// No arrow is longer than this, in points: a large sheet has large arrows.
const LONGEST: f64 = 48.0;
/// The arrows of one sheet are about one size: one that is so many times as long as most is a shape of something else.
const TIMES: f64 = 2.5;
const SMALLEST: f64 = 1.2;

/// A mark at the end of a line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct End {
    /// The tip of an arrow, the middle of a slash or of a dot.
    pub at: Point,
    /// The way an arrow points, one long. None: a slash or a dot, which point nowhere.
    pub points: Option<Point>,
    /// How long the mark is.
    pub long: f64,
}

fn corners(shape: &Shape) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    for p in &shape.points {
        if out.last().is_none_or(|q| distance(*q, *p) > 0.05) {
            out.push(*p);
        }
    }
    if out.len() > 1 && distance(out[0], out[out.len() - 1]) <= 0.05 {
        out.pop();
    }
    out
}

/// The tip of a triangle is the corner across its shortest side, and that side has to be clearly the shortest: an arrow is
/// slim.
fn arrow(c: &[Point]) -> Option<End> {
    let side = |i: usize| distance(c[(i + 1) % 3], c[(i + 2) % 3]);
    let mut order = [0, 1, 2];
    order.sort_by(|a, b| side(*a).total_cmp(&side(*b)));
    let [tip, b, a] = order;
    if side(tip) > 0.85 * side(b) || side(b) < 0.6 * side(a) {
        return None;
    }
    let base = middle(c[(tip + 1) % 3], c[(tip + 2) % 3]);
    let way = unit(minus(c[tip], base))?;
    Some(End {
        at: c[tip],
        points: Some(way),
        long: distance(c[tip], base),
    })
}

fn dot_of(c: &[Point]) -> Option<End> {
    let n = c.len() as f64;
    let at = [
        c.iter().map(|p| p[0]).sum::<f64>() / n,
        c.iter().map(|p| p[1]).sum::<f64>() / n,
    ];
    let far: Vec<f64> = c.iter().map(|p| distance(*p, at)).collect();
    let mean = far.iter().sum::<f64>() / n;
    let is_round = far.iter().all(|f| (f - mean).abs() < 0.25 * mean);
    (is_round && mean <= 4.0).then_some(End {
        at,
        points: None,
        long: 2.0 * mean,
    })
}

fn of_shape(shape: &Shape) -> Option<End> {
    let c = corners(shape);
    let reach = c
        .iter()
        .flat_map(|p| c.iter().map(move |q| distance(*p, *q)))
        .fold(0.0, f64::max);
    let most = if c.len() == 3 { LONGEST } else { LARGEST };
    if !(SMALLEST..=most).contains(&reach) {
        return None;
    }
    match c.len() {
        2 if !shape.filled => Some(End {
            at: middle(c[0], c[1]),
            points: None,
            long: reach,
        }),
        3 => arrow(&c),
        6.. if shape.closed => dot_of(&c),
        _ => None,
    }
}

/// All end marks of the page, in the order of its shapes and then of its rounds. A small thin circle is the zero of a row.
pub fn ends(drawn: &Drawn) -> Vec<End> {
    let mut out: Vec<End> = drawn.shapes.iter().filter_map(of_shape).collect();
    let mut long: Vec<f64> = out
        .iter()
        .filter(|e| e.points.is_some())
        .map(|e| e.long)
        .collect();
    long.sort_by(f64::total_cmp);
    if let Some(usual) = long.get(long.len() / 2).copied() {
        out.retain(|e| e.points.is_none() || e.long <= TIMES * usual.max(LARGEST / TIMES));
    }
    let zeros = drawn
        .rounds
        .iter()
        .filter(|r| r.whole && r.pen == Pen::Thin && (0.8..=4.0).contains(&r.radius));
    out.extend(zeros.map(|r| End {
        at: r.middle,
        points: None,
        long: 2.0 * r.radius,
    }));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(points: &[Point], closed: bool, filled: bool) -> Shape {
        Shape {
            points: points.to_vec(),
            closed,
            filled,
        }
    }

    #[test]
    fn a_filled_and_an_open_arrow_point_the_same_way() {
        let filled = shape(&[[10.0, 5.0], [2.0, 3.5], [2.0, 6.5]], true, true);
        let open = shape(&[[2.0, 3.5], [10.0, 5.0], [2.0, 6.5]], false, false);
        for s in [filled, open] {
            let end = of_shape(&s).unwrap();
            assert_eq!(end.at, [10.0, 5.0]);
            let way = end.points.unwrap();
            assert!((way[0] - 1.0).abs() < 1e-9 && way[1].abs() < 1e-9);
        }
    }

    #[test]
    fn a_slash_and_a_dot_point_nowhere() {
        let slash = of_shape(&shape(&[[0.0, 0.0], [4.0, 4.0]], false, false)).unwrap();
        assert_eq!((slash.at, slash.points), ([2.0, 2.0], None));
        let ring: Vec<Point> = (0..18)
            .map(|i| {
                let a = f64::from(i) * 20.0_f64.to_radians();
                [7.0 + 1.8 * a.cos(), 7.0 + 1.8 * a.sin()]
            })
            .collect();
        let dot = of_shape(&shape(&ring, true, true)).unwrap();
        assert!(distance(dot.at, [7.0, 7.0]) < 1e-6 && dot.points.is_none());
    }

    fn arrow_of(tip: Point, long: f64) -> Shape {
        let back = tip[0] - long;
        shape(
            &[
                tip,
                [back, tip[1] - 0.2 * long],
                [back, tip[1] + 0.2 * long],
            ],
            true,
            true,
        )
    }

    #[test]
    fn the_arrows_of_a_large_sheet_are_arrows_too() {
        let shapes = (0..6).map(|i| arrow_of([100.0, 40.0 * f64::from(i)], 20.0));
        let drawn = Drawn {
            shapes: shapes.collect(),
            ..Drawn::default()
        };
        assert_eq!(ends(&drawn).len(), 6);
    }

    #[test]
    fn a_shape_far_longer_than_the_arrows_of_its_sheet_is_none() {
        let mut shapes: Vec<Shape> = (0..6)
            .map(|i| arrow_of([100.0, 40.0 * f64::from(i)], 7.0))
            .collect();
        shapes.push(arrow_of([300.0, 300.0], 40.0));
        let drawn = Drawn {
            shapes,
            ..Drawn::default()
        };
        let found = ends(&drawn);
        assert_eq!(found.len(), 6);
        assert!(found.iter().all(|e| e.long < 8.0));
    }

    #[test]
    fn a_wide_triangle_and_a_large_shape_are_no_end() {
        let wide = shape(&[[0.0, 0.0], [6.0, 0.0], [3.0, 5.2]], true, true);
        assert!(of_shape(&wide).is_none());
        let large = shape(&[[0.0, 0.0], [60.0, 3.0], [0.0, 6.0]], true, true);
        assert!(of_shape(&large).is_none());
    }
}
