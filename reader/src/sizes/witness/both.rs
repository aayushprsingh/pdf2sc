//! The reader and the witness side by side: where they agree a tie is sure, where they differ both places are kept and it is marked.
//! Provenance: original code.

use super::super::doubt::Doubt;
use super::super::{Kind, Size, Sizes};
use super::claims::From;
use super::{Claim, Length, Sort, Span, Tie, Unsure, Way, Witness};
use crate::shapes::{Point, distance};

/// Whose place a number has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Agree,
    /// They differ, and this one's place is taken. The other place is the second one.
    Reader,
    Witness,
    OnlyReader,
    OnlyWitness,
    None,
}

/// A number with its place by both.
#[derive(Clone, Debug)]
pub struct Joint {
    pub claim: usize,
    pub source: Source,
    /// As `Size::points`; the tip alone, when a leader shows no round.
    pub points: Vec<Point>,
    /// The second place.
    pub second: Vec<Point>,
    pub marked: bool,
}

impl Span {
    /// The ends of a length, three points on a round, the corner of an angle with its two ends, or the tip of a leader.
    pub fn points(&self, sort: Sort, value: Option<f64>, scale: Option<f64>) -> Vec<Point> {
        if self.way == Way::Angle {
            let centre = self.arms.first().and_then(|a| a.first()).copied();
            return centre.into_iter().chain([self.from, self.to]).collect();
        }
        let round = self
            .round
            .filter(|_| sort != Sort::Length || self.way == Way::Leader);
        let Some((centre, radius)) = round else {
            return match self.way {
                Way::Leader => vec![self.from],
                _ => vec![self.from, self.to],
            };
        };
        // Of rounds with one middle the one that is as large as the number says.
        let more = if sort == Sort::Radius { 1.0 } else { 2.0 };
        let off = |r: &f64| {
            value
                .zip(scale)
                .map_or(0.0, |(v, s)| (more * r * s - v).abs())
        };
        let all = std::iter::once(radius).chain(self.others.iter().copied());
        let r = all
            .min_by(|a, b| off(a).total_cmp(&off(b)))
            .unwrap_or(radius);
        let at = |turn: f64| [centre[0] + r * turn.cos(), centre[1] + r * turn.sin()];
        vec![at(0.0), at(2.0), at(4.0)]
    }
}

/// Does the reader's size stand at this place?
fn is_at(size: &Size, span: &Span) -> bool {
    let near = |a: Point, b: Point| distance(a, b) < 1.5;
    match (&size.points[..], span.way) {
        ([_, p, q], Way::Angle) => {
            (near(*p, span.from) && near(*q, span.to)) || (near(*p, span.to) && near(*q, span.from))
        }
        ([p, q], w) if w != Way::Leader => {
            (near(*p, span.from) && near(*q, span.to)) || (near(*p, span.to) && near(*q, span.from))
        }
        ([p, _, _], _) => {
            let on = |centre: Point, r: f64| {
                size.points
                    .iter()
                    .all(|x| (distance(*x, centre) - r).abs() < 0.8)
            };
            if let Some((centre, r)) = span.round {
                return std::iter::once(&r)
                    .chain(&span.others)
                    .any(|r| on(centre, *r));
            }
            // A diameter on the side view: its three points lie on the round over the dimension line.
            let middle = super::super::geometry::middle(span.from, span.to);
            span.way != Way::Leader
                && on(middle, distance(*p, middle))
                && (distance(*p, middle) - distance(span.from, middle)).abs() < 0.8
        }
        _ => false,
    }
}

/// What a doubt of the reader is about: the place, or the number and the words at it. Only the first kind ends when two
/// witnesses agree.
fn is_of_place(d: &Doubt) -> bool {
    matches!(
        d,
        Doubt::NotJoined
            | Doubt::DoesNotFit
            | Doubt::AsNear
            | Doubt::OnlyFits
            | Doubt::Pushed
            | Doubt::OtherCircle
            | Doubt::Where(_)
    )
}

fn doubts(size: &Size) -> [bool; 2] {
    let of_place = size.fits == Some(false) || size.doubts.iter().any(is_of_place);
    [
        of_place,
        !size.others.is_empty() || size.doubts.iter().any(|d| !is_of_place(d)),
    ]
}

fn one(witness: &Witness, n: usize, c: &Claim, size: Option<&Size>, tie: Option<&Tie>) -> Joint {
    let scale = witness.scale.map(|s| s.0);
    let span = tie.map(|t| &witness.spans[t.span]);
    let value = tie.and_then(|t| t.value).or(c.values.first().copied());
    let points = |s: &Span| s.points(c.sort, value, scale);
    let [of_place, of_number] = size.map_or([false, false], doubts);
    let its = size.filter(|s| !s.points.is_empty());
    let mut out = Joint {
        claim: n,
        source: Source::None,
        points: Vec::new(),
        second: tie
            .and_then(|t| t.next)
            .map_or(Vec::new(), |x| points(&witness.spans[x.0])),
        marked: true,
    };
    match (its, tie.zip(span)) {
        (None, None) => {}
        (Some(s), None) => {
            out.source = Source::OnlyReader;
            out.points.clone_from(&s.points);
            // An angle has no second witness when its round line is not drawn whole.
            out.marked = of_place || of_number || (s.fits != Some(true) && s.kind != Kind::Angle);
        }
        (None, Some((t, span))) => {
            out.source = Source::OnlyWitness;
            out.points = points(span);
            out.marked = of_number || !t.unsure.is_empty();
        }
        (Some(s), Some((t, span))) if is_at(s, span) => {
            out.source = Source::Agree;
            // Of rounds with one middle, the one that is as large as the number says.
            let is_better = s.fits != Some(true) && t.evidence.length == Length::Fits;
            out.points = if is_better {
                points(span)
            } else {
                s.points.clone()
            };
            let speaks_against =
                t.evidence.length == Length::Off || t.unsure.contains(&Unsure::AsGood);
            // Both follow one leader to rounds with the same middle: only the length tells which round it is.
            let is_either = span.way == Way::Leader
                && !span.others.is_empty()
                && t.evidence.length != Length::Fits;
            out.marked =
                of_number || (of_place && !t.unsure.is_empty()) || speaks_against || is_either;
        }
        (Some(s), Some((t, span))) => {
            let is_better =
                t.evidence.length == Length::Fits && (s.fits != Some(true) || t.unsure.is_empty());
            out.source = if is_better {
                Source::Witness
            } else {
                Source::Reader
            };
            (out.points, out.second) = (points(span), s.points.clone());
            if !is_better {
                std::mem::swap(&mut out.points, &mut out.second);
            }
        }
    }
    out
}

/// Every number of the page with its place by both.
pub fn both(sizes: &Sizes, witness: &Witness) -> Vec<Joint> {
    let all = witness.claims.iter().enumerate();
    all.map(|(n, c)| {
        let size = match c.from {
            From::Size(i) => sizes.sizes.get(i),
            From::Note(_) | From::Left(_) => None,
        };
        one(
            witness,
            n,
            c,
            size,
            witness.ties.iter().find(|t| t.claim == n),
        )
    })
    .collect()
}
