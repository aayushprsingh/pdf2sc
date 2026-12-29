//! What this slice gets: the lines, rounds and small shapes of the page (slice 1), the numbers with where they stand (slices 2
//! to 4) and the views (slice 5). A drawing is hostile input: the counts are capped and each number has to be finite.
//! Provenance: original code. The pens are the kinds of line that every drawing has: thick for an edge, thin for a size.

use pdf2sc_sheet::{Area, Claim, Point, Reading, Views};

/// The caps. A sheet with more is refused, with a sentence.
pub const MOST_LINES: usize = 200_000;
pub const MOST_SHAPES: usize = 50_000;
pub const MOST_NUMBERS: usize = 5_000;
pub const MOST_VIEWS: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pen {
    /// An edge that is seen.
    Thick,
    /// A dimension line, an extension line, a leader.
    Thin,
    /// A hidden edge.
    Dashed,
    /// A centre line.
    Chain,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub from: Point,
    pub to: Point,
    pub pen: Pen,
}

/// A circle or a piece of one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub middle: Point,
    pub radius: f64,
    pub pen: Pen,
    /// A whole circle. A piece of one says nothing about a diameter.
    pub whole: bool,
}

/// A small shape as the page has it: the triangle of an arrow, a slash, a dot. Letters are none: slice 2 has taken them.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub points: Vec<Point>,
    pub closed: bool,
    pub filled: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawn {
    pub lines: Vec<Line>,
    pub rounds: Vec<Round>,
    pub shapes: Vec<Shape>,
}

/// A statement of slice 4 with the place of its text. The seam type `Run` has the box; how the words are turned is missing
/// there, and a size cannot be tied without it.
#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub reading: Reading,
    pub area: Area,
    /// Degrees against the clock, as a person reads the words: 0 is level, 90 runs upwards.
    pub turn: f64,
}

impl Number {
    /// How high its letters are, and how long its words. The box of turned words is around all of them, so both are worked
    /// out from its two sides.
    pub fn high_and_long(&self) -> (f64, f64) {
        let (wide, high) = (
            (self.area.right - self.area.left).abs(),
            (self.area.bottom - self.area.top).abs(),
        );
        let (s, c) = (
            self.turn.to_radians().sin().abs(),
            self.turn.to_radians().cos().abs(),
        );
        let det = c * c - s * s;
        if det.abs() < 0.2 {
            // Near 45 degrees the two sides say nearly the same: the shorter one is taken for the letters.
            return (wide.min(high) * 0.5, wide.max(high));
        }
        let long = (wide * c - high * s) / det;
        let em = (high * c - wide * s) / det;
        if long > 0.0 && em > 0.0 {
            (em.max(1.0), long.max(1.0))
        } else {
            (wide.min(high).max(1.0), wide.max(high).max(1.0))
        }
    }

    /// The direction of its words on the page, where y goes down.
    pub fn along(&self) -> Point {
        let a = self.turn.to_radians();
        [a.cos(), -a.sin()]
    }
}

/// All that goes in. `D` is the list of doubts of the program.
#[derive(Clone, Debug)]
pub struct Sheet<D> {
    pub drawn: Drawn,
    pub numbers: Vec<Claim<Number, D>>,
    pub views: Views<D>,
    /// Scales that the sheet itself names, as points of the page for one unit of the numbers. The title block says 1:2 and not
    /// the unit, so the caller gives one for each unit that can be. They are candidates, not answers.
    pub said: Vec<f64>,
}

/// Why a sheet is not looked at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal(pub String);

fn is_finite(points: &[Point]) -> bool {
    points.iter().all(|p| p[0].is_finite() && p[1].is_finite())
}

fn is_area(a: &Area) -> bool {
    [a.left, a.top, a.right, a.bottom]
        .iter()
        .all(|n| n.is_finite())
}

/// None when the sheet can be looked at.
pub fn refusal<D>(sheet: &Sheet<D>) -> Option<Refusal> {
    let d = &sheet.drawn;
    let no = |what: &str| Some(Refusal(format!("The drawing has {what}. It was not read.")));
    if d.lines.len() + d.rounds.len() > MOST_LINES {
        return no("more lines than this program takes");
    }
    if d.shapes.len() > MOST_SHAPES || d.shapes.iter().any(|s| s.points.len() > 400) {
        return no("more small shapes than this program takes");
    }
    if sheet.numbers.len() > MOST_NUMBERS {
        return no("more numbers than this program takes");
    }
    if sheet.views.views.len() > MOST_VIEWS {
        return no("more views than this program takes");
    }
    let lines = d.lines.iter().all(|l| is_finite(&[l.from, l.to]));
    let rounds = d
        .rounds
        .iter()
        .all(|r| is_finite(&[r.middle]) && r.radius.is_finite() && r.radius >= 0.0);
    let shapes = d.shapes.iter().all(|s| is_finite(&s.points));
    let numbers = sheet.numbers.iter().all(|n| {
        let n = n.value();
        is_area(&n.area) && n.turn.is_finite() && n.reading.value.is_none_or(f64::is_finite)
    });
    let views = sheet.views.views.iter().all(|v| is_area(&v.value().area));
    let said = sheet.said.iter().all(|s| s.is_finite() && *s > 0.0);
    if !(lines && rounds && shapes && numbers && views && said) {
        return no("a place or a number that is no number");
    }
    None
}
