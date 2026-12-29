//! Points and lines of the page: differences, lengths, and how far a point is from a line or a box.
//! Provenance: original code; plane geometry of a school book.

use pdf2sc_sheet::{Area, Point};

pub fn minus(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

pub fn plus(a: Point, b: Point, times: f64) -> Point {
    [a[0] + b[0] * times, a[1] + b[1] * times]
}

pub fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub fn long(a: Point) -> f64 {
    a[0].hypot(a[1])
}

pub fn distance(a: Point, b: Point) -> f64 {
    long(minus(a, b))
}

pub fn middle(a: Point, b: Point) -> Point {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

/// The direction of a line, one long. None: it has no length.
pub fn unit(a: Point) -> Option<Point> {
    let l = long(a);
    (l > 1e-9).then(|| [a[0] / l, a[1] / l])
}

/// How far a point is from the piece of a line between two points.
pub fn from_piece(p: Point, a: Point, b: Point) -> f64 {
    let ab = minus(b, a);
    let wide = dot(ab, ab);
    if wide < 1e-12 {
        return distance(p, a);
    }
    let t = (dot(minus(p, a), ab) / wide).clamp(0.0, 1.0);
    distance(p, plus(a, ab, t))
}

/// How far a point is from a box: 0 inside of it.
pub fn from_area(p: Point, area: &Area) -> f64 {
    let dx = (area.left - p[0]).max(p[0] - area.right).max(0.0);
    let dy = (area.top - p[1]).max(p[1] - area.bottom).max(0.0);
    dx.hypot(dy)
}

pub fn middle_of(area: &Area) -> Point {
    [
        (area.left + area.right) / 2.0,
        (area.top + area.bottom) / 2.0,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_beside_a_piece_and_beyond_its_end() {
        assert!((from_piece([5.0, 3.0], [0.0, 0.0], [10.0, 0.0]) - 3.0).abs() < 1e-9);
        assert!((from_piece([13.0, 4.0], [0.0, 0.0], [10.0, 0.0]) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn a_box_and_a_line() {
        let area = Area::of([10.0, 10.0, 20.0, 14.0]);
        assert_eq!(from_area([15.0, 12.0], &area), 0.0);
        assert!((from_area([15.0, 20.0], &area) - 6.0).abs() < 1e-9);
    }
}
