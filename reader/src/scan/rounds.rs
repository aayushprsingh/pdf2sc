//! Circles and arcs from the round pieces of lines: pieces of one circle belong together, and what is not drawn of it stays open.
//! Provenance: port of `rounded` in `web/page/scan-lines.js`, of this repository; the open parts are original code.

use super::fit::Circle;
use super::lines::{Bow, Sight, alike};
use super::sharp::sharpened;
use crate::shapes::Point;
use std::f64::consts::TAU;

impl Sight<'_> {
    /// Round pieces with the same middle and radius become one circle or arc.
    pub fn rounded(&self, mut round: Vec<(Circle, Vec<Point>)>) -> Vec<Bow> {
        let cap = self.cap;
        round.sort_by_key(|r| std::cmp::Reverse(r.1.len()));
        let mut groups: Vec<(Circle, Vec<Point>, Option<f64>)> = Vec::new();
        for (circle, points) in round {
            let weight = self.weigh_bow(&circle, &points);
            // A short arc alone says little about its circle; both together have to lie on one.
            let mut best: Option<(f64, usize, Circle)> = None;
            for (k, (g, its, w)) in groups.iter().enumerate() {
                if !alike(*w, weight) || g.worst(&points) > 2.0 + 0.1 * g.radius {
                    continue;
                }
                let both = [its.as_slice(), &points].concat();
                let Some(c) = Circle::through(&both) else {
                    continue;
                };
                let off = c.worst(&both);
                let may = 1.2 + (0.004 * c.radius).min(0.05 * cap) + 0.02 * cap;
                if off < may && best.is_none_or(|b| off < b.0) {
                    best = Some((off, k, c));
                }
            }
            match best {
                Some((_, k, c)) => {
                    groups[k].0 = c;
                    groups[k].1.extend(points);
                }
                None => groups.push((circle, points, weight)),
            }
        }
        let bows = groups.into_iter();
        bows.flat_map(|(c, points, _)| self.bows(c, points))
            .collect()
    }

    /// One circle, or an arc for each part of it that is drawn.
    fn bows(&self, circle: Circle, points: Vec<Point>) -> Vec<Bow> {
        let circle = sharpened(self, circle, &points);
        let weight = self.weigh_bow(&circle, &points);
        let n = (TAU * circle.radius).round().max(24.0);
        let hits = (0..n as usize).filter(|i| {
            let p = circle.at(TAU * *i as f64 / n);
            self.ink.near(p[0], p[1])
        });
        let share = hits.count() as f64 / n;
        let bow = |from, sweep| Bow {
            circle,
            from,
            sweep,
            weight,
        };
        if share > 0.9 && points.len() as f64 > 0.45 * n {
            return vec![bow(0.0, TAU)];
        }
        let mut at: Vec<f64> = points.iter().map(|p| circle.angle(*p)).collect();
        at.sort_by(f64::total_cmp);
        let Some(first) = at.first().copied() else {
            return Vec::new();
        };
        at.push(first + TAU);
        let gaps: Vec<[f64; 2]> = at.windows(2).map(|p| [p[0], p[1]]).collect();
        let widest = |a: &&[f64; 2], b: &&[f64; 2]| (a[1] - a[0]).total_cmp(&(b[1] - b[0]));
        let Some(widest) = gaps.iter().max_by(widest) else {
            return Vec::new();
        };
        // It ends at its widest gap, and at each other one that is paper.
        let ends = gaps
            .iter()
            .filter(|g| *g == widest || self.is_paper(&circle, **g));
        let ends: Vec<[f64; 2]> = ends.copied().collect();
        let mut out = Vec::new();
        for (k, gap) in ends.iter().enumerate() {
            let next = ends.get(k + 1).map_or(ends[0][0] + TAU, |g| g[0]);
            let (from, sweep) = (gap[1], next - gap[1]);
            let long = sweep * circle.radius;
            let many = at
                .iter()
                .filter(|a| (**a - from).rem_euclid(TAU) <= sweep + 1e-9);
            if long > 0.4 * self.cap && many.count() as f64 > 0.3 * long {
                out.push(bow(from, sweep));
            }
        }
        out
    }

    /// Is nothing drawn on this part of a circle? A line that crosses it, or an arrow over it, is no gap.
    fn is_paper(&self, c: &Circle, [from, to]: [f64; 2]) -> bool {
        let long = (to - from) * c.radius;
        if long < 0.5 * self.cap {
            return false;
        }
        let n = long.ceil() as usize;
        let dark = |k: &usize| {
            let p = c.at(from + (to - from) * *k as f64 / n as f64);
            self.is_dark([p, p])
        };
        2 * (0..=n).filter(dark).count() < n
    }
}
