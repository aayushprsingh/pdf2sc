//! Four signs of drawings by the shape that a font paints: Ø ⌴ ⌵ ↧. A font of such signs calls them by any letter, so its own table
//! does not say what they are (#188).
//! Provenance: original code; what the signs look like is common practice on drawings.

use hayro_interpret::kurbo::{BezPath, Point, Rect, Shape};
use std::cell::Cell;
use std::f64::consts::{PI, TAU};

/// A sign has few strokes. More than this is something else, or a hostile font.
const MOST_PIECES: usize = 200;
/// How much work the shapes of one page may take: a piece that is compared with a point is one. A hostile file can have thousands
/// of shapes that each look like a sign almost to the end.
pub const MOST_WORK: usize = 20_000_000;
/// In how many places a row or a ray is looked at.
const FINE: usize = 100;
const RAYS: usize = 48;

/// A shape that a font paints, y up.
struct Painted<'a> {
    path: &'a BezPath,
    box_: Rect,
    done: &'a Cell<usize>,
}

/// The painted pieces of a row or a ray, from 0 to 1.
type Pieces = Vec<[f64; 2]>;

fn pieces(is_painted: impl Fn(f64) -> bool) -> Pieces {
    let mut out: Pieces = Vec::new();
    let mut open = false;
    for i in 0..FINE {
        let at = i as f64 / FINE as f64;
        let on = is_painted(at + 0.5 / FINE as f64);
        if on && !open {
            out.push([at, at]);
        }
        if on && let Some(last) = out.last_mut() {
            last[1] = at + 1.0 / FINE as f64;
        }
        open = on;
    }
    out
}

fn near(a: f64, b: f64, slip: f64) -> bool {
    (a - b).abs() < slip
}

impl Painted<'_> {
    fn is_at(&self, x: f64, y: f64) -> bool {
        self.done.set(self.done.get() + self.path.elements().len());
        self.done.get() < MOST_WORK && self.path.winding(Point::new(x, y)) != 0
    }

    /// `up`: from 0 at the foot of the shape to 1 at its head.
    fn row(&self, up: f64) -> Pieces {
        let y = self.box_.y0 + up * self.box_.height();
        pieces(|s| self.is_at(self.box_.x0 + s * self.box_.width(), y))
    }

    /// One piece from the left end of the shape to the right one.
    fn is_level(&self, up: f64) -> bool {
        matches!(self.row(up)[..], [[a, b]] if a < 0.03 && b > 0.97)
    }

    /// How wide the row is, when it lies in the middle.
    fn wide(&self, up: f64) -> Option<f64> {
        let row = self.row(up);
        let (a, b) = (row.first()?[0], row.last()?[1]);
        near(a + b, 1.0, 0.08).then_some(b - a)
    }

    /// ⌴: a level line with an upright one at each end.
    fn is_counterbore(&self) -> bool {
        let sides = |up: &f64| matches!(self.row(*up)[..], [[a, b], [c, d]] if a < 0.03 && b < 0.15 && c > 0.85 && d > 0.97);
        (1.3..3.5).contains(&(self.box_.width() / self.box_.height()))
            && self.is_level(0.03)
            && [0.3, 0.45, 0.6, 0.75, 0.9].iter().all(sides)
    }

    /// ⌵: two slanted lines from one foot, about square to each other. A letter V is narrower.
    fn is_countersink(&self) -> bool {
        let slants = |up: &f64| {
            let row = self.row(*up);
            let [p, q] = row[..] else { return false };
            let is_side = |[a, b]: [f64; 2], at: f64| near((a + b) / 2.0, at, 0.07) && b - a < 0.2;
            is_side(p, 0.5 - up / 2.0) && is_side(q, 0.5 + up / 2.0)
        };
        (1.6..2.6).contains(&(self.box_.width() / self.box_.height()))
            && self.wide(0.03).is_some_and(|w| w < 0.3)
            && [0.4, 0.5, 0.6, 0.7, 0.8, 0.9].iter().all(slants)
    }

    /// ↧: an arrow down from the middle of a level line.
    fn is_depth(&self) -> bool {
        let is_stem = |up: f64| matches!(self.row(up)[..], [[a, b]] if near(a + b, 1.0, 0.08) && b - a < 0.25);
        let head = [0.03, 0.15, 0.3].map(|up| self.wide(up));
        let [Some(tip), Some(low), Some(high)] = head else {
            return false;
        };
        (0.4..1.4).contains(&(self.box_.width() / self.box_.height()))
            && self.is_level(0.96)
            && is_stem(0.8)
            && is_stem(0.03)
            && tip + 0.05 < low
            && low + 0.05 < high
    }

    /// Ø: a round, with a line through its middle that rises to the right and goes on outside of it. A zero with a stroke is
    /// narrower, or its stroke ends inside.
    fn is_diameter(&self) -> bool {
        let centre = self.box_.center();
        let far = self.box_.width().hypot(self.box_.height()) / 2.0;
        let ray = |i: usize| {
            let (up, right) = (i as f64 * TAU / RAYS as f64).sin_cos();
            pieces(|s| self.is_at(centre.x + s * far * right, centre.y + s * far * up))
        };
        // The end of the round where no line can be: to the right and down.
        let Some(radius) = ray(RAYS * 7 / 8).last().map(|p| p[1]) else {
            return false;
        };
        let mut out = Vec::new();
        for i in 0..RAYS {
            let row = ray(i);
            let Some(last) = row.last() else { return false };
            let angle = (i as f64 * TAU / RAYS as f64) % PI;
            let along = (0.6..1.35).contains(&angle);
            if last[1] > 1.12 * radius {
                out.push(i);
            }
            // The round itself, and in the middle the line.
            let is_round = near(last[1], radius, 0.1 * radius) && last[0] > 0.7 * radius;
            let is_free = row.len() == 2 && row[0][0] < 0.01 && row[0][1] < 0.45 * radius;
            if !along && !(is_round && is_free) {
                return false;
            }
        }
        // On both sides, and there the line is whole.
        let whole = |i: &&usize| matches!(ray(**i)[..], [[a, _]] if a < 0.01);
        let (right, left): (Vec<usize>, Vec<usize>) = out.iter().partition(|i| **i < RAYS / 2);
        right.iter().any(|i| whole(&i)) && left.iter().any(|i| whole(&i))
    }
}

impl Painted<'_> {
    /// □: a line at each side, about square.
    fn is_square(&self) -> bool {
        let sides = |up: &f64| matches!(self.row(*up)[..], [[a, b], [c, d]] if a < 0.03 && b < 0.2 && c > 0.8 && d > 0.97);
        (0.85..1.18).contains(&(self.box_.width() / self.box_.height()))
            && self.is_level(0.03)
            && self.is_level(0.97)
            && [0.25, 0.4, 0.5, 0.6, 0.75].iter().all(sides)
    }

    /// R: an upright line at the left, a round at the head that closes about the middle, and a leg that goes out to the right.
    fn is_radius(&self) -> bool {
        let stem = |row: &[[f64; 2]]| row[0][0] < 0.15 && row[0][1] < 0.5;
        // Where the right one of two pieces ends.
        let right = |up: f64| match self.row(up)[..] {
            [p, q] if stem(&[p]) => Some(q[1]),
            _ => None,
        };
        let is_one =
            |up: f64, least: f64| matches!(self.row(up)[..], [[a, b]] if a < 0.15 && b > least);
        let (Some(foot), Some(leg), Some(bow)) = (right(0.06), right(0.25), right(0.75)) else {
            return false;
        };
        (0.5..1.1).contains(&(self.box_.width() / self.box_.height()))
            && is_one(0.96, 0.5)
            && [0.4, 0.45, 0.5, 0.55].iter().any(|up| is_one(*up, 0.5))
            && foot > 0.9
            && foot > leg + 0.04
            && bow > 0.7
    }
}

/// As `sign_of`, for a filled shape before a number, where a letter R and a square are signs too (#301).
pub fn painted_sign(path: &BezPath, done: &Cell<usize>) -> Option<char> {
    sign_of(path, done).or_else(|| {
        let box_ = path.bounding_box();
        if path.elements().len() > MOST_PIECES || !(box_.width() > 0.0 && box_.height() > 0.0) {
            return None;
        }
        let it = Painted { path, box_, done };
        let sign = if it.is_square() {
            Some('□')
        } else {
            it.is_radius().then_some('R')
        };
        sign.filter(|_| done.get() < MOST_WORK)
    })
}

/// The sign that this shape of a font is, when its form leaves no doubt. `done` is the work so far; after `MOST_WORK` no shape is a
/// sign any more.
pub fn sign_of(path: &BezPath, done: &Cell<usize>) -> Option<char> {
    if path.elements().len() > MOST_PIECES || done.get() >= MOST_WORK {
        return None;
    }
    let box_ = path.bounding_box();
    if !(box_.width() > 0.0 && box_.height() > 0.0 && box_.is_finite()) {
        return None;
    }
    let it = Painted { path, box_, done };
    let sign = if it.is_counterbore() {
        Some('⌴')
    } else if it.is_countersink() {
        Some('⌵')
    } else if it.is_depth() {
        Some('↧')
    } else {
        it.is_diameter().then_some('Ø')
    };
    // Without the last points the form is not known.
    sign.filter(|_| done.get() < MOST_WORK)
}

#[cfg(test)]
mod tests {
    use super::{sign_of as sign_with, *};
    use hayro_interpret::kurbo::{Affine, Circle, Line, Stroke, StrokeOpts, stroke};

    fn sign_of(path: &BezPath) -> Option<char> {
        sign_with(path, &Cell::new(0))
    }

    /// Strokes as wide as 1, as a font paints them.
    fn painted(lines: &[[f64; 4]], round: Option<(f64, f64)>) -> BezPath {
        let mut out = BezPath::new();
        let mut put = |shape: BezPath| {
            let pen = Stroke::new(1.0);
            out.extend(stroke(shape, &pen, &StrokeOpts::default(), 0.01));
        };
        for [a, b, c, d] in lines {
            put(Line::new((*a, *b), (*c, *d)).to_path(0.1));
        }
        if let Some((radius, narrow)) = round {
            let round = Circle::new((0.0, 0.0), radius).to_path(0.01);
            put(Affine::scale_non_uniform(narrow, 1.0) * round);
        }
        out
    }

    #[test]
    fn the_signs_are_known_by_their_shape() {
        let u = [
            [0.0, 0.0, 20.0, 0.0],
            [0.0, 0.0, 0.0, 10.0],
            [19.5, 0.0, 19.5, 10.0],
        ];
        assert_eq!(sign_of(&painted(&u, None)), Some('⌴'));
        let v = [[0.0, 10.0, 10.0, 0.0], [10.0, 0.0, 20.0, 10.0]];
        assert_eq!(sign_of(&painted(&v, None)), Some('⌵'));
        let arrow = [
            [0.0, 14.0, 12.0, 14.0],
            [6.0, 14.0, 6.0, 0.0],
            [6.0, 0.0, 1.0, 8.0],
            [6.0, 0.0, 11.0, 8.0],
        ];
        assert_eq!(sign_of(&painted(&arrow, None)), Some('↧'));
        let slash = [[-5.0, -8.0, 5.0, 8.0]];
        assert_eq!(sign_of(&painted(&slash, Some((6.0, 1.0)))), Some('Ø'));
    }

    #[test]
    fn what_only_looks_like_one_is_none() {
        let none = |lines: &[[f64; 4]], round| assert_eq!(sign_of(&painted(lines, round)), None);
        // V, a narrow and a wider U, T, and an arrow without its line.
        none(&[[0.0, 10.0, 4.0, 0.0], [4.0, 0.0, 8.0, 10.0]], None);
        none(
            &[
                [0.0, 0.0, 8.0, 0.0],
                [0.0, 0.0, 0.0, 10.0],
                [8.0, 0.0, 8.0, 10.0],
            ],
            None,
        );
        none(
            &[
                [0.0, 0.0, 10.0, 0.0],
                [0.0, 0.0, 0.0, 10.0],
                [10.0, 0.0, 10.0, 10.0],
            ],
            None,
        );
        none(&[[0.0, 14.0, 12.0, 14.0], [6.0, 14.0, 6.0, 0.0]], None);
        none(
            &[
                [6.0, 14.0, 6.0, 0.0],
                [6.0, 0.0, 1.0, 8.0],
                [6.0, 0.0, 11.0, 8.0],
            ],
            None,
        );
        // 0, a zero with a stroke inside, a narrow one with a long stroke, a round with a line down to the right, and ⌖.
        none(&[], Some((6.0, 1.0)));
        none(&[[-3.0, -4.0, 3.0, 4.0]], Some((6.0, 1.0)));
        none(&[[-5.0, -8.0, 5.0, 8.0]], Some((6.0, 0.6)));
        none(&[[-5.0, 8.0, 5.0, -8.0]], Some((6.0, 1.0)));
        none(
            &[[-9.0, 0.0, 9.0, 0.0], [0.0, -9.0, 0.0, 9.0]],
            Some((6.0, 1.0)),
        );
    }

    #[test]
    fn a_shape_without_a_size_is_none() {
        assert_eq!(sign_of(&BezPath::new()), None);
        assert_eq!(
            sign_of(&painted(&vec![[0.0, 0.0, 1.0, 1.0]; 300], None)),
            None
        );
        let mut wild = BezPath::new();
        wild.move_to((0.0, 0.0));
        wild.line_to((f64::INFINITY, 1.0));
        wild.line_to((1.0, f64::NAN));
        assert_eq!(sign_of(&wild), None);
    }

    /// Each look costs what it did, also one that finds nothing.
    #[test]
    fn the_work_on_all_shapes_has_an_end() {
        let zero = painted(&[[-3.0, -4.0, 3.0, 4.0]], Some((6.0, 1.0)));
        let slash = painted(&[[-5.0, -8.0, 5.0, 8.0]], Some((6.0, 1.0)));
        let done = Cell::new(0);
        assert_eq!(sign_with(&zero, &done), None);
        assert!(done.get() > 0);
        assert_eq!(sign_with(&slash, &done), Some('Ø'));
        // The end comes in the middle of a look, and then before one.
        done.set(MOST_WORK - 1000);
        assert_eq!(sign_with(&slash, &done), None);
        let end = done.get();
        assert_eq!(sign_with(&slash, &done), None);
        assert_eq!(done.get(), end);
    }
}
