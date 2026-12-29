//! The places of a page between which a size can stand, from the marks alone: no number is looked at here.
//! Provenance: original code; it takes the arrows, slashes, dots and rounds that the reader finds (arrows.rs, leaders.rs).

use super::super::arrows::{Arrow, Arrows, touched};
use super::super::geometry::{Area, along, back, box_of, cross, dot, grown, middle, minus};
use super::super::ground::Ground;
use super::super::leaders::{Circle, circles_of};
use super::super::pairs::drawn;
use super::{Span, Way, angle, feet, leads};
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// Points: how far from one line two arrows may lie, and how near two places may be.
const BESIDE: f64 = 0.7;
const LEAST: f64 = 0.8;
/// How many partners of an arrow are tried, and how many places a page may have.
const TRIED: usize = 6;
const MOST: usize = 4000;
/// Points: how far a line is followed beyond its arrow.
const TAIL: f64 = 400.0;

struct Finder<'a> {
    ground: &'a Ground,
    arrows: &'a Arrows,
    circles: &'a [Circle],
}

impl Finder<'_> {
    /// The arrows on the line of this one that point against it, the nearest first, with the way to them: before its tip, or
    /// behind it.
    fn partners(&self, i: usize, side: f64) -> Vec<(usize, f64)> {
        let a = &self.arrows.all[i];
        let most = self.ground.width.max(self.ground.height);
        let end = along(a.tip, a.way, side * most);
        let area = grown(box_of(&[a.tip, end]), 1.0);
        let mut out: Vec<(usize, f64)> = self
            .arrows
            .tips
            .within(area)
            .into_iter()
            .collect::<Vec<_>>()
            .into_iter()
            .filter(|k| *k != i && dot(a.way, self.arrows.all[*k].way) < -0.995)
            .map(|k| (k, minus(self.arrows.all[k].tip, a.tip)))
            .filter(|(_, d)| cross(a.way, *d).abs() < BESIDE)
            .map(|(k, d)| (k, side * dot(d, a.way)))
            .filter(|(_, s)| *s > LEAST)
            .collect();
        out.sort_by(|x, y| x.1.total_cmp(&y.1));
        out.truncate(TRIED);
        out
    }

    /// Does the tip of another arrow stand on this line between its ends?
    fn is_through(&self, p: Point, q: Point) -> bool {
        let long = distance(p, q);
        let way = super::super::geometry::unit(minus(q, p));
        let here = self.arrows.tips.within(grown(box_of(&[p, q]), 1.0));
        here.into_iter().any(|k| {
            let a = &self.arrows.all[k];
            let d = minus(a.tip, p);
            let on = dot(d, way);
            cross(way, d).abs() < BESIDE
                && dot(a.way, way).abs() > 0.99
                && on > LEAST
                && on < long - LEAST
        })
    }

    /// How far the line is drawn on from here, up to the next arrow on it.
    fn tail(&self, at: Point, way: Point, head: f64) -> f64 {
        let parts = drawn(self.ground, at, way, 0.0, TAIL);
        let first = parts.into_iter().find(|s| s[0] < head + 1.6 && s[1] > 0.5);
        let far = first.map_or(0.0, |s| s[1].min(TAIL));
        let end = along(at, way, far + 40.0);
        let here = self
            .arrows
            .tips
            .within(grown(box_of(&[at, end]), 1.0))
            .into_iter();
        here.map(|k| &self.arrows.all[k])
            .filter(|b| dot(b.way, way).abs() > 0.99 && cross(way, minus(b.tip, at)).abs() < BESIDE)
            .map(|b| dot(minus(b.tip, at), way))
            .filter(|s| *s > LEAST)
            .fold(far, f64::min)
    }

    fn span(&self, i: usize, k: usize, way: Way) -> Span {
        let (a, b) = (&self.arrows.all[i], &self.arrows.all[k]);
        let long = distance(a.tip, b.tip);
        let centre = middle(a.tip, b.tip);
        let is_its = |c: &&Circle| {
            c.sweep > 1.0 && (c.radius - long / 2.0).abs() < 0.5 && distance(c.centre, centre) < 0.5
        };
        let round = self.circles.iter().find(is_its);
        let line = super::super::geometry::unit(minus(b.tip, a.tip));
        let tails = [
            self.tail(a.tip, back(line), a.long),
            self.tail(b.tip, line, b.long),
        ];
        let mut span = Span {
            view: None,
            from: a.tip,
            to: b.tip,
            feet: [a.tip, b.tip],
            way,
            round: round.map(|c| (c.centre, c.radius)),
            others: Vec::new(),
            angle: None,
            tails,
            arms: Vec::new(),
            marks: vec![i, k],
            through: self.is_through(a.tip, b.tip),
            bare: ![a, b].into_iter().all(|a| touched(self.ground, a, None)),
        };
        span.arms = leads::arms(self.ground, self.arrows, &span);
        span
    }

    /// Arrows that point away from each other, with the line between them. It may have one gap for a number.
    fn inside(&self, i: usize, k: usize, long: f64) -> Option<Way> {
        let (a, b) = (&self.arrows.all[i], &self.arrows.all[k]);
        let way = back(a.way);
        let mut at = 0.0_f64;
        let mut gaps = 0;
        let mut covered = 0.0;
        for [x, y] in drawn(self.ground, a.tip, way, 0.0, long) {
            let (x, y) = (x.max(0.0), y.min(long));
            if y <= x {
                continue;
            }
            gaps += usize::from(x - at > a.long.max(b.long) + 1.0);
            covered += y - x.max(at);
            at = at.max(y);
        }
        gaps += usize::from(long - at > a.long.max(b.long) + 1.0);
        let is_line = gaps <= 1 && covered > 0.15 * long;
        let slash = a.slash || b.slash;
        is_line.then_some(if slash { Way::Slash } else { Way::Inside })
    }

    /// Has the arrow its own piece of line behind it?
    fn has_line(&self, a: &Arrow) -> bool {
        let parts = drawn(self.ground, a.tip, back(a.way), -1.0, TAIL);
        parts
            .into_iter()
            .any(|[u, v]| u < a.long + 1.5 && v > a.long + 0.8)
    }

    fn outside(&self, i: usize, k: usize) -> Option<Way> {
        let both = [i, k].map(|n| &self.arrows.all[n]);
        if both.iter().any(|a| a.slash) {
            return None;
        }
        both.iter()
            .all(|a| self.has_line(a))
            .then_some(Way::Outside)
    }

    fn pairs(&self) -> Vec<Span> {
        let mut out: Vec<Span> = Vec::new();
        for i in 0..self.arrows.all.len() {
            if out.len() > MOST {
                break;
            }
            for (k, long) in self.partners(i, -1.0).into_iter().filter(|p| p.0 > i) {
                let way = self.inside(i, k, long);
                out.extend(way.map(|way| self.span(i, k, way)));
            }
            // Beyond the next arrow another size begins.
            if let Some((k, _)) = self.partners(i, 1.0).into_iter().find(|p| p.0 != i)
                && k > i
                && let Some(way) = self.outside(i, k)
            {
                out.push(self.span(i, k, way));
            }
        }
        // Arrows from outside that have their own places on both sides stand between two other sizes.
        let inner: HashSet<usize> = out
            .iter()
            .filter(|s| matches!(s.way, Way::Inside | Way::Slash) && !s.through)
            .flat_map(|s| s.marks.iter().copied())
            .collect();
        for s in out.iter_mut().filter(|s| s.way == Way::Outside) {
            if s.marks.iter().any(|m| inner.contains(m)) {
                s.way = Way::Between;
            }
        }
        out
    }
}

/// All of them, with the views that they belong to.
pub fn places(ground: &Ground, arrows: &Arrows) -> (Vec<Span>, Vec<Area>) {
    let circles = circles_of(ground, &HashSet::new());
    let finder = Finder {
        ground,
        arrows,
        circles: &circles,
    };
    let mut spans = finder.pairs();
    spans.extend(leads::leaders(ground, arrows, &circles, &spans));
    spans.extend(angle::angles(ground, arrows));
    let views = feet::stand(ground, arrows, &mut spans);
    (spans, views)
}
