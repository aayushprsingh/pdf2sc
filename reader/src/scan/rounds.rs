//! Circles and arcs from the round pieces of lines: pieces of one circle belong together, and what is not drawn of it stays open.
//! Provenance: port of `rounded` in `web/page/scan-lines.js`, of this repository; the open parts are original code.

use super::fit::Circle;
use super::lines::{Bow, Sight, alike};
use super::sharp::sharpened;
use crate::shapes::{Point, distance};
use std::f64::consts::TAU;

/// With more round pieces than this each one goes to the best circle so far: to compare all pairs again and again would take too long.
const MANY: usize = 120;
/// Pixels: so much better is a circle around the middle of a hole.
const AROUND: f64 = 0.6;

/// Round pieces that lie on one circle.
struct Group {
    circle: Circle,
    points: Vec<Point>,
    weight: Option<f64>,
}

impl Sight<'_> {
    /// Round pieces with the same middle and radius become one circle or arc.
    pub fn rounded(&self, mut round: Vec<(Circle, Vec<Point>)>) -> Vec<Bow> {
        round.sort_by_key(|r| std::cmp::Reverse(r.1.len()));
        let all = round.into_iter().map(|(circle, points)| Group {
            weight: self.weigh_bow(&circle, &points),
            circle,
            points,
        });
        let all: Vec<Group> = all.collect();
        let groups = if all.len() > MANY {
            self.one_by_one(all)
        } else {
            self.best_first(all)
        };
        let bows = groups.into_iter();
        bows.flat_map(|g| self.bows(g.circle, g.points)).collect()
    }

    /// The circle of both, and how far the worst pixel is from it. A short arc alone says little about its circle; both together have
    /// to lie on one.
    fn both(&self, g: &Group, h: &Group) -> Option<(f64, Circle)> {
        if !alike(g.weight, h.weight) || g.circle.worst(&h.points) > 2.0 + 0.1 * g.circle.radius {
            return None;
        }
        let both = [g.points.as_slice(), &h.points].concat();
        let c = Circle::through(&both)?;
        let off = c.worst(&both);
        let may = 1.2 + (0.004 * c.radius).min(0.05 * self.cap) + 0.02 * self.cap;
        (off < may).then_some((off, c))
    }

    fn one_by_one(&self, all: Vec<Group>) -> Vec<Group> {
        let mut out: Vec<Group> = Vec::new();
        for h in all {
            let fits = out.iter().enumerate();
            let fits = fits.filter_map(|(k, g)| Some((k, self.both(g, &h)?)));
            match fits.min_by(|a, b| a.1.0.total_cmp(&b.1.0)) {
                Some((k, (_, c))) => {
                    out[k].circle = c;
                    out[k].points.extend(h.points);
                }
                None => out.push(h),
            }
        }
        out
    }

    /// The two that fit best are joined first. Two slots around a hole each have a short arc on the inner and on the outer circle. The
    /// inner one of the left slot and the outer one of the right lie on one circle too, to half a pixel, but that has its middle beside
    /// the hole.
    fn best_first(&self, mut all: Vec<Group>) -> Vec<Group> {
        let whole = all
            .iter()
            .filter(|g| g.points.len() as f64 > 0.6 * TAU * g.circle.radius);
        let holes: Vec<Circle> = whole.map(|g| g.circle).collect();
        let fit = |g: &Group, h: &Group| {
            let (off, c) = self.both(g, h)?;
            let near = |o: &Circle| distance(o.centre, c.centre) < 1.5 + 0.004 * c.radius;
            Some((off - if holes.iter().any(near) { AROUND } else { 0.0 }, c))
        };
        let n = all.len();
        let mut fits = Vec::new();
        for k in 0..n {
            fits.extend((0..k).filter_map(|i| Some((i, k, fit(&all[i], &all[k])?))));
        }
        let mut gone = vec![false; n];
        let best = |fits: &[(usize, usize, (f64, Circle))]| {
            let all = fits.iter().copied();
            all.min_by(|a, b| a.2.0.total_cmp(&b.2.0))
        };
        while let Some((i, k, (_, circle))) = best(&fits) {
            let points = std::mem::take(&mut all[k].points);
            all[i].points.extend(points);
            all[i].circle = circle;
            gone[k] = true;
            fits.retain(|f| ![f.0, f.1].iter().any(|m| [i, k].contains(m)));
            for m in (0..n).filter(|m| *m != i && !gone[*m]) {
                let (a, b) = (m.min(i), m.max(i));
                fits.extend(fit(&all[a], &all[b]).map(|f| (a, b, f)));
            }
        }
        let left = all.into_iter().zip(gone);
        left.filter_map(|(g, gone)| (!gone).then_some(g)).collect()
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
