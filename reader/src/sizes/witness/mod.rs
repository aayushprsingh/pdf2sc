//! A second witness for which number belongs to which place (#301). It finds the places from the marks alone, without a look at any
//! number, and then ties each number to one of them, with the evidence kept apart. The reader does not call it: only
//! `examples/ties.rs` and the tests do.
//! Provenance: original code; the ways to give a size are common practice on drawings.

mod angle;
mod both;
mod choose;
mod claims;
mod feet;
mod leads;
mod length;
mod spans;
mod stand;

pub use both::{Joint, Source, both};
pub use claims::{Claim, Sort};

use super::Sizes;
use super::arrows::arrows_of;
use super::geometry::Area;
use super::ground::Ground;
use crate::shapes::{Point, distance};
use crate::{Page, Refusal};

/// How a drawing shows between which two places a size is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Way {
    /// Arrows between the two places, with their line.
    Inside,
    /// Arrows from outside, at a narrow place.
    Outside,
    /// The place between two arrows that belong to the places on both sides.
    Between,
    /// Slashes or dots.
    Slash,
    /// A line with an arrow that leads to a round, to an edge or to a corner.
    Leader,
    Angle,
}

/// Two places of a view that a size can be between, or the round or the point that a leader shows.
#[derive(Clone, Debug)]
pub struct Span {
    /// The number of the view in `Witness::views`.
    pub view: Option<usize>,
    /// The tips of the marks. Of a leader both are its tip.
    pub from: Point,
    pub to: Point,
    /// What the ends stand for: the corners, edges or middles from which the extension lines come. Without such a line, the tip.
    pub feet: [Point; 2],
    pub way: Way,
    /// Its middle and its radius, when it is a diameter or shows a round.
    pub round: Option<(Point, f64)>,
    /// Rounds with the same middle: a leader to a counterbore names the hole in it too.
    pub others: Vec<f64>,
    /// Of an angle, in degrees.
    pub angle: Option<f64>,
    /// How far the line goes on beyond both tips.
    pub tails: [f64; 2],
    /// The lines from this place to a number that stands away from it, each to its free end.
    pub arms: Vec<Vec<Point>>,
    /// The arrows of it.
    marks: Vec<usize>,
    /// Another mark stands between the two.
    through: bool,
    /// Nothing is drawn at one of its tips: the part may be a picture there.
    bare: bool,
}

impl Span {
    /// How long it is on the paper, for a number of this sort. None: nothing says it.
    pub fn long(&self, sort: Sort) -> Option<f64> {
        match (self.way, self.round) {
            (Way::Angle, _) => None,
            (Way::Leader, Some((_, r))) if sort == Sort::Radius => Some(r),
            (Way::Leader, Some((_, r))) => Some(2.0 * r),
            (Way::Leader, None) => None,
            _ if sort == Sort::Radius => Some(distance(self.from, self.to)),
            _ => Some(distance(self.from, self.to)),
        }
    }

    /// Do both name the same two places?
    pub fn is_same(&self, o: &Self) -> bool {
        let near = |a: Point, b: Point| distance(a, b) < 1.5;
        let ends = (near(self.from, o.from) && near(self.to, o.to))
            || (near(self.from, o.to) && near(self.to, o.from));
        let leads = (self.way == Way::Leader) == (o.way == Way::Leader);
        let round = self.round.zip(o.round);
        (ends && leads) || round.is_some_and(|((p, r), (q, s))| near(p, q) && (r - s).abs() < 0.5)
    }
}

/// What the length of the lines says about a tie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Length {
    /// Distance on the paper times the scale is the number.
    Fits,
    Off,
    /// No scale is known, the sheet is not to scale, or the place has no length.
    Unknown,
}

/// The evidence for one tie, apart by its kind.
#[derive(Clone, Copy, Debug)]
pub struct Evidence {
    /// How well the number stands at the place: 0 is best, and from `FAR` on it only stands in its neighbourhood.
    pub stands: f64,
    pub length: Length,
    /// The number runs along the line, or is level.
    pub turned_well: bool,
    /// Another number stands better at this place.
    pub rival: bool,
}

/// Why a tie is not sure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsure {
    /// A second place is as good.
    AsGood,
    /// The number is another one than its line is long.
    Length,
    /// Only one kind of evidence: nothing says how long it should be.
    NoLength,
    /// It stands away from its place, and only the length ties it.
    Away,
    /// The number itself was not read for sure.
    Number,
}

#[derive(Clone, Debug)]
pub struct Tie {
    /// Numbers of `Witness::claims` and `Witness::spans`.
    pub claim: usize,
    pub span: usize,
    pub evidence: Evidence,
    /// The value with which it fits, when the number can be read in more than one way.
    pub value: Option<f64>,
    /// The second best place and how much worse it is.
    pub next: Option<(usize, f64)>,
    pub unsure: Vec<Unsure>,
}

/// Where the scale comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// Most sizes agree on it.
    Sizes,
    /// Only the title block says it.
    Title,
}

/// What the witness found on a page.
pub struct Witness {
    pub views: Vec<Area>,
    pub spans: Vec<Span>,
    pub claims: Vec<Claim>,
    pub ties: Vec<Tie>,
    /// The true length of a point on the paper, by the sheet and by details with a scale of their own.
    pub scale: Option<(f64, By)>,
    pub details: Vec<f64>,
    /// The sheet says that it is not to scale, or its clear sizes agree on none. Then no length was used.
    pub not_to_scale: bool,
}

/// `sizes`: only its numbers are used, where they stand and what they say. Which lines the reader gave them is not looked at.
pub fn witness(page: &Page, sizes: &Sizes) -> Result<Witness, Refusal> {
    let ground = Ground::new(page);
    let arrows = arrows_of(&ground);
    let (spans, views) = spans::places(&ground, &arrows);
    let claims = claims::of(sizes);
    let stands = stand::all(&claims, &spans);
    let measure = length::measure(page, sizes, &claims, &spans, &stands);
    let ties = choose::ties(&claims, &spans, &stands, &measure);
    if ground.work.is_too_much() {
        return Err(Refusal::Crowded);
    }
    Ok(Witness {
        views,
        spans,
        claims,
        ties,
        scale: measure.scale,
        details: measure.details,
        not_to_scale: measure.not_to_scale,
    })
}
