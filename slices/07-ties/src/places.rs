//! Slice 6: the places that a size can be between, from the marks alone. Two end marks on one thin line are a place between
//! two edges, with arrows inside or from outside; an extension line leads from each tip to what is meant. No number is
//! looked at: each place is a candidate.
//! Provenance: original code. The idea to find the places first and to look at the numbers afterwards, and the three ways
//! inside, outside and between, are those of `reader/src/sizes/witness/` on the branch `issue-301-ties` of this repository;
//! the code is written anew for the lines of the page as slice 1 gives them.

use crate::drawn::{Drawn, Line, Pen};
use crate::ends::End;
use crate::geometry::{cross, distance, dot, from_area, from_piece, minus, unit};
use pdf2sc_sheet::{Point, Shows, Sort, Span, View};

/// Two places are one, in points.
pub const NEAR: f64 = 0.8;
/// How far from the box of its view an extension line may begin.
const FROM_VIEW: f64 = 24.0;
/// The sine of the angle that two lines of one direction may differ by.
const ALONG: f64 = 0.08;
/// The sine of the angle from which on one line crosses another.
const ACROSS: f64 = 0.3;
/// So much less square than the most square one may an extension line be, as a cosine.
const SQUARE: f64 = 0.05;
const SHORTEST: f64 = 2.5;
/// No wider is the gap that a dimension line leaves for its words, in points.
const GAP: f64 = 120.0;
/// No longer is a line that its words can hide wholly, in points.
const WORDS: f64 = 72.0;
/// More pairs of marks and lines than this are not looked at.
pub const MOST_LOOKS: usize = 60_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Arrows between the two places, with their line.
    Inside,
    /// Arrows from outside, or the arrows of the places on both sides.
    Outside,
    /// One arrow that leads to a round, an edge or a corner.
    Leader,
}

/// A candidate of slice 6: the seam type, and where its marks are. A number is compared with the marks, not with the edges.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub span: Span,
    /// The tips of its marks. Of a leader both are its tip.
    pub tips: [Point; 2],
    pub way: Way,
    /// The free end of each line that leads from here to words that stand away.
    pub arms: Vec<Point>,
    /// The leader that it has, by its number: the rounds on one middle share one.
    pub lead: Option<usize>,
    /// Its marks touch what it shows. False for a round that only has the same middle as the round at which the arrow ends.
    pub touched: bool,
}

impl Place {
    /// How long it is on the paper, for a number of this sort. None: nothing is drawn that a number could be compared with.
    pub fn long(&self, sort: Sort) -> Option<f64> {
        match (self.span.shows, sort) {
            (_, Sort::Length | Sort::Diameter | Sort::Radius) => {}
            _ => return None,
        }
        match (self.span.shows, self.way) {
            (Shows::Round { radius, .. }, _) if sort == Sort::Radius => Some(radius),
            (Shows::Round { radius, .. }, _) => Some(2.0 * radius),
            (Shows::Angle { .. }, _) | (_, Way::Leader) => None,
            (Shows::Length, _) => Some(distance(self.tips[0], self.tips[1])),
        }
    }

    pub fn is_round(&self) -> bool {
        matches!(self.span.shows, Shows::Round { .. })
    }

    /// The same two tips, or the same round.
    pub fn is_same(&self, o: &Self) -> bool {
        let near = |a: Point, b: Point| distance(a, b) <= 1.5 * NEAR;
        match (self.span.shows, o.span.shows) {
            (
                Shows::Round { middle, radius },
                Shows::Round {
                    middle: m,
                    radius: r,
                },
            ) => near(middle, m) && (radius - r).abs() <= NEAR,
            (Shows::Length, Shows::Length) => {
                self.way != Way::Leader
                    && o.way != Way::Leader
                    && ((near(self.tips[0], o.tips[0]) && near(self.tips[1], o.tips[1]))
                        || (near(self.tips[0], o.tips[1]) && near(self.tips[1], o.tips[0])))
            }
            _ => false,
        }
    }
}

/// A mark with the thin lines that it touches.
pub struct Marked {
    pub end: End,
    /// The thin and centre lines that pass it, by their numbers in `Drawn::lines`.
    pub lines: Vec<usize>,
    /// Of an arrow: the thin line behind it.
    pub shaft: Option<usize>,
}

fn way_of(l: &Line) -> Option<Point> {
    unit(minus(l.to, l.from))
}

/// Each end mark with its lines. An arrow without a line behind it is none of a size: it is left out.
pub fn marked(drawn: &Drawn, ends: &[End]) -> Vec<Marked> {
    let mut out = Vec::new();
    for end in ends {
        let passes = |l: &&(usize, &Line)| {
            matches!(l.1.pen, Pen::Thin | Pen::Chain)
                && from_piece(end.at, l.1.from, l.1.to) <= NEAR
        };
        let all: Vec<(usize, &Line)> = drawn.lines.iter().enumerate().collect();
        let lines: Vec<usize> = all.iter().filter(passes).map(|l| l.0).collect();
        let shaft = end.points.and_then(|way| {
            lines.iter().copied().find(|i| {
                let l = &drawn.lines[*i];
                let behind = |p: Point| dot(minus(p, end.at), way) < -0.5 * end.long;
                l.pen == Pen::Thin
                    && way_of(l).is_some_and(|w| cross(w, way).abs() < ALONG)
                    && (behind(l.from) || behind(l.to))
            })
        });
        // A slash or a dot at which a thin line ends can be the end of a leader.
        let ends_here = |i: &usize| {
            let l = &drawn.lines[*i];
            l.pen == Pen::Thin
                && (distance(l.from, end.at) <= NEAR || distance(l.to, end.at) <= NEAR)
        };
        let shaft = shaft.or_else(|| {
            lines
                .iter()
                .copied()
                .find(ends_here)
                .filter(|_| end.points.is_none())
        });
        // A slash or a dot points nowhere. It is a mark where a thin line ends, or where another line crosses the thin
        // line that it lies on: the edge or the extension line that is meant. A spot of dirt on a line has neither.
        let is_met = shaft.is_some()
            || lines.iter().any(|i| {
                let Some(w) = way_of(&drawn.lines[*i]) else {
                    return false;
                };
                drawn.lines.iter().any(|l| {
                    from_piece(end.at, l.from, l.to) <= NEAR
                        && way_of(l).is_some_and(|v| cross(w, v).abs() > ACROSS)
                })
            });
        if (end.points.is_none() && is_met) || (end.points.is_some() && shaft.is_some()) {
            out.push(Marked {
                end: *end,
                lines,
                shaft,
            });
        }
    }
    out
}

/// Does this mark lie on one straight line with the place `other`, in the direction `u`? An arrow points along that line;
/// a slash or a dot has a thin line that way. The other place may be no more than a point beside it.
fn is_along(drawn: &Drawn, m: &Marked, u: Point, other: Point) -> bool {
    let on = |w: Point| {
        cross(w, u).abs() < ALONG && cross(minus(other, m.end.at), w).abs() <= 1.5 * NEAR
    };
    match m.end.points {
        Some(way) => on(way),
        None => m.lines.iter().any(|i| {
            let l = &drawn.lines[*i];
            l.pen == Pen::Thin && way_of(l).is_some_and(on)
        }),
    }
}

/// Is there a thin line between two slashes or dots? Most of the way is covered, or a piece of line begins at each of them
/// and the words stand in the gap.
fn is_joined(drawn: &Drawn, a: Point, b: Point) -> bool {
    let (Some(u), far) = (unit(minus(b, a)), distance(a, b)) else {
        return false;
    };
    let mut pieces: Vec<(f64, f64)> = Vec::new();
    for l in drawn.lines.iter().filter(|l| l.pen == Pen::Thin) {
        let off = |p: Point| cross(minus(p, a), u).abs();
        if off(l.from) <= NEAR && off(l.to) <= NEAR {
            let (s, t) = (dot(minus(l.from, a), u), dot(minus(l.to, a), u));
            let (s, t) = (s.min(t).max(0.0), s.max(t).min(far));
            if t > s {
                pieces.push((s, t));
            }
        }
    }
    pieces.sort_by(|x, y| x.0.total_cmp(&y.0));
    let (mut sum, mut upto) = (0.0, 0.0_f64);
    for (s, t) in &pieces {
        sum += (t - s.max(upto)).max(0.0);
        upto = upto.max(*t);
    }
    let short = (0.3 * far).min(1.0);
    let begins = pieces.iter().any(|(s, t)| *s <= NEAR && *t >= short);
    let ends = pieces
        .iter()
        .any(|(s, t)| *t >= far - NEAR && *s <= far - short);
    sum >= 0.6 * far || (begins && ends && far - sum <= GAP)
}

/// What is meant at a tip: the end of the extension line through it that lies at a view, or the tip itself. Of two ends
/// that are as near to a view, the one that is farther from the tip: an extension line goes a little beyond its arrow.
fn foot(drawn: &Drawn, m: &Marked, u: Point, views: &[View]) -> Point {
    let to_view = |p: Point| {
        let all = views.iter().map(|v| from_area(p, &v.area));
        all.fold(f64::INFINITY, f64::min)
    };
    // Of the lines through the tip those that are most square to the dimension line: a scratch across it is none.
    let skew = |i: &usize| way_of(&drawn.lines[*i]).map(|w| dot(w, u).abs());
    let least = m.lines.iter().filter_map(&skew).fold(0.9, f64::min);
    let mut best: Option<(f64, f64, Point)> = None;
    for l in m
        .lines
        .iter()
        .filter(|i| skew(i).is_some_and(|k| k <= least + SQUARE))
        .map(|i| &drawn.lines[*i])
    {
        for end in [l.from, l.to] {
            let key = (to_view(end), -distance(end, m.end.at), end);
            let is_better =
                best.is_none_or(|b| key.0 < b.0 - 0.5 || (key.0 <= b.0 + 0.5 && key.1 < b.1));
            if is_better {
                best = Some(key);
            }
        }
    }
    best.map_or(m.end.at, |b| b.2)
}

/// The view that a point belongs to: the smallest one that holds it, else the nearest one that is not far.
pub fn view_of(views: &[View], p: Point) -> Option<usize> {
    let size = |v: &View| (v.area.right - v.area.left) * (v.area.bottom - v.area.top);
    let key = |(i, v): (usize, &View)| {
        let far = from_area(p, &v.area);
        (far <= FROM_VIEW).then(|| (far, size(v), i))
    };
    let all = views.iter().enumerate().filter_map(key);
    all.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
        .map(|k| k.2)
}

/// The smallest view that is near both points.
fn view_of_both(views: &[View], p: Point, q: Point) -> Option<usize> {
    let size = |v: &View| (v.area.right - v.area.left) * (v.area.bottom - v.area.top);
    let near = |v: &&View| from_area(p, &v.area).max(from_area(q, &v.area)) <= FROM_VIEW;
    let all = views.iter().enumerate().filter(|(_, v)| near(v));
    all.min_by(|a, b| size(a.1).total_cmp(&size(b.1)))
        .map(|k| k.0)
}

/// The pair of two marks as a place, when they are the two ends of one size.
fn pair(drawn: &Drawn, all: &[Marked], i: usize, j: usize, views: &[View]) -> Option<Place> {
    let (a, b) = (&all[i], &all[j]);
    let far = distance(a.end.at, b.end.at);
    let u = unit(minus(b.end.at, a.end.at)).filter(|_| far >= SHORTEST)?;
    if !is_along(drawn, a, u, b.end.at) || !is_along(drawn, b, u, a.end.at) {
        return None;
    }
    // +1: it points to the other one. 0: it points nowhere.
    let to = |m: &Marked, u: Point| {
        m.end
            .points
            .map_or(0, |w| if dot(w, u) > 0.0 { 1 } else { -1 })
    };
    let way = match (to(a, u), to(b, [-u[0], -u[1]])) {
        // Two arrows that point away from each other are one size only with their line between them: else they are the
        // outer arrows of two sizes on one line.
        (-1, -1) | (-1, 0) | (0, -1) if is_joined(drawn, a.end.at, b.end.at) => Way::Inside,
        (1, 1) | (1, 0) | (0, 1) => Way::Outside,
        // On a short line the words can fill all of the room between two slashes.
        (0, 0) if far <= WORDS || is_joined(drawn, a.end.at, b.end.at) => Way::Inside,
        _ => return None,
    };
    let between = |m: &Marked| {
        let t = dot(minus(m.end.at, a.end.at), u);
        let off = cross(minus(m.end.at, a.end.at), u).abs();
        t > 1.0 && t < far - 1.0 && off <= NEAR && is_along(drawn, m, u, a.end.at)
    };
    if all.iter().any(between) {
        return None;
    }
    let (from, to_) = (foot(drawn, a, u, views), foot(drawn, b, u, views));
    let view = match (view_of(views, from), view_of(views, to_)) {
        // Two views can lie over each other when one of them is none: the one that is near both ends is taken.
        (Some(v), Some(w)) if v != w => view_of_both(views, from, to_),
        (v, w) => v.or(w),
    };
    Some(Place {
        span: Span {
            view,
            from,
            to: to_,
            shows: Shows::Length,
        },
        tips: [a.end.at, b.end.at],
        way,
        arms: Vec::new(),
        lead: None,
        touched: true,
    })
}

/// All places between two marks. With arrows inside first: the same two tips are one place.
pub fn between(drawn: &Drawn, all: &[Marked], views: &[View]) -> Vec<Place> {
    let mut out: Vec<Place> = Vec::new();
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            let Some(place) = pair(drawn, all, i, j, views) else {
                continue;
            };
            match out.iter().position(|o| o.is_same(&place)) {
                Some(n) if out[n].way == Way::Outside && place.way == Way::Inside => out[n] = place,
                Some(_) => {}
                None => out.push(place),
            }
        }
    }
    out
}

/// The marks that are an end of one of these places. An arrow that comes from outside is one too: its tail is no leader.
pub fn used(all: &[Marked], places: &[Place]) -> Vec<bool> {
    let is_tip = |m: &Marked| {
        let at = |p: &Place| p.tips.iter().any(|t| distance(*t, m.end.at) <= 0.05);
        places.iter().any(at)
    };
    all.iter().map(is_tip).collect()
}
