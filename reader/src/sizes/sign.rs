//! Signs that are drawn as lines beside a number: Ø, °, ±, a depth, a counterbore.
//! Provenance: port of `signIn` and `name` in `web/page/read-texts.js`, of this repository; what the signs look like is
//! common practice.

use super::boxes::ring_of;
use super::ground::{Ground, Shape};
use super::run::Run;
use crate::shapes::{Point, distance};
use std::collections::HashSet;

const MOST_STROKES: usize = 200;

/// How much farther from its number a drawn Ø is looked for, in heights of the letters.
pub const AWAY: [f64; 3] = [0.5, 1.0, 1.5];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sign {
    None,
    Known(char),
    /// The ° of an angle, and the ± of its limits behind it.
    Limits,
    /// Something is drawn there, and nobody knows what.
    Odd,
}

pub type Stroke = [Point; 2];

struct Ring {
    centre: Point,
    radius: f64,
}

/// Each line once: some programs write each stroke of a sign two times (#39).
fn single(lines: &[Stroke], em: f64) -> Vec<usize> {
    let twin = |[a, b]: Stroke, [p, q]: Stroke| {
        // The next stroke of a small round is no copy.
        let slip = (0.03 * em).min(0.3 * distance(a, b));
        (distance(a, p) < slip && distance(b, q) < slip)
            || (distance(a, q) < slip && distance(b, p) < slip)
    };
    let all = 0..lines.len();
    all.filter(|i| !lines[..*i].iter().any(|o| twin(lines[*i], *o)))
        .collect()
}

/// What is drawn between u0 and u1 on the line of this run.
pub fn sign_in(ground: &Ground, r: &Run, u0: f64, u1: f64) -> Sign {
    sign_but(ground, r, u0, u1, &HashSet::new())
}

/// The same without the shapes in `but`, which are known already.
pub fn sign_but(ground: &Ground, r: &Run, u0: f64, u1: f64, but: &HashSet<Shape>) -> Sign {
    let em = r.size;
    let (low, high) = (r.y - 0.3 * em, r.y + 1.1 * em);
    let inside = |p: &Point| p[0] >= u0 && p[0] <= u1 && p[1] >= low && p[1] <= high;
    let mut strokes: Vec<Stroke> = Vec::new();
    let mut bows: Vec<Stroke> = Vec::new();
    let mut rounds = Vec::new();
    for shape in ground.near.within(r.area(u0, u1, low, high)) {
        if ground.aside.contains(&shape) || but.contains(&shape) {
            continue;
        }
        match shape {
            Shape::Line(i) => {
                let line = ground.lines[i].ends.map(|p| r.local(p));
                // The outline of an arrow head is no sign (#40).
                if line.iter().all(inside) && !ground.outlined(i) {
                    strokes.push(line);
                }
            }
            Shape::Arc(i) => {
                let arc = &ground.arcs[i];
                if arc.radius >= 0.7 * em {
                    continue;
                }
                let centre = r.local(arc.centre);
                if arc.sweep > 2.5 {
                    if inside(&centre) {
                        rounds.push(Ring {
                            centre,
                            radius: arc.radius,
                        });
                    }
                    continue;
                }
                let n = (arc.sweep / 0.4).ceil().max(1.0) as usize;
                let points: Vec<Point> = arc.points(n).iter().map(|p| r.local(*p)).collect();
                if points.iter().all(inside) {
                    bows.extend(points.windows(2).map(|w| [w[0], w[1]]));
                }
            }
        }
    }
    // A drawing with hundreds of strokes at this place is no sign.
    if strokes.len() + bows.len() > MOST_STROKES {
        return Sign::Odd;
    }
    let straight = strokes.len();
    strokes.extend(bows);
    let once = single(&strokes, em);
    let all: Vec<Stroke> = once.iter().map(|i| strokes[*i]).collect();
    if let Some(ring) = ring_of(&all, em) {
        let left: Vec<Stroke> = (0..all.len())
            .filter(|i| !ring.own.contains(i))
            .map(|i| all[i])
            .collect();
        rounds.push(Ring {
            centre: ring.centre,
            radius: ring.radius,
        });
        return name(&left, &rounds, r.y, em);
    }
    // Many short strokes that make no round are no proof of nothing. Level and upright ones can be a dashed line.
    let crumbs = all.iter().filter(|[a, b]| {
        let long = distance(*a, *b);
        long <= 0.12 * em && (a[0] - b[0]).abs().min((a[1] - b[1]).abs()) > 0.15 * long
    });
    if rounds.is_empty() && crumbs.count() >= 6 {
        return Sign::Odd;
    }
    let left: Vec<Stroke> = once
        .iter()
        .filter(|i| **i < straight)
        .map(|i| strokes[*i])
        .collect();
    name(&left, &rounds, r.y, em)
}

struct Bar {
    a: Point,
    b: Point,
    long: f64,
    middle: Point,
    flat: bool,
    steep: bool,
}

fn kind(bars: &[Bar], is: fn(&Bar) -> bool) -> Vec<&Bar> {
    bars.iter().filter(|b| is(b)).collect()
}

impl Bar {
    fn flat(&self) -> bool {
        self.flat
    }

    fn steep(&self) -> bool {
        self.steep
    }

    fn slant(&self) -> bool {
        !self.flat && !self.steep
    }

    fn foot(&self) -> f64 {
        self.a[1].min(self.b[1])
    }

    fn head(&self) -> f64 {
        self.a[1].max(self.b[1])
    }
}

fn name(lines: &[Stroke], rounds: &[Ring], base: f64, em: f64) -> Sign {
    if lines.is_empty() && rounds.is_empty() {
        return Sign::None;
    }
    let bars: Vec<Bar> = lines
        .iter()
        .map(|[a, b]| Bar {
            a: *a,
            b: *b,
            long: distance(*a, *b),
            middle: super::geometry::middle(*a, *b),
            flat: (a[1] - b[1]).abs() < 0.08 * em,
            steep: (a[0] - b[0]).abs() < 0.08 * em,
        })
        .filter(|b| b.long > 0.12 * em)
        .collect();
    if let Some(round) = rounds.iter().find(|o| o.radius > 0.18 * em) {
        let through = |b: &&Bar| {
            distance(b.middle, round.centre) < 0.45 * round.radius && b.long > 1.5 * round.radius
        };
        let through: Vec<&Bar> = bars.iter().filter(through).collect();
        if through.iter().any(|b| b.flat) && through.iter().any(|b| b.steep) {
            return Sign::Known('⌖');
        }
        return if through.iter().any(|b| !b.flat && !b.steep) {
            Sign::Known('Ø')
        } else {
            Sign::Odd
        };
    }
    if !rounds.is_empty() {
        let up = rounds.iter().any(|o| o.centre[1] > base + 0.4 * em);
        if up && bars.is_empty() {
            return Sign::Known('°');
        }
        let behind = |b: &Bar| rounds.iter().all(|o| b.a[0].min(b.b[0]) > o.centre[0]);
        let all = [Bar::flat, Bar::steep, Bar::slant].map(|is| kind(&bars, is));
        let [flat, steep, slant] = &all;
        let is_limits =
            up && bars.iter().all(behind) && upright(flat, steep, slant, base, em) == Some('±');
        return if is_limits { Sign::Limits } else { Sign::Odd };
    }
    let all = [Bar::flat, Bar::steep, Bar::slant].map(|is| kind(&bars, is));
    let [flat, steep, slant] = &all;
    if let Some(sign) = upright(flat, steep, slant, base, em) {
        return Sign::Known(sign);
    }
    if let ([], [], [p, q]) = (&flat[..], &steep[..], &slant[..]) {
        let ends = |b: &Bar| {
            if b.a[1] < b.b[1] {
                (b.a, b.b)
            } else {
                (b.b, b.a)
            }
        };
        let ((d0, u0), (d1, u1)) = (ends(p), ends(q));
        // With one side much longer it is the mark of a surface (#301).
        let is_even = p.long.min(q.long) > 0.65 * p.long.max(q.long);
        if distance(d0, d1) < 0.12 * em && distance(u0, u1) > 0.3 * em && is_even {
            return Sign::Known('⌵');
        }
    }
    // Only level or only upright: the end of a dimension line, or an edge.
    if slant.is_empty() && (flat.is_empty() || steep.is_empty()) {
        Sign::None
    } else {
        Sign::Odd
    }
}

/// The signs of level and upright strokes: ± ⟂ ⌴ □ ↧.
fn upright(flat: &[&Bar], steep: &[&Bar], slant: &[&Bar], base: f64, em: f64) -> Option<char> {
    let s = steep.first()?;
    let (low, high) = (s.foot(), s.head());
    match (flat, steep.len(), slant) {
        ([_, ..], 1, []) => {
            // The upright line stands in the middle of the level one: at its end it is the back of an arrow.
            let across = flat.iter().any(|o| {
                (o.middle[0] - s.middle[0]).abs() < 0.15 * em
                    && o.middle[1] > low + 0.25 * s.long
                    && o.middle[1] < high - 0.25 * s.long
            });
            if across && flat.iter().any(|o| o.middle[1] <= low + 0.1 * em) {
                return Some('±');
            }
            (flat.len() == 1 && (flat[0].middle[1] - low).abs() < 0.1 * em).then_some('⟂')
        }
        ([one], 2, []) => (one.middle[1] < base + 0.4 * em).then_some('⌴'),
        // The strokes of a # go on over each other (#301).
        ([p, q], 2, []) => {
            let wide = (s.middle[0] - steep[1].middle[0]).abs();
            let high = (p.middle[1] - q.middle[1]).abs();
            let is_side = |b: &&&Bar, long: f64| (b.long - long).abs() < 0.2 * em;
            let is_closed =
                flat.iter().all(|b| is_side(&b, wide)) && steep.iter().all(|b| is_side(&b, high));
            is_closed.then_some('□')
        }
        ([top], 1, [p, q]) => {
            let down = [p, q].iter().all(|o| (o.foot() - low).abs() < 0.1 * em);
            (top.middle[1] > s.middle[1] && s.long > 0.45 * em && down).then_some('↧')
        }
        _ => None,
    }
}
