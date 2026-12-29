//! What slice 1 hands on of the lines of a page, as plain facts: each line and each round with its pen. `sheet` has no type for
//! it yet, because today it is `reader::Page`; these are the fields of it that this slice reads.
//! Provenance: original code; the three kinds of dashes are those of `reader/src/pen.rs`.

use pdf2sc_sheet::Point;

/// A page with more lines than this is no drawing of one part, or it is hostile (as MOST_LINES in `reader/src/page.rs`).
pub const MOST: usize = 60_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dash {
    None,
    /// Dashes of one length: a hidden edge.
    Dash,
    /// Dashes of two lengths: a middle line.
    Chain,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub a: Point,
    pub b: Point,
    /// In points.
    pub width: f64,
    pub dash: Dash,
}

/// A round or a piece of one: from the angle `from` on, `sweep` degrees, both as the page has them (y down).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arc {
    pub centre: Point,
    pub radius: f64,
    pub from: f64,
    pub sweep: f64,
    pub width: f64,
    pub dash: Dash,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawn {
    pub lines: Vec<Line>,
    pub arcs: Vec<Arc>,
}

impl Line {
    pub fn is_level(&self, near: f64) -> bool {
        (self.a[1] - self.b[1]).abs() <= near && (self.a[0] - self.b[0]).abs() > near
    }

    pub fn is_upright(&self, near: f64) -> bool {
        (self.a[0] - self.b[0]).abs() <= near && (self.a[1] - self.b[1]).abs() > near
    }

    pub fn long(&self) -> f64 {
        (self.a[0] - self.b[0]).hypot(self.a[1] - self.b[1])
    }

    fn is_number(&self) -> bool {
        [self.a[0], self.a[1], self.b[0], self.b[1], self.width]
            .iter()
            .all(|n| n.is_finite())
    }
}

impl Arc {
    pub fn is_whole(&self) -> bool {
        self.sweep.abs() >= 359.5
    }

    /// Its two ends on the page.
    pub fn ends(&self) -> [Point; 2] {
        let at = |degrees: f64| {
            let t = degrees.to_radians();
            [
                self.centre[0] + self.radius * t.cos(),
                self.centre[1] + self.radius * t.sin(),
            ]
        };
        [at(self.from), at(self.from + self.sweep)]
    }

    fn is_number(&self) -> bool {
        let all = [
            self.centre[0],
            self.centre[1],
            self.radius,
            self.from,
            self.sweep,
            self.width,
        ];
        all.iter().all(|n| n.is_finite()) && self.radius > 0.0
    }
}

impl Drawn {
    /// Is each number of it a number, and is it no more than a drawing has?
    pub fn is_sound(&self) -> bool {
        self.lines.len() + self.arcs.len() <= MOST
            && self.lines.iter().all(Line::is_number)
            && self.arcs.iter().all(Arc::is_number)
    }
}
